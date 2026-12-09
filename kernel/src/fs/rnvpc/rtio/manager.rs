// SPDX-License-Identifier: MPL-2.0

use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use ostd::sync::{RwMutexReadGuard, RwMutexWriteGuard};

use super::RtioFilesystemOps;
use crate::{fs::rnvpc::frame::Rnvpc, prelude::*};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RtioConfig {
    pub(crate) worker_count: usize,
    pub(crate) worker_slots: usize,
    pub(crate) submission_queues: u16,
}

/// Serializes quiesced drain operations against normal migration rounds.
pub(crate) struct MigrationGate {
    access: RwMutex<()>,
    exclusive_serial: Mutex<()>,
    quiescing: AtomicBool,
    shared_waiters: ostd::sync::WaitQueue,
}

impl MigrationGate {
    pub(crate) const fn new() -> Self {
        Self {
            access: RwMutex::new(()),
            exclusive_serial: Mutex::new(()),
            quiescing: AtomicBool::new(false),
            shared_waiters: ostd::sync::WaitQueue::new(),
        }
    }

    pub(crate) fn enter_shared(&self) -> MigrationPermit<'_> {
        self.shared_waiters.wait_until(|| {
            if self.quiescing.load(Ordering::Acquire) {
                return None;
            }
            let access = self.access.try_read()?;
            if self.quiescing.load(Ordering::Acquire) {
                drop(access);
                return None;
            }
            Some(MigrationPermit { _access: access })
        })
    }

    pub(crate) fn enter_exclusive(&self) -> MigrationQuiesceGuard<'_> {
        let serial = self.exclusive_serial.lock();
        self.quiescing.store(true, Ordering::Release);
        let access = self.access.write();
        MigrationQuiesceGuard {
            gate: self,
            access: Some(access),
            _serial: serial,
        }
    }

    #[cfg(ktest)]
    pub(crate) fn is_quiescing_for_test(&self) -> bool {
        self.quiescing.load(Ordering::Acquire)
    }
}

pub(crate) struct MigrationPermit<'a> {
    _access: RwMutexReadGuard<'a, ()>,
}

pub(crate) struct MigrationQuiesceGuard<'a> {
    pub(crate) gate: &'a MigrationGate,
    access: Option<RwMutexWriteGuard<'a, ()>>,
    _serial: MutexGuard<'a, ()>,
}

impl Drop for MigrationQuiesceGuard<'_> {
    fn drop(&mut self) {
        drop(self.access.take());
        self.gate.quiescing.store(false, Ordering::Release);
        self.gate.shared_waiters.wake_all();
    }
}

/// Runtime state shared by the WAL and redirect-entry migration pipelines.
pub(crate) struct RtioManager<O: RtioFilesystemOps> {
    pool: Arc<Rnvpc>,
    fs_id: u64,
    config: RtioConfig,
    ops: O,
    pub(crate) migration_lock: Mutex<()>,
    pub(crate) migration_gate: MigrationGate,
    pub(crate) worker_triggers: Box<[Arc<ostd::sync::WaitQueue>]>,
    pub(crate) worker_epochs: Box<[AtomicUsize]>,
    pub(crate) worker_wake_pending: Box<[AtomicBool]>,
    pub(crate) worker_runtimes: Box<[O::WorkerRuntime]>,
    pub(crate) durability: O::Durability,
    pub(crate) capacity_waiters: AtomicUsize,
    pub(crate) progress_waiters: AtomicUsize,
    pub(crate) completion_lock: Mutex<()>,
    pub(crate) completion_queue: O::CompletionQueue,
    pub(crate) completion_trigger: Arc<ostd::sync::WaitQueue>,
    pub(crate) reclaim_queue: O::ReclaimQueue,
    pub(crate) reclaim_pending: AtomicUsize,
    pub(crate) in_flight: AtomicUsize,
    pub(crate) failed: AtomicBool,
    profile: O::Profile,
}

impl<O: RtioFilesystemOps> RtioManager<O> {
    pub(crate) fn new(pool: Arc<Rnvpc>, fs_id: u64, config: RtioConfig, ops: O) -> Result<Self> {
        if config.worker_count == 0 || config.worker_slots == 0 {
            return_errno_with_message!(Errno::EINVAL, "rTIO requires at least one worker");
        }
        let worker_triggers = (0..config.worker_slots)
            .map(|_| Arc::new(ostd::sync::WaitQueue::new()))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let worker_epochs = (0..config.worker_slots)
            .map(|_| AtomicUsize::new(0))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let worker_wake_pending = (0..config.worker_slots)
            .map(|_| AtomicBool::new(false))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let worker_runtimes = worker_triggers
            .iter()
            .enumerate()
            .map(|(worker_id, trigger)| ops.make_worker_runtime(worker_id, trigger.clone()))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let durability = ops.make_durability();
        let completion_queue = ops.make_completion_queue();
        let reclaim_queue = ops.make_reclaim_queue(config.worker_count)?;
        let profile = ops.make_profile(config.worker_count, config.submission_queues);
        Ok(Self {
            pool,
            fs_id,
            config,
            ops,
            migration_lock: Mutex::new(()),
            migration_gate: MigrationGate::new(),
            worker_triggers,
            worker_epochs,
            worker_wake_pending,
            worker_runtimes,
            durability,
            capacity_waiters: AtomicUsize::new(0),
            progress_waiters: AtomicUsize::new(0),
            completion_lock: Mutex::new(()),
            completion_queue,
            completion_trigger: Arc::new(ostd::sync::WaitQueue::new()),
            reclaim_queue,
            reclaim_pending: AtomicUsize::new(0),
            in_flight: AtomicUsize::new(0),
            failed: AtomicBool::new(false),
            profile,
        })
    }

    pub(crate) fn pool(&self) -> &Arc<Rnvpc> {
        &self.pool
    }

    pub(crate) const fn fs_id(&self) -> u64 {
        self.fs_id
    }

    pub(crate) const fn config(&self) -> RtioConfig {
        self.config
    }

    pub(crate) fn ops(&self) -> &O {
        &self.ops
    }

    pub(crate) fn profile(&self) -> &O::Profile {
        &self.profile
    }

    /// Coalesces repeated wake requests until the worker begins its next round.
    pub(crate) fn request_worker(&self, worker_id: usize) -> bool {
        let (Some(pending), Some(epoch), Some(trigger)) = (
            self.worker_wake_pending.get(worker_id),
            self.worker_epochs.get(worker_id),
            self.worker_triggers.get(worker_id),
        ) else {
            return false;
        };
        if pending.swap(true, Ordering::AcqRel) {
            return false;
        }
        epoch.fetch_add(1, Ordering::Release);
        trigger.wake_one();
        true
    }

    pub(crate) fn request_all_workers(&self) {
        for worker_id in 0..self.worker_triggers.len() {
            self.request_worker(worker_id);
        }
    }

    pub(crate) fn begin_worker_round(&self, worker_id: usize) -> usize {
        let Some(pending) = self.worker_wake_pending.get(worker_id) else {
            return 0;
        };
        let observed = self.worker_epochs[worker_id].load(Ordering::Acquire);
        pending.store(false, Ordering::Release);
        observed
    }

    pub(crate) fn fail_stop(&self) {
        self.failed.store(true, Ordering::Release);
        self.completion_trigger.wake_all();
        self.request_all_workers();
        self.pool.wake_data_capacity_waiters();
    }
}

#[cfg(ktest)]
mod tests {
    use ostd::prelude::ktest;

    use super::*;
    use crate::fs::rnvpc::rtio::{RtioFilesystemOps, RtioIoLimits};

    struct TestOps;

    impl RtioFilesystemOps for TestOps {
        type AllocationLease = ();
        type MappingBatch = ();
        type WorkerRuntime = ();
        type Durability = ();
        type CompletionQueue = ();
        type ReclaimQueue = ();
        type Profile = ();

        fn io_limits(&self) -> Result<RtioIoLimits> {
            Ok(RtioIoLimits {
                submission_queues: 1,
                max_segments_per_bio: 1,
            })
        }

        fn make_worker_runtime(
            &self,
            _worker_id: usize,
            _trigger: Arc<ostd::sync::WaitQueue>,
        ) {
        }

        fn make_durability(&self) {}
        fn make_completion_queue(&self) {}
        fn make_reclaim_queue(&self, _worker_count: usize) -> Result<()> {
            Ok(())
        }
        fn make_profile(&self, _worker_count: usize, _submission_queues: u16) {}
        fn flush_device(&self) -> Result<()> {
            Ok(())
        }
    }

    #[ktest]
    fn rnvpce_rtio_manager_binds_pool_and_fs() {
        crate::fs::rnvpc::init_for_ext4_tests();
        let pool = crate::fs::rnvpc::pool().unwrap().clone();
        let manager = RtioManager::new(
            pool.clone(),
            0x3141,
            RtioConfig {
                worker_count: 1,
                worker_slots: 1,
                submission_queues: 1,
            },
            TestOps,
        )
        .unwrap();

        assert!(Arc::ptr_eq(manager.pool(), &pool));
        assert_eq!(manager.fs_id(), 0x3141);
        assert!(manager.request_worker(0));
        assert!(!manager.request_worker(0));
        assert_eq!(manager.begin_worker_round(0), 1);
        assert!(manager.request_worker(0));
    }
}
