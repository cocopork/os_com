// SPDX-License-Identifier: MPL-2.0

//! Bounded asynchronous NV migration with queue-bound rTIO workers.
//! BIO callbacks enqueue only;
//! process-context completion owns durability and publishes reclaim work items;
//! foreground or background helpers own SSD publication and NVPage reclamation.
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use aster_block::bio::{BioDirection, BioQueueAffinity};
use ostd::{
    cpu::CpuId,
    mm::io::util::HasVmReaderWriter,
    sync::{LocalIrqDisabled, RwMutexWriteGuard},
    util::id_set::Id,
};
use spin::Once;

use super::{
    block_group::AllocationGroupLease, fs::Ext4, inode::RnvpceSsdMapping, pipeline_profile as pp,
    prelude::*,
};
use crate::fs::rnvpc::{
    self,
    batch_metrics::{self, Event, Phase},
    frame::EvictingDataPage,
    redirect_index::NvExtentEntryLease,
};

mod batch;
mod durability;
mod reclaim;
pub(crate) mod worker;

use batch::MigrationBatch;
pub(super) use durability::DurabilityArbiter;
use reclaim::ReclaimQueueSet;
use worker::DurableBatchResult;
pub(super) use worker::RtioWorkerRuntime;

const MIGRATION_BATCH_PAGES: usize = super::writeback::WRITEBACK_BATCH;
const RECLAIM_BATCH_ENTRIES: usize = 128;
const METADATA_WRITEBACK_HIGH_WATER_NUMERATOR: usize = 3;
const METADATA_WRITEBACK_HIGH_WATER_DENOMINATOR: usize = 4;

struct SsdMappingUpdate {
    lease_index: usize,
    inode: u64,
    logical_start: u64,
    page_count: u16,
    ranges: Vec<Range<Ext4Bid>>,
}

struct SsdMappingBatch {
    updates: Vec<SsdMappingUpdate>,
    allocation_groups: BTreeMap<usize, Range<Ext4Bid>>,
}

fn should_writeback_native_metadata(metadata_pages: usize, reserve_pages: usize) -> bool {
    let high_water = reserve_pages
        .saturating_mul(METADATA_WRITEBACK_HIGH_WATER_NUMERATOR)
        .div_ceil(METADATA_WRITEBACK_HIGH_WATER_DENOMINATOR)
        .max(1);
    metadata_pages >= high_water
}

fn should_run_background_migration(
    worker_dirty_pages: usize,
    capacity_waiters: usize,
    progress_waiters: usize,
) -> bool {
    worker_dirty_pages != 0
        && (worker_dirty_pages >= MIGRATION_BATCH_PAGES
            || capacity_waiters != 0
            || progress_waiters != 0)
}

fn is_retryable_migration_round_error(errno: Errno) -> bool {
    matches!(errno, Errno::EAGAIN | Errno::EBUSY)
}

fn is_stale_allocation_writeback_candidate(errno: Errno) -> bool {
    matches!(errno, Errno::EBUSY | Errno::ENOENT | Errno::ESTALE)
}
const MAX_RTIO_WORKERS: usize = 16;
const DEFAULT_RTIO_WORKERS: usize = 8;

static RTIO_WORKERS_PARAM: Once<String> = Once::new();
aster_cmdline::define_kv_param!("rtio_workers", RTIO_WORKERS_PARAM);

pub(super) fn rtio_worker_count(
    mode: rnvpc::mode::RnvpcMode,
    _cpu_count: usize,
    submission_queues: u16,
    override_value: Option<usize>,
) -> Result<usize> {
    if override_value.is_some_and(|workers| !(1..=MAX_RTIO_WORKERS).contains(&workers)) {
        return_errno_with_message!(Errno::EINVAL, "rtio_workers must be between 1 and 16");
    }
    if mode != rnvpc::mode::RnvpcMode::RnvpcExtend {
        return Ok(1);
    }
    let submission_queues = usize::from(submission_queues);
    if submission_queues == 0 || override_value.is_some_and(|workers| workers > submission_queues) {
        return_errno_with_message!(
            Errno::EINVAL,
            "rtio_workers exceeds available submission queues"
        );
    }
    Ok(override_value.unwrap_or_else(|| DEFAULT_RTIO_WORKERS.min(submission_queues)))
}

pub(super) fn configured_rtio_worker_count(
    mode: rnvpc::mode::RnvpcMode,
    submission_queues: u16,
) -> Result<usize> {
    let override_value = RTIO_WORKERS_PARAM
        .get()
        .map(|value| {
            value
                .parse::<usize>()
                .map_err(|_| Error::with_message(Errno::EINVAL, "rtio_workers must be an integer"))
        })
        .transpose()?;
    rtio_worker_count(
        mode,
        ostd::cpu::num_cpus(),
        submission_queues,
        override_value,
    )
}

const fn uses_shared_migration_rounds(mode: rnvpc::mode::RnvpcMode) -> bool {
    matches!(mode, rnvpc::mode::RnvpcMode::RnvpcExtend)
}

enum MigrationSubmitter {
    Worker(u16),
    Quiesced(u16),
    Legacy,
}

impl MigrationSubmitter {
    fn affinity(&self) -> BioQueueAffinity {
        match self {
            Self::Worker(queue_id) => BioQueueAffinity::Queue(*queue_id),
            Self::Quiesced(queue_id) => BioQueueAffinity::Queue(*queue_id),
            Self::Legacy => BioQueueAffinity::Any,
        }
    }
}

pub(super) struct MigrationGate {
    access: RwMutex<()>,
    exclusive_serial: Mutex<()>,
    quiescing: AtomicBool,
    shared_waiters: ostd::sync::WaitQueue,
}

impl MigrationGate {
    pub(super) const fn new() -> Self {
        Self {
            access: RwMutex::new(()),
            exclusive_serial: Mutex::new(()),
            quiescing: AtomicBool::new(false),
            shared_waiters: ostd::sync::WaitQueue::new(),
        }
    }

    pub(super) fn enter_shared(&self) -> MigrationPermit<'_> {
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

    pub(super) fn enter_exclusive(&self) -> MigrationQuiesceGuard<'_> {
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
    fn is_quiescing_for_test(&self) -> bool {
        self.quiescing.load(Ordering::Acquire)
    }
}

pub(super) struct MigrationPermit<'a> {
    _access: RwMutexReadGuard<'a, ()>,
}

pub(super) struct MigrationQuiesceGuard<'a> {
    gate: &'a MigrationGate,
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

pub(super) type CompletionQueue = Arc<SpinLock<VecDeque<Arc<MigrationBatch>>, LocalIrqDisabled>>;

pub(super) struct CompletionJob {
    status: BioStatus,
    pages: Vec<PendingPage>,
}
pub(super) type ReclaimQueue = Arc<ReclaimQueueSet<ReclaimWorkItem>>;

pub(super) fn reclaim_queue(worker_count: usize) -> Result<ReclaimQueue> {
    Ok(Arc::new(ReclaimQueueSet::new(worker_count)?))
}

#[cfg(ktest)]
pub(super) fn assert_reclaim_queue_contract() {
    reclaim::assert_queue_contract();
}

pub(super) struct ReclaimWorkItem {
    entry: NvExtentEntryLease,
    batch: Arc<ReclaimBatch>,
    ready_at_ns: u64,
}

struct ReclaimBatch {
    remaining_work_items: AtomicUsize,
}

impl ReclaimBatch {
    fn new(work_items: usize) -> Arc<Self> {
        debug_assert!(work_items != 0);
        Arc::new(Self {
            remaining_work_items: AtomicUsize::new(work_items),
        })
    }

    fn complete_work_item(&self, fs: &Ext4) {
        if self.remaining_work_items.fetch_sub(1, Ordering::AcqRel) == 1 {
            fs.request_nv_migration();
        }
    }
}

struct PendingPage {
    inode: u64,
    index: u64,
    page: rnvpc::id::NvPageId,
    generation: u64,
    target: u64,
    lease: MigrationLease,
}

enum MigrationLease {
    Legacy(EvictingDataPage),
}

impl MigrationLease {
    fn dma_segment(&self) -> Result<ostd::mm::USegment> {
        match self {
            Self::Legacy(lease) => lease.dma_segment(),
        }
    }
}

impl Ext4 {
    pub(super) fn release_unpublished_rnvpce_range(
        &self,
        range: Range<Ext4Bid>,
        nvm_allocated: bool,
    ) -> Result<()> {
        if nvm_allocated {
            return self
                .persist_rnvpce_free_before_release(range)
                .map_err(|failure| failure.into_error());
        }
        let op = self.begin_op(self.single_block_map_credits(0))?;
        self.free_blocks(
            super::journal::BlockFreeAuth::without_revoke_duty(
                range.start,
                u32::try_from(range.end - range.start).map_err(|_| Error::new(Errno::EOVERFLOW))?,
            ),
            op.get(),
        )
    }

    pub(super) fn rollback_unpublished_rnvpce_ranges(
        &self,
        ranges: &[Range<Ext4Bid>],
    ) -> Result<()> {
        for range in ranges.iter().rev() {
            self.release_unpublished_rnvpce_range(range.clone(), true)?;
        }
        Ok(())
    }

    pub(super) fn start_nv_migration(self: &Arc<Self>) -> Result<()> {
        let worker_count = if uses_shared_migration_rounds(self.rnvpc_mode()) {
            self.rtio_profile.worker_count()
        } else {
            1
        };
        if uses_shared_migration_rounds(self.rnvpc_mode()) {
            pp::configure_rtio_workers(worker_count);
            rnvpc::pool()
                .ok_or_else(|| Error::new(Errno::EINVAL))?
                .configure_migration_workers(self.rnvpc_fs_id(), worker_count)?;
        }
        if !self.nv_migration_enabled() {
            return Ok(());
        }
        for worker_id in 0..worker_count {
            // Bind once before spawning; scheduler migration never changes the queue.
            let affinity = BioQueueAffinity::Queue(worker_id as u16);
            if uses_shared_migration_rounds(self.rnvpc_mode()) {
                self.rtio_profile
                    .record_worker_mapping(self.block_device().as_ref(), worker_id);
            }
            let weak = Arc::downgrade(self);
            let trigger = self.nv_migration_triggers[worker_id].clone();
            crate::thread::kernel_thread::ThreadOptions::new(move || {
                loop {
                    let observed;
                    let durability_generation;
                    {
                        let Some(fs) = weak.upgrade() else {
                            break;
                        };
                        observed = fs.begin_nv_migration_worker_round(worker_id);
                        durability_generation = fs.rtio_durability.generation();
                        if uses_shared_migration_rounds(fs.rnvpc_mode()) {
                            if let Err(error) = fs.process_rtio_worker_completions(worker_id) {
                                error!("rTIO owner completion failed: {error:?}");
                                fs.fail_nv_migration();
                            }
                            match fs
                                .rtio_durability
                                .try_advance_background(&fs, Some(worker_id))
                            {
                                Ok(_) => {}
                                Err(error) => {
                                    error!("rTIO durability failed: {error:?}");
                                    fs.fail_nv_migration();
                                }
                            }
                            if let Err(error) = fs.process_rtio_worker_completions(worker_id) {
                                error!("rTIO owner completion failed: {error:?}");
                                fs.fail_nv_migration();
                            }
                        }
                        if fs.is_shutdown() || fs.nv_migration_failed.load(Ordering::Acquire) {
                            break;
                        }
                        let capacity_waiters = fs.nv_capacity_waiters.load(Ordering::Acquire);
                        let progress_waiters =
                            fs.nv_migration_progress_waiters.load(Ordering::Acquire);
                        // Completed pages remain a clean NV cache until space
                        // or an explicit progress barrier requires reclamation.
                        if capacity_waiters != 0 || progress_waiters != 0 {
                            match fs.help_nv_reclaim(worker_id, MIGRATION_BATCH_PAGES) {
                                Ok(reclaimed) if reclaimed != 0 => continue,
                                Ok(_) => {}
                                Err(error) => {
                                    error!("NV worker-local reclaim failed: {error:?}");
                                    fs.fail_nv_migration();
                                    break;
                                }
                            }
                        }
                        let run_migration = if uses_shared_migration_rounds(fs.rnvpc_mode()) {
                            let pool = rnvpc::pool()
                                .expect("rNVPCe migration worker requires an initialized pool");
                            let mut worker_dirty_pages = pool
                                .migration_worker_load_snapshot(fs.rnvpc_fs_id(), worker_id)
                                .map_or(0, |load| load.queued_dirty_pages);
                            if worker_dirty_pages == 0
                                && (capacity_waiters != 0 || progress_waiters != 0)
                            {
                                match pool.rebalance_migration_inode(fs.rnvpc_fs_id(), worker_id) {
                                    Ok(true) => {
                                        worker_dirty_pages = pool
                                            .migration_worker_load_snapshot(
                                                fs.rnvpc_fs_id(),
                                                worker_id,
                                            )
                                            .map_or(0, |load| load.queued_dirty_pages);
                                    }
                                    Ok(false) => {}
                                    Err(error) => {
                                        error!("rTIO pressure rebalance failed: {error:?}");
                                        fs.fail_nv_migration();
                                    }
                                }
                            }
                            should_run_background_migration(
                                worker_dirty_pages,
                                capacity_waiters,
                                progress_waiters,
                            )
                        } else {
                            rnvpc::needs_flush_watermark()
                                || capacity_waiters != 0
                                || progress_waiters != 0
                        };
                        if run_migration {
                            let result = if uses_shared_migration_rounds(fs.rnvpc_mode()) {
                                fs.migrate_nv_round_on_queue(MIGRATION_BATCH_PAGES, affinity)
                            } else {
                                fs.migrate_nv_round(MIGRATION_BATCH_PAGES)
                            };
                            match result {
                                // Keep the pipeline full while work and credits exist.
                                Ok(submitted) if submitted != 0 => continue,
                                Ok(_) => {}
                                Err(error) if is_retryable_migration_round_error(error.error()) => {
                                }
                                Err(error) => {
                                    error!("NV migration failed: {error:?}");
                                    fs.fail_nv_migration();
                                    break;
                                }
                            }
                        }
                        let queued_dirty_pages = rnvpc::pool()
                            .and_then(|pool| pool.migration_queued_dirty_pages(fs.rnvpc_fs_id()))
                            .unwrap_or(0);
                        match fs.rtio_durability.try_advance_idle(
                            &fs,
                            Some(worker_id),
                            queued_dirty_pages,
                        ) {
                            Ok(processed) if processed != 0 => {
                                if let Err(error) = fs.process_rtio_worker_completions(worker_id) {
                                    error!("rTIO owner completion failed: {error:?}");
                                    fs.fail_nv_migration();
                                }
                                continue;
                            }
                            Ok(_) => {}
                            Err(error) => {
                                error!("rTIO durability failed: {error:?}");
                                fs.fail_nv_migration();
                                break;
                            }
                        }
                    }
                    // The timeout only retries idle/stalled candidates. Successful
                    // rounds have no timer delay; completion wakes all workers.
                    let _ = trigger.wait_until_or_timeout(
                        || {
                            weak.upgrade()
                                .is_none_or(|fs| {
                                    fs.is_shutdown()
                                        || fs.nv_migration_worker_epochs[worker_id]
                                            .load(Ordering::Acquire)
                                            != observed
                                        || (uses_shared_migration_rounds(fs.rnvpc_mode())
                                            && fs
                                                .rtio_durability
                                                .completion_edge_since(durability_generation))
                                })
                                .then_some(())
                        },
                        &Duration::from_millis(10),
                    );
                }
            })
            .spawn();
        }
        if !self.rnvpc_extend_enabled() {
            let weak = Arc::downgrade(self);
            let trigger = self.nv_completion_trigger.clone();
            let queue = self.nv_completion_queue.clone();
            crate::thread::kernel_thread::ThreadOptions::new(move || {
                loop {
                    {
                        let Some(fs) = weak.upgrade() else {
                            break;
                        };
                        if let Err(error) = fs.process_nv_completions() {
                            error!("NV completion failed: {error:?}");
                            fs.fail_nv_migration();
                        }
                        if fs.is_shutdown() && fs.nv_in_flight.load(Ordering::Acquire) == 0 {
                            break;
                        }
                    }
                    let _ = trigger.wait_until_or_timeout(
                        || (!queue.lock().is_empty()).then_some(()),
                        &Duration::from_millis(10),
                    );
                }
            })
            .spawn();
        }
        if self.allocation_metadata_pager_enabled() {
            let weak = Arc::downgrade(self);
            let trigger = self.nv_allocation_pager_trigger.clone();
            crate::thread::kernel_thread::ThreadOptions::new(move || {
                loop {
                    let Some(fs) = weak.upgrade() else {
                        break;
                    };
                    if fs.is_shutdown() || fs.nv_migration_failed.load(Ordering::Acquire) {
                        break;
                    }
                    let observed = fs.nv_allocation_pager_epoch.load(Ordering::Acquire);
                    match fs.writeback_one_allocation_group() {
                        Ok(true) => continue,
                        Ok(false) => {
                            let pool = rnvpc::pool();
                            let metadata_pressure = pool.as_ref().is_some_and(|pool| {
                                should_writeback_native_metadata(
                                    pool.stats().metadata_pages,
                                    pool.metadata_reserve_pages(),
                                )
                            });
                            if metadata_pressure {
                                match fs.writeback_native_metadata_batch(32) {
                                    Ok(written) if written != 0 => continue,
                                    Ok(_) => {}
                                    Err(error) => {
                                        error!("native metadata pager failed: {error:?}");
                                        fs.fail_nv_migration();
                                        break;
                                    }
                                }
                            }
                        }
                        Err(error) => {
                            error!("allocation metadata pager failed: {error:?}");
                            fs.fail_nv_migration();
                            break;
                        }
                    }
                    drop(fs);
                    let _ = trigger.wait_until_or_timeout(
                        || {
                            weak.upgrade()
                                .is_none_or(|fs| {
                                    fs.is_shutdown()
                                        || fs.nv_allocation_pager_epoch.load(Ordering::Acquire)
                                            != observed
                                })
                                .then_some(())
                        },
                        &Duration::from_millis(100),
                    );
                }
            })
            .spawn();
        }
        Ok(())
    }

    pub(super) fn request_allocation_writeback(&self) {
        self.nv_allocation_pager_epoch
            .fetch_add(1, Ordering::Release);
        self.nv_allocation_pager_trigger.wake_one();
    }

    fn writeback_one_allocation_group(&self) -> Result<bool> {
        let pool = rnvpc::pool().ok_or_else(|| Error::new(Errno::EINVAL))?;
        let mut resident = self.resident_native_allocation_groups()?;
        if resident.len() < pool.allocation_group_cache_limit() {
            return Ok(false);
        }
        // Full groups cannot satisfy a future allocation. Otherwise evict the
        // group with the least remaining space before broad free groups.
        resident.sort_by_key(|(group, _, free_blocks)| (*free_blocks != 0, *free_blocks, *group));
        let victim = resident[0];
        // This lock coordinates only the pager with sync's final allocation
        // export. rNVPCe data migration does not acquire it.
        let _allocation_export = self.nv_migration_lock.lock();
        match self.writeback_rnvpce_allocation_group(victim.0, victim.1) {
            Ok(()) => {}
            Err(error) if is_stale_allocation_writeback_candidate(error.error()) => {}
            Err(error) => return Err(error),
        }
        Ok(true)
    }

    /// Writes independent native EXT4 metadata images as one durability batch.
    /// All BIOs are submitted before waiting; one device flush then permits the
    /// exact-generation latest-copy transitions and image reclamation.
    fn writeback_native_metadata_batch(&self, limit: usize) -> Result<usize> {
        // The generation check protects NVM reclamation, but cannot undo an old
        // SSD write that completes after a newer batch.  Keep at most one native
        // metadata export batch in flight across the pager and sync paths.
        let _export = self.nv_migration_lock.lock();
        self.writeback_native_metadata_batch_locked(limit)
    }

    fn writeback_native_metadata_batch_locked(&self, limit: usize) -> Result<usize> {
        let pool = rnvpc::pool().ok_or_else(|| Error::new(Errno::EINVAL))?;
        let candidates = pool.native_metadata_writeback_candidates(self.rnvpc_fs_id(), limit)?;
        if candidates.is_empty() {
            return Ok(0);
        }

        let mut io_batch = IoBatch::new();
        let mut submitted = Vec::new();
        for key in candidates {
            let writeback = match pool.capture_native_metadata_writeback(key) {
                Ok(writeback) => writeback,
                Err(error)
                    if matches!(error.error(), Errno::ESTALE | Errno::EBUSY | Errno::ENOENT) =>
                {
                    continue;
                }
                Err(error) => return Err(error),
            };
            let segment = BioSegment::alloc(1, BioDirection::ToDevice);
            segment
                .writer()?
                .write_fallible(&mut VmReader::from(writeback.bytes().as_slice()).to_fallible())?;
            self.write_blocks_async(key.native_block(), segment, None, &mut io_batch)?;
            submitted.push(writeback);
        }
        if submitted.is_empty() {
            return Ok(0);
        }

        io_batch.wait_all()?;
        if self.block_device().sync()? != BioStatus::Complete {
            return_errno_with_message!(Errno::EIO, "native metadata batch flush failed");
        }
        let mut completed = 0;
        for writeback in submitted {
            match pool.complete_native_metadata_writeback(&writeback) {
                Ok(()) => {
                    completed += 1;
                    pp::NV_RESIDENCY_REMOVALS.record_units(1);
                }
                Err(error) if error.error() == Errno::ESTALE => {}
                Err(error) => return Err(error),
            }
        }
        Ok(completed)
    }

    #[cfg(ktest)]
    pub(super) fn writeback_native_metadata_batch_for_test(&self, limit: usize) -> Result<usize> {
        self.writeback_native_metadata_batch(limit)
    }

    pub(super) fn wake_nv_capacity_waiters(&self) {
        if let Some(pool) = rnvpc::pool() {
            pool.wake_data_capacity_waiters();
        }
        self.nv_completion_trigger.wake_all();
    }

    fn fail_nv_migration(&self) {
        self.nv_migration_failed.store(true, Ordering::Release);
        self.wake_nv_capacity_waiters();
        self.request_nv_migration();
    }

    pub(super) fn request_nv_migration(&self) {
        for worker_id in 0..self.nv_migration_triggers.len() {
            self.request_nv_migration_worker(worker_id);
        }
    }

    pub(super) fn request_nv_migration_worker(&self, worker_id: usize) {
        let (Some(pending), Some(epoch), Some(trigger)) = (
            self.nv_migration_wake_pending.get(worker_id),
            self.nv_migration_worker_epochs.get(worker_id),
            self.nv_migration_triggers.get(worker_id),
        ) else {
            return;
        };
        if pending
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            epoch.fetch_add(1, Ordering::Release);
            trigger.wake_one();
        }
    }

    pub(super) fn begin_nv_migration_worker_round(&self, worker_id: usize) -> usize {
        let Some(pending) = self.nv_migration_wake_pending.get(worker_id) else {
            return 0;
        };
        let observed = self.nv_migration_worker_epochs[worker_id].load(Ordering::Acquire);
        pending.store(false, Ordering::Release);
        observed
    }

    pub(super) fn request_nv_migration_for_inode(&self, inode: u64) {
        let Some(pool) = rnvpc::pool() else {
            return;
        };
        let Some(owner) = pool.nv_entry_owner_worker(self.rnvpc_fs_id(), inode) else {
            return;
        };
        let capacity_waiters = self.nv_capacity_waiters.load(Ordering::Acquire);
        let progress_waiters = self.nv_migration_progress_waiters.load(Ordering::Acquire);
        if capacity_waiters != 0 || progress_waiters != 0 {
            self.request_nv_migration();
            return;
        }
        let worker_dirty_pages = pool
            .migration_worker_load_snapshot(self.rnvpc_fs_id(), owner)
            .map_or(0, |load| load.queued_dirty_pages);
        if worker_dirty_pages >= MIGRATION_BATCH_PAGES {
            self.request_nv_migration_worker(owner);
        }
    }

    /// Sleeps outside inode/publication locks until a migration round completes.
    /// Retrying re-reads source of truth and reserves the exact required page count.
    pub(super) fn wait_for_nv_capacity(&self, pages: usize) -> Result<()> {
        if !self.nv_migration_enabled() {
            return_errno_with_message!(Errno::EAGAIN, "NV migration is disabled");
        }
        self.nv_capacity_waiters.fetch_add(1, Ordering::AcqRel);
        let wait_started = pp::now();
        let result: Result<()> = (|| {
            let pool = rnvpc::pool().ok_or_else(|| Error::new(Errno::EINVAL))?;
            loop {
                if pool.can_reserve_data_pages(pages) {
                    break;
                }
                self.request_nv_migration();
                pool.wait_for_data_capacity_or(
                    pages,
                    || self.is_shutdown() || self.nv_migration_failed.load(Ordering::Acquire),
                    || false,
                );
                if self.is_shutdown() || self.nv_migration_failed.load(Ordering::Acquire) {
                    break;
                }
            }
            Ok(())
        })();
        pp::NV_CAPACITY_WAIT.record_since(wait_started, pages);
        self.nv_capacity_waiters.fetch_sub(1, Ordering::AcqRel);
        self.request_nv_migration();
        result?;
        if self.is_shutdown() || self.nv_migration_failed.load(Ordering::Acquire) {
            return_errno_with_message!(Errno::EIO, "NV migration cannot reclaim capacity");
        }
        Ok(())
    }

    /// Forces progress for a page whose redirect is already owned by migration.
    /// This is distinct from capacity pressure: below the high watermark, only
    /// an explicit waiter makes the worker drain such a page.
    pub(super) fn wait_for_nv_migration_progress(
        &self,
        pool: &rnvpc::frame::Rnvpc,
        lease_epoch: u64,
    ) -> Result<()> {
        if !self.nv_migration_enabled() {
            return_errno_with_message!(Errno::EAGAIN, "NV migration is disabled");
        }
        self.nv_migration_progress_waiters
            .fetch_add(1, Ordering::AcqRel);
        self.request_nv_migration();
        pool.wait_for_data_page_lease_change_until(lease_epoch, || {
            self.is_shutdown() || self.nv_migration_failed.load(Ordering::Acquire)
        });
        self.nv_migration_progress_waiters
            .fetch_sub(1, Ordering::AcqRel);
        if self.is_shutdown() || self.nv_migration_failed.load(Ordering::Acquire) {
            return_errno_with_message!(Errno::EIO, "NV migration cannot make progress");
        }
        Ok(())
    }

    pub(super) fn wait_for_nv_entry_progress(
        &self,
        entry: &crate::fs::rnvpc::redirect_index::DirtyNvExtentEntry,
        observed: crate::fs::rnvpc::redirect_index::NvExtentEntryState,
    ) -> Result<()> {
        if !self.nv_migration_enabled() {
            return_errno_with_message!(Errno::EAGAIN, "NV migration is disabled");
        }
        self.nv_migration_progress_waiters
            .fetch_add(1, Ordering::AcqRel);
        self.request_nv_migration();
        entry.wait_for_state_change(observed);
        self.nv_migration_progress_waiters
            .fetch_sub(1, Ordering::AcqRel);
        if self.is_shutdown() || self.nv_migration_failed.load(Ordering::Acquire) {
            return_errno_with_message!(Errno::EIO, "NV migration cannot make progress");
        }
        Ok(())
    }

    pub(super) fn migrate_nv_round(&self, budget: usize) -> Result<usize> {
        if uses_shared_migration_rounds(self.rnvpc_mode()) {
            // Direct process-context callers use a valid, explicit queue zero.
            return self.migrate_nv_round_on_queue(budget, BioQueueAffinity::Queue(0));
        }
        let _serial = self.nv_migration_lock.lock();
        self.migrate_nv_round_inner(budget, MigrationSubmitter::Legacy)
    }

    pub(super) fn migrate_nv_round_on_queue(
        &self,
        budget: usize,
        affinity: BioQueueAffinity,
    ) -> Result<usize> {
        let BioQueueAffinity::Queue(queue_id) = affinity else {
            return_errno_with_message!(Errno::EINVAL, "rNVPCe migration requires a strict queue");
        };
        if !uses_shared_migration_rounds(self.rnvpc_mode())
            || queue_id >= self.block_device().metadata().nr_submission_queues
        {
            return_errno_with_message!(
                Errno::EINVAL,
                "rNVPCe migration requires a valid strict queue"
            );
        }
        let _permit = self.nv_migration_gate.enter_shared();
        let _active_worker = pp::enter_rtio_worker_round();
        self.migrate_nv_round_inner(budget, MigrationSubmitter::Worker(queue_id))
    }

    fn migrate_rnvpce_round_quiesced(
        &self,
        guard: &MigrationQuiesceGuard<'_>,
        budget: usize,
    ) -> Result<usize> {
        if !core::ptr::eq(guard.gate, &self.nv_migration_gate) {
            return_errno_with_message!(Errno::EINVAL, "migration guard belongs to another fs");
        }
        // Exclusive quiescence owns this round; no worker/shared permit is taken.
        // Preserve logical owner and hardware-queue affinity while the sync
        // context temporarily performs the owner's submission work.
        let worker_count = rnvpc::pool()
            .and_then(|pool| pool.migration_worker_count(self.rnvpc_fs_id()))
            .ok_or_else(|| Error::new(Errno::EINVAL))?;
        for worker_id in 0..worker_count {
            let submitted = self.migrate_nv_round_inner(
                budget,
                MigrationSubmitter::Quiesced(
                    u16::try_from(worker_id).map_err(|_| Error::new(Errno::EOVERFLOW))?,
                ),
            )?;
            if submitted != 0 {
                return Ok(submitted);
            }
        }
        Ok(0)
    }

    fn migrate_nv_round_inner(
        &self,
        budget: usize,
        submitter: MigrationSubmitter,
    ) -> Result<usize> {
        let affinity = submitter.affinity();
        let profile_started = pp::now();
        if self.nv_migration_failed.load(Ordering::Acquire) {
            return_errno_with_message!(Errno::EIO, "ambiguous migration target requires recovery");
        }
        let budget = budget.min(MIGRATION_BATCH_PAGES);
        if budget == 0 {
            return Ok(0);
        }
        let Some(pool) = rnvpc::pool() else {
            return Ok(0);
        };
        pool.ensure_publication_certain()?;
        let candidate_started = pp::now();
        let mut pages = Vec::new();
        let mut nv_entries = Vec::new();
        if self.rnvpc_extend_enabled() {
            let worker_id = match submitter {
                MigrationSubmitter::Worker(queue_id) => usize::from(queue_id),
                MigrationSubmitter::Quiesced(queue_id) => usize::from(queue_id),
                MigrationSubmitter::Legacy => 0,
            };
            let load_before = pool
                .migration_worker_load_snapshot(self.rnvpc_fs_id(), worker_id)
                .unwrap_or_default();
            nv_entries =
                pool.claim_ready_nv_entries_for_worker(self.rnvpc_fs_id(), worker_id, budget)?;
            for lease in &nv_entries {
                batch_metrics::count(Event::CandidateRanges, 1);
                batch_metrics::count(
                    Event::CandidatePages,
                    usize::from(lease.entry().page_count()),
                );
            }
            let selected_pages = nv_entries
                .iter()
                .map(|lease| usize::from(lease.entry().page_count()))
                .sum();
            pp::record_rtio_candidate_round(
                selected_pages,
                load_before.queued_dirty_pages,
                load_before.in_flight_pages,
                load_before.completion_pending_pages,
                self.nv_reclaim_pending.load(Ordering::Acquire),
                self.nv_capacity_waiters.load(Ordering::Acquire) != 0
                    || self.nv_migration_progress_waiters.load(Ordering::Acquire) != 0,
            );
        } else {
            for (inode, index, page, target, generation, seq) in
                rnvpc::flush_candidates(self.rnvpc_fs_id(), budget)
            {
                if target == 0 {
                    continue;
                }
                if let Ok(lease) = pool.pin_for_writeback_seq(page, seq) {
                    pages.push(PendingPage {
                        inode,
                        index,
                        page,
                        generation,
                        target,
                        lease: MigrationLease::Legacy(lease),
                    });
                }
            }
        }
        let selected_pages = if self.rnvpc_extend_enabled() {
            nv_entries
                .iter()
                .map(|lease| usize::from(lease.entry().page_count()))
                .sum()
        } else {
            pages.len()
        };
        pp::NV_CANDIDATE_SELECT.record_since(candidate_started, selected_pages);
        if selected_pages == 0 {
            return Ok(0);
        }
        let target_started = pp::now();
        let mut migration_leases = Vec::new();
        if self.rnvpc_extend_enabled() {
            migration_leases = self.reserve_nv_entry_target_groups(&nv_entries)?;
            let groups = migration_leases
                .iter()
                .map(AllocationGroupLease::group)
                .collect::<BTreeSet<_>>();
            self.reserve_nv_entry_targets(&nv_entries, &groups)?;
        }
        pp::NV_TARGET_PREPARE.record_since(target_started, selected_pages);
        let submitted = selected_pages;
        if submitted == 0 {
            debug_assert!(migration_leases.is_empty());
            return Ok(0);
        }
        let data_submit_started = pp::now();
        let max_segments = self
            .block_device()
            .metadata()
            .max_nr_segments_per_bio
            .max(1);
        let mut submissions = Vec::new();
        if self.rnvpc_extend_enabled() {
            for lease in &nv_entries {
                let entry = lease.entry();
                let page_count = usize::from(entry.page_count());
                let mut offset = 0usize;
                while offset < page_count {
                    let chunk = (page_count - offset).min(max_segments);
                    let target = entry.ssd_target_at(offset)?;
                    let mut contiguous = 1usize;
                    while contiguous < chunk
                        && entry.ssd_target_at(offset + contiguous)? == target + contiguous as u64
                    {
                        contiguous += 1;
                    }
                    let mut segments = Vec::with_capacity(contiguous);
                    for page_offset in offset..offset + contiguous {
                        segments.push(BioSegment::new_from_segment(
                            pool.data_segment_for_migration(lease, page_offset)?,
                            BioDirection::ToDevice,
                        ));
                    }
                    submissions.push((target, segments, Vec::new()));
                    offset += contiguous;
                }
            }
        } else {
            pages.sort_by_key(|page| page.target);
            let mut pending = pages.into_iter().peekable();
            while let Some(first) = pending.next() {
                let target = first.target;
                let mut run = vec![first];
                while run.len() < max_segments
                    && pending
                        .peek()
                        .is_some_and(|next| next.target == target + run.len() as u64)
                {
                    run.push(pending.next().unwrap());
                }
                let mut segments = Vec::with_capacity(run.len());
                for page in &run {
                    segments.push(BioSegment::new_from_segment(
                        page.lease.dma_segment()?,
                        BioDirection::ToDevice,
                    ));
                }
                submissions.push((target, segments, run));
            }
        }
        let owner_worker_id = self.rnvpc_extend_enabled().then(|| match submitter {
            MigrationSubmitter::Worker(queue_id) | MigrationSubmitter::Quiesced(queue_id) => {
                usize::from(queue_id)
            }
            MigrationSubmitter::Legacy => 0,
        });
        let batch = MigrationBatch::new(
            submissions.len(),
            submitted,
            migration_leases,
            nv_entries,
            owner_worker_id,
            self.rnvpc_extend_enabled(),
        );
        let submitted_bios = submissions.len();
        pp::NV_MIGRATION_BIOS.record_units(submitted_bios);
        let in_flight = self.nv_in_flight.fetch_add(submitted, Ordering::AcqRel) + submitted;
        if self.rnvpc_extend_enabled() {
            self.rtio_durability.note_submitted_pages(submitted);
            pp::record_rtio_submission(submitted, submitted_bios, in_flight);
        }
        let mut submit_error = None;
        for (target, segments, run) in submissions {
            let completed = self.nv_completion_queue.clone();
            let trigger = self.nv_completion_trigger.clone();
            let owner_runtime =
                owner_worker_id.and_then(|owner| self.rtio_worker_runtimes.get(owner).cloned());
            let durability = self.rtio_durability.clone();
            let callback_batch = batch.clone();
            let callback_pages: Arc<SpinLock<Option<Vec<PendingPage>>, LocalIrqDisabled>> =
                Arc::new(SpinLock::new(Some(run)));
            let submitted_pages = callback_pages.clone();
            let callback: BioCompleteFn = Box::new(move |status| {
                // All callback-owned memory was allocated before submission.
                let pages = submitted_pages
                    .lock()
                    .take()
                    .expect("migration BIO callback must run exactly once");
                if let Some(runtime) = owner_runtime.as_ref() {
                    callback_batch.complete_data_for_owner(
                        CompletionJob { status, pages },
                        runtime,
                        &durability,
                    );
                } else {
                    callback_batch.complete_data(
                        CompletionJob { status, pages },
                        &completed,
                        &trigger,
                    );
                }
            });
            let mut io_batch = IoBatch::new();
            let pages = segments.iter().map(BioSegment::nblocks).sum();
            let result = if self.rnvpc_extend_enabled() {
                self.write_segments_on_queue_async(
                    target,
                    segments,
                    affinity,
                    Some(callback),
                    &mut io_batch,
                )
            } else {
                self.write_segments_async(target, segments, Some(callback), &mut io_batch)
            };
            if result.is_ok()
                && let MigrationSubmitter::Worker(queue_id) = submitter
            {
                self.rtio_profile.record_submission(queue_id, pages, 1);
            }
            if let Err(error) = result {
                // Enqueue failure drops the callback without running it. Recover
                // its pages from the shared slot and complete the batch once.
                let pages = callback_pages
                    .lock()
                    .take()
                    .expect("failed migration submission must retain its pages");
                let job = CompletionJob {
                    status: BioStatus::IoError,
                    pages,
                };
                if let Some(runtime) =
                    owner_worker_id.and_then(|owner| self.rtio_worker_runtimes.get(owner))
                {
                    batch.complete_data_for_owner(job, runtime, &self.rtio_durability);
                } else {
                    batch.complete_data(
                        job,
                        &self.nv_completion_queue,
                        &self.nv_completion_trigger,
                    );
                }
                submit_error = Some(error);
            }
        }
        if self.rnvpc_extend_enabled() {
            let metadata_started = pp::now();
            let metadata_result = batch.with_nv_entry_leases(|entries| {
                let mapping_batch = self.build_ssd_mapping_batch(entries)?;
                self.install_ssd_mapping_batch(&mapping_batch)?;
                self.commit_ssd_mapping_batch(&pool, entries, &mapping_batch)
            });
            pp::NV_METADATA_SUBMIT.record_since(metadata_started, submitted);
            let runtime = owner_worker_id
                .and_then(|owner| self.rtio_worker_runtimes.get(owner))
                .ok_or_else(|| Error::new(Errno::EUCLEAN))?;
            batch.complete_metadata_for_owner(
                metadata_result.is_ok(),
                runtime,
                &self.rtio_durability,
            );
            if let Err(error) = metadata_result {
                pp::NV_QUARANTINED_TARGETS.record_units(submitted);
                self.fail_nv_migration();
                submit_error = Some(error);
            }
        }
        pp::NV_DATA_SUBMIT.record_since(data_submit_started, submitted);
        if let Some(error) = submit_error {
            return Err(error.into());
        }
        pp::NV_FLUSH_TOTAL.record_since(profile_started, submitted);
        Ok(submitted)
    }

    /// Allocates first-write SSD homes before the foreground transaction
    /// publishes its redirects and baseline extent. Allocation metadata is
    /// NVM-latest before any file mapping can name the returned blocks.
    pub(super) fn allocate_rnvpce_migration_blocks(
        &self,
        count: u32,
        goal: Option<Ext4Bid>,
    ) -> Result<Vec<Range<Ext4Bid>>> {
        self.allocate_rnvpce_migration_blocks_inner(count, goal, true)
    }

    fn reserve_rnvpce_migration_blocks(
        &self,
        count: u32,
        goal: Option<Ext4Bid>,
    ) -> Result<Vec<Range<Ext4Bid>>> {
        self.allocate_rnvpce_migration_blocks_inner(count, goal, false)
    }

    fn allocate_rnvpce_migration_blocks_inner(
        &self,
        count: u32,
        goal: Option<Ext4Bid>,
        publish_allocation_metadata: bool,
    ) -> Result<Vec<Range<Ext4Bid>>> {
        if count == 0 {
            return Ok(Vec::new());
        }
        let group_started = pp::now();
        let cpu = CpuId::current_racy().as_usize();
        // A locality hint is advisory. In particular, the exclusive end of an
        // allocation at the end of the device equals `total_blocks`; treat it
        // as absent instead of turning a later allocation into EINVAL.
        let goal = goal.filter(|block| self.block_group_index_for_block(*block).is_ok());
        let goal_group = goal.and_then(|block| self.block_group_index_for_block(block).ok());
        pp::NV_FOREGROUND_GROUP_RESERVE.record_since(group_started, count as usize);
        let mut ranges = Vec::new();
        let allocation_result = (|| {
            let mut remaining = count;
            let mut next_goal = goal;
            while remaining != 0 {
                let mut allocated_range = None;
                let mut saw_busy = false;
                for group in self.allocation_group_selector.candidates(
                    cpu,
                    next_goal
                        .and_then(|block| self.block_group_index_for_block(block).ok())
                        .or(goal_group),
                    1,
                ) {
                    let op = self.begin_op(self.single_block_map_credits(0))?;
                    let block_started = pp::now();
                    let allowed = BTreeSet::from([group]);
                    match self.alloc_rnvpce_blocks_in_groups(remaining, &allowed, op.get()) {
                        Ok(range) => {
                            pp::NV_FOREGROUND_BLOCK_ALLOCATE
                                .record_since(block_started, (range.end - range.start) as usize);
                            allocated_range = Some((group, range));
                            break;
                        }
                        Err(error) if error.error() == Errno::EBUSY => {
                            super::allocator::metrics::GROUP_BUSY_RETRIES.record(1);
                            saw_busy = true;
                        }
                        Err(error) if error.error() == Errno::ENOSPC => {
                            super::allocator::metrics::SUMMARY_FALSE_POSITIVES.record(1);
                        }
                        Err(error) => return Err(error),
                    }
                }
                let (group, range) = allocated_range.ok_or_else(|| {
                    Error::new(if saw_busy {
                        Errno::EBUSY
                    } else {
                        Errno::ENOSPC
                    })
                })?;
                let allocated = u32::try_from(range.end - range.start)
                    .map_err(|_| Error::new(Errno::EOVERFLOW))?;
                if allocated == 0 || allocated > remaining {
                    return_errno_with_message!(Errno::EUCLEAN, "invalid foreground allocation");
                }
                remaining -= allocated;
                next_goal = Some(range.end);
                self.allocation_group_selector.record_success(cpu, group);
                if publish_allocation_metadata {
                    let metadata_started = pp::now();
                    if let Err(failure) = self.persist_rnvpce_allocation_range(range.clone(), true)
                    {
                        let uncertain = failure.is_uncertain();
                        let error = failure.into_error();
                        if !uncertain {
                            self.release_unpublished_rnvpce_range(range, false)?;
                        }
                        return Err(error);
                    }
                    pp::NV_FOREGROUND_ALLOCATION_METADATA
                        .record_since(metadata_started, allocated as usize);
                }
                ranges.push(range);
            }
            Ok(())
        })();
        if let Err(error) = allocation_result {
            if let Err(rollback_error) = self.rollback_unpublished_rnvpce_ranges(&ranges) {
                self.fail_nv_migration();
                error!("foreground SSD allocation rollback failed: {rollback_error:?}");
            }
            return Err(error);
        }
        Ok(ranges)
    }

    fn reserve_nv_entry_target_groups(
        &self,
        entries: &[NvExtentEntryLease],
    ) -> Result<Vec<AllocationGroupLease>> {
        let mut required = BTreeSet::new();
        let mut needed = 0usize;
        for lease in entries {
            let entry = lease.entry();
            let ranges = entry.ssd_mapping_runs();
            if ranges.is_empty() {
                needed = needed
                    .checked_add(usize::from(entry.page_count()))
                    .ok_or_else(|| Error::new(Errno::EOVERFLOW))?;
                continue;
            }
            for range in ranges {
                required.insert(self.block_group_index_for_block(range.start)?);
                required.insert(self.block_group_index_for_block(range.end - 1)?);
            }
        }
        self.reserve_nv_allocation_groups(&required, needed)
    }

    fn reserve_nv_allocation_groups(
        &self,
        required: &BTreeSet<usize>,
        needed: usize,
    ) -> Result<Vec<AllocationGroupLease>> {
        let cpu = CpuId::current_racy().as_usize();
        let mut leases = Vec::new();
        let mut selected = BTreeSet::new();
        let mut available = 0usize;
        for &group in required {
            let lease = self.block_group(group).try_claim_migration()?;
            available =
                available.saturating_add(self.block_group(group).free_blocks_count() as usize);
            selected.insert(group);
            leases.push(lease);
        }
        let mut saw_busy = false;
        if available < needed {
            for group in
                self.allocation_group_selector
                    .candidates(cpu, required.first().copied(), 1)
            {
                if selected.contains(&group) {
                    continue;
                }
                match self.block_group(group).try_claim_migration() {
                    Ok(lease) => {
                        available = available
                            .saturating_add(self.block_group(group).free_blocks_count() as usize);
                        selected.insert(group);
                        leases.push(lease);
                        if available >= needed {
                            break;
                        }
                    }
                    Err(error) if error.error() == Errno::EBUSY => saw_busy = true,
                    Err(error) => return Err(error),
                }
            }
        }
        if available < needed {
            return Err(Error::new(if saw_busy {
                Errno::EBUSY
            } else {
                Errno::ENOSPC
            }));
        }
        Ok(leases)
    }

    /// Reserves volatile SSD targets before data submission. Native allocation
    /// and extent images are published by the independent metadata branch only
    /// after every data BIO has been queued.
    fn reserve_nv_entry_targets(
        &self,
        entries: &[NvExtentEntryLease],
        groups: &BTreeSet<usize>,
    ) -> Result<()> {
        for lease in entries {
            let entry = lease.entry();
            if entry.ssd_block_range().start != 0 {
                pp::NV_MAPPING_REUSE.record_units(usize::from(entry.page_count()));
                continue;
            }
            let page_count = u32::from(entry.page_count());
            let ranges = self.reserve_rnvpce_migration_blocks_in_groups(page_count, groups)?;
            pp::NV_MIGRATION_PHYSICAL_RUNS.record_units(ranges.len());
            entry.publish_ssd_mapping_runs(&ranges)?;
        }
        Ok(())
    }

    fn reserve_rnvpce_migration_blocks_in_groups(
        &self,
        count: u32,
        groups: &BTreeSet<usize>,
    ) -> Result<Vec<Range<Ext4Bid>>> {
        if count == 0 {
            return Ok(Vec::new());
        }
        let cpu = CpuId::current_racy().as_usize();
        let mut ranges = Vec::new();
        let allocation_result = (|| {
            let mut remaining = count;
            while remaining != 0 {
                let op = self.begin_op(self.single_block_map_credits(0))?;
                let range = self.alloc_rnvpce_blocks_in_groups(remaining, groups, op.get())?;
                let allocated = u32::try_from(range.end - range.start)
                    .map_err(|_| Error::new(Errno::EOVERFLOW))?;
                if allocated == 0 || allocated > remaining {
                    return_errno_with_message!(Errno::EUCLEAN, "invalid migration allocation");
                }
                remaining -= allocated;
                let group = self.block_group_index_for_block(range.start)?;
                self.allocation_group_selector.record_success(cpu, group);
                ranges.push(range);
            }
            Ok(())
        })();
        if let Err(error) = allocation_result {
            if let Err(rollback_error) = self.rollback_unpublished_rnvpce_ranges(&ranges) {
                self.fail_nv_migration();
                error!("migration SSD allocation rollback failed: {rollback_error:?}");
            }
            return Err(error);
        }
        Ok(ranges)
    }

    /// Captures the immutable SSD targets owned by this migration batch.
    ///
    /// This stage performs no metadata mutation and no persistent publication.
    fn build_ssd_mapping_batch(&self, entries: &[NvExtentEntryLease]) -> Result<SsdMappingBatch> {
        let mut updates = Vec::new();
        let mut allocation_groups = BTreeMap::new();
        for (lease_index, lease) in entries.iter().enumerate() {
            let entry = lease.entry();
            if entry.record_snapshot()?.latest_copy()?
                == rnvpc::descriptor::NvRedirectLatestCopy::LatestOnNvWithSsdMapping
            {
                continue;
            }
            let ranges = entry.ssd_mapping_runs();
            if ranges.is_empty() {
                return_errno_with_message!(Errno::EUCLEAN, "migration target reservation is empty");
            }
            let mapped_pages = ranges.iter().try_fold(0u64, |total, range| {
                if range.is_empty() {
                    return_errno_with_message!(
                        Errno::EUCLEAN,
                        "migration target contains an empty range"
                    );
                }
                let first_group = self.block_group_index_for_block(range.start)?;
                let last_group = self.block_group_index_for_block(range.end - 1)?;
                if first_group != last_group {
                    return_errno_with_message!(
                        Errno::EUCLEAN,
                        "migration target crosses an allocation group"
                    );
                }
                // The allocation image contains the complete bitmap, so one
                // representative range publishes all reservations in a group.
                allocation_groups
                    .entry(first_group)
                    .or_insert_with(|| range.clone());
                total
                    .checked_add(range.end - range.start)
                    .ok_or_else(|| Error::new(Errno::EOVERFLOW))
            })?;
            if mapped_pages != u64::from(entry.page_count()) {
                return_errno_with_message!(
                    Errno::EUCLEAN,
                    "migration targets do not cover the redirect entry"
                );
            }
            updates.push(SsdMappingUpdate {
                lease_index,
                inode: entry.inode(),
                logical_start: entry.logical_start(),
                page_count: entry.page_count(),
                ranges,
            });
        }
        Ok(SsdMappingBatch {
            updates,
            allocation_groups,
        })
    }

    /// Installs allocation images and native EXT4 extent mappings in batches.
    ///
    /// Redirect entries remain NVM-latest throughout this stage, so a retry
    /// can safely encounter an already-installed native mapping.
    fn install_ssd_mapping_batch(&self, batch: &SsdMappingBatch) -> Result<()> {
        for range in batch.allocation_groups.values() {
            self.persist_rnvpce_allocation_range(range.clone(), true)
                .map_err(|failure| {
                    let error = failure.into_error();
                    error!("rNVPCe target allocation publication failed: {error:?}");
                    error
                })?;
        }

        let mut inode_mappings: BTreeMap<u64, Vec<RnvpceSsdMapping>> = BTreeMap::new();
        for update in &batch.updates {
            let mut logical_start = update.logical_start;
            for range in &update.ranges {
                let page_count = u16::try_from(range.end - range.start)
                    .map_err(|_| Error::new(Errno::EOVERFLOW))?;
                inode_mappings
                    .entry(update.inode)
                    .or_default()
                    .push(RnvpceSsdMapping {
                        logical_start,
                        ssd_start: range.start,
                        page_count,
                    });
                logical_start = logical_start
                    .checked_add(u64::from(page_count))
                    .ok_or_else(|| Error::new(Errno::EOVERFLOW))?;
            }
        }
        for (inode_number, mappings) in inode_mappings {
            let ino = u32::try_from(inode_number).map_err(|_| Error::new(Errno::EOVERFLOW))?;
            let inode = self.read_inode(ino)?;
            inode
                .install_rnvpce_ssd_mappings(self, &mappings)
                .inspect_err(|error| {
                    error!("rNVPCe native extent mapping installation failed: {error:?}");
                })?;
        }
        Ok(())
    }

    /// Publishes redirect state only after every native mapping is installed.
    fn commit_ssd_mapping_batch(
        &self,
        pool: &Arc<rnvpc::frame::Rnvpc>,
        entries: &[NvExtentEntryLease],
        batch: &SsdMappingBatch,
    ) -> Result<()> {
        for update in &batch.updates {
            let lease = entries
                .get(update.lease_index)
                .ok_or_else(|| Error::new(Errno::EUCLEAN))?;
            pool.publish_nv_entry_ssd_mapping(lease, &update.ranges)
                .inspect_err(|error| {
                    error!("rNVPCe redirect mapping publication failed: {error:?}");
                })?;
            let pages = u64::from(update.page_count);
            let credits = Ext4::delayed_ssd_credits(pages)?;
            let _unused = self.consume_delayed_ssd_space(credits, pages)?;
        }
        Ok(())
    }

    pub(super) fn process_nv_completions(&self) -> Result<usize> {
        if self.rnvpc_extend_enabled() {
            let mut failure = self.rtio_durability.try_advance(self, None).err();
            let mut count = 0usize;
            for worker_id in 0..self.rtio_worker_runtimes.len() {
                match self.process_rtio_worker_completions(worker_id) {
                    Ok(processed) => count = count.saturating_add(processed),
                    Err(error) => failure = Some(error),
                }
            }
            return match failure {
                Some(error) => Err(error),
                None => Ok(count),
            };
        }
        let _serial = self.nv_completion_lock.lock();
        // Move the whole backing queue to process context without allocating
        // or releasing object leases while holding its IRQ-safe spinlock.
        let mut drained = VecDeque::new();
        core::mem::swap(&mut *self.nv_completion_queue.lock(), &mut drained);
        if drained.is_empty() {
            return Ok(0);
        }
        let count = drained
            .iter()
            .map(|batch| batch.page_count())
            .sum::<usize>();
        let mut failure = None;
        while let Some(batch) = drained.pop_front() {
            if let Err(error) = self.finish_nv_completion_batch(batch) {
                failure = Some(error);
            }
        }
        drop(drained);
        self.nv_in_flight.fetch_sub(count, Ordering::AcqRel);
        self.request_nv_migration();
        match failure {
            Some(error) => Err(error),
            None => Ok(count),
        }
    }

    fn process_rtio_worker_completions(&self, worker_id: usize) -> Result<usize> {
        let runtime = self
            .rtio_worker_runtimes
            .get(worker_id)
            .ok_or_else(|| Error::new(Errno::EINVAL))?;
        let data_complete_depth = runtime.data_complete_depth();
        let durable_result_depth = runtime.durable_result_depth();
        let mut count = 0usize;
        let mut batches = 0usize;
        let mut failure = None;
        for result in runtime.take_durable_results() {
            batches = batches.saturating_add(1);
            count = count.saturating_add(result.batch.page_count());
            if let Err(error) = self.finish_rnvpce_durable_result(worker_id, result) {
                failure = Some(error);
            }
        }
        if count != 0 {
            self.nv_in_flight.fetch_sub(count, Ordering::AcqRel);
            self.request_nv_migration();
        }
        self.rtio_profile.record_owner_completion(
            worker_id,
            count,
            batches,
            data_complete_depth,
            durable_result_depth,
        );
        match failure {
            Some(error) => Err(error),
            None => Ok(count),
        }
    }

    fn finish_rnvpce_durable_result(
        &self,
        worker_id: usize,
        result: DurableBatchResult,
    ) -> Result<()> {
        if result.batch.owner_worker_id() != Some(worker_id) {
            return_errno_with_message!(Errno::ESTALE, "rTIO completion reached non-owner");
        }
        let pool = rnvpc::pool().ok_or_else(|| Error::new(Errno::EINVAL))?;
        let completion_started = result.batch.completion_started();
        if !result.durable {
            self.restore_failed_migration_jobs(&pool, result.jobs);
            return_errno_with_message!(Errno::EIO, "orderless migration batch I/O failed");
        }
        drop(result.jobs);
        let entries = result.batch.take_nv_entry_leases();
        if entries.is_empty() {
            return_errno_with_message!(Errno::EUCLEAN, "rNVPCe completion lost entry leases");
        }
        drop(result.batch.take_migration_leases());
        let mut completed = Vec::with_capacity(entries.len());
        for entry in entries {
            if pool.complete_nv_entry(&entry)? {
                completed.push(entry);
            } else {
                pp::NV_MIGRATION_REDIRTIED.record_units(usize::from(entry.entry().page_count()));
            }
        }
        if completed.is_empty() {
            pp::NV_COMPLETION_TOTAL.record_since(completion_started, result.batch.page_count());
            return Ok(());
        }
        // One persistent publication covers the worker-owned completion batch.
        pool.publish_clean_nv_entries(&completed)?;
        let mut cached_entries = Vec::new();
        let mut uncached_entries = Vec::new();
        for lease in completed {
            let entry = lease.entry();
            let cached_pages = entry
                .inode()
                .try_into()
                .ok()
                .and_then(|ino| self.cached_inode(ino))
                .map_or(0, |inode| inode.publish_rnvpce_clean_nv(entry));
            if cached_pages == 0 {
                uncached_entries.push(lease);
            } else {
                cached_entries.push(lease);
            }
        }
        // A write-only range has no hot-path owner after SSD becomes
        // current. Release it in this completion batch instead of
        // filling the NV pool and forcing foreground capacity reclaim.
        if !uncached_entries.is_empty() {
            let uncached_pages = uncached_entries
                .iter()
                .map(|entry| usize::from(entry.entry().page_count()))
                .sum();
            pool.release_clean_nv_entries(&uncached_entries)?;
            batch_metrics::count(Event::ReclaimedPages, uncached_pages);
            batch_metrics::count(Event::ReclaimedSlotRanges, uncached_entries.len());
        }
        if cached_entries.is_empty() {
            pp::NV_COMPLETION_TOTAL.record_since(completion_started, result.batch.page_count());
            return Ok(());
        }
        let reclaim_batch = ReclaimBatch::new(cached_entries.len());
        for entry in cached_entries {
            let entry_pages = usize::from(entry.entry().page_count());
            self.nv_reclaim_pending
                .fetch_add(entry_pages, Ordering::AcqRel);
            self.nv_reclaim_queue.publish(
                worker_id,
                ReclaimWorkItem {
                    entry,
                    batch: reclaim_batch.clone(),
                    ready_at_ns: pp::now(),
                },
                entry_pages,
            )?;
            self.request_nv_migration_worker(worker_id);
        }
        pp::NV_COMPLETION_TOTAL.record_since(completion_started, result.batch.page_count());
        Ok(())
    }

    fn finish_nv_completion_batch(&self, batch: Arc<MigrationBatch>) -> Result<()> {
        let completion_started = batch.completion_started();
        let page_count = batch.page_count();
        let pool = rnvpc::pool().ok_or_else(|| Error::new(Errno::EINVAL))?;
        let jobs = batch.take_jobs();
        if jobs.iter().any(|job| job.status != BioStatus::Complete) {
            self.restore_failed_migration_jobs(pool, jobs);
            return_errno_with_message!(Errno::EIO, "orderless migration batch I/O failed");
        }
        let started = batch_metrics::now();
        let device_flush_started = pp::now();
        self.persist_nv_allocations()?;
        pp::NV_DEVICE_FLUSH.record_since(device_flush_started, page_count);
        batch_metrics::elapsed(Phase::DataBarrier, started);
        let mut groups: BTreeMap<(u64, u64, u64), Vec<PendingPage>> = BTreeMap::new();
        let mut failure = None;
        for job in jobs {
            for page in job.pages {
                let identity = (page.inode, page.index, 0);
                groups.entry(identity).or_default().push(page);
            }
        }
        for (_identity, pages) in groups {
            for page in pages {
                let result = (|| {
                    let inode = self.read_inode(
                        page.inode
                            .try_into()
                            .map_err(|_| Error::new(Errno::EOVERFLOW))?,
                    )?;
                    inode.install_rnvpce_ssd_page(self, page.index, page.target)?;
                    self.persist_nv_allocations()?;
                    if rnvpc::prepare_flush_completion(
                        self.rnvpc_fs_id(),
                        page.inode,
                        page.index,
                        page.page,
                        page.generation,
                    )? {
                        let MigrationLease::Legacy(lease) = page.lease;
                        lease.finish(None)?;
                        rnvpc::finalize_flush_completion(
                            self.rnvpc_fs_id(),
                            page.inode,
                            page.page,
                            page.generation,
                        )?;
                    }
                    Ok(())
                })();
                if let Err(error) = result {
                    failure = Some(error);
                }
            }
        }
        if let Some(error) = failure {
            return Err(error);
        }
        pp::NV_COMPLETION_TOTAL.record_since(completion_started, page_count);
        Ok(())
    }

    pub(super) fn help_nv_reclaim(&self, worker_id: usize, budget: usize) -> Result<usize> {
        let mut entries = Vec::new();
        let mut completions = Vec::new();
        let mut page_total = 0usize;
        while page_total < budget && entries.len() < RECLAIM_BATCH_ENTRIES {
            let Some((work_item, pages_count)) = self.nv_reclaim_queue.claim(worker_id)? else {
                break;
            };
            let ReclaimWorkItem {
                entry,
                batch,
                ready_at_ns,
            } = work_item;
            pp::NV_RECLAIM_READY_WAIT.record_since(ready_at_ns, pages_count);
            page_total = page_total.saturating_add(pages_count);
            entries.push(entry);
            completions.push((batch, pages_count));
        }
        if entries.is_empty() {
            return Ok(0);
        }
        let publish_started = pp::now();
        let pool = rnvpc::pool().ok_or_else(|| Error::new(Errno::EINVAL))?;
        // Detach only exact CleanNv slots before freeing their backing range.
        // Each inode owns its XArray lock; no global page-cache lock is taken.
        for lease in &entries {
            let entry = lease.entry();
            let Ok(ino) = entry.inode().try_into() else {
                continue;
            };
            if let Some(inode) = self.cached_inode(ino) {
                if let Err(error) = inode.retire_rnvpce_clean_nv(self, &pool, entry) {
                    self.fail_nv_migration();
                    return Err(error);
                }
            }
        }
        let result = pool.release_clean_nv_entries(&entries).map(|_| ());
        pp::NV_EXTENT_PUBLISH.record_since(publish_started, page_total);
        pp::NV_RECLAIM_HELP.record_since(publish_started, page_total);
        let reclaimed_ranges = entries.len();
        for (batch, pages_count) in completions {
            self.nv_reclaim_pending
                .fetch_sub(pages_count, Ordering::AcqRel);
            batch.complete_work_item(self);
        }
        if let Err(error) = result {
            self.fail_nv_migration();
            return Err(error);
        }
        batch_metrics::count(Event::ReclaimedPages, page_total);
        batch_metrics::count(Event::ReclaimedSlotRanges, reclaimed_ranges);
        Ok(page_total)
    }

    fn restore_failed_migration_jobs(
        &self,
        _pool: &Arc<rnvpc::frame::Rnvpc>,
        jobs: Vec<CompletionJob>,
    ) {
        for job in jobs {
            for page in job.pages {
                drop(page);
            }
        }
    }

    fn persist_nv_allocations(&self) -> Result<()> {
        if let Some(journal) = self.journal() {
            journal.commit_and_wait_running()?;
        } else {
            self.sync_metadata()?;
        }
        if self.block_device().sync()? != BioStatus::Complete {
            return_errno!(Errno::EIO);
        }
        Ok(())
    }

    pub(super) fn drain_nv_in_flight(&self) -> Result<()> {
        let mut failure = None;
        while self.nv_in_flight.load(Ordering::Acquire) != 0
            || self.nv_reclaim_pending.load(Ordering::Acquire) != 0
        {
            if let Err(error) = self.process_nv_completions() {
                failure = Some(error);
            }
            for worker_id in 0..self.nv_reclaim_queue.worker_count() {
                if let Err(error) = self.help_nv_reclaim(worker_id, MIGRATION_BATCH_PAGES) {
                    failure = Some(error);
                }
            }
            if self.rnvpc_extend_enabled() {
                crate::thread::Thread::yield_now();
                continue;
            }
            let _ = self.nv_completion_trigger.wait_until_or_timeout(
                || {
                    ((self.nv_in_flight.load(Ordering::Acquire) == 0
                        && self.nv_reclaim_pending.load(Ordering::Acquire) == 0)
                        || !self.nv_completion_queue.lock().is_empty()
                        || self.nv_reclaim_queue.total_ready_units() != 0)
                        .then_some(())
                },
                &Duration::from_millis(10),
            );
        }
        if let Some(error) = failure {
            return Err(error);
        }
        Ok(())
    }

    pub(super) fn export_nv_for_sync(&self) -> Result<()> {
        if !self.rnvpc_extend_enabled() {
            return Ok(());
        }
        let migration = self.nv_migration_gate.enter_exclusive();
        loop {
            let (submitted, deferred) =
                match self.migrate_rnvpce_round_quiesced(&migration, MIGRATION_BATCH_PAGES) {
                    Ok(submitted) => (submitted, false),
                    Err(error) if error.error() == Errno::EAGAIN => (0, true),
                    Err(error) => return Err(error),
                };
            self.drain_nv_in_flight()?;
            if deferred {
                continue;
            }
            if submitted == 0 {
                break;
            }
        }
        let _pool = rnvpc::pool().ok_or_else(|| Error::new(Errno::EINVAL))?;
        // After the device flush, exact-generation transitions transfer
        // source of truth back to SSD and release the resident bitmap chunks.
        let _allocation_export = self.nv_migration_lock.lock();
        // Export may allocate native extent metadata after the last rTIO
        // target publication. Refresh every resident group so the generation
        // written back below names the exact post-export allocation image.
        let resident = self.resident_native_allocation_groups()?;
        for (group, generation, _) in resident {
            self.writeback_rnvpce_allocation_group(group, generation)?;
        }
        while self.writeback_native_metadata_batch_locked(128)? != 0 {}
        batch_metrics::dump();
        Ok(())
    }
}

#[cfg(ktest)]
pub(super) mod tests {
    use ostd::prelude::ktest;

    use super::{
        super::nv_tests::{
            QueueRecordingDisk, assert_cross_queue_ssd_page, cross_queue_fixture, cross_queue_write,
        },
        *,
    };
    use crate::fs::{
        fs_impls::ext4::{
            allocator::group_selector::AllocationGroupSelector,
            block_group::AllocationWritebackState,
        },
        rnvpc::mode::RnvpcMode,
    };

    #[ktest]
    fn rtio_worker_policy_defaults_and_bounds() {
        for (cpus, queues, expected) in [
            (64, 16, 8),
            (16, 16, 8),
            (4, 16, 8),
            (0, 16, 8),
            (64, 8, 8),
            (64, 4, 4),
            (64, 3, 3),
            (64, 2, 2),
            (64, 1, 1),
            (256, 16, 8),
        ] {
            assert_eq!(
                rtio_worker_count(RnvpcMode::RnvpcExtend, cpus, queues, None).unwrap(),
                expected
            );
        }
        for workers in [1, 2, 4, 16] {
            assert_eq!(
                rtio_worker_count(RnvpcMode::RnvpcExtend, 64, 16, Some(workers)).unwrap(),
                workers
            );
        }
        for (queues, workers) in [(1, 1), (2, 2), (4, 4), (16, 16)] {
            assert_eq!(
                rtio_worker_count(RnvpcMode::RnvpcExtend, 64, queues, Some(workers)).unwrap(),
                workers
            );
        }
        for (queues, workers) in [(16, 0), (16, 17), (2, 3), (1, 4)] {
            assert_eq!(
                rtio_worker_count(RnvpcMode::RnvpcExtend, 64, queues, Some(workers))
                    .unwrap_err()
                    .error(),
                Errno::EINVAL
            );
        }
        assert_eq!(
            rtio_worker_count(RnvpcMode::RnvpcExtend, 64, 0, None)
                .unwrap_err()
                .error(),
            Errno::EINVAL
        );
        for mode in [RnvpcMode::Rnvpc, RnvpcMode::Native] {
            assert_eq!(rtio_worker_count(mode, 64, 1, None).unwrap(), 1);
            assert_eq!(rtio_worker_count(mode, 64, 1, Some(4)).unwrap(), 1);
        }
    }

    #[ktest]
    fn rnvpce_background_migration_waits_for_batch_or_waiter() {
        assert!(!should_run_background_migration(
            MIGRATION_BATCH_PAGES - 1,
            0,
            0,
        ));
        assert!(should_run_background_migration(MIGRATION_BATCH_PAGES, 0, 0,));
        assert!(!should_run_background_migration(0, 1, 1));
        assert!(should_run_background_migration(1, 1, 0));
        assert!(should_run_background_migration(1, 0, 1));
    }

    #[ktest]
    fn rnvpce_workers_keep_stable_distinct_queue_ids() {
        use aster_block::bio::BioQueueAffinity;
        use ostd::mm::VmReader;

        use super::super::test_utils::{Ext4FixtureBuilder, make_empty_file_inode};

        rnvpc::init_for_ext4_tests();
        crate::time::clocks::init_for_ktest();
        let fixture = Ext4FixtureBuilder::new(2048, 256, 2048)
            .with_free_blocks(128)
            .with_uuid([0xe4; 16])
            .build()
            .unwrap();
        for ino in 11..20 {
            fixture.write_raw_inode(ino, &make_empty_file_inode());
        }
        assert_eq!(
            fixture
                .ext4
                .migrate_nv_round_on_queue(1, BioQueueAffinity::Queue(0))
                .unwrap_err()
                .error(),
            Errno::EINVAL
        );
        let disk = Arc::new(QueueRecordingDisk::new(fixture.disk.clone()));
        drop(fixture);
        let options = CString::new("rnvpce=on,rtio=off").unwrap();
        let fs = Ext4::open(disk.clone(), Some(options.as_c_str())).unwrap();
        rnvpc::pool()
            .unwrap()
            .configure_migration_workers(fs.rnvpc_fs_id(), 4)
            .unwrap();
        for ino in 11..19 {
            fs.read_inode(ino)
                .unwrap()
                .write_at(
                    0,
                    &mut VmReader::from([ino as u8; PAGE_SIZE].as_slice()).to_fallible(),
                )
                .unwrap();
        }
        disk.writes.lock().clear();
        for affinity in [BioQueueAffinity::Any, BioQueueAffinity::Queue(4)] {
            assert_eq!(
                fs.migrate_nv_round_on_queue(1, affinity)
                    .unwrap_err()
                    .error(),
                Errno::EINVAL
            );
        }
        let mut workers = Vec::new();
        for worker_id in 0..4 {
            let fs = fs.clone();
            workers.push(
                crate::thread::kernel_thread::ThreadOptions::new(move || {
                    let affinity = BioQueueAffinity::Queue(worker_id);
                    for _ in 0..2 {
                        assert_eq!(fs.migrate_nv_round_on_queue(1, affinity).unwrap(), 1);
                        crate::thread::Thread::yield_now();
                    }
                })
                .spawn(),
            );
        }
        for worker in workers {
            worker.join();
        }
        let writes = disk.writes.lock();
        assert_eq!(writes.len(), 8);
        for queue_id in 0..4 {
            assert_eq!(
                writes
                    .iter()
                    .filter(|&&affinity| affinity == BioQueueAffinity::Queue(queue_id))
                    .count(),
                2
            );
        }
        drop(writes);
        for queue_id in 0..4 {
            let stats = fs.rtio_profile.submission_snapshot(queue_id).unwrap();
            assert_eq!(stats.pages, 2);
            assert_eq!(stats.bios, 2);
        }
        let before = disk.disk.flush_count();
        assert_eq!(fs.process_nv_completions().unwrap(), 8);
        assert_eq!(disk.disk.flush_count() - before, 1);
        assert_eq!(fs.help_nv_reclaim(0, 8).unwrap(), 0);

        fs.read_inode(19)
            .unwrap()
            .write_at(
                0,
                &mut VmReader::from([19; PAGE_SIZE].as_slice()).to_fallible(),
            )
            .unwrap();
        disk.writes.lock().clear();
        let guard = fs.nv_migration_gate.enter_exclusive();
        assert_eq!(fs.migrate_rnvpce_round_quiesced(&guard, 1).unwrap(), 1);
        drop(guard);
        assert_eq!(*disk.writes.lock(), vec![BioQueueAffinity::Queue(0)]);
        assert_eq!(
            fs.rtio_profile.submission_snapshot(0).unwrap().pages,
            2,
            "quiesced sync submissions are not worker activity"
        );
        assert_eq!(fs.process_nv_completions().unwrap(), 1);
        assert_eq!(fs.help_nv_reclaim(0, 1).unwrap(), 0);
        disk.writes.lock().clear();
        fs.write_segments_async(
            200,
            vec![BioSegment::alloc(1, BioDirection::ToDevice)],
            None,
            &mut IoBatch::new(),
        )
        .unwrap();
        assert_eq!(*disk.writes.lock(), vec![BioQueueAffinity::Any]);
    }

    fn wait_for_queue_test(mut condition: impl FnMut() -> bool) {
        let deadline = ostd::timer::Jiffies::elapsed().as_duration() + Duration::from_secs(5);
        while !condition() {
            assert!(
                ostd::timer::Jiffies::elapsed().as_duration() < deadline,
                "queue test progress timed out"
            );
            crate::thread::Thread::yield_now();
        }
    }

    #[ktest]
    fn rnvpce_ready_owners_share_one_durability_flush() {
        let (fs, disk) = cross_queue_fixture(0xed);
        let batch0 = MigrationBatch::new(1, 1, Vec::new(), Vec::new(), Some(0), false);
        let batch1 = MigrationBatch::new(1, 1, Vec::new(), Vec::new(), Some(1), false);
        fs.rtio_durability.note_submitted_pages(2);
        batch0.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &fs.rtio_worker_runtimes[0],
            &fs.rtio_durability,
        );
        batch1.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &fs.rtio_worker_runtimes[1],
            &fs.rtio_durability,
        );

        let before = disk.disk.flush_count();
        assert_eq!(fs.rtio_durability.try_advance(&fs, None).unwrap(), 2);
        assert_eq!(disk.disk.flush_count() - before, 1);
        assert_eq!(fs.rtio_durability.ready_page_count(), 0);
        assert_eq!(fs.rtio_worker_runtimes[0].durable_result_depth(), 1);
        assert_eq!(fs.rtio_worker_runtimes[1].durable_result_depth(), 1);
        assert_eq!(fs.rtio_worker_runtimes[2].durable_result_depth(), 0);
        assert_eq!(fs.rtio_worker_runtimes[3].durable_result_depth(), 0);

        let late = MigrationBatch::new(1, 1, Vec::new(), Vec::new(), Some(2), false);
        fs.rtio_durability.note_submitted_pages(1);
        late.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &fs.rtio_worker_runtimes[2],
            &fs.rtio_durability,
        );
        assert_eq!(fs.rtio_durability.try_advance(&fs, None).unwrap(), 1);
        assert_eq!(disk.disk.flush_count() - before, 2);
        assert_eq!(fs.rtio_worker_runtimes[2].durable_result_depth(), 1);
    }

    fn publish_test_data_complete_batch(fs: &Ext4, owner: usize, pages: usize) {
        let batch = MigrationBatch::new(1, pages, Vec::new(), Vec::new(), Some(owner), false);
        batch.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &fs.rtio_worker_runtimes[owner],
            &fs.rtio_durability,
        );
    }

    #[ktest]
    fn rnvpce_durability_coalescing_defers_small_epoch_with_pending_data() {
        let (fs, disk) = cross_queue_fixture(0xf1);
        fs.rtio_durability.note_submitted_pages(2);
        publish_test_data_complete_batch(&fs, 0, 1);

        let before = disk.disk.flush_count();
        assert_eq!(
            fs.rtio_durability
                .try_advance_background(&fs, Some(0))
                .unwrap(),
            0
        );
        assert_eq!(disk.disk.flush_count(), before);
        assert_eq!(fs.rtio_durability.pending_data_page_count(), 1);
        assert_eq!(fs.rtio_durability.ready_page_count(), 1);
        assert_eq!(fs.rtio_worker_runtimes[0].data_complete_depth(), 1);
    }

    #[ktest]
    fn rnvpce_durability_busy_worker_does_not_mistake_no_pending_bio_for_idle() {
        let (fs, disk) = cross_queue_fixture(0xf5);
        fs.rtio_durability.note_submitted_pages(1);
        publish_test_data_complete_batch(&fs, 0, 1);

        let before = disk.disk.flush_count();
        assert_eq!(
            fs.rtio_durability
                .try_advance_background(&fs, Some(0))
                .unwrap(),
            0
        );
        assert_eq!(disk.disk.flush_count(), before);
        assert_eq!(fs.rtio_durability.ready_page_count(), 1);
    }

    #[ktest]
    fn rnvpce_durability_coalescing_flushes_tail_without_pending_data() {
        let (fs, disk) = cross_queue_fixture(0xf2);
        fs.rtio_durability.note_submitted_pages(1);
        publish_test_data_complete_batch(&fs, 0, 1);

        let before = disk.disk.flush_count();
        assert_eq!(
            fs.rtio_durability
                .try_advance_idle(&fs, Some(0), 0)
                .unwrap(),
            1
        );
        assert_eq!(disk.disk.flush_count() - before, 1);
        assert_eq!(fs.rtio_durability.ready_page_count(), 0);
    }

    #[ktest]
    fn rnvpce_durability_coalescing_flushes_full_epoch_with_pending_data() {
        let (fs, disk) = cross_queue_fixture(0xf3);
        fs.rtio_durability
            .note_submitted_pages(MIGRATION_BATCH_PAGES + 1);
        publish_test_data_complete_batch(&fs, 0, MIGRATION_BATCH_PAGES);

        let before = disk.disk.flush_count();
        assert_eq!(
            fs.rtio_durability
                .try_advance_background(&fs, Some(0))
                .unwrap(),
            MIGRATION_BATCH_PAGES
        );
        assert_eq!(disk.disk.flush_count() - before, 1);
        assert_eq!(fs.rtio_durability.pending_data_page_count(), 1);
        assert_eq!(fs.rtio_durability.ready_page_count(), 0);
    }

    #[ktest]
    fn rnvpce_durability_force_advance_ignores_coalescing_threshold() {
        let (fs, disk) = cross_queue_fixture(0xf4);
        fs.rtio_durability.note_submitted_pages(2);
        publish_test_data_complete_batch(&fs, 0, 1);

        let before = disk.disk.flush_count();
        assert_eq!(fs.rtio_durability.try_advance(&fs, None).unwrap(), 1);
        assert_eq!(disk.disk.flush_count() - before, 1);
        assert_eq!(fs.rtio_durability.pending_data_page_count(), 1);
        assert_eq!(fs.rtio_durability.ready_page_count(), 0);
    }

    // Catches sync passing active workers, admitting a late worker while
    // quiescing, failing to drain, or taking a shared permit under exclusivity.
    #[ktest]
    pub(in crate::fs::fs_impls::ext4) fn rnvpce_sync_quiesces_all_queue_bound_workers() {
        use crate::fs::rnvpc::{index::PageKey, redirect_index::NvExtentEntryState};

        let (fs, disk) = cross_queue_fixture(0xe8);
        for ino in 11..14 {
            cross_queue_write(&fs, ino);
        }
        disk.writes.lock().clear();
        disk.pause_writes.store(0b11, Ordering::Release);
        let mut workers = Vec::new();
        for queue in 0..2 {
            let fs = fs.clone();
            workers.push(
                crate::thread::kernel_thread::ThreadOptions::new(move || {
                    assert_eq!(
                        fs.migrate_nv_round_on_queue(1, BioQueueAffinity::Queue(queue))
                            .unwrap(),
                        1
                    );
                })
                .spawn(),
            );
        }
        wait_for_queue_test(|| disk.entered_writes.load(Ordering::Acquire) == 0b11);
        assert_eq!(fs.nv_in_flight.load(Ordering::Acquire), 2);
        assert!(fs.nv_completion_queue.lock().is_empty());
        let sync_done = Arc::new(AtomicBool::new(false));
        disk.pause_flush.store(true, Ordering::Release);
        let sync_fs = fs.clone();
        let sync_done_for_thread = sync_done.clone();
        let sync = crate::thread::kernel_thread::ThreadOptions::new(move || {
            sync_fs.export_nv_for_sync().unwrap();
            sync_done_for_thread.store(true, Ordering::Release);
        })
        .spawn();
        wait_for_queue_test(|| fs.nv_migration_gate.is_quiescing_for_test());

        let late_state = Arc::new(AtomicUsize::new(0));
        let late_fs = fs.clone();
        let late_state_for_thread = late_state.clone();
        let late_worker = crate::thread::kernel_thread::ThreadOptions::new(move || {
            late_state_for_thread.store(1, Ordering::Release);
            assert_eq!(
                late_fs
                    .migrate_nv_round_on_queue(1, BioQueueAffinity::Queue(2))
                    .unwrap(),
                0
            );
            late_state_for_thread.store(2, Ordering::Release);
        })
        .spawn();
        wait_for_queue_test(|| late_state.load(Ordering::Acquire) == 1);

        disk.released_writes.store(0b01, Ordering::Release);
        disk.waiters.wake_all();
        workers.remove(0).join();
        // One active shared round still owns queue 1. Sync cannot reach its
        // data barrier even though queue 0's callback has already completed.
        assert!(!sync_done.load(Ordering::Acquire));
        assert!(!disk.entered_flush.load(Ordering::Acquire));
        assert_eq!(late_state.load(Ordering::Acquire), 1);
        assert!(fs.nv_completion_queue.lock().is_empty());
        assert_eq!(fs.rtio_worker_runtimes[0].data_complete_depth(), 1);
        assert_eq!(fs.nv_in_flight.load(Ordering::Acquire), 2);

        disk.released_writes.store(0b11, Ordering::Release);
        disk.waiters.wake_all();
        workers.pop().unwrap().join();
        wait_for_queue_test(|| disk.entered_flush.load(Ordering::Acquire));
        // Exclusive sync has submitted the third dirty page itself on its
        // owner queue 2
        // and is draining all three pages through the common durability gate.
        assert_eq!(fs.nv_in_flight.load(Ordering::Acquire), 3);
        assert_eq!(fs.nv_reclaim_pending.load(Ordering::Acquire), 0);
        assert_eq!(fs.nv_reclaim_queue.total_ready_units(), 0);
        assert!(!sync_done.load(Ordering::Acquire));
        assert_eq!(late_state.load(Ordering::Acquire), 1);
        assert!(fs.nv_migration_gate.is_quiescing_for_test());
        let writes = disk.writes.lock();
        assert_eq!(writes.len(), 3);
        assert_eq!(
            writes
                .iter()
                .filter(|&&queue| queue == BioQueueAffinity::Queue(0))
                .count(),
            1
        );
        assert_eq!(
            writes
                .iter()
                .filter(|&&queue| queue == BioQueueAffinity::Queue(1))
                .count(),
            1
        );
        assert_eq!(
            writes
                .iter()
                .filter(|&&queue| queue == BioQueueAffinity::Queue(2))
                .count(),
            1
        );
        drop(writes);
        let pool = rnvpc::pool().unwrap();
        for ino in 11..14 {
            assert_eq!(
                pool.lookup_dirty_nv_entry(PageKey::new(fs.rnvpc_fs_id(), ino, 0))
                    .unwrap()
                    .state(),
                NvExtentEntryState::Migrating
            );
        }
        disk.pause_flush.store(false, Ordering::Release);
        disk.waiters.wake_all();
        wait_for_queue_test(|| {
            sync_done.load(Ordering::Acquire) && late_state.load(Ordering::Acquire) == 2
        });
        sync.join();
        late_worker.join();
        assert!(!fs.nv_migration_gate.is_quiescing_for_test());
        assert_eq!(fs.nv_in_flight.load(Ordering::Acquire), 0);
        assert_eq!(fs.nv_reclaim_pending.load(Ordering::Acquire), 0);
        assert!(fs.nv_completion_queue.lock().is_empty());
        assert_eq!(fs.rtio_durability.ready_batch_count(), 0);
        assert_eq!(fs.rtio_durability.pending_data_page_count(), 0);
        assert_eq!(fs.rtio_durability.ready_page_count(), 0);
        for runtime in fs.rtio_worker_runtimes.iter() {
            assert_eq!(runtime.data_complete_depth(), 0);
            assert_eq!(runtime.durable_result_depth(), 0);
        }
        assert_eq!(fs.nv_reclaim_queue.total_ready_units(), 0);
        for ino in 11..14 {
            assert_cross_queue_ssd_page(&fs, &disk, ino);
        }
        assert_eq!(fs.process_nv_completions().unwrap(), 0);
        for worker_id in 0..fs.nv_reclaim_queue.worker_count() {
            assert_eq!(fs.help_nv_reclaim(worker_id, 3).unwrap(), 0);
        }
    }

    #[ktest]
    fn only_rnvpce_uses_parallel_migration_rounds() {
        assert!(uses_shared_migration_rounds(RnvpcMode::RnvpcExtend));
        assert!(!uses_shared_migration_rounds(RnvpcMode::Rnvpc));
        assert!(!uses_shared_migration_rounds(RnvpcMode::Native));
    }

    #[ktest]
    fn native_metadata_writeback_requires_metadata_pressure() {
        assert!(!should_writeback_native_metadata(47, 64));
        assert!(should_writeback_native_metadata(48, 64));
        assert!(should_writeback_native_metadata(64, 64));
    }

    #[ktest]
    fn migration_gate_shared_rounds_precede_quiesce() {
        let gate = Arc::new(MigrationGate::new());
        let first = gate.enter_shared();
        let second = gate.enter_shared();
        let writer_state = Arc::new(AtomicUsize::new(0));
        let release_writer = Arc::new(AtomicBool::new(false));

        let writer_gate = gate.clone();
        let writer_state_for_thread = writer_state.clone();
        let release_writer_for_thread = release_writer.clone();
        let writer = crate::thread::kernel_thread::ThreadOptions::new(move || {
            writer_state_for_thread.store(1, Ordering::Release);
            let exclusive = writer_gate.enter_exclusive();
            writer_state_for_thread.store(2, Ordering::Release);
            while !release_writer_for_thread.load(Ordering::Acquire) {
                crate::thread::Thread::yield_now();
            }
            drop(exclusive);
            writer_state_for_thread.store(3, Ordering::Release);
        })
        .spawn();
        while writer_state.load(Ordering::Acquire) == 0 {
            crate::thread::Thread::yield_now();
        }
        while !gate.is_quiescing_for_test() {
            crate::thread::Thread::yield_now();
        }

        let late_reader_entered = Arc::new(AtomicBool::new(false));
        let late_gate = gate.clone();
        let late_reader_entered_for_thread = late_reader_entered.clone();
        let late_reader = crate::thread::kernel_thread::ThreadOptions::new(move || {
            let _shared = late_gate.enter_shared();
            late_reader_entered_for_thread.store(true, Ordering::Release);
        })
        .spawn();

        drop(first);
        crate::thread::Thread::yield_now();
        assert_eq!(writer_state.load(Ordering::Acquire), 1);
        drop(second);
        while writer_state.load(Ordering::Acquire) == 1 {
            crate::thread::Thread::yield_now();
        }
        assert_eq!(writer_state.load(Ordering::Acquire), 2);
        assert!(
            !late_reader_entered.load(Ordering::Acquire),
            "a queued exclusive guard must prevent later shared admission"
        );

        release_writer.store(true, Ordering::Release);
        writer.join();
        late_reader.join();
        assert_eq!(writer_state.load(Ordering::Acquire), 3);
        assert!(late_reader_entered.load(Ordering::Acquire));
    }

    #[ktest]
    fn rnvpce_group_lease_disjoint_groups_progress_concurrently() {
        let first = AllocationGroupLease::try_claim(
            1,
            Arc::new(Mutex::new(AllocationWritebackState::new_clean())),
        )
        .unwrap();
        let second = AllocationGroupLease::try_claim(
            2,
            Arc::new(Mutex::new(AllocationWritebackState::new_clean())),
        )
        .unwrap();
        assert_ne!(first.group(), second.group());
    }

    #[ktest]
    fn rnvpce_group_lease_same_group_has_one_migration_owner() {
        let state = Arc::new(Mutex::new(AllocationWritebackState::new_clean()));
        let first = AllocationGroupLease::try_claim(1, state.clone()).unwrap();
        assert!(AllocationGroupLease::try_claim(1, state.clone()).is_err());
        drop(first);
        assert!(AllocationGroupLease::try_claim(1, state).is_ok());
    }

    #[ktest]
    fn rnvpce_group_lease_stale_lease_cannot_release_new_owner() {
        let state = Arc::new(Mutex::new(AllocationWritebackState::new_clean()));
        let first = AllocationGroupLease::try_claim(1, state.clone()).unwrap();
        let stale_generation = first.generation();
        drop(first);
        let second = AllocationGroupLease::try_claim(1, state.clone()).unwrap();
        assert_ne!(stale_generation, second.generation());
        state.lock().release_migration(stale_generation);
        assert!(state.lock().has_migration_owner());
    }

    #[ktest]
    fn rnvpce_group_lease_writeback_defers_owned_group() {
        let state = Arc::new(Mutex::new(AllocationWritebackState::new_clean()));
        let _lease = AllocationGroupLease::try_claim(1, state.clone()).unwrap();
        assert!(state.lock().begin().is_none());
    }

    #[ktest]
    fn rnvpce_group_lease_busy_goal_retries_another_candidate() {
        let selector = AllocationGroupSelector::new(4, 2);
        selector.update_summary(0, 32, 32);
        selector.update_summary(2, 32, 32);
        let states = (0..4)
            .map(|_| Arc::new(Mutex::new(AllocationWritebackState::new_clean())))
            .collect::<Vec<_>>();
        let _busy = AllocationGroupLease::try_claim(0, states[0].clone()).unwrap();
        let selected = selector
            .candidates(0, Some(0), 1)
            .find_map(|group| AllocationGroupLease::try_claim(group, states[group].clone()).ok())
            .unwrap();
        assert_eq!(selected.group(), 2);
    }

    #[ktest]
    fn rnvpce_busy_group_contention_is_retryable() {
        assert!(is_retryable_migration_round_error(Errno::EBUSY));
    }

    #[ktest]
    fn rnvpce_missing_allocation_writeback_candidate_is_stale() {
        for errno in [Errno::EBUSY, Errno::ENOENT, Errno::ESTALE] {
            assert!(is_stale_allocation_writeback_candidate(errno));
        }
        assert!(!is_stale_allocation_writeback_candidate(Errno::EIO));
    }
}
