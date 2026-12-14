// SPDX-License-Identifier: MPL-2.0

//! Bounded asynchronous NV migration with queue-bound rTIO workers.
//! BIO callbacks enqueue only;
//! process-context completion owns durability and publishes reclaim work items;
//! foreground or background helpers own SSD publication and NVPage reclamation.
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use aster_block::bio::{BioDirection, BioQueueAffinity};
use ostd::{cpu::CpuId, mm::io::util::HasVmReaderWriter, sync::LocalIrqDisabled, util::id_set::Id};
use spin::Once;

use super::{
    block_group::AllocationGroupLease, fs::Ext4, inode::RnvpceSsdMapping, pipeline_profile as pp,
    prelude::*,
};
use crate::fs::rnvpc::{
    self,
    batch_metrics::{self, Event, Phase},
    frame::EvictingDataPage,
    redirect_index::{MAX_DIRTY_MIGRATION_EXTENT_PAGES, NvExtentEntryLease},
    rtio::{
        MigrationGate, MigrationQuiesceGuard, PreparedTargets, RtioEntryTargets, RtioFilesystemOps,
        RtioSubmission,
    },
};

mod batch;
mod durability;
mod metadata_writeback;
mod rtio_ops;
pub(crate) mod worker;

use batch::MigrationBatch;
pub(super) use durability::DurabilityArbiter;
pub(super) use metadata_writeback::Ext4MetadataWritebackControl;
use rnvpc::rtio::ReclaimQueueSet;
pub(super) use rtio_ops::{Ext4RtioManager, Ext4RtioOps};
use worker::DurableBatchResult;
pub(super) use worker::RtioWorkerRuntime;

const MIGRATION_BATCH_PAGES: usize = super::writeback::WRITEBACK_BATCH;
const RECLAIM_BATCH_ENTRIES: usize = 128;
const METADATA_WRITEBACK_HIGH_WATER_NUMERATOR: usize = 3;
const METADATA_WRITEBACK_HIGH_WATER_DENOMINATOR: usize = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct MigrationEntryShape {
    inode: u64,
    logical_start: u64,
    page_count: u16,
    mapping_free: bool,
}

impl MigrationEntryShape {
    const fn mapping_free(inode: u64, logical_start: u64, page_count: u16) -> Self {
        Self {
            inode,
            logical_start,
            page_count,
            mapping_free: true,
        }
    }

    fn logical_end(self) -> Option<u64> {
        self.logical_start.checked_add(u64::from(self.page_count))
    }
}

/// Forms runtime-only allocation groups without changing persistent redirect
/// entry boundaries. Only mapping-free, logically adjacent entries belonging
/// to one inode share an SSD allocation request.
fn mapping_free_migration_groups(entries: &[MigrationEntryShape]) -> Vec<Range<usize>> {
    let mut groups = Vec::new();
    let mut first = 0usize;
    while first < entries.len() {
        let mut end = first + 1;
        let mut pages = usize::from(entries[first].page_count);
        if entries[first].mapping_free {
            while end < entries.len() {
                let previous = entries[end - 1];
                let next = entries[end];
                let next_pages = usize::from(next.page_count);
                if !next.mapping_free
                    || next.inode != previous.inode
                    || previous.logical_end() != Some(next.logical_start)
                    || pages.saturating_add(next_pages) > MAX_DIRTY_MIGRATION_EXTENT_PAGES
                {
                    break;
                }
                pages += next_pages;
                end += 1;
            }
        }
        groups.push(first..end);
        first = end;
    }
    groups
}

/// Divides one allocation result among the original redirect entries while
/// preserving both entry order and physical allocation order.
fn partition_migration_targets(
    ranges: &[Range<Ext4Bid>],
    page_counts: &[u16],
) -> Result<Vec<Vec<Range<Ext4Bid>>>> {
    if ranges.iter().any(Range::is_empty) || page_counts.iter().any(|count| *count == 0) {
        return_errno_with_message!(Errno::EINVAL, "empty migration target partition");
    }
    let available = ranges.iter().try_fold(0u64, |total, range| {
        total
            .checked_add(range.end - range.start)
            .ok_or_else(|| Error::new(Errno::EOVERFLOW))
    })?;
    let required = page_counts.iter().try_fold(0u64, |total, count| {
        total
            .checked_add(u64::from(*count))
            .ok_or_else(|| Error::new(Errno::EOVERFLOW))
    })?;
    if available != required {
        return_errno_with_message!(Errno::EUCLEAN, "migration target partition size mismatch");
    }

    let mut partitions = Vec::with_capacity(page_counts.len());
    let mut range_index = 0usize;
    let mut next_block = ranges.first().map(|range| range.start).unwrap_or(0);
    for &page_count in page_counts {
        let mut remaining = u64::from(page_count);
        let mut partition = Vec::new();
        while remaining != 0 {
            let range = ranges
                .get(range_index)
                .ok_or_else(|| Error::new(Errno::EUCLEAN))?;
            let available = range.end - next_block;
            let consumed = remaining.min(available);
            partition.push(next_block..next_block + consumed);
            next_block += consumed;
            remaining -= consumed;
            if next_block == range.end {
                range_index += 1;
                if let Some(next) = ranges.get(range_index) {
                    next_block = next.start;
                }
            }
        }
        partitions.push(partition);
    }
    Ok(partitions)
}

/// Returns maximal physically contiguous BIO spans, capped by the device's
/// segment limit. The input must already be sorted by SSD block.
fn contiguous_target_spans(targets: &[Ext4Bid], max_segments: usize) -> Result<Vec<Range<usize>>> {
    if max_segments == 0 {
        return_errno_with_message!(Errno::EINVAL, "zero BIO segment limit");
    }
    let mut spans = Vec::new();
    let mut first = 0usize;
    while first < targets.len() {
        let mut end = first + 1;
        while end < targets.len()
            && end - first < max_segments
            && targets[end - 1]
                .checked_add(1)
                .is_some_and(|expected| targets[end] == expected)
        {
            end += 1;
        }
        spans.push(first..end);
        first = end;
    }
    Ok(spans)
}

struct SsdMappingUpdate {
    lease_index: usize,
    inode: u64,
    logical_start: u64,
    page_count: u16,
    ranges: Vec<Range<Ext4Bid>>,
}

pub(in crate::fs::fs_impls::ext4) struct SsdMappingBatch {
    updates: Vec<SsdMappingUpdate>,
    allocation_groups: BTreeMap<usize, Range<Ext4Bid>>,
}

/// Coalesces adjacent redirect-derived mappings into the native EXT4 extent
/// runs installed by Step 5. Persistent redirect entries keep their original
/// boundaries; this only removes redundant extent-tree operations.
fn coalesce_ssd_mappings(mappings: Vec<RnvpceSsdMapping>) -> Result<Vec<RnvpceSsdMapping>> {
    let mut merged: Vec<RnvpceSsdMapping> = Vec::with_capacity(mappings.len());
    for mapping in mappings {
        if mapping.page_count == 0 {
            return_errno_with_message!(Errno::EUCLEAN, "empty SSD mapping");
        }
        let Some(previous) = merged.last_mut() else {
            merged.push(mapping);
            continue;
        };
        let previous_pages = u64::from(previous.page_count);
        let logical_contiguous = previous
            .logical_start
            .checked_add(previous_pages)
            .is_some_and(|end| end == mapping.logical_start);
        let physical_contiguous = previous
            .ssd_start
            .checked_add(previous_pages)
            .is_some_and(|end| end == mapping.ssd_start);
        if logical_contiguous && physical_contiguous {
            if let Some(page_count) = previous.page_count.checked_add(mapping.page_count) {
                previous.page_count = page_count;
                continue;
            }
        }
        merged.push(mapping);
    }
    Ok(merged)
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

fn should_attempt_migration_rebalance(
    worker_dirty_pages: usize,
    queued_dirty_pages: usize,
) -> bool {
    worker_dirty_pages == 0 && queued_dirty_pages != 0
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

#[derive(Clone, Copy)]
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
    rnvpc::rtio::assert_queue_contract();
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

struct MigrationCandidates {
    legacy_pages: Vec<PendingPage>,
    nv_entries: Vec<NvExtentEntryLease>,
    selected_pages: usize,
}

struct MigrationSubmission {
    target: Ext4Bid,
    segments: Vec<BioSegment>,
    legacy_pages: Vec<PendingPage>,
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
            self.rtio_ref().profile().worker_count()
        } else {
            1
        };
        if uses_shared_migration_rounds(self.rnvpc_mode()) {
            pp::configure_rtio_workers(worker_count);
            self.rtio_ref()
                .pool()
                .configure_migration_workers(self.rnvpc_fs_id(), worker_count)?;
        }
        if !self.nv_migration_enabled() {
            return Ok(());
        }
        for worker_id in 0..worker_count {
            // Bind once before spawning; scheduler migration never changes the queue.
            let affinity = BioQueueAffinity::Queue(worker_id as u16);
            if uses_shared_migration_rounds(self.rnvpc_mode()) {
                self.rtio_ref()
                    .profile()
                    .record_worker_mapping(self.block_device().as_ref(), worker_id);
            }
            let weak = Arc::downgrade(self);
            let trigger = self.rtio_ref().worker_triggers[worker_id].clone();
            crate::thread::kernel_thread::ThreadOptions::new(move || {
                loop {
                    let observed;
                    let durability_generation;
                    {
                        let Some(fs) = weak.upgrade() else {
                            break;
                        };
                        pp::record_rtio_worker_service(worker_id);
                        observed = fs.begin_nv_migration_worker_round(worker_id);
                        durability_generation = fs.rtio_ref().durability.generation();
                        if uses_shared_migration_rounds(fs.rnvpc_mode()) {
                            if let Err(error) = fs.process_rtio_worker_completions(worker_id) {
                                error!("rTIO owner completion failed: {error:?}");
                                fs.fail_nv_migration();
                            }
                            match fs
                                .rtio_ref()
                                .durability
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
                        if fs.is_shutdown() || fs.rtio_ref().failed.load(Ordering::Acquire) {
                            break;
                        }
                        let capacity_waiters =
                            fs.rtio_ref().capacity_waiters.load(Ordering::Acquire);
                        let progress_waiters =
                            fs.rtio_ref().progress_waiters.load(Ordering::Acquire);
                        let queued_dirty_pages = fs
                            .rtio_ref()
                            .pool()
                            .migration_queued_dirty_pages(fs.rnvpc_fs_id())
                            .unwrap_or(0);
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
                            let pool = fs.rtio_ref().pool();
                            let mut worker_dirty_pages = pool
                                .migration_worker_load_snapshot(fs.rnvpc_fs_id(), worker_id)
                                .map_or(0, |load| load.queued_dirty_pages);
                            if should_attempt_migration_rebalance(
                                worker_dirty_pages,
                                queued_dirty_pages,
                            ) {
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
                        match fs.rtio_ref().durability.try_advance_idle(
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
                                        || fs.rtio_ref().worker_epochs[worker_id]
                                            .load(Ordering::Acquire)
                                            != observed
                                        || (uses_shared_migration_rounds(fs.rnvpc_mode())
                                            && fs
                                                .rtio_ref()
                                                .durability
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
            let trigger = self.rtio_ref().completion_trigger.clone();
            let queue = self.rtio_ref().completion_queue.clone();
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
                        if fs.is_shutdown() && fs.rtio_ref().in_flight.load(Ordering::Acquire) == 0
                        {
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
        if self.metadata_writeback_enabled() {
            let weak = Arc::downgrade(self);
            let trigger = self.metadata_writeback_control.trigger();
            crate::thread::kernel_thread::ThreadOptions::new(move || {
                loop {
                    let Some(fs) = weak.upgrade() else {
                        break;
                    };
                    if fs.is_shutdown() || fs.rtio_ref().failed.load(Ordering::Acquire) {
                        break;
                    }
                    let observed = fs.metadata_writeback_control.request_seq();
                    match fs.writeback_one_allocation_group() {
                        Ok(true) => continue,
                        Ok(false) => {
                            let pool = fs.rtio_ref().pool();
                            let metadata_pressure = should_writeback_native_metadata(
                                pool.stats().metadata_pages,
                                pool.metadata_reserve_pages(),
                            );
                            if metadata_pressure {
                                match fs.writeback_native_metadata_batch(32) {
                                    Ok(written) if written != 0 => continue,
                                    Ok(_) => {}
                                    Err(error) => {
                                        error!("native metadata writeback failed: {error:?}");
                                        fs.fail_nv_migration();
                                        break;
                                    }
                                }
                            }
                        }
                        Err(error) => {
                            error!("allocation metadata writeback failed: {error:?}");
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
                                        || fs.metadata_writeback_control.request_seq() != observed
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
        self.metadata_writeback_control.request();
    }

    fn writeback_one_allocation_group(&self) -> Result<bool> {
        let pool = self.rtio_ref().pool();
        let mut resident = self.resident_native_allocation_groups()?;
        if resident.len() < pool.allocation_group_cache_limit() {
            return Ok(false);
        }
        // Full groups cannot satisfy a future allocation. Otherwise evict the
        // group with the least remaining space before broad free groups.
        resident.sort_by_key(|(group, _, free_blocks)| (*free_blocks != 0, *free_blocks, *group));
        let victim = resident[0];
        // This lock coordinates only the metadata writeback worker with sync's final allocation
        // export. rNVPCe data migration does not acquire it.
        let _allocation_export = self.rtio_ref().migration_lock.lock();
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
        // metadata export batch in flight across background writeback and sync paths.
        let _export = self.rtio_ref().migration_lock.lock();
        self.writeback_native_metadata_batch_locked(limit)
    }

    fn writeback_native_metadata_batch_locked(&self, limit: usize) -> Result<usize> {
        let pool = self.rtio_ref().pool();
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
        self.rtio_ref().pool().wake_data_capacity_waiters();
        self.rtio_ref().completion_trigger.wake_all();
    }

    fn fail_nv_migration(&self) {
        self.rtio_ref().fail_stop();
    }

    pub(super) fn request_nv_migration(&self) {
        self.rtio_ref().request_all_workers();
    }

    pub(super) fn request_nv_migration_worker(&self, worker_id: usize) {
        let signaled = self.rtio_ref().request_worker(worker_id);
        pp::record_rtio_worker_wake(worker_id, pp::RtioWakeSource::Directed, signaled);
    }

    pub(super) fn begin_nv_migration_worker_round(&self, worker_id: usize) -> usize {
        self.rtio_ref().begin_worker_round(worker_id)
    }

    pub(super) fn request_nv_migration_for_inode(&self, inode: u64) {
        let pool = self.rtio_ref().pool();
        let Some(owner) = pool.nv_entry_owner_worker(self.rnvpc_fs_id(), inode) else {
            return;
        };
        let capacity_waiters = self.rtio_ref().capacity_waiters.load(Ordering::Acquire);
        let progress_waiters = self.rtio_ref().progress_waiters.load(Ordering::Acquire);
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
        self.rtio_ref()
            .capacity_waiters
            .fetch_add(1, Ordering::AcqRel);
        let wait_started = pp::now();
        let result: Result<()> = (|| {
            let pool = self.rtio_ref().pool();
            loop {
                if pool.can_reserve_data_pages(pages) {
                    break;
                }
                self.request_nv_migration();
                pool.wait_for_data_capacity_or(
                    pages,
                    || self.is_shutdown() || self.rtio_ref().failed.load(Ordering::Acquire),
                    || false,
                )?;
                if self.is_shutdown() || self.rtio_ref().failed.load(Ordering::Acquire) {
                    break;
                }
            }
            Ok(())
        })();
        pp::NV_CAPACITY_WAIT.record_since(wait_started, pages);
        self.rtio_ref()
            .capacity_waiters
            .fetch_sub(1, Ordering::AcqRel);
        self.request_nv_migration();
        result?;
        if self.is_shutdown() || self.rtio_ref().failed.load(Ordering::Acquire) {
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
        self.rtio_ref()
            .progress_waiters
            .fetch_add(1, Ordering::AcqRel);
        self.request_nv_migration();
        let result = pool.wait_for_data_page_lease_change_until(lease_epoch, || {
            self.is_shutdown() || self.rtio_ref().failed.load(Ordering::Acquire)
        });
        self.rtio_ref()
            .progress_waiters
            .fetch_sub(1, Ordering::AcqRel);
        result?;
        if self.is_shutdown() || self.rtio_ref().failed.load(Ordering::Acquire) {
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
        self.rtio_ref()
            .progress_waiters
            .fetch_add(1, Ordering::AcqRel);
        self.request_nv_migration();
        let result = entry.wait_for_state_change(observed);
        self.rtio_ref()
            .progress_waiters
            .fetch_sub(1, Ordering::AcqRel);
        result?;
        if self.is_shutdown() || self.rtio_ref().failed.load(Ordering::Acquire) {
            return_errno_with_message!(Errno::EIO, "NV migration cannot make progress");
        }
        Ok(())
    }

    pub(super) fn migrate_nv_round(&self, budget: usize) -> Result<usize> {
        if uses_shared_migration_rounds(self.rnvpc_mode()) {
            // Direct process-context callers use a valid, explicit queue zero.
            return self.migrate_nv_round_on_queue(budget, BioQueueAffinity::Queue(0));
        }
        let _serial = self.rtio_ref().migration_lock.lock();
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
        let _permit = self.rtio_ref().migration_gate.enter_shared();
        let _active_worker = pp::enter_rtio_worker_round();
        self.migrate_nv_round_inner(budget, MigrationSubmitter::Worker(queue_id))
    }

    fn migrate_rnvpce_round_quiesced(
        &self,
        guard: &MigrationQuiesceGuard<'_>,
        budget: usize,
    ) -> Result<usize> {
        if !core::ptr::eq(guard.gate, &self.rtio_ref().migration_gate) {
            return_errno_with_message!(Errno::EINVAL, "migration guard belongs to another fs");
        }
        // Exclusive quiescence owns this round; no worker/shared permit is taken.
        // Preserve logical owner and hardware-queue affinity while the sync
        // context temporarily performs the owner's submission work.
        let worker_count = self
            .rtio_ref()
            .pool()
            .migration_worker_count(self.rnvpc_fs_id())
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
        let profile_started = pp::now();
        if self.rtio_ref().failed.load(Ordering::Acquire) {
            return_errno_with_message!(Errno::EIO, "ambiguous migration target requires recovery");
        }
        let budget = budget.min(MIGRATION_BATCH_PAGES);
        if budget == 0 {
            return Ok(0);
        }
        let pool = self.rtio_ref().pool();
        pool.ensure_publication_certain()?;

        // Step 1: Claim one bounded set of dirty NV entries or legacy pages.
        let candidate_started = pp::now();
        let candidates = self.claim_migration_candidates(pool, budget, submitter)?;
        pp::NV_CANDIDATE_SELECT.record_since(candidate_started, candidates.selected_pages);
        if candidates.selected_pages == 0 {
            return Ok(0);
        }

        // Step 2: Reserve SSD allocation groups and assign immutable targets.
        let target_started = pp::now();
        let migration_leases = if self.rnvpc_extend_enabled() {
            self.rtio_ref()
                .ops()
                .prepare_ssd_targets(&candidates.nv_entries)?
                .allocation_leases
        } else {
            Vec::new()
        };
        pp::NV_TARGET_PREPARE.record_since(target_started, candidates.selected_pages);

        // Step 3: Build physically ordered BIOs, including cross-entry merging.
        let data_submit_started = pp::now();
        let max_segments = self
            .block_device()
            .metadata()
            .max_nr_segments_per_bio
            .max(1);
        let submissions = self.build_migration_submissions(
            pool,
            candidates.legacy_pages,
            &candidates.nv_entries,
            max_segments,
        )?;

        // Step 4: Create the batch and submit every data BIO asynchronously.
        let submitted = candidates.selected_pages;
        let owner_worker_id = self.migration_owner_worker_id(submitter);
        let batch = MigrationBatch::new(
            submissions.len(),
            submitted,
            migration_leases,
            candidates.nv_entries,
            owner_worker_id,
            self.rnvpc_extend_enabled(),
        );
        batch.with_nv_entry_leases(|entries| {
            let mut versions = batch.checkpoint_versions.lock();
            for lease in entries {
                let entry = lease.entry();
                let inode = entry
                    .inode()
                    .try_into()
                    .ok()
                    .and_then(|ino| self.cached_inode(ino));
                versions.push(inode.map(|inode| {
                    let start = entry.logical_start() * PAGE_SIZE as u64;
                    let end = start + u64::from(entry.page_count()) * PAGE_SIZE as u64;
                    let version = inode.checkpoint_data_version();
                    (inode, start..end, version)
                }));
            }
            Ok(())
        })?;
        let submitted_bios = submissions.len();
        pp::NV_MIGRATION_BIOS.record_units(submitted_bios);
        let in_flight = self
            .rtio_ref()
            .in_flight
            .fetch_add(submitted, Ordering::AcqRel)
            + submitted;
        if self.rnvpc_extend_enabled() {
            self.rtio_ref().durability.note_submitted_pages(submitted);
            pp::record_rtio_submission(submitted, submitted_bios, in_flight);
        }
        let mut submit_error = self
            .submit_migration_data(submissions, &batch, owner_worker_id, submitter)
            .err();

        // Step 5: Install and commit SSD allocation and extent metadata.
        if self.rnvpc_extend_enabled() {
            let metadata_started = pp::now();
            let metadata_result =
                self.submit_migration_metadata(&batch, owner_worker_id, submitted);
            pp::NV_METADATA_SUBMIT.record_since(metadata_started, submitted);
            if let Err(error) = metadata_result {
                submit_error = Some(error);
            }
        }

        // Step 6: Close profiling and propagate the final round status.
        pp::NV_DATA_SUBMIT.record_since(data_submit_started, submitted);
        if let Some(error) = submit_error {
            return Err(error.into());
        }
        pp::NV_FLUSH_TOTAL.record_since(profile_started, submitted);
        Ok(submitted)
    }

    fn claim_migration_candidates(
        &self,
        pool: &Arc<rnvpc::frame::Rnvpc>,
        budget: usize,
        submitter: MigrationSubmitter,
    ) -> Result<MigrationCandidates> {
        let mut legacy_pages = Vec::new();
        let mut nv_entries = Vec::new();
        if self.rnvpc_extend_enabled() {
            let worker_id = match submitter {
                MigrationSubmitter::Worker(queue_id) | MigrationSubmitter::Quiesced(queue_id) => {
                    usize::from(queue_id)
                }
                MigrationSubmitter::Legacy => 0,
            };
            let load_before = pool
                .migration_worker_load_snapshot(self.rnvpc_fs_id(), worker_id)
                .unwrap_or_default();
            nv_entries =
                pool.claim_ready_nv_entries_for_worker(self.rnvpc_fs_id(), worker_id, budget)?;
            nv_entries.sort_by_key(|lease| {
                let entry = lease.entry();
                (entry.inode(), entry.logical_start())
            });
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
                self.rtio_ref().reclaim_pending.load(Ordering::Acquire),
                self.rtio_ref().capacity_waiters.load(Ordering::Acquire) != 0
                    || self.rtio_ref().progress_waiters.load(Ordering::Acquire) != 0,
            );
        } else {
            for (inode, index, page, target, generation, seq) in
                rnvpc::flush_candidates(self.rnvpc_fs_id(), budget)
            {
                if target == 0 {
                    continue;
                }
                if let Ok(lease) = pool.pin_for_writeback_seq(page, seq) {
                    legacy_pages.push(PendingPage {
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
            legacy_pages.len()
        };
        Ok(MigrationCandidates {
            legacy_pages,
            nv_entries,
            selected_pages,
        })
    }

    fn prepare_migration_targets(
        &self,
        entries: &[NvExtentEntryLease],
    ) -> Result<Vec<AllocationGroupLease>> {
        if !self.rnvpc_extend_enabled() {
            return Ok(Vec::new());
        }
        // Resolve the current native mapping under the migration lease.
        // A redirect with no volatile target may cover written blocks, holes,
        // unwritten extents, or any combination of the three.
        let mut reused = Vec::new();
        let mut partial = BTreeMap::new();
        let mut cached = BTreeMap::new();
        for (index, lease) in entries.iter().enumerate() {
            let entry = lease.entry();
            if !entry.ssd_mapping_runs().is_empty() {
                continue;
            }
            let ino = u32::try_from(entry.inode()).map_err(|_| Error::new(Errno::EOVERFLOW))?;
            let inode = match cached.entry(ino) {
                alloc::collections::btree_map::Entry::Occupied(slot) => slot.into_mut(),
                alloc::collections::btree_map::Entry::Vacant(slot) => slot.insert(self.read_inode(ino)?),
            };
            let (blocks, written) = inode.resolve_migration_blocks(entry.logical_range())?;
            if written {
                let runs = self.migration_runs(blocks.into_iter().flatten())?;
                reused.push((lease, runs));
            } else if blocks.iter().any(Option::is_some) {
                partial.insert(index, blocks);
            }
        }
        for chunk in reused.chunks(MAX_DIRTY_MIGRATION_EXTENT_PAGES) {
            self.rtio_ref().pool().publish_reused_mappings(chunk)?;
            let pages = chunk.iter().map(|(lease, _)| u64::from(lease.entry().page_count())).sum();
            self.consume_delayed_ssd_space(Self::delayed_ssd_credits(pages)?, 0)?;
        }
        let leases = self.reserve_nv_entry_target_groups(entries, &partial)?;
        let groups = leases
            .iter()
            .map(AllocationGroupLease::group)
            .collect::<BTreeSet<_>>();
        // Fill only holes. Reusing unwritten blocks lets native installation
        // convert them to written without allocating a second physical range.
        for (index, blocks) in partial {
            let holes = blocks.iter().filter(|block| block.is_none()).count();
            let allocated = self.reserve_rnvpce_migration_blocks_in_groups(holes as u32, &groups)?;
            let mut free = allocated.iter().cloned().flatten();
            let targets = blocks.into_iter().map(|block| {
                block.or_else(|| free.next()).ok_or_else(|| Error::new(Errno::EUCLEAN))
            }).collect::<Result<Vec<_>>>()?;
            let runs = self.migration_runs(targets.into_iter())?;
            entries[index].entry().publish_ssd_mapping_runs(&runs)?;
        }
        self.reserve_nv_entry_targets(entries, &groups)?;
        Ok(leases)
    }

    fn build_migration_submissions(
        &self,
        pool: &Arc<rnvpc::frame::Rnvpc>,
        mut legacy_pages: Vec<PendingPage>,
        nv_entries: &[NvExtentEntryLease],
        max_segments: usize,
    ) -> Result<Vec<MigrationSubmission>> {
        let mut submissions = Vec::new();
        if self.rnvpc_extend_enabled() {
            let selected_pages = nv_entries
                .iter()
                .map(|lease| usize::from(lease.entry().page_count()))
                .sum();
            let mut targeted_segments = Vec::with_capacity(selected_pages);
            for lease in nv_entries {
                let entry = lease.entry();
                for page_offset in 0..usize::from(entry.page_count()) {
                    targeted_segments.push((
                        entry.ssd_target_at(page_offset)?,
                        BioSegment::new_from_segment(
                            pool.data_segment_for_migration(lease, page_offset)?,
                            BioDirection::ToDevice,
                        ),
                    ));
                }
            }
            targeted_segments.sort_by_key(|(target, _)| *target);
            let targets = targeted_segments
                .iter()
                .map(|(target, _)| *target)
                .collect::<Vec<_>>();
            let spans = contiguous_target_spans(&targets, max_segments)?;
            let mut segments = targeted_segments.into_iter().map(|(_, segment)| segment);
            for span in spans {
                let mut run_segments = Vec::with_capacity(span.len());
                run_segments.extend(segments.by_ref().take(span.len()));
                submissions.push(MigrationSubmission {
                    target: targets[span.start],
                    segments: run_segments,
                    legacy_pages: Vec::new(),
                });
            }
            return Ok(submissions);
        }

        legacy_pages.sort_by_key(|page| page.target);
        let mut pending = legacy_pages.into_iter().peekable();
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
            submissions.push(MigrationSubmission {
                target,
                segments,
                legacy_pages: run,
            });
        }
        Ok(submissions)
    }

    fn migration_owner_worker_id(&self, submitter: MigrationSubmitter) -> Option<usize> {
        self.rnvpc_extend_enabled().then(|| match submitter {
            MigrationSubmitter::Worker(queue_id) | MigrationSubmitter::Quiesced(queue_id) => {
                usize::from(queue_id)
            }
            MigrationSubmitter::Legacy => 0,
        })
    }

    fn submit_migration_data(
        &self,
        submissions: Vec<MigrationSubmission>,
        batch: &Arc<MigrationBatch>,
        owner_worker_id: Option<usize>,
        submitter: MigrationSubmitter,
    ) -> Result<()> {
        let affinity = submitter.affinity();
        let mut submit_error = None;
        for submission in submissions {
            let completed = self.rtio_ref().completion_queue.clone();
            let trigger = self.rtio_ref().completion_trigger.clone();
            let owner_runtime = owner_worker_id
                .and_then(|owner| self.rtio_ref().worker_runtimes.get(owner).cloned());
            let durability = self.rtio_ref().durability.clone();
            let callback_batch = batch.clone();
            let callback_pages: Arc<SpinLock<Option<Vec<PendingPage>>, LocalIrqDisabled>> =
                Arc::new(SpinLock::new(Some(submission.legacy_pages)));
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
            let pages = submission.segments.iter().map(BioSegment::nblocks).sum();
            if self.rnvpc_extend_enabled() {
                pp::record_rtio_bio_submission();
            }
            let result = if self.rnvpc_extend_enabled() {
                self.rtio_ref().ops().submit_data(
                    RtioSubmission {
                        target_block: submission.target,
                        segments: submission.segments,
                        affinity,
                    },
                    callback,
                )
            } else {
                self.write_segments_async(
                    submission.target,
                    submission.segments,
                    Some(callback),
                    &mut io_batch,
                )
            };
            if result.is_ok()
                && let MigrationSubmitter::Worker(queue_id) = submitter
            {
                self.rtio_ref()
                    .profile()
                    .record_submission(queue_id, pages, 1);
            }
            if let Err(error) = result {
                if self.rnvpc_extend_enabled() {
                    pp::record_rtio_bio_completion();
                }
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
                    owner_worker_id.and_then(|owner| self.rtio_ref().worker_runtimes.get(owner))
                {
                    batch.complete_data_for_owner(job, runtime, &self.rtio_ref().durability);
                } else {
                    batch.complete_data(
                        job,
                        &self.rtio_ref().completion_queue,
                        &self.rtio_ref().completion_trigger,
                    );
                }
                submit_error = Some(error);
            }
        }
        if let Some(error) = submit_error {
            Err(error)
        } else {
            Ok(())
        }
    }

    fn submit_migration_metadata(
        &self,
        batch: &Arc<MigrationBatch>,
        owner_worker_id: Option<usize>,
        submitted_pages: usize,
    ) -> Result<()> {
        let result = batch.with_nv_entry_leases(|entries| {
            let build_started = pp::now();
            let targets = PreparedTargets {
                allocation_leases: Vec::new(),
                entries: entries
                    .iter()
                    .enumerate()
                    .map(|(lease_index, lease)| RtioEntryTargets {
                        lease_index,
                        ranges: lease.entry().ssd_mapping_runs(),
                    })
                    .collect(),
            };
            let mapping_batch = self
                .rtio_ref()
                .ops()
                .install_ssd_mappings(entries, &targets)
                .inspect_err(|error| {
                    error!(
                        "rNVPCe migration metadata build failed: worker={owner_worker_id:?}, \
                     pages={submitted_pages}, entries={}, error={error:?}",
                        entries.len()
                    );
                })?;
            pp::NV_METADATA_BATCH_BUILD.record_since(build_started, entries.len());
            let commit_started = pp::now();
            let result = self
                .rtio_ref()
                .ops()
                .commit_ssd_mappings(entries, &mapping_batch)
                .inspect_err(|error| {
                    error!(
                        "rNVPCe migration metadata commit failed: worker={owner_worker_id:?}, \
                         pages={submitted_pages}, updates={}, error={error:?}",
                        mapping_batch.updates.len()
                    );
                });
            pp::NV_METADATA_REDIRECT_COMMIT
                .record_since(commit_started, mapping_batch.updates.len());
            result
        });
        let runtime = owner_worker_id
            .and_then(|owner| self.rtio_ref().worker_runtimes.get(owner))
            .ok_or_else(|| Error::new(Errno::EUCLEAN))?;
        batch.complete_metadata_for_owner(result.is_ok(), runtime, &self.rtio_ref().durability);
        if result.is_err() {
            pp::NV_QUARANTINED_TARGETS.record_units(submitted_pages);
            self.fail_nv_migration();
        }
        result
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

    fn migration_runs(&self, blocks: impl Iterator<Item = Ext4Bid>) -> Result<Vec<Range<Ext4Bid>>> {
        let mut runs: Vec<Range<Ext4Bid>> = Vec::new();
        for block in blocks {
            if let Some(last) = runs.last_mut()
                && last.end == block
                && self.block_group_index_for_block(last.start)? == self.block_group_index_for_block(block)?
            {
                last.end += 1;
            } else {
                runs.push(block..block + 1);
            }
        }
        Ok(runs)
    }

    fn reserve_nv_entry_target_groups(
        &self,
        entries: &[NvExtentEntryLease],
        partial: &BTreeMap<usize, Vec<Option<Ext4Bid>>>,
    ) -> Result<Vec<AllocationGroupLease>> {
        let mut required = BTreeSet::new();
        let mut needed = 0usize;
        for (index, lease) in entries.iter().enumerate() {
            if let Some(blocks) = partial.get(&index) {
                for block in blocks {
                    if let Some(block) = block {
                        required.insert(self.block_group_index_for_block(*block)?);
                    } else {
                        needed += 1;
                    }
                }
                continue;
            }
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
        let shapes = entries
            .iter()
            .map(|lease| {
                let entry = lease.entry();
                MigrationEntryShape {
                    inode: entry.inode(),
                    logical_start: entry.logical_start(),
                    page_count: entry.page_count(),
                    mapping_free: entry.ssd_mapping_runs().is_empty(),
                }
            })
            .collect::<Vec<_>>();
        for group in mapping_free_migration_groups(&shapes) {
            let grouped_entries = &entries[group.clone()];
            if !shapes[group.start].mapping_free {
                let entry = grouped_entries[0].entry();
                pp::NV_MAPPING_REUSE.record_units(usize::from(entry.page_count()));
                continue;
            }
            let page_counts = grouped_entries
                .iter()
                .map(|lease| lease.entry().page_count())
                .collect::<Vec<_>>();
            let page_count = page_counts.iter().try_fold(0u32, |total, count| {
                total
                    .checked_add(u32::from(*count))
                    .ok_or_else(|| Error::new(Errno::EOVERFLOW))
            })?;
            let ranges = self.reserve_rnvpce_migration_blocks_in_groups(page_count, groups)?;
            pp::NV_MIGRATION_PHYSICAL_RUNS.record_units(ranges.len());
            let partitions = partition_migration_targets(&ranges, &page_counts)?;
            for (lease, partition) in grouped_entries.iter().zip(partitions) {
                lease.entry().publish_ssd_mapping_runs(&partition)?;
            }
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
            if entry.record_snapshot()?.latest_state()?
                == rnvpc::descriptor::NvRedirectLatestState::NvLatestSsdMapped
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
        let allocation_started = pp::now();
        for range in batch.allocation_groups.values() {
            self.persist_rnvpce_allocation_range(range.clone(), true)
                .map_err(|failure| {
                    let error = failure.into_error();
                    error!("rNVPCe target allocation publication failed: {error:?}");
                    error
                })?;
        }
        pp::NV_METADATA_ALLOCATION_PUBLISH
            .record_since(allocation_started, batch.allocation_groups.len());

        let extent_started = pp::now();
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
        let mut installed_runs = 0usize;
        for (inode_number, mappings) in inode_mappings {
            let mappings = coalesce_ssd_mappings(mappings)?;
            installed_runs = installed_runs
                .checked_add(mappings.len())
                .ok_or_else(|| Error::new(Errno::EOVERFLOW))?;
            let ino = u32::try_from(inode_number).map_err(|_| Error::new(Errno::EOVERFLOW))?;
            let inode = self.read_inode(ino)?;
            inode
                .install_rnvpce_ssd_mappings(self, &mappings)
                .inspect_err(|error| {
                    error!("rNVPCe native extent mapping installation failed: {error:?}");
                })?;
        }
        pp::NV_METADATA_EXTENT_INSTALL.record_since(extent_started, installed_runs);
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
            let _unused = self
                .consume_delayed_ssd_space(credits, pages)
                .inspect_err(|error| {
                    let persistent_credits = pool
                        .nv_entries_for_fs(self.rnvpc_fs_id())
                        .iter()
                        .filter_map(|entry| {
                            (entry.record_snapshot().ok()?.latest_state().ok()?
                                == rnvpc::descriptor::NvRedirectLatestState::NvLatestSsdUnallocated)
                                .then(|| {
                                    Ext4::delayed_ssd_credits(u64::from(entry.page_count())).ok()
                                })
                                .flatten()
                        })
                        .fold(0u64, u64::saturating_add);
                    error!(
                        "rNVPCe delayed SSD admission consumption failed: inode={}, \
                         logical_start={}, pages={pages}, credits={credits}, ledger={}, \
                         persistent_credits={persistent_credits}, error={error:?}",
                        update.inode,
                        update.logical_start,
                        self.delayed_ssd_space_reserved()
                    );
                })?;
        }
        Ok(())
    }

    pub(super) fn process_nv_completions(&self) -> Result<usize> {
        if self.rnvpc_extend_enabled() {
            let mut failure = self.rtio_ref().durability.try_advance(self, None).err();
            let mut count = 0usize;
            for worker_id in 0..self.rtio_ref().worker_runtimes.len() {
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
        let _serial = self.rtio_ref().completion_lock.lock();
        // Move the whole backing queue to process context without allocating
        // or releasing object leases while holding its IRQ-safe spinlock.
        let mut drained = VecDeque::new();
        core::mem::swap(&mut *self.rtio_ref().completion_queue.lock(), &mut drained);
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
        self.rtio_ref().in_flight.fetch_sub(count, Ordering::AcqRel);
        self.request_nv_migration();
        match failure {
            Some(error) => Err(error),
            None => Ok(count),
        }
    }

    fn process_rtio_worker_completions(&self, worker_id: usize) -> Result<usize> {
        let runtime = self
            .rtio_ref()
            .worker_runtimes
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
            self.rtio_ref().in_flight.fetch_sub(count, Ordering::AcqRel);
            self.request_nv_migration();
        }
        self.rtio_ref().profile().record_owner_completion(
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
        let pool = self.rtio_ref().pool();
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
        let versions = core::mem::take(&mut *result.batch.checkpoint_versions.lock());
        debug_assert_eq!(entries.len(), versions.len());
        for (index, entry) in entries.into_iter().enumerate() {
            if versions.get(index).and_then(Option::as_ref).is_some_and(
                |(inode, range, version)| inode.checkpoint_range_updated_since(range, *version),
            ) {
                entry.redirty_migration();
            }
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
            self.rtio_ref()
                .reclaim_pending
                .fetch_add(entry_pages, Ordering::AcqRel);
            self.rtio_ref().reclaim_queue.publish(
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
        let pool = self.rtio_ref().pool();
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
            let Some((work_item, pages_count)) = self.rtio_ref().reclaim_queue.claim(worker_id)?
            else {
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
        let pool = self.rtio_ref().pool();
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
            self.rtio_ref()
                .reclaim_pending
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
        while self.rtio_ref().in_flight.load(Ordering::Acquire) != 0
            || self.rtio_ref().reclaim_pending.load(Ordering::Acquire) != 0
        {
            if let Err(error) = self.process_nv_completions() {
                failure = Some(error);
            }
            for worker_id in 0..self.rtio_ref().reclaim_queue.worker_count() {
                if let Err(error) = self.help_nv_reclaim(worker_id, MIGRATION_BATCH_PAGES) {
                    failure = Some(error);
                }
            }
            if self.rnvpc_extend_enabled() {
                crate::thread::Thread::yield_now();
                continue;
            }
            let _ = self.rtio_ref().completion_trigger.wait_until_or_timeout(
                || {
                    ((self.rtio_ref().in_flight.load(Ordering::Acquire) == 0
                        && self.rtio_ref().reclaim_pending.load(Ordering::Acquire) == 0)
                        || !self.rtio_ref().completion_queue.lock().is_empty()
                        || self.rtio_ref().reclaim_queue.total_ready_units() != 0)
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
        let migration = self.rtio_ref().migration_gate.enter_exclusive();
        // Shared workers can leave completed or in-flight batches behind after
        // they release the migration gate.  Drain those batches before the
        // quiesced sync path selects more entries: until completion drops their
        // allocation-group leases, a new batch targeting the same group would
        // fail spuriously with EBUSY.
        self.drain_nv_in_flight()?;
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
        let _pool = self.rtio_ref().pool();
        // After the device flush, exact-generation transitions transfer
        // source of truth back to SSD and release the resident bitmap chunks.
        let _allocation_export = self.rtio_ref().migration_lock.lock();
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
        super::nv_tests::{QueueRecordingDisk, cross_queue_fixture, cross_queue_write},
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
    fn rnvpce_idle_worker_rebalances_when_another_worker_has_queued_work() {
        assert!(should_attempt_migration_rebalance(0, 1));
        assert!(!should_attempt_migration_rebalance(1, 1));
        assert!(!should_attempt_migration_rebalance(0, 0));
    }

    // Catches mapping-free redirects remaining one migration allocation and
    // one BIO each after delayed SSD allocation moved out of the foreground.
    #[ktest]
    fn rnvpce_cross_entry_migration_coalesces_adjacent_redirects() {
        let entries = [
            MigrationEntryShape::mapping_free(11, 0, 1),
            MigrationEntryShape::mapping_free(11, 1, 1),
            MigrationEntryShape::mapping_free(11, 2, 2),
            MigrationEntryShape::mapping_free(12, 0, 1),
        ];

        assert_eq!(mapping_free_migration_groups(&entries), vec![0..3, 3..4]);
    }

    // Catches a single physical allocation being discarded and reallocated
    // per redirect instead of being divided among the claimed entries.
    #[ktest]
    fn rnvpce_cross_entry_migration_partitions_one_ssd_run() {
        assert_eq!(
            partition_migration_targets(&[10_000..10_004], &[1, 1, 2]).unwrap(),
            vec![
                vec![10_000..10_001],
                vec![10_001..10_002],
                vec![10_002..10_004],
            ]
        );
    }

    // Catches BIO construction stopping at redirect boundaries even when the
    // assigned SSD targets are physically adjacent.
    #[ktest]
    fn rnvpce_cross_entry_migration_builds_one_contiguous_bio_span() {
        assert_eq!(
            contiguous_target_spans(&[100, 101, 102, 103], 128).unwrap(),
            vec![0..4]
        );
        assert_eq!(
            contiguous_target_spans(&[100, 101, 200, 201], 128).unwrap(),
            vec![0..2, 2..4]
        );
    }

    // Catches Step 5 reinstalling one native EXT4 mapping per redirect entry
    // after allocation and BIO construction already coalesced the same run.
    #[ktest]
    fn rnvpce_cross_entry_migration_installs_one_contiguous_extent() {
        let mappings = vec![
            RnvpceSsdMapping {
                logical_start: 0,
                ssd_start: 10_000,
                page_count: 1,
            },
            RnvpceSsdMapping {
                logical_start: 1,
                ssd_start: 10_001,
                page_count: 2,
            },
            // A physical discontinuity must remain a separate extent.
            RnvpceSsdMapping {
                logical_start: 3,
                ssd_start: 20_000,
                page_count: 1,
            },
            // A logical discontinuity must also remain separate.
            RnvpceSsdMapping {
                logical_start: 8,
                ssd_start: 20_001,
                page_count: 1,
            },
        ];

        let merged = coalesce_ssd_mappings(mappings).unwrap();
        assert_eq!(merged.len(), 3);
        assert_eq!(
            (
                merged[0].logical_start,
                merged[0].ssd_start,
                merged[0].page_count,
            ),
            (0, 10_000, 3)
        );
        assert_eq!(
            (
                merged[1].logical_start,
                merged[1].ssd_start,
                merged[1].page_count,
            ),
            (3, 20_000, 1)
        );
        assert_eq!(
            (
                merged[2].logical_start,
                merged[2].ssd_start,
                merged[2].page_count,
            ),
            (8, 20_001, 1)
        );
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
            let stats = fs
                .rtio_ref()
                .profile()
                .submission_snapshot(queue_id)
                .unwrap();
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
        let guard = fs.rtio_ref().migration_gate.enter_exclusive();
        assert_eq!(fs.migrate_rnvpce_round_quiesced(&guard, 1).unwrap(), 1);
        drop(guard);
        assert_eq!(*disk.writes.lock(), vec![BioQueueAffinity::Queue(0)]);
        assert_eq!(
            fs.rtio_ref()
                .profile()
                .submission_snapshot(0)
                .unwrap()
                .pages,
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
        fs.rtio_ref().durability.note_submitted_pages(2);
        batch0.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &fs.rtio_ref().worker_runtimes[0],
            &fs.rtio_ref().durability,
        );
        batch1.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &fs.rtio_ref().worker_runtimes[1],
            &fs.rtio_ref().durability,
        );

        let before = disk.disk.flush_count();
        assert_eq!(fs.rtio_ref().durability.try_advance(&fs, None).unwrap(), 2);
        assert_eq!(disk.disk.flush_count() - before, 1);
        assert_eq!(fs.rtio_ref().durability.ready_page_count(), 0);
        assert_eq!(fs.rtio_ref().worker_runtimes[0].durable_result_depth(), 1);
        assert_eq!(fs.rtio_ref().worker_runtimes[1].durable_result_depth(), 1);
        assert_eq!(fs.rtio_ref().worker_runtimes[2].durable_result_depth(), 0);
        assert_eq!(fs.rtio_ref().worker_runtimes[3].durable_result_depth(), 0);

        let late = MigrationBatch::new(1, 1, Vec::new(), Vec::new(), Some(2), false);
        fs.rtio_ref().durability.note_submitted_pages(1);
        late.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &fs.rtio_ref().worker_runtimes[2],
            &fs.rtio_ref().durability,
        );
        assert_eq!(fs.rtio_ref().durability.try_advance(&fs, None).unwrap(), 1);
        assert_eq!(disk.disk.flush_count() - before, 2);
        assert_eq!(fs.rtio_ref().worker_runtimes[2].durable_result_depth(), 1);
    }

    fn publish_test_data_complete_batch(fs: &Ext4, owner: usize, pages: usize) {
        let batch = MigrationBatch::new(1, pages, Vec::new(), Vec::new(), Some(owner), false);
        batch.complete_data_for_owner(
            CompletionJob {
                status: BioStatus::Complete,
                pages: Vec::new(),
            },
            &fs.rtio_ref().worker_runtimes[owner],
            &fs.rtio_ref().durability,
        );
    }

    #[ktest]
    fn rnvpce_durability_coalescing_defers_small_epoch_with_pending_data() {
        let (fs, disk) = cross_queue_fixture(0xf1);
        fs.rtio_ref().durability.note_submitted_pages(2);
        publish_test_data_complete_batch(&fs, 0, 1);

        let before = disk.disk.flush_count();
        assert_eq!(
            fs.rtio_ref()
                .durability
                .try_advance_background(&fs, Some(0))
                .unwrap(),
            0
        );
        assert_eq!(disk.disk.flush_count(), before);
        assert_eq!(fs.rtio_ref().durability.pending_data_page_count(), 1);
        assert_eq!(fs.rtio_ref().durability.ready_page_count(), 1);
        assert_eq!(fs.rtio_ref().worker_runtimes[0].data_complete_depth(), 1);
    }

    #[ktest]
    fn rnvpce_durability_busy_worker_does_not_mistake_no_pending_bio_for_idle() {
        let (fs, disk) = cross_queue_fixture(0xf5);
        fs.rtio_ref().durability.note_submitted_pages(1);
        publish_test_data_complete_batch(&fs, 0, 1);

        let before = disk.disk.flush_count();
        assert_eq!(
            fs.rtio_ref()
                .durability
                .try_advance_background(&fs, Some(0))
                .unwrap(),
            0
        );
        assert_eq!(disk.disk.flush_count(), before);
        assert_eq!(fs.rtio_ref().durability.ready_page_count(), 1);
    }

    #[ktest]
    fn rnvpce_durability_coalescing_flushes_tail_without_pending_data() {
        let (fs, disk) = cross_queue_fixture(0xf2);
        fs.rtio_ref().durability.note_submitted_pages(1);
        publish_test_data_complete_batch(&fs, 0, 1);

        let before = disk.disk.flush_count();
        assert_eq!(
            fs.rtio_ref()
                .durability
                .try_advance_idle(&fs, Some(0), 0)
                .unwrap(),
            1
        );
        assert_eq!(disk.disk.flush_count() - before, 1);
        assert_eq!(fs.rtio_ref().durability.ready_page_count(), 0);
    }

    #[ktest]
    fn rnvpce_durability_coalescing_flushes_full_epoch_with_pending_data() {
        let (fs, disk) = cross_queue_fixture(0xf3);
        fs.rtio_ref()
            .durability
            .note_submitted_pages(MIGRATION_BATCH_PAGES + 1);
        publish_test_data_complete_batch(&fs, 0, MIGRATION_BATCH_PAGES);

        let before = disk.disk.flush_count();
        assert_eq!(
            fs.rtio_ref()
                .durability
                .try_advance_background(&fs, Some(0))
                .unwrap(),
            MIGRATION_BATCH_PAGES
        );
        assert_eq!(disk.disk.flush_count() - before, 1);
        assert_eq!(fs.rtio_ref().durability.pending_data_page_count(), 1);
        assert_eq!(fs.rtio_ref().durability.ready_page_count(), 0);
    }

    #[ktest]
    fn rnvpce_durability_force_advance_ignores_coalescing_threshold() {
        let (fs, disk) = cross_queue_fixture(0xf4);
        fs.rtio_ref().durability.note_submitted_pages(2);
        publish_test_data_complete_batch(&fs, 0, 1);

        let before = disk.disk.flush_count();
        assert_eq!(fs.rtio_ref().durability.try_advance(&fs, None).unwrap(), 1);
        assert_eq!(disk.disk.flush_count() - before, 1);
        assert_eq!(fs.rtio_ref().durability.pending_data_page_count(), 1);
        assert_eq!(fs.rtio_ref().durability.ready_page_count(), 0);
    }

    // Catches sync passing active workers, admitting a late worker while
    // quiescing, failing to drain, or taking a shared permit under exclusivity.
    #[ktest]
    pub(in crate::fs::fs_impls::ext4) fn rnvpce_sync_quiesces_all_queue_bound_workers() {
        let (fs, disk) = cross_queue_fixture(0xe8);
        for ino in 11..13 {
            cross_queue_write(&fs, ino);
        }
        disk.writes.lock().clear();
        disk.pause_writes.store(0b01, Ordering::Release);
        let worker_fs = fs.clone();
        let worker = crate::thread::kernel_thread::ThreadOptions::new(move || {
            assert_eq!(
                worker_fs
                    .migrate_nv_round_on_queue(1, BioQueueAffinity::Queue(0))
                    .unwrap(),
                1
            );
        })
        .spawn();
        wait_for_queue_test(|| disk.entered_writes.load(Ordering::Acquire) == 0b01);
        assert_eq!(fs.rtio_ref().in_flight.load(Ordering::Acquire), 1);
        assert!(fs.rtio_ref().completion_queue.lock().is_empty());
        let sync_done = Arc::new(AtomicBool::new(false));
        disk.pause_flush.store(true, Ordering::Release);
        let sync_fs = fs.clone();
        let sync_done_for_thread = sync_done.clone();
        let sync = crate::thread::kernel_thread::ThreadOptions::new(move || {
            sync_fs.export_nv_for_sync().unwrap();
            sync_done_for_thread.store(true, Ordering::Release);
        })
        .spawn();
        wait_for_queue_test(|| fs.rtio_ref().migration_gate.is_quiescing_for_test());

        let late_state = Arc::new(AtomicUsize::new(0));
        let late_fs = fs.clone();
        let late_state_for_thread = late_state.clone();
        let late_worker = crate::thread::kernel_thread::ThreadOptions::new(move || {
            late_state_for_thread.store(1, Ordering::Release);
            assert_eq!(
                late_fs
                    .migrate_nv_round_on_queue(1, BioQueueAffinity::Queue(1))
                    .unwrap(),
                0
            );
            late_state_for_thread.store(2, Ordering::Release);
        })
        .spawn();
        wait_for_queue_test(|| late_state.load(Ordering::Acquire) == 1);

        disk.released_writes.store(0b01, Ordering::Release);
        disk.waiters.wake_all();
        worker.join();
        wait_for_queue_test(|| disk.entered_flush.load(Ordering::Acquire));
        // Exclusive sync must first drain the batch submitted before it
        // quiesced the workers.  Their allocation-group leases may overlap the
        // remaining dirty page, so submitting that page before this durability
        // point can fail spuriously with EBUSY.
        assert_eq!(fs.rtio_ref().in_flight.load(Ordering::Acquire), 1);
        assert_eq!(fs.rtio_ref().reclaim_pending.load(Ordering::Acquire), 0);
        assert_eq!(fs.rtio_ref().reclaim_queue.total_ready_units(), 0);
        assert!(!sync_done.load(Ordering::Acquire));
        assert_eq!(late_state.load(Ordering::Acquire), 1);
        assert!(fs.rtio_ref().migration_gate.is_quiescing_for_test());
        let writes = disk.writes.lock();
        assert_eq!(writes.len(), 1);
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
            0
        );
        drop(writes);
        disk.pause_flush.store(false, Ordering::Release);
        disk.waiters.wake_all();
        wait_for_queue_test(|| {
            sync_done.load(Ordering::Acquire) && late_state.load(Ordering::Acquire) == 2
        });
        sync.join();
        late_worker.join();
        assert!(!fs.rtio_ref().migration_gate.is_quiescing_for_test());
        assert_eq!(fs.rtio_ref().in_flight.load(Ordering::Acquire), 0);
        assert_eq!(fs.rtio_ref().reclaim_pending.load(Ordering::Acquire), 0);
        assert!(fs.rtio_ref().completion_queue.lock().is_empty());
        assert_eq!(fs.rtio_ref().durability.ready_batch_count(), 0);
        assert_eq!(fs.rtio_ref().durability.pending_data_page_count(), 0);
        assert_eq!(fs.rtio_ref().durability.ready_page_count(), 0);
        for runtime in fs.rtio_ref().worker_runtimes.iter() {
            assert_eq!(runtime.data_complete_depth(), 0);
            assert_eq!(runtime.durable_result_depth(), 0);
        }
        assert_eq!(fs.rtio_ref().reclaim_queue.total_ready_units(), 0);
        assert_eq!(fs.process_nv_completions().unwrap(), 0);
        for worker_id in 0..fs.rtio_ref().reclaim_queue.worker_count() {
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
