// SPDX-License-Identifier: MPL-2.0

//! Runtime-only completion gate for one orderless migration round.

use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use ostd::sync::LocalIrqDisabled;

use super::{
    CompletionJob, CompletionQueue, durability::DurabilityArbiter, worker::RtioWorkerRuntime,
};
use crate::{
    fs::{
        fs_impls::ext4::{block_group::AllocationGroupLease, pipeline_profile as pp},
        rnvpc::redirect_index::{DirtyNvExtentEntry, NvExtentEntryLease},
    },
    prelude::*,
};

pub(crate) struct MigrationBatch {
    remaining_branches: AtomicUsize,
    remaining_data_requests: AtomicUsize,
    metadata_succeeded: AtomicBool,
    queued: AtomicBool,
    page_count: usize,
    created_at_ns: u64,
    ready_at_ns: AtomicU64,
    owner_worker_id: Option<usize>,
    migration_leases: Mutex<Option<Vec<AllocationGroupLease>>>,
    nv_entry_leases: Mutex<Option<Vec<NvExtentEntryLease>>>,
    /// Immutable entry references used by the BIO completion callback.  The
    /// callback runs with local IRQs disabled and therefore must not acquire
    /// the sleepable `nv_entry_leases` mutex.
    migration_io_entries: Vec<Arc<DirtyNvExtentEntry>>,
    /// One sample per NV entry lease in submission order.
    pub(super) checkpoint_versions:
        Mutex<Vec<Option<(Arc<super::super::inode::Inode>, core::ops::Range<u64>, u64)>>>,
    jobs: SpinLock<Vec<CompletionJob>, LocalIrqDisabled>,
}

impl MigrationBatch {
    pub(super) fn new(
        data_requests: usize,
        page_count: usize,
        migration_leases: Vec<AllocationGroupLease>,
        nv_entry_leases: Vec<NvExtentEntryLease>,
        owner_worker_id: Option<usize>,
        metadata_pending: bool,
    ) -> Arc<Self> {
        debug_assert!(data_requests != 0);
        let migration_io_entries = nv_entry_leases
            .iter()
            .map(|lease| lease.entry().clone())
            .collect();
        Arc::new(Self {
            remaining_branches: AtomicUsize::new(data_requests + usize::from(metadata_pending)),
            remaining_data_requests: AtomicUsize::new(data_requests),
            metadata_succeeded: AtomicBool::new(true),
            queued: AtomicBool::new(false),
            page_count,
            created_at_ns: pp::now(),
            ready_at_ns: AtomicU64::new(0),
            owner_worker_id,
            migration_leases: Mutex::new(Some(migration_leases)),
            nv_entry_leases: Mutex::new(Some(nv_entry_leases)),
            migration_io_entries,
            checkpoint_versions: Mutex::new(Vec::new()),
            jobs: SpinLock::new(Vec::with_capacity(data_requests)),
        })
    }

    pub(super) const fn page_count(&self) -> usize {
        self.page_count
    }

    pub(super) const fn owner_worker_id(&self) -> Option<usize> {
        self.owner_worker_id
    }

    pub(super) fn take_migration_leases(&self) -> Vec<AllocationGroupLease> {
        self.migration_leases.lock().take().unwrap_or_default()
    }

    pub(super) fn take_nv_entry_leases(&self) -> Vec<NvExtentEntryLease> {
        self.nv_entry_leases.lock().take().unwrap_or_default()
    }

    pub(super) fn with_nv_entry_leases<T>(
        &self,
        operation: impl FnOnce(&[NvExtentEntryLease]) -> Result<T>,
    ) -> Result<T> {
        let leases = self.nv_entry_leases.lock();
        operation(leases.as_deref().unwrap_or(&[]))
    }

    pub(super) fn completion_started(&self) -> u64 {
        let started = pp::now();
        let ready = self.ready_at_ns.load(Ordering::Acquire);
        if ready != 0 {
            pp::NV_COMPLETION_QUEUE_WAIT.record_since(ready, self.page_count);
        }
        started
    }

    pub(super) fn complete_data(
        self: &Arc<Self>,
        job: CompletionJob,
        queue: &CompletionQueue,
        trigger: &ostd::sync::WaitQueue,
    ) {
        self.jobs.lock().push(job);
        self.release_data_pins_if_last_request();
        let previous = self.remaining_branches.fetch_sub(1, Ordering::AcqRel);
        debug_assert!(previous != 0);
        if previous == 1 {
            self.try_queue(queue, trigger);
        }
    }

    pub(super) fn complete_data_for_owner(
        self: &Arc<Self>,
        job: CompletionJob,
        runtime: &RtioWorkerRuntime,
        arbiter: &DurabilityArbiter,
    ) {
        self.jobs.lock().push(job);
        self.release_data_pins_if_last_request();
        let previous = self.remaining_branches.fetch_sub(1, Ordering::AcqRel);
        debug_assert!(previous != 0);
        if previous == 1 && !self.queued.swap(true, Ordering::AcqRel) {
            let ready_at = pp::now();
            pp::NV_ASYNC_READY_WAIT.record_since(self.created_at_ns, self.page_count);
            self.ready_at_ns.store(ready_at, Ordering::Release);
            runtime.publish_data_complete(self.clone(), arbiter);
        }
    }

    fn release_data_pins_if_last_request(&self) {
        if self.owner_worker_id.is_some() {
            pp::record_rtio_bio_completion();
        }
        if self.remaining_data_requests.fetch_sub(1, Ordering::AcqRel) != 1 {
            return;
        }
        if self.owner_worker_id.is_some() {
            let completed_at_ns = pp::now();
            pp::record_rtio_batch_completion(self.page_count, self.created_at_ns, completed_at_ns);
        }
        for entry in &self.migration_io_entries {
            let _ = entry.release_migration_io_pin();
        }
    }

    pub(super) fn complete_metadata_for_owner(
        self: &Arc<Self>,
        succeeded: bool,
        runtime: &RtioWorkerRuntime,
        arbiter: &DurabilityArbiter,
    ) {
        if !succeeded {
            self.metadata_succeeded.store(false, Ordering::Release);
        }
        let previous = self.remaining_branches.fetch_sub(1, Ordering::AcqRel);
        debug_assert!(previous != 0);
        if previous == 1 && !self.queued.swap(true, Ordering::AcqRel) {
            let ready_at = pp::now();
            pp::NV_ASYNC_READY_WAIT.record_since(self.created_at_ns, self.page_count);
            self.ready_at_ns.store(ready_at, Ordering::Release);
            runtime.publish_data_complete(self.clone(), arbiter);
        }
    }

    pub(super) fn metadata_succeeded(&self) -> bool {
        self.metadata_succeeded.load(Ordering::Acquire)
    }

    fn try_queue(self: &Arc<Self>, queue: &CompletionQueue, trigger: &ostd::sync::WaitQueue) {
        if self.remaining_branches.load(Ordering::Acquire) != 0
            || self.queued.swap(true, Ordering::AcqRel)
        {
            return;
        }
        let ready_at = pp::now();
        pp::NV_ASYNC_READY_WAIT.record_since(self.created_at_ns, self.page_count);
        self.ready_at_ns.store(ready_at, Ordering::Release);
        queue.lock().push_back(self.clone());
        trigger.wake_one();
    }

    pub(super) fn take_jobs(&self) -> Vec<CompletionJob> {
        let mut jobs = self.jobs.lock();
        core::mem::take(&mut *jobs)
    }
}

#[cfg(ktest)]
mod tests {
    use aster_block::bio::BioStatus;
    use ostd::prelude::ktest;

    use super::*;

    fn queue() -> CompletionQueue {
        Arc::new(SpinLock::new(VecDeque::new()))
    }

    #[ktest]
    fn orderless_batch_waits_for_all_data_once() {
        let trigger = ostd::sync::WaitQueue::new();
        let completed = queue();
        let batch = MigrationBatch::new(1, 7, Vec::new(), Vec::new(), None, false);
        batch.complete_data(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &completed,
            &trigger,
        );
        assert_eq!(completed.lock().len(), 1);
        let ready = completed.lock().pop_front().unwrap();
        assert_eq!(ready.page_count(), 7);
        let jobs = ready.take_jobs();
        assert_eq!(jobs.len(), 1);
    }

    #[ktest]
    fn rnvpce_batch_retains_immutable_owner() {
        let batch = MigrationBatch::new(1, 7, Vec::new(), Vec::new(), Some(3), false);
        assert_eq!(batch.owner_worker_id(), Some(3));
    }

    #[ktest]
    fn orderless_batch_waits_for_data_and_metadata() {
        let trigger = Arc::new(ostd::sync::WaitQueue::new());
        let runtime = RtioWorkerRuntime::new(0, trigger);
        let arbiter = DurabilityArbiter::new();
        arbiter.note_submitted_pages(7);
        let batch = MigrationBatch::new(1, 7, Vec::new(), Vec::new(), Some(0), true);
        batch.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &runtime,
            &arbiter,
        );
        assert_eq!(runtime.data_complete_depth(), 0);
        batch.complete_metadata_for_owner(true, &runtime, &arbiter);
        assert_eq!(runtime.data_complete_depth(), 1);
        assert!(batch.metadata_succeeded());
    }

    #[ktest]
    fn orderless_batch_accepts_metadata_first_completion() {
        let trigger = Arc::new(ostd::sync::WaitQueue::new());
        let runtime = RtioWorkerRuntime::new(0, trigger);
        let arbiter = DurabilityArbiter::new();
        arbiter.note_submitted_pages(4);
        let batch = MigrationBatch::new(1, 4, Vec::new(), Vec::new(), Some(0), true);

        batch.complete_metadata_for_owner(true, &runtime, &arbiter);
        assert_eq!(runtime.data_complete_depth(), 0);
        batch.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &runtime,
            &arbiter,
        );

        assert_eq!(runtime.data_complete_depth(), 1);
        assert!(batch.metadata_succeeded());
    }

    #[ktest]
    fn orderless_batch_preserves_each_branch_failure() {
        let trigger = Arc::new(ostd::sync::WaitQueue::new());
        let runtime = RtioWorkerRuntime::new(0, trigger);
        let arbiter = DurabilityArbiter::new();
        arbiter.note_submitted_pages(2);
        let metadata_failure = MigrationBatch::new(1, 1, Vec::new(), Vec::new(), Some(0), true);
        metadata_failure.complete_metadata_for_owner(false, &runtime, &arbiter);
        metadata_failure.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &runtime,
            &arbiter,
        );
        assert!(!metadata_failure.metadata_succeeded());

        let data_failure = MigrationBatch::new(1, 1, Vec::new(), Vec::new(), Some(0), true);
        data_failure.complete_metadata_for_owner(true, &runtime, &arbiter);
        data_failure.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::IoError,
                pages: Vec::new(),
            },
            &runtime,
            &arbiter,
        );
        assert_eq!(runtime.data_complete_depth(), 2);
        let jobs = data_failure.take_jobs();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].status, BioStatus::IoError);
    }
}
