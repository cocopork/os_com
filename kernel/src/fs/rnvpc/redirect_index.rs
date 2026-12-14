// SPDX-License-Identifier: MPL-2.0

//! Volatile exact-page redirect and contiguous-page-range indexes for rNVPCe.

use core::{
    ops::{Bound, Range},
    sync::atomic::{AtomicBool, AtomicU8, AtomicU16, AtomicU64, AtomicUsize, Ordering},
};

use ostd::sync::WaitQueue;

use super::{
    descriptor::{NvObjectState, NvRedirectExtentRecord, NvRedirectLatestState},
    index::PageKey,
    metadata::PersistentObjectRef,
};
use crate::prelude::*;

mod ownership;

pub(crate) use ownership::MigrationWorkerLoadSnapshot;
use ownership::{INODE_WORK_IDLE, InodeMigrationState, MigrationWorkerSet};

const REDIRECT_PARTITION_COUNT: usize = 64;
const REDIRECT_PARTITION_PAGES: u64 = 256;
pub(crate) const MAX_DIRTY_MIGRATION_EXTENT_PAGES: usize = 128;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DescriptorHandle {
    pub(crate) reference: PersistentObjectRef,
    pub(crate) logical_version: u64,
    pub(crate) state: NvObjectState,
    pub(crate) ssd_target: u64,
    pub(crate) migration_target: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub(crate) enum NvExtentEntryState {
    Publishing = 1,
    Dirty = 2,
    Extending = 3,
    Migrating = 4,
    IoComplete = 5,
    Clean = 6,
    Reclaiming = 7,
    Reclaimed = 8,
}

impl NvExtentEntryState {
    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Publishing,
            2 => Self::Dirty,
            3 => Self::Extending,
            4 => Self::Migrating,
            5 => Self::IoComplete,
            6 => Self::Clean,
            7 => Self::Reclaiming,
            8 => Self::Reclaimed,
            _ => panic!("invalid NV extent entry state"),
        }
    }
}

pub(crate) struct DirtyNvExtentEntry {
    record: NvRedirectExtentRecord,
    committed_pages: AtomicU16,
    /// Mirrors the durable record after migration installs an SSD mapping.
    /// A redirtied entry must not reserve or consume SSD admission twice.
    latest_state: AtomicU8,
    /// Volatile migration target cache. Persistent SSD identity lives only in
    /// the native EXT4 extent tree.
    ssd_mapping_start: AtomicU64,
    ssd_mapping_runs: SpinLock<Vec<Range<u64>>>,
    state: AtomicU8,
    readers: AtomicUsize,
    writers: AtomicUsize,
    migration_registered: AtomicBool,
    candidate_queued: AtomicBool,
    migration_snapshot_active: AtomicBool,
    migration_redirtied: AtomicBool,
    waiters: WaitQueue,
}

impl DirtyNvExtentEntry {
    pub(crate) fn new(record: NvRedirectExtentRecord) -> Result<Self> {
        Self::new_with_state(record, NvExtentEntryState::Dirty)
    }

    pub(crate) fn new_publishing(record: NvRedirectExtentRecord) -> Result<Self> {
        Self::new_with_state(record, NvExtentEntryState::Publishing)
    }

    fn new_with_state(record: NvRedirectExtentRecord, state: NvExtentEntryState) -> Result<Self> {
        record.validate()?;
        let latest_state = record.latest_state()?;
        if !matches!(
            latest_state,
            NvRedirectLatestState::NvLatestSsdUnallocated
                | NvRedirectLatestState::NvLatestSsdMapped
        ) {
            return_errno_with_message!(Errno::EINVAL, "dirty entry is not NV current");
        }
        Ok(Self {
            committed_pages: AtomicU16::new(record.page_count()),
            latest_state: AtomicU8::new(latest_state as u8),
            ssd_mapping_start: AtomicU64::new(0),
            ssd_mapping_runs: SpinLock::new(Vec::new()),
            record,
            state: AtomicU8::new(state as u8),
            readers: AtomicUsize::new(0),
            writers: AtomicUsize::new(0),
            migration_registered: AtomicBool::new(false),
            candidate_queued: AtomicBool::new(false),
            migration_snapshot_active: AtomicBool::new(false),
            migration_redirtied: AtomicBool::new(false),
            waiters: WaitQueue::new(),
        })
    }

    pub(crate) fn record_snapshot(&self) -> Result<NvRedirectExtentRecord> {
        self.record
            .with_page_count(self.page_count())?
            .with_latest_state(self.latest_state())
    }

    fn latest_state(&self) -> NvRedirectLatestState {
        match self.latest_state.load(Ordering::Acquire) {
            1 => NvRedirectLatestState::NvLatestSsdUnallocated,
            2 => NvRedirectLatestState::NvLatestSsdMapped,
            3 => NvRedirectLatestState::SsdLatestMapped,
            _ => unreachable!("validated redirect entry has a known latest state"),
        }
    }

    /// Advances the runtime view after the matching persistent record is durable.
    pub(crate) fn publish_latest_state(&self, latest_state: NvRedirectLatestState) -> Result<()> {
        let expected = NvRedirectLatestState::NvLatestSsdUnallocated as u8;
        match self.latest_state.compare_exchange(
            expected,
            latest_state as u8,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => Ok(()),
            Err(current) if current == latest_state as u8 => Ok(()),
            Err(_) => return_errno_with_message!(
                Errno::ESTALE,
                "redirect latest state changed before publication"
            ),
        }
    }

    pub(crate) fn state(&self) -> NvExtentEntryState {
        NvExtentEntryState::from_u8(self.state.load(Ordering::Acquire))
    }

    pub(crate) const fn fs_id(&self) -> u64 {
        self.record.fs_id()
    }

    pub(crate) const fn inode(&self) -> u64 {
        self.record.inode()
    }

    pub(crate) const fn logical_start(&self) -> u64 {
        self.record.logical_start()
    }

    pub(crate) fn page_count(&self) -> u16 {
        self.committed_pages.load(Ordering::Acquire)
    }

    pub(crate) fn retain_prefix(&self, expected_pages: u16, retained_pages: u16) -> Result<()> {
        if retained_pages == 0 || retained_pages >= expected_pages {
            return_errno_with_message!(Errno::EINVAL, "invalid NV redirect prefix");
        }
        self.committed_pages
            .compare_exchange(
                expected_pages,
                retained_pages,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .map_err(|_| Error::new(Errno::ESTALE))?;
        Ok(())
    }

    pub(crate) fn logical_range(&self) -> Range<u64> {
        self.logical_start()..self.logical_start() + u64::from(self.page_count())
    }

    pub(crate) fn nv_slot_range(&self) -> Range<u64> {
        let start = self
            .record
            .nv_slot_range()
            .expect("validated dirty entry has a bounded NV range")
            .start;
        start..start + u64::from(self.page_count())
    }

    pub(crate) fn ssd_block_range(&self) -> Range<u64> {
        let start = self.ssd_mapping_start.load(Ordering::Acquire);
        start..start + u64::from(self.page_count())
    }

    pub(crate) fn publish_ssd_mapping_start(&self, start: u64) -> Result<()> {
        if start == 0 {
            return_errno_with_message!(Errno::EINVAL, "zero SSD mapping start");
        }
        match self
            .ssd_mapping_start
            .compare_exchange(0, start, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => {
                *self.ssd_mapping_runs.lock() = vec![start..start + u64::from(self.page_count())];
                Ok(())
            }
            Err(current) if current == start => Ok(()),
            Err(_) => Err(Error::new(Errno::ESTALE)),
        }
    }

    pub(crate) fn publish_ssd_mapping_runs(&self, runs: &[Range<u64>]) -> Result<()> {
        if runs.is_empty()
            || runs.iter().any(Range::is_empty)
            || runs
                .iter()
                .try_fold(0u64, |total, run| total.checked_add(run.end - run.start))
                != Some(u64::from(self.page_count()))
        {
            return_errno_with_message!(Errno::EINVAL, "invalid SSD mapping runs");
        }
        let first = runs[0].start;
        match self
            .ssd_mapping_start
            .compare_exchange(0, first, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => {
                *self.ssd_mapping_runs.lock() = runs.to_vec();
                Ok(())
            }
            Err(current) if current == first && *self.ssd_mapping_runs.lock() == runs => Ok(()),
            Err(_) => Err(Error::new(Errno::ESTALE)),
        }
    }

    pub(crate) fn ssd_mapping_runs(&self) -> Vec<Range<u64>> {
        self.ssd_mapping_runs.lock().clone()
    }

    pub(crate) fn extend_ssd_mapping_tail(
        &self,
        expected_pages: u16,
        first_target: u64,
        added_pages: u16,
    ) -> Result<bool> {
        if added_pages == 0 || self.page_count() != expected_pages {
            return_errno_with_message!(Errno::EINVAL, "invalid SSD mapping extension");
        }
        let mapping_start = self.ssd_mapping_start.load(Ordering::Acquire);
        if mapping_start == 0 {
            if first_target != 0 || !self.ssd_mapping_runs.lock().is_empty() {
                return_errno_with_message!(Errno::ESTALE, "unexpected SSD mapping extension");
            }
            return Ok(false);
        }
        if first_target == 0 {
            return_errno_with_message!(Errno::ESTALE, "missing SSD mapping extension");
        }
        let mut runs = self.ssd_mapping_runs.lock();
        let mapped_pages = runs.iter().try_fold(0u64, |total, run| {
            total
                .checked_add(run.end - run.start)
                .ok_or_else(|| Error::new(Errno::EOVERFLOW))
        })?;
        let last = runs.last_mut().ok_or_else(|| Error::new(Errno::ESTALE))?;
        if mapped_pages != u64::from(expected_pages) || last.end != first_target {
            return_errno_with_message!(Errno::ESTALE, "SSD mapping tail changed");
        }
        last.end = last
            .end
            .checked_add(u64::from(added_pages))
            .ok_or_else(|| Error::new(Errno::EOVERFLOW))?;
        Ok(true)
    }

    pub(crate) fn shrink_ssd_mapping_tail(&self, added_pages: u16) {
        let mut runs = self.ssd_mapping_runs.lock();
        let Some(last) = runs.last_mut() else {
            return;
        };
        last.end = last.end.saturating_sub(u64::from(added_pages));
    }

    pub(crate) fn ssd_target_at(&self, mut page_offset: usize) -> Result<u64> {
        for run in self.ssd_mapping_runs.lock().iter() {
            let pages =
                usize::try_from(run.end - run.start).map_err(|_| Error::new(Errno::EOVERFLOW))?;
            if page_offset < pages {
                return run
                    .start
                    .checked_add(page_offset as u64)
                    .ok_or_else(|| Error::new(Errno::EOVERFLOW));
            }
            page_offset -= pages;
        }
        return_errno_with_message!(Errno::ENOENT, "SSD mapping is not materialized")
    }

    fn transition(&self, from: NvExtentEntryState, to: NvExtentEntryState) -> Result<()> {
        self.state
            .compare_exchange(from as u8, to as u8, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| Error::new(Errno::ESTALE))?;
        self.waiters.wake_all();
        Ok(())
    }

    fn begin_migration(&self) -> Result<()> {
        self.transition(NvExtentEntryState::Dirty, NvExtentEntryState::Migrating)?;
        self.migration_redirtied.store(false, Ordering::Release);
        self.migration_snapshot_active
            .store(true, Ordering::Release);
        Ok(())
    }

    pub(crate) fn release_migration_io_pin(&self) -> Result<()> {
        self.transition(NvExtentEntryState::Migrating, NvExtentEntryState::Dirty)
    }

    fn activate_publication(&self) {
        self.state
            .compare_exchange(
                NvExtentEntryState::Publishing as u8,
                NvExtentEntryState::Dirty as u8,
                Ordering::Release,
                Ordering::Relaxed,
            )
            .expect("a prepared NV extent entry is activated exactly once");
        self.waiters.wake_all();
    }

    pub(crate) fn try_read(self: &Arc<Self>) -> Result<NvExtentReadGuard> {
        loop {
            let state = self.state();
            if !matches!(
                state,
                NvExtentEntryState::Dirty
                    | NvExtentEntryState::Extending
                    | NvExtentEntryState::Migrating
                    | NvExtentEntryState::IoComplete
                    | NvExtentEntryState::Clean
            ) {
                return_errno_with_message!(Errno::ESTALE, "NV extent entry is reclaiming");
            }
            self.readers.fetch_add(1, Ordering::AcqRel);
            if matches!(
                self.state(),
                NvExtentEntryState::Dirty
                    | NvExtentEntryState::Extending
                    | NvExtentEntryState::Migrating
                    | NvExtentEntryState::IoComplete
                    | NvExtentEntryState::Clean
            ) {
                return Ok(NvExtentReadGuard {
                    entry: self.clone(),
                });
            }
            if self.readers.fetch_sub(1, Ordering::AcqRel) == 1 {
                self.waiters.wake_all();
            }
        }
    }

    pub(crate) fn try_write(self: &Arc<Self>) -> Result<NvExtentWriteGuard> {
        if self.state() != NvExtentEntryState::Dirty {
            return_errno_with_message!(Errno::EBUSY, "NV extent entry is migrating");
        }
        self.writers.fetch_add(1, Ordering::AcqRel);
        if self.state() == NvExtentEntryState::Dirty {
            if self.migration_snapshot_active.load(Ordering::Acquire) {
                self.migration_redirtied.store(true, Ordering::Release);
            }
            return Ok(NvExtentWriteGuard {
                entry: self.clone(),
            });
        }
        if self.writers.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.waiters.wake_all();
        }
        return_errno_with_message!(Errno::EBUSY, "NV extent entry is migrating")
    }

    pub(crate) fn wait_for_state_change(&self, observed: NvExtentEntryState) -> Result<()> {
        if observed == NvExtentEntryState::Reclaimed {
            return Ok(());
        }
        self.waiters
            .pause_until(|| (self.state() != observed).then_some(()))
    }

    pub(crate) fn begin_extension(
        self: &Arc<Self>,
        expected_pages: u16,
        committed_pages: u16,
    ) -> Result<NvExtentEntryExtension> {
        if self.page_count() != expected_pages
            || committed_pages <= expected_pages
            || usize::from(committed_pages) > MAX_DIRTY_MIGRATION_EXTENT_PAGES
        {
            return_errno_with_message!(Errno::EINVAL, "invalid NV extent extension");
        }
        if self.migration_snapshot_active.load(Ordering::Acquire) {
            return_errno_with_message!(
                Errno::EBUSY,
                "NV extent has an in-flight migration snapshot"
            );
        }
        self.transition(NvExtentEntryState::Dirty, NvExtentEntryState::Extending)
            .map_err(|_| Error::new(Errno::EBUSY))?;
        self.wait_for_writers();
        Ok(NvExtentEntryExtension {
            entry: self.clone(),
            expected_pages,
            committed_pages,
            committed: false,
        })
    }

    fn wait_for_writers(&self) {
        let _ = self
            .waiters
            .wait_until(|| (self.writers.load(Ordering::Acquire) == 0).then_some(()));
    }

    fn begin_reclaim_and_wait_for_readers(&self) -> Result<()> {
        self.transition(NvExtentEntryState::Clean, NvExtentEntryState::Reclaiming)?;
        let _ = self
            .waiters
            .wait_until(|| (self.readers.load(Ordering::Acquire) == 0).then_some(()));
        Ok(())
    }

    fn publish_clean(&self) -> Result<()> {
        self.transition(NvExtentEntryState::IoComplete, NvExtentEntryState::Clean)
    }

    fn finish_reclaim(&self) -> Result<()> {
        self.transition(
            NvExtentEntryState::Reclaiming,
            NvExtentEntryState::Reclaimed,
        )
    }
}

pub(crate) struct NvExtentEntryExtension {
    entry: Arc<DirtyNvExtentEntry>,
    expected_pages: u16,
    committed_pages: u16,
    committed: bool,
}

impl NvExtentEntryExtension {
    pub(crate) fn entry(&self) -> &Arc<DirtyNvExtentEntry> {
        &self.entry
    }

    pub(crate) const fn expected_pages(&self) -> u16 {
        self.expected_pages
    }

    pub(crate) const fn committed_pages(&self) -> u16 {
        self.committed_pages
    }

    fn publish_page_count(&self) {
        self.entry
            .committed_pages
            .store(self.committed_pages, Ordering::Release);
    }

    fn commit(mut self) {
        self.publish_page_count();
        self.entry
            .transition(NvExtentEntryState::Extending, NvExtentEntryState::Dirty)
            .expect("exclusive NV extent extension state changed");
        self.committed = true;
    }

    fn abort(mut self) {
        self.entry
            .transition(NvExtentEntryState::Extending, NvExtentEntryState::Dirty)
            .expect("exclusive NV extent extension state changed");
        self.committed = true;
    }
}

impl Drop for NvExtentEntryExtension {
    fn drop(&mut self) {
        if !self.committed {
            let _ = self
                .entry
                .transition(NvExtentEntryState::Extending, NvExtentEntryState::Dirty);
        }
    }
}

pub(crate) struct NvExtentReadGuard {
    entry: Arc<DirtyNvExtentEntry>,
}

impl NvExtentReadGuard {
    pub(crate) fn entry(&self) -> &Arc<DirtyNvExtentEntry> {
        &self.entry
    }

    pub(crate) fn nv_slot(&self, logical_page: u64) -> Result<u64> {
        let offset = logical_page
            .checked_sub(self.entry.logical_start())
            .filter(|offset| *offset < u64::from(self.entry.page_count()))
            .ok_or_else(|| Error::new(Errno::EINVAL))?;
        self.entry
            .nv_slot_range()
            .start
            .checked_add(offset)
            .ok_or_else(|| Error::new(Errno::EOVERFLOW))
    }
}

impl Drop for NvExtentReadGuard {
    fn drop(&mut self) {
        if self.entry.readers.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.entry.waiters.wake_all();
        }
    }
}

pub(crate) struct NvExtentWriteGuard {
    entry: Arc<DirtyNvExtentEntry>,
}

impl NvExtentWriteGuard {
    pub(crate) fn entry(&self) -> &Arc<DirtyNvExtentEntry> {
        &self.entry
    }
}

impl Drop for NvExtentWriteGuard {
    fn drop(&mut self) {
        if self.entry.writers.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.entry.waiters.wake_all();
        }
    }
}

pub(crate) struct NvExtentEntryLease {
    entry: Arc<DirtyNvExtentEntry>,
    ownership: Option<Arc<OwnershipClaim>>,
}

struct OwnershipClaim {
    inode_map: Arc<InodeRedirectMap>,
    workers: Arc<MigrationWorkerSet>,
    worker_id: usize,
    pages: usize,
    phase: AtomicU8,
}

const OWNERSHIP_CLAIMED: u8 = 0;
const OWNERSHIP_COMPLETED: u8 = 1;
const OWNERSHIP_REMOVED: u8 = 2;

impl NvExtentEntryLease {
    pub(crate) fn entry(&self) -> &Arc<DirtyNvExtentEntry> {
        &self.entry
    }

    /// Conservatively retry this exact leased image after a newer operation.
    pub(crate) fn redirty_migration(&self) {
        self.entry.migration_redirtied.store(true, Ordering::Release);
    }

    pub(crate) fn wait_for_writers(&self) {
        self.entry.wait_for_writers();
    }

    pub(crate) fn begin_reclaim_and_wait_for_readers(&self) -> Result<()> {
        self.entry.begin_reclaim_and_wait_for_readers()
    }

    pub(crate) fn publish_clean(&self) -> Result<()> {
        self.entry.publish_clean()
    }

    pub(crate) fn finish_reclaim(&self) -> Result<()> {
        self.entry.finish_reclaim()
    }
}

impl Drop for NvExtentEntryLease {
    fn drop(&mut self) {
        let returned = self.entry.state.compare_exchange(
            NvExtentEntryState::Migrating as u8,
            NvExtentEntryState::Dirty as u8,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        let aborted = returned.is_ok()
            || (self.entry.state() == NvExtentEntryState::Dirty
                && self
                    .entry
                    .migration_snapshot_active
                    .swap(false, Ordering::AcqRel));
        if aborted {
            self.entry
                .migration_snapshot_active
                .store(false, Ordering::Release);
        }
        if aborted
            && let Some(ownership) = &self.ownership
            && ownership
                .phase
                .compare_exchange(
                    OWNERSHIP_CLAIMED,
                    OWNERSHIP_REMOVED,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                )
                .is_ok()
        {
            ownership.workers.return_claim(
                &ownership.inode_map,
                &self.entry,
                ownership.worker_id,
                ownership.pages,
            );
        }
        self.entry.waiters.wake_all();
    }
}

#[cfg(ktest)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RedirectRange {
    pub(crate) fs_id: u64,
    pub(crate) inode: u64,
    pub(crate) logical_start: u64,
    pub(crate) pages: Vec<DescriptorHandle>,
    pub(crate) epoch: u64,
    partition: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DirtyMigrationExtent {
    fs_id: u64,
    inode: u64,
    logical_start: u64,
    pages: Vec<DescriptorHandle>,
    partition: usize,
}

impl DirtyMigrationExtent {
    pub(crate) fn try_new(
        partition: usize,
        entries: Vec<(PageKey, DescriptorHandle)>,
    ) -> Result<Self> {
        let Some((first_key, first_handle)) = entries.first().copied() else {
            return_errno_with_message!(Errno::EINVAL, "empty dirty migration extent");
        };
        if entries.len() > MAX_DIRTY_MIGRATION_EXTENT_PAGES {
            return_errno_with_message!(Errno::E2BIG, "dirty migration extent is too large");
        }
        if first_handle.state != NvObjectState::NvDirty
            || redirect_partition_index(first_key) != partition
        {
            return_errno_with_message!(Errno::EINVAL, "invalid dirty migration extent head");
        }
        for pair in entries.windows(2) {
            if !dirty_entries_are_contiguous(pair[0], pair[1])
                || redirect_partition_index(pair[1].0) != partition
            {
                return_errno_with_message!(
                    Errno::EINVAL,
                    "dirty migration extent is not contiguous"
                );
            }
        }
        Ok(Self {
            fs_id: first_key.fs_id,
            inode: first_key.inode,
            logical_start: first_key.page_index,
            pages: entries.into_iter().map(|(_, handle)| handle).collect(),
            partition,
        })
    }

    pub(crate) fn logical_start(&self) -> u64 {
        self.logical_start
    }

    pub(crate) fn fs_id(&self) -> u64 {
        self.fs_id
    }

    pub(crate) fn inode(&self) -> u64 {
        self.inode
    }

    pub(crate) fn len(&self) -> usize {
        self.pages.len()
    }

    pub(crate) fn nv_base_slot(&self) -> u64 {
        self.pages[0]
            .reference
            .slot()
            .expect("a dirty redirect has an NVPage slot")
    }

    pub(crate) fn pages(&self) -> &[DescriptorHandle] {
        &self.pages
    }

    fn start_key(&self) -> PageKey {
        PageKey::new(self.fs_id, self.inode, self.logical_start)
    }

    fn contains(&self, key: PageKey) -> bool {
        self.fs_id == key.fs_id
            && self.inode == key.inode
            && key.page_index >= self.logical_start
            && key.page_index < self.logical_start + self.pages.len() as u64
    }
}

#[derive(Clone, Debug)]
struct IndexedDirtyExtent {
    extent: DirtyMigrationExtent,
    generation: u64,
}

#[derive(Clone, Debug)]
pub(crate) struct MigrationExtentLease {
    extent: DirtyMigrationExtent,
    generation: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct MigrationConflict {
    pub(crate) logical_start: u64,
    pub(crate) logical_end: u64,
    pub(crate) generation: u64,
}

impl MigrationExtentLease {
    pub(crate) fn extent(&self) -> &DirtyMigrationExtent {
        &self.extent
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }
}

fn dirty_entries_are_contiguous(
    previous: (PageKey, DescriptorHandle),
    next: (PageKey, DescriptorHandle),
) -> bool {
    previous.0.fs_id == next.0.fs_id
        && previous.0.inode == next.0.inode
        && previous.0.page_index.checked_add(1) == Some(next.0.page_index)
        && previous
            .1
            .reference
            .slot()
            .and_then(|slot| slot.checked_add(1))
            == next.1.reference.slot()
        && previous.1.state == NvObjectState::NvDirty
        && next.1.state == NvObjectState::NvDirty
        && previous.1.migration_target == next.1.migration_target
        && ((previous.1.ssd_target == 0 && next.1.ssd_target == 0)
            || previous
                .1
                .ssd_target
                .checked_add(1)
                .is_some_and(|target| target == next.1.ssd_target))
}

fn build_dirty_migration_extents(
    entries: Vec<(PageKey, DescriptorHandle)>,
) -> Result<Vec<DirtyMigrationExtent>> {
    let mut extents = Vec::new();
    let mut current = Vec::new();
    for entry in entries {
        let can_append = current.last().copied().is_some_and(|previous| {
            current.len() < MAX_DIRTY_MIGRATION_EXTENT_PAGES
                && dirty_entries_are_contiguous(previous, entry)
                && redirect_partition_index(previous.0) == redirect_partition_index(entry.0)
        });
        if !current.is_empty() && !can_append {
            let partition = redirect_partition_index(current[0].0);
            extents.push(DirtyMigrationExtent::try_new(
                partition,
                core::mem::take(&mut current),
            )?);
        }
        current.push(entry);
    }
    if !current.is_empty() {
        let partition = redirect_partition_index(current[0].0);
        extents.push(DirtyMigrationExtent::try_new(partition, current)?);
    }
    Ok(extents)
}

fn redirect_partition_index(key: PageKey) -> usize {
    let owner = key
        .fs_id
        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
        .rotate_left(17)
        ^ key.inode.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    (owner.wrapping_add(key.page_index / REDIRECT_PARTITION_PAGES)
        % REDIRECT_PARTITION_COUNT as u64) as usize
}

fn inode_redirect_partition_index(fs_id: u64, inode: u64) -> usize {
    let owner = fs_id.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(17)
        ^ inode.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    (owner % REDIRECT_PARTITION_COUNT as u64) as usize
}

#[derive(Debug)]
pub(crate) struct PendingRedirectBatch {
    reservations: Vec<(PageKey, u64)>,
}

impl PendingRedirectBatch {
    pub(crate) fn logical_version(&self, key: PageKey) -> Option<u64> {
        self.reservations
            .iter()
            .find_map(|(reserved, version)| (*reserved == key).then_some(*version))
    }
}

#[derive(Default)]
struct RedirectPartition {
    committed: BTreeMap<PageKey, DescriptorHandle>,
    pending: BTreeMap<PageKey, BTreeSet<u64>>,
    dirty: BTreeSet<PageKey>,
    ready_pages: VecDeque<PageKey>,
    ready_set: BTreeSet<PageKey>,
    claimed_extents: BTreeMap<PageKey, IndexedDirtyExtent>,
    next_extent_generation: u64,
    epoch: u64,
}

struct InodeRedirectMap {
    fs_id: u64,
    entries: SpinLock<BTreeMap<u64, Arc<DirtyNvExtentEntry>>>,
    dirty_entries: SpinLock<BTreeMap<u64, Arc<DirtyNvExtentEntry>>>,
    migration_workers: SpinLock<Option<Arc<MigrationWorkerSet>>>,
    migration: SpinLock<InodeMigrationState>,
    migration_owner: AtomicUsize,
    queued_dirty_pages: AtomicUsize,
    work_state: AtomicU8,
    #[cfg(ktest)]
    migration_lock_acquisitions: AtomicUsize,
    #[cfg(ktest)]
    candidate_entry_visits: AtomicUsize,
}

impl InodeRedirectMap {
    fn new(fs_id: u64) -> Self {
        Self {
            fs_id,
            entries: SpinLock::new(BTreeMap::new()),
            dirty_entries: SpinLock::new(BTreeMap::new()),
            migration_workers: SpinLock::new(None),
            migration: SpinLock::new(InodeMigrationState::default()),
            migration_owner: AtomicUsize::new(usize::MAX),
            queued_dirty_pages: AtomicUsize::new(0),
            work_state: AtomicU8::new(INODE_WORK_IDLE),
            #[cfg(ktest)]
            migration_lock_acquisitions: AtomicUsize::new(0),
            #[cfg(ktest)]
            candidate_entry_visits: AtomicUsize::new(0),
        }
    }

    fn enqueue_dirty_entry(&self, entry: &Arc<DirtyNvExtentEntry>) {
        if entry
            .candidate_queued
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            self.dirty_entries
                .lock()
                .insert(entry.logical_start(), entry.clone());
        }
    }

    fn pop_dirty_entry(&self) -> Option<Arc<DirtyNvExtentEntry>> {
        let mut dirty_entries = self.dirty_entries.lock();
        let (_, entry) = dirty_entries.pop_first()?;
        entry.candidate_queued.store(false, Ordering::Release);
        Some(entry)
    }

    fn has_dirty_entries(&self) -> bool {
        !self.dirty_entries.lock().is_empty()
    }
}

pub(crate) struct RedirectDirectory {
    partitions: Box<[SpinLock<RedirectPartition>]>,
    inode_maps: Box<[SpinLock<BTreeMap<(u64, u64), Arc<InodeRedirectMap>>>]>,
    migration_workers: SpinLock<BTreeMap<u64, Arc<MigrationWorkerSet>>>,
    next_candidate_partition: AtomicUsize,
    candidate_extent_visits: AtomicUsize,
    #[cfg(ktest)]
    overlap_lookups: AtomicUsize,
    #[cfg(ktest)]
    dirty_extent_rebuilds: AtomicUsize,
    #[cfg(ktest)]
    migration_worker_table_lookups: AtomicUsize,
}

impl RedirectDirectory {
    pub(crate) fn new() -> Result<Self> {
        let mut partitions = Vec::new();
        partitions
            .try_reserve_exact(REDIRECT_PARTITION_COUNT)
            .map_err(|_| Error::new(Errno::ENOMEM))?;
        for _ in 0..REDIRECT_PARTITION_COUNT {
            partitions.push(SpinLock::new(RedirectPartition::default()));
        }
        let mut inode_maps = Vec::new();
        inode_maps
            .try_reserve_exact(REDIRECT_PARTITION_COUNT)
            .map_err(|_| Error::new(Errno::ENOMEM))?;
        for _ in 0..REDIRECT_PARTITION_COUNT {
            inode_maps.push(SpinLock::new(BTreeMap::new()));
        }
        Ok(Self {
            partitions: partitions.into_boxed_slice(),
            inode_maps: inode_maps.into_boxed_slice(),
            migration_workers: SpinLock::new(BTreeMap::new()),
            next_candidate_partition: AtomicUsize::new(0),
            candidate_extent_visits: AtomicUsize::new(0),
            #[cfg(ktest)]
            overlap_lookups: AtomicUsize::new(0),
            #[cfg(ktest)]
            dirty_extent_rebuilds: AtomicUsize::new(0),
            #[cfg(ktest)]
            migration_worker_table_lookups: AtomicUsize::new(0),
        })
    }

    pub(crate) fn lookup(&self, key: PageKey) -> Option<DescriptorHandle> {
        self.partitions[self.partition_index(key)]
            .lock()
            .committed
            .get(&key)
            .copied()
    }

    pub(crate) fn publish_dirty_entry(&self, entry: Arc<DirtyNvExtentEntry>) -> Result<()> {
        self.publish_one_entry(entry, NvExtentEntryState::Dirty)
    }

    pub(crate) fn finish_entry_extension(&self, extension: NvExtentEntryExtension) -> Result<()> {
        let entry = extension.entry().clone();
        let inode_map = self
            .inode_map(entry.fs_id(), entry.inode(), false)?
            .ok_or_else(|| Error::new(Errno::ESTALE))?;
        let entries = inode_map.entries.lock();
        if !entries
            .get(&entry.logical_start())
            .is_some_and(|mapped| Arc::ptr_eq(mapped, &entry))
        {
            return_errno_with_message!(Errno::ESTALE, "extended NV entry disappeared");
        }
        let new_end = entry
            .logical_start()
            .checked_add(u64::from(extension.committed_pages()))
            .ok_or_else(|| Error::new(Errno::EOVERFLOW))?;
        if entries
            .range((Bound::Excluded(entry.logical_start()), Bound::Unbounded))
            .next()
            .is_some_and(|(start, _)| *start < new_end)
        {
            return_errno_with_message!(Errno::EBUSY, "extended NV entry overlaps successor");
        }
        let added = usize::from(extension.committed_pages() - extension.expected_pages());
        extension.publish_page_count();
        let workers = entry
            .migration_registered
            .load(Ordering::Acquire)
            .then(|| self.migration_worker_set_for_inode(&inode_map))
            .flatten();
        if let Some(workers) = &workers {
            workers.account_dirty_extension(&inode_map, added);
        }
        extension.commit();
        if let Some(workers) = workers {
            inode_map.enqueue_dirty_entry(&entry);
            workers.ensure_dirty_ready(&inode_map);
        }
        drop(entries);
        Ok(())
    }

    pub(crate) fn abort_entry_extension(&self, extension: NvExtentEntryExtension, requeue: bool) {
        let entry = extension.entry().clone();
        extension.abort();
        if !requeue || !entry.migration_registered.load(Ordering::Acquire) {
            return;
        }
        let Ok(Some(inode_map)) = self.inode_map(entry.fs_id(), entry.inode(), false) else {
            return;
        };
        if let Some(workers) = self.migration_worker_set_for_inode(&inode_map) {
            inode_map.enqueue_dirty_entry(&entry);
            workers.ensure_dirty_ready(&inode_map);
        }
    }

    pub(crate) fn publish_entries(&self, new_entries: &[Arc<DirtyNvExtentEntry>]) -> Result<()> {
        self.prepare_entries(new_entries)?;
        self.activate_prepared_entries_atomically(new_entries)
    }

    pub(crate) fn prepare_entries(&self, new_entries: &[Arc<DirtyNvExtentEntry>]) -> Result<()> {
        for entry in new_entries {
            if entry.state() != NvExtentEntryState::Publishing {
                return_errno_with_message!(Errno::EINVAL, "NV extent entry is not publishing");
            }
        }
        let mut ordered = new_entries.iter().collect::<Vec<_>>();
        ordered.sort_unstable_by_key(|entry| (entry.fs_id(), entry.inode(), entry.logical_start()));
        for pair in ordered.windows(2) {
            if (pair[0].fs_id(), pair[0].inode()) == (pair[1].fs_id(), pair[1].inode())
                && pair[0].logical_range().end > pair[1].logical_start()
            {
                return_errno_with_message!(Errno::EBUSY, "NV extent publication overlaps itself");
            }
        }
        let mut inserted = Vec::new();
        inserted
            .try_reserve_exact(ordered.len())
            .map_err(|_| Error::new(Errno::ENOMEM))?;
        for entry in ordered {
            if let Err(error) =
                self.publish_one_entry(entry.clone(), NvExtentEntryState::Publishing)
            {
                for published in inserted.iter().rev() {
                    let _ = self.remove_entry(published);
                }
                return Err(error);
            }
            inserted.push(entry.clone());
        }
        Ok(())
    }

    pub(crate) fn activate_prepared_entries_atomically(
        &self,
        entries: &[Arc<DirtyNvExtentEntry>],
    ) -> Result<()> {
        for entry in entries {
            let inode_map = self
                .inode_map(entry.fs_id(), entry.inode(), false)?
                .ok_or_else(|| Error::new(Errno::ESTALE))?;
            let mapped_entries = inode_map.entries.lock();
            if !mapped_entries
                .get(&entry.logical_start())
                .is_some_and(|mapped| Arc::ptr_eq(mapped, entry))
            {
                return_errno_with_message!(Errno::ESTALE, "prepared NV extent entry disappeared");
            }
            entry.activate_publication();
            self.schedule_dirty_entry_in_map(entry, &inode_map);
        }
        Ok(())
    }

    pub(crate) fn discard_prepared_entries(
        &self,
        entries: &[Arc<DirtyNvExtentEntry>],
    ) -> Result<()> {
        for entry in entries.iter().rev() {
            self.remove_entry(entry)?;
        }
        Ok(())
    }

    fn publish_one_entry(
        &self,
        entry: Arc<DirtyNvExtentEntry>,
        expected_state: NvExtentEntryState,
    ) -> Result<()> {
        if entry.state() != expected_state {
            return_errno_with_message!(Errno::EINVAL, "NV extent entry state changed");
        }
        let inode_map = self
            .inode_map(entry.fs_id(), entry.inode(), true)?
            .expect("requested creation returns an inode redirect map");
        let mut entries = inode_map.entries.lock();
        let range = entry.logical_range();
        if Self::entries_overlap(&entries, range.clone()) {
            return_errno_with_message!(Errno::EBUSY, "NV extent entry overlaps an existing entry");
        }
        entries.insert(range.start, entry.clone());
        if expected_state == NvExtentEntryState::Dirty {
            self.schedule_dirty_entry_in_map(&entry, &inode_map);
        }
        Ok(())
    }

    fn schedule_dirty_entry_in_map(
        &self,
        entry: &Arc<DirtyNvExtentEntry>,
        inode_map: &Arc<InodeRedirectMap>,
    ) {
        let Some(workers) = self.migration_worker_set_for_inode(inode_map) else {
            return;
        };
        if entry
            .migration_registered
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }
        workers.publish_dirty(inode_map, entry, usize::from(entry.page_count()));
    }

    pub(crate) fn configure_migration_workers(&self, fs_id: u64, workers: usize) -> Result<()> {
        let mut configured = self.migration_workers.lock();
        if let Some(current) = configured.get(&fs_id) {
            if current.worker_count() == workers {
                return Ok(());
            }
            if !current.is_idle() {
                return_errno_with_message!(Errno::EBUSY, "migration workers are active");
            }
        }
        let workers = Arc::new(MigrationWorkerSet::new(workers)?);
        configured.insert(fs_id, workers.clone());
        drop(configured);
        let inode_maps = self
            .inode_maps
            .iter()
            .flat_map(|partition| {
                partition
                    .lock()
                    .iter()
                    .filter_map(|(&(owner_fs_id, _), map)| {
                        (owner_fs_id == fs_id).then(|| map.clone())
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        for inode_map in inode_maps {
            *inode_map.migration_workers.lock() = Some(workers.clone());
            let entries = inode_map
                .entries
                .lock()
                .values()
                .cloned()
                .collect::<Vec<_>>();
            for entry in entries {
                if entry.state() == NvExtentEntryState::Dirty
                    && entry
                        .migration_registered
                        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                        .is_ok()
                {
                    workers.publish_dirty(&inode_map, &entry, usize::from(entry.page_count()));
                }
            }
        }
        Ok(())
    }

    fn migration_worker_set(&self, fs_id: u64) -> Option<Arc<MigrationWorkerSet>> {
        #[cfg(ktest)]
        self.migration_worker_table_lookups
            .fetch_add(1, Ordering::Relaxed);
        self.migration_workers.lock().get(&fs_id).cloned()
    }

    fn migration_worker_set_for_inode(
        &self,
        inode_map: &InodeRedirectMap,
    ) -> Option<Arc<MigrationWorkerSet>> {
        if let Some(workers) = inode_map.migration_workers.lock().clone() {
            return Some(workers);
        }
        let workers = self.migration_worker_set(inode_map.fs_id)?;
        let mut cached = inode_map.migration_workers.lock();
        Some(cached.get_or_insert_with(|| workers.clone()).clone())
    }

    #[cfg(ktest)]
    fn migration_worker_table_lookups_for_test(&self) -> usize {
        self.migration_worker_table_lookups.load(Ordering::Relaxed)
    }

    pub(crate) fn owner_worker(&self, fs_id: u64, inode: u64) -> Option<usize> {
        let inode_map = self.inode_map(fs_id, inode, false).ok().flatten()?;
        let owner = inode_map.migration_owner.load(Ordering::Acquire);
        (owner != usize::MAX).then_some(owner)
    }

    pub(crate) fn migration_worker_load_snapshot(
        &self,
        fs_id: u64,
        worker_id: usize,
    ) -> Option<MigrationWorkerLoadSnapshot> {
        self.migration_worker_set(fs_id)?.snapshot(worker_id)
    }

    pub(crate) fn rebalance_migration_inode(&self, fs_id: u64, helper_id: usize) -> Result<bool> {
        self.migration_worker_set(fs_id)
            .ok_or_else(|| Error::new(Errno::EINVAL))?
            .rebalance_queued_inode(helper_id)
    }

    pub(crate) fn migration_queued_dirty_pages(&self, fs_id: u64) -> Option<usize> {
        self.migration_worker_set(fs_id)
            .map(|workers| workers.queued_dirty_pages())
    }

    pub(crate) fn migration_worker_count(&self, fs_id: u64) -> Option<usize> {
        self.migration_worker_set(fs_id)
            .map(|workers| workers.worker_count())
    }

    #[cfg(ktest)]
    pub(crate) fn migration_lock_acquisitions_for_test(&self, fs_id: u64, inode: u64) -> usize {
        self.inode_map(fs_id, inode, false)
            .ok()
            .flatten()
            .map_or(0, |map| {
                map.migration_lock_acquisitions.load(Ordering::Acquire)
            })
    }

    #[cfg(ktest)]
    fn candidate_entry_visits_for_test(&self, fs_id: u64, inode: u64) -> usize {
        self.inode_map(fs_id, inode, false)
            .ok()
            .flatten()
            .map_or(0, |map| map.candidate_entry_visits.load(Ordering::Acquire))
    }

    pub(crate) fn lookup_dirty_entry(&self, key: PageKey) -> Option<Arc<DirtyNvExtentEntry>> {
        self.lookup_page(key)
    }

    pub(crate) fn lookup_page(&self, key: PageKey) -> Option<Arc<DirtyNvExtentEntry>> {
        let inode_map = self.inode_map(key.fs_id, key.inode, false).ok().flatten()?;
        let entries = inode_map.entries.lock();
        let (_, entry) = entries.range(..=key.page_index).next_back()?;
        entry
            .logical_range()
            .contains(&key.page_index)
            .then(|| entry.clone())
            .filter(|entry| {
                !matches!(
                    entry.state(),
                    NvExtentEntryState::Publishing | NvExtentEntryState::Reclaimed
                )
            })
    }

    pub(crate) fn lookup_overlaps(
        &self,
        fs_id: u64,
        inode: u64,
        range: Range<u64>,
    ) -> Result<Vec<Arc<DirtyNvExtentEntry>>> {
        if range.start >= range.end {
            return_errno_with_message!(Errno::EINVAL, "empty redirect lookup range");
        }
        #[cfg(ktest)]
        self.overlap_lookups.fetch_add(1, Ordering::Relaxed);
        let Some(inode_map) = self.inode_map(fs_id, inode, false)? else {
            return Ok(Vec::new());
        };
        let entries = inode_map.entries.lock();
        let mut overlaps = Vec::new();
        if let Some((_, entry)) = entries.range(..=range.start).next_back()
            && entry.logical_range().end > range.start
        {
            overlaps.push(entry.clone());
        }
        for (_, entry) in entries.range(range.start..) {
            if entry.logical_start() >= range.end {
                break;
            }
            if overlaps
                .last()
                .is_none_or(|previous| !Arc::ptr_eq(previous, entry))
            {
                overlaps.push(entry.clone());
            }
        }
        Ok(overlaps)
    }

    pub(crate) fn entries_for_fs(&self, fs_id: u64) -> Vec<Arc<DirtyNvExtentEntry>> {
        let mut snapshot = Vec::new();
        for maps in &self.inode_maps {
            let maps = maps.lock();
            for ((owner_fs, _), inode_map) in maps.iter() {
                if *owner_fs != fs_id {
                    continue;
                }
                snapshot.extend(inode_map.entries.lock().values().cloned());
            }
        }
        snapshot
    }

    #[cfg(ktest)]
    pub(crate) fn overlap_lookup_count(&self) -> usize {
        self.overlap_lookups.load(Ordering::Acquire)
    }

    #[cfg(ktest)]
    pub(crate) fn dirty_entry_count(&self, fs_id: u64, inode: u64) -> usize {
        self.inode_map(fs_id, inode, false)
            .ok()
            .flatten()
            .map_or(0, |map| map.entries.lock().len())
    }

    #[cfg(ktest)]
    pub(crate) fn page_handle_count(&self, fs_id: u64, inode: u64) -> usize {
        self.partitions
            .iter()
            .map(|partition| {
                partition
                    .lock()
                    .committed
                    .keys()
                    .filter(|key| (key.fs_id, key.inode) == (fs_id, inode))
                    .count()
            })
            .sum()
    }

    pub(crate) fn claim_ready_entries(
        &self,
        fs_id: u64,
        page_budget: usize,
    ) -> Result<Vec<NvExtentEntryLease>> {
        if page_budget == 0 {
            return Ok(Vec::new());
        }
        let start = self
            .next_candidate_partition
            .fetch_add(1, Ordering::Relaxed)
            % self.partitions.len();
        let mut claimed_pages = 0usize;
        let mut leases = Vec::new();
        for offset in 0..self.partitions.len() {
            let partition = (start + offset) % self.partitions.len();
            let inode_maps = self.inode_maps[partition].lock();
            for ((owner_fs_id, _), inode_map) in inode_maps.iter() {
                if *owner_fs_id != fs_id {
                    continue;
                }
                let entries = inode_map.entries.lock();
                for entry in entries.values() {
                    if entry.begin_migration().is_err() {
                        continue;
                    }
                    claimed_pages = claimed_pages.saturating_add(usize::from(entry.page_count()));
                    leases.push(NvExtentEntryLease {
                        entry: entry.clone(),
                        ownership: None,
                    });
                    if claimed_pages >= page_budget {
                        return Ok(leases);
                    }
                }
            }
        }
        Ok(leases)
    }

    pub(crate) fn claim_ready_entries_for_worker(
        &self,
        fs_id: u64,
        worker_id: usize,
        page_budget: usize,
    ) -> Result<Vec<NvExtentEntryLease>> {
        if page_budget == 0 {
            return Ok(Vec::new());
        }
        let workers = self
            .migration_worker_set(fs_id)
            .ok_or_else(|| Error::new(Errno::EINVAL))?;
        let mut claimed_pages = 0usize;
        let mut leases = Vec::new();
        while claimed_pages < page_budget {
            let Some(inode_map) = workers.pop_ready_inode(worker_id)? else {
                break;
            };
            debug_assert_eq!(inode_map.fs_id, fs_id);
            debug_assert_eq!(workers.owner(&inode_map), Some(worker_id));
            while claimed_pages < page_budget {
                let Some(entry) = inode_map.pop_dirty_entry() else {
                    break;
                };
                #[cfg(ktest)]
                inode_map
                    .candidate_entry_visits
                    .fetch_add(1, Ordering::Relaxed);
                if entry.begin_migration().is_err() {
                    workers.record_entry_state_conflict(worker_id);
                    continue;
                }
                let pages = usize::from(entry.page_count());
                match workers.claim_pages(&inode_map, worker_id, pages) {
                    Ok(true) => {}
                    Ok(false) => {
                        entry
                            .migration_snapshot_active
                            .store(false, Ordering::Release);
                        let _ = entry
                            .transition(NvExtentEntryState::Migrating, NvExtentEntryState::Dirty);
                        inode_map.enqueue_dirty_entry(&entry);
                        break;
                    }
                    Err(error) => {
                        entry
                            .migration_snapshot_active
                            .store(false, Ordering::Release);
                        let _ = entry
                            .transition(NvExtentEntryState::Migrating, NvExtentEntryState::Dirty);
                        inode_map.enqueue_dirty_entry(&entry);
                        workers.finish_inode_turn(&inode_map, worker_id, true);
                        return Err(error);
                    }
                }
                claimed_pages = claimed_pages.saturating_add(pages);
                leases.push(NvExtentEntryLease {
                    entry: entry.clone(),
                    ownership: Some(Arc::new(OwnershipClaim {
                        inode_map: inode_map.clone(),
                        workers: workers.clone(),
                        worker_id,
                        pages,
                        phase: AtomicU8::new(OWNERSHIP_CLAIMED),
                    })),
                });
            }
            let has_dirty = inode_map.has_dirty_entries();
            workers.finish_inode_turn(&inode_map, worker_id, has_dirty);
        }
        Ok(leases)
    }

    pub(crate) fn complete_entry(&self, lease: &NvExtentEntryLease) -> Result<bool> {
        if lease.entry.state() == NvExtentEntryState::Migrating {
            lease.entry.release_migration_io_pin()?;
        }
        lease
            .entry
            .transition(NvExtentEntryState::Dirty, NvExtentEntryState::IoComplete)?;
        lease.entry.wait_for_writers();
        lease
            .entry
            .migration_snapshot_active
            .store(false, Ordering::Release);
        if lease
            .entry
            .migration_redirtied
            .swap(false, Ordering::AcqRel)
        {
            lease
                .entry
                .transition(NvExtentEntryState::IoComplete, NvExtentEntryState::Dirty)?;
            if let Some(ownership) = &lease.ownership
                && ownership
                    .phase
                    .compare_exchange(
                        OWNERSHIP_CLAIMED,
                        OWNERSHIP_REMOVED,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    )
                    .is_ok()
            {
                ownership.workers.return_claim(
                    &ownership.inode_map,
                    &lease.entry,
                    ownership.worker_id,
                    ownership.pages,
                );
            }
            return Ok(false);
        }
        if let Some(ownership) = &lease.ownership {
            ownership.workers.complete_claim(
                &ownership.inode_map,
                ownership.worker_id,
                ownership.pages,
            )?;
            ownership
                .phase
                .store(OWNERSHIP_COMPLETED, Ordering::Release);
        }
        Ok(true)
    }

    pub(crate) fn remove_reclaimed_entry(&self, lease: &NvExtentEntryLease) -> Result<()> {
        let entry = lease.entry();
        if entry.state() != NvExtentEntryState::Reclaiming {
            return_errno_with_message!(Errno::ESTALE, "NV extent entry is not reclaiming");
        }
        self.remove_entry(entry)?;
        Ok(())
    }

    pub(crate) fn remove_reclaimed_entries(&self, leases: &[NvExtentEntryLease]) -> Result<()> {
        let mut groups: BTreeMap<(u64, u64), Vec<&NvExtentEntryLease>> = BTreeMap::new();
        for lease in leases {
            let entry = lease.entry();
            if entry.state() != NvExtentEntryState::Reclaiming {
                return_errno_with_message!(Errno::ESTALE, "NV extent entry is not reclaiming");
            }
            groups
                .entry((entry.fs_id(), entry.inode()))
                .or_default()
                .push(lease);
        }
        for ((fs_id, inode), group) in groups {
            let inode_map = self
                .inode_map(fs_id, inode, false)?
                .ok_or_else(|| Error::new(Errno::ESTALE))?;
            let mut entries = inode_map.entries.lock();
            for lease in &group {
                let entry = lease.entry();
                if !entries
                    .get(&entry.logical_start())
                    .is_some_and(|candidate| Arc::ptr_eq(candidate, entry))
                {
                    return_errno_with_message!(Errno::ESTALE, "NV extent entry owner changed");
                }
            }
            if let Some(workers) = self.migration_worker_set_for_inode(&inode_map) {
                let pages = group.iter().try_fold(0usize, |total, lease| {
                    total
                        .checked_add(usize::from(lease.entry().page_count()))
                        .ok_or_else(|| Error::new(Errno::EOVERFLOW))
                })?;
                workers.remove_active_entries(&inode_map, group.len(), pages)?;
            }
            for lease in group {
                entries.remove(&lease.entry().logical_start());
            }
        }
        Ok(())
    }

    pub(crate) fn remove_entry(&self, entry: &Arc<DirtyNvExtentEntry>) -> Result<()> {
        let state = entry.state();
        let inode_map = self
            .inode_map(entry.fs_id(), entry.inode(), false)?
            .ok_or_else(|| Error::new(Errno::ESTALE))?;
        let mut entries = inode_map.entries.lock();
        if !entries
            .get(&entry.logical_start())
            .is_some_and(|candidate| Arc::ptr_eq(candidate, entry))
        {
            return_errno_with_message!(Errno::ESTALE, "NV extent entry owner changed");
        }
        if state == NvExtentEntryState::Reclaiming
            && let Some(workers) = self.migration_worker_set_for_inode(&inode_map)
        {
            workers.remove_active_entry(&inode_map, usize::from(entry.page_count()))?;
        }
        entries.remove(&entry.logical_start());
        Ok(())
    }

    fn entries_overlap(
        entries: &BTreeMap<u64, Arc<DirtyNvExtentEntry>>,
        range: Range<u64>,
    ) -> bool {
        entries
            .range(..range.end)
            .next_back()
            .is_some_and(|(_, entry)| entry.logical_range().end > range.start)
    }

    fn inode_map(
        &self,
        fs_id: u64,
        inode: u64,
        create: bool,
    ) -> Result<Option<Arc<InodeRedirectMap>>> {
        let partition = inode_redirect_partition_index(fs_id, inode);
        let mut maps = self.inode_maps[partition].lock();
        if let Some(map) = maps.get(&(fs_id, inode)) {
            return Ok(Some(map.clone()));
        }
        if !create {
            return Ok(None);
        }
        let map = Arc::new(InodeRedirectMap::new(fs_id));
        maps.insert((fs_id, inode), map.clone());
        Ok(Some(map))
    }

    pub(crate) fn reserve_versions(&self, keys: &[PageKey]) -> Result<PendingRedirectBatch> {
        let unique: BTreeSet<_> = keys.iter().copied().collect();
        if unique.len() != keys.len() {
            return_errno_with_message!(Errno::EINVAL, "duplicate redirect publication key");
        }
        let partition_ids = self.partitions_for(keys);
        let mut guards = Vec::new();
        guards
            .try_reserve_exact(partition_ids.len())
            .map_err(|_| Error::new(Errno::ENOMEM))?;
        for partition in partition_ids {
            guards.push((partition, self.partitions[partition].lock()));
        }

        let mut reservations = Vec::new();
        reservations
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::new(Errno::ENOMEM))?;
        for key in keys {
            let partition = self.partition_index(*key);
            let state = guards
                .iter()
                .find(|(index, _)| *index == partition)
                .map(|(_, state)| state)
                .expect("requested redirect partition is locked");
            if state
                .claimed_extents
                .values()
                .any(|indexed| indexed.extent.contains(*key))
            {
                return_errno_with_message!(Errno::EBUSY, "redirect range is migrating");
            }
            if state.pending.contains_key(key) {
                return_errno_with_message!(
                    Errno::EBUSY,
                    "redirect key already has a pending publication"
                );
            }
            let committed = state
                .committed
                .get(key)
                .map(|handle| handle.logical_version)
                .unwrap_or(0);
            let pending = state
                .pending
                .get(key)
                .and_then(|versions| versions.last().copied())
                .unwrap_or(0);
            let version = committed
                .max(pending)
                .checked_add(1)
                .ok_or_else(|| Error::new(Errno::EOVERFLOW))?;
            reservations.push((*key, version));
        }
        for (key, version) in &reservations {
            let partition = self.partition_index(*key);
            let state = guards
                .iter_mut()
                .find(|(index, _)| *index == partition)
                .map(|(_, state)| state)
                .expect("requested redirect partition is locked");
            state.pending.entry(*key).or_default().insert(*version);
        }
        Ok(PendingRedirectBatch { reservations })
    }

    pub(crate) fn abort_reserved(&self, batch: &PendingRedirectBatch) -> Result<()> {
        let keys: Vec<_> = batch.reservations.iter().map(|(key, _)| *key).collect();
        let partition_ids = self.partitions_for(&keys);
        let mut guards = Vec::new();
        for partition in partition_ids {
            guards.push((partition, self.partitions[partition].lock()));
        }
        for (key, version) in &batch.reservations {
            let state = guards
                .iter()
                .find(|(index, _)| *index == self.partition_index(*key))
                .map(|(_, state)| state)
                .expect("requested redirect partition is locked");
            if !state
                .pending
                .get(key)
                .is_some_and(|versions| versions.contains(version))
            {
                return_errno!(Errno::ESTALE);
            }
        }
        for (key, version) in &batch.reservations {
            let state = guards
                .iter_mut()
                .find(|(index, _)| *index == self.partition_index(*key))
                .map(|(_, state)| state)
                .expect("requested redirect partition is locked");
            let versions = state.pending.get_mut(key).expect("reservation was checked");
            versions.remove(version);
            if versions.is_empty() {
                state.pending.remove(key);
            }
        }
        Ok(())
    }

    pub(crate) fn commit_reserved(
        &self,
        batch: &PendingRedirectBatch,
        updates: &[(PageKey, DescriptorHandle)],
    ) -> Result<()> {
        if updates.len() != batch.reservations.len() {
            return_errno!(Errno::EINVAL);
        }
        let update_map: BTreeMap<_, _> = updates.iter().copied().collect();
        if update_map.len() != updates.len() {
            return_errno_with_message!(Errno::EINVAL, "duplicate redirect commit key");
        }
        let keys: Vec<_> = batch.reservations.iter().map(|(key, _)| *key).collect();
        let partition_ids = self.partitions_for(&keys);
        let mut guards = Vec::new();
        for partition in partition_ids {
            guards.push((partition, self.partitions[partition].lock()));
        }
        for (key, version) in &batch.reservations {
            let state = guards
                .iter()
                .find(|(index, _)| *index == self.partition_index(*key))
                .map(|(_, state)| state)
                .expect("requested redirect partition is locked");
            let handle = update_map
                .get(key)
                .ok_or_else(|| Error::new(Errno::EINVAL))?;
            if handle.logical_version != *version
                || !state
                    .pending
                    .get(key)
                    .is_some_and(|versions| versions.contains(version))
            {
                return_errno!(Errno::ESTALE);
            }
            if state
                .committed
                .get(key)
                .is_some_and(|current| current.logical_version == *version && current != handle)
            {
                return_errno!(Errno::EUCLEAN);
            }
        }
        for (key, version) in &batch.reservations {
            let state = guards
                .iter_mut()
                .find(|(index, _)| *index == self.partition_index(*key))
                .map(|(_, state)| state)
                .expect("requested redirect partition is locked");
            let versions = state.pending.get_mut(key).expect("reservation was checked");
            versions.remove(version);
            if versions.is_empty() {
                state.pending.remove(key);
            }
            let handle = *update_map.get(key).expect("commit update was checked");
            if state
                .committed
                .get(key)
                .is_none_or(|current| current.logical_version < handle.logical_version)
            {
                state.committed.insert(*key, handle);
                Self::set_dirty(state, *key, handle.state);
                Self::refresh_ready_key(state, *key);
                state.epoch = state.epoch.wrapping_add(1);
            }
        }
        Ok(())
    }

    pub(crate) fn install_committed(&self, key: PageKey, handle: DescriptorHandle) -> Result<bool> {
        let mut state = self.partitions[self.partition_index(key)].lock();
        if state
            .claimed_extents
            .values()
            .any(|indexed| indexed.extent.contains(key))
        {
            return_errno_with_message!(Errno::EBUSY, "redirect range is migrating");
        }
        if let Some(current) = state.committed.get(&key) {
            if current.logical_version > handle.logical_version {
                return Ok(false);
            }
            if current.logical_version == handle.logical_version {
                if *current == handle {
                    return Ok(false);
                }
                return_errno!(Errno::EUCLEAN);
            }
        }
        state.committed.insert(key, handle);
        Self::set_dirty(&mut state, key, handle.state);
        Self::refresh_ready_key(&mut state, key);
        state.epoch = state.epoch.wrapping_add(1);
        Ok(true)
    }

    pub(crate) fn compare_update(
        &self,
        key: PageKey,
        expected: DescriptorHandle,
        replacement: DescriptorHandle,
    ) -> bool {
        if expected.reference != replacement.reference
            || expected.logical_version != replacement.logical_version
        {
            return false;
        }
        let mut state = self.partitions[self.partition_index(key)].lock();
        if state.committed.get(&key) != Some(&expected) {
            return false;
        }
        state.committed.insert(key, replacement);
        Self::set_dirty(&mut state, key, replacement.state);
        Self::refresh_ready_key(&mut state, key);
        state.epoch = state.epoch.wrapping_add(1);
        true
    }

    pub(crate) fn compare_remove(&self, key: PageKey, expected: DescriptorHandle) -> bool {
        self.compare_remove_batch(&[(key, expected)]) == 1
    }

    pub(crate) fn compare_remove_batch(&self, expected: &[(PageKey, DescriptorHandle)]) -> usize {
        let keys = expected.iter().map(|(key, _)| *key).collect::<Vec<_>>();
        let partition_ids = self.partitions_for(&keys);
        let mut guards = partition_ids
            .iter()
            .map(|partition| (*partition, self.partitions[*partition].lock()))
            .collect::<Vec<_>>();
        let mut removed = 0;
        for (key, handle) in expected {
            let partition = self.partition_index(*key);
            let state = guards
                .iter_mut()
                .find(|(index, _)| *index == partition)
                .map(|(_, state)| state)
                .expect("requested redirect partition is locked");
            if state.committed.get(key) != Some(handle) {
                continue;
            }
            state.committed.remove(key);
            state.dirty.remove(key);
            state.ready_set.remove(key);
            state.epoch = state.epoch.wrapping_add(1);
            removed += 1;
        }
        removed
    }

    pub(crate) fn rebuild<I>(&self, entries: I) -> Result<()>
    where
        I: IntoIterator<Item = (PageKey, DescriptorHandle)>,
    {
        let mut rebuilt = BTreeMap::new();
        for (key, handle) in entries {
            if rebuilt.insert(key, handle).is_some() {
                return_errno_with_message!(Errno::EUCLEAN, "duplicate rebuilt redirect key");
            }
        }
        let mut guards = Vec::new();
        for partition in 0..self.partitions.len() {
            guards.push(self.partitions[partition].lock());
        }
        for state in &mut guards {
            state.committed.clear();
            state.pending.clear();
            state.dirty.clear();
            state.ready_pages.clear();
            state.ready_set.clear();
            state.claimed_extents.clear();
            state.epoch = state.epoch.wrapping_add(1);
        }
        for (key, handle) in rebuilt {
            let state = &mut guards[self.partition_index(key)];
            state.committed.insert(key, handle);
            Self::set_dirty(state, key, handle.state);
        }
        for (partition, state) in guards.iter_mut().enumerate() {
            self.rebuild_partition_ready_pages(state, partition)?;
        }
        Ok(())
    }

    pub(crate) fn claim_ready_extents(
        &self,
        fs_id: u64,
        page_budget: usize,
    ) -> Result<Vec<MigrationExtentLease>> {
        self.candidate_extent_visits.store(0, Ordering::Relaxed);
        if page_budget == 0 {
            return Ok(Vec::new());
        }
        let start = self
            .next_candidate_partition
            .fetch_add(1, Ordering::Relaxed)
            % self.partitions.len();
        let mut remaining = page_budget;
        let mut leases = Vec::new();
        for offset in 0..self.partitions.len() {
            let partition = (start + offset) % self.partitions.len();
            let mut state = self.partitions[partition].lock();
            let queued = state.ready_pages.len();
            for _ in 0..queued {
                let Some(seed) = state.ready_pages.pop_front() else {
                    break;
                };
                if !state.ready_set.remove(&seed) {
                    continue;
                }
                self.candidate_extent_visits.fetch_add(1, Ordering::Relaxed);
                let Some(extent) = Self::extent_from_seed(&state, partition, seed)? else {
                    continue;
                };
                if extent.fs_id() != fs_id || extent.len() > remaining {
                    Self::enqueue_ready_key(&mut state, seed);
                    continue;
                }
                state.next_extent_generation = state
                    .next_extent_generation
                    .checked_add(1)
                    .ok_or_else(|| Error::new(Errno::EOVERFLOW))?;
                let indexed = IndexedDirtyExtent {
                    extent: extent.clone(),
                    generation: state.next_extent_generation,
                };
                for offset in 0..extent.len() {
                    state.ready_set.remove(&PageKey::new(
                        extent.fs_id(),
                        extent.inode(),
                        extent.logical_start() + offset as u64,
                    ));
                }
                let start_key = extent.start_key();
                remaining -= extent.len();
                state.claimed_extents.insert(start_key, indexed.clone());
                leases.push(MigrationExtentLease {
                    extent,
                    generation: indexed.generation,
                });
                if remaining == 0 {
                    return Ok(leases);
                }
            }
        }
        Ok(leases)
    }

    pub(crate) fn requeue_extent(&self, lease: MigrationExtentLease) -> Result<()> {
        let partition = lease.extent.partition;
        let start_key = lease.extent.start_key();
        let mut state = self.partitions[partition].lock();
        let Some(indexed) = state.claimed_extents.get(&start_key) else {
            return_errno!(Errno::ESTALE);
        };
        if indexed.generation != lease.generation || indexed.extent != lease.extent {
            return_errno!(Errno::ESTALE);
        }
        state.claimed_extents.remove(&start_key);
        for offset in 0..lease.extent.len() {
            Self::refresh_ready_key(
                &mut state,
                PageKey::new(
                    lease.extent.fs_id(),
                    lease.extent.inode(),
                    lease.extent.logical_start() + offset as u64,
                ),
            );
        }
        Ok(())
    }

    pub(crate) fn complete_extent(&self, lease: &MigrationExtentLease) -> Result<()> {
        let partition = lease.extent.partition;
        let start_key = lease.extent.start_key();
        let mut state = self.partitions[partition].lock();
        let Some(indexed) = state.claimed_extents.get(&start_key) else {
            return_errno!(Errno::ESTALE);
        };
        if indexed.generation != lease.generation || indexed.extent != lease.extent {
            return_errno!(Errno::ESTALE);
        }
        state.claimed_extents.remove(&start_key);
        Ok(())
    }

    pub(crate) fn validate_claimed_extent(&self, lease: &MigrationExtentLease) -> bool {
        let partition = lease.extent.partition;
        let start_key = lease.extent.start_key();
        let state = self.partitions[partition].lock();
        let Some(indexed) = state.claimed_extents.get(&start_key) else {
            return false;
        };
        if indexed.generation != lease.generation || indexed.extent != lease.extent {
            return false;
        }
        lease
            .extent
            .pages
            .iter()
            .enumerate()
            .all(|(offset, handle)| {
                let key = PageKey::new(
                    lease.extent.fs_id,
                    lease.extent.inode,
                    lease.extent.logical_start + offset as u64,
                );
                state.committed.get(&key) == Some(handle)
            })
    }

    pub(crate) fn claimed_extent_overlaps(
        &self,
        fs_id: u64,
        inode: u64,
        logical_start: u64,
        pages: usize,
    ) -> bool {
        self.first_claimed_overlap(fs_id, inode, logical_start, pages)
            .is_some()
    }

    pub(crate) fn first_claimed_overlap(
        &self,
        fs_id: u64,
        inode: u64,
        logical_start: u64,
        pages: usize,
    ) -> Option<MigrationConflict> {
        let logical_end = logical_start.checked_add(pages as u64)?;
        let mut cursor = logical_start;
        let mut first = None;
        while cursor < logical_end {
            let key = PageKey::new(fs_id, inode, cursor);
            let partition = self.partition_index(key);
            let state = self.partitions[partition].lock();
            for indexed in state.claimed_extents.values() {
                let extent = &indexed.extent;
                let extent_end = extent.logical_start + extent.pages.len() as u64;
                if extent.fs_id == fs_id
                    && extent.inode == inode
                    && extent.logical_start < logical_end
                    && logical_start < extent_end
                {
                    let conflict = MigrationConflict {
                        logical_start: extent.logical_start,
                        logical_end: extent_end,
                        generation: indexed.generation,
                    };
                    if first.is_none_or(|current: MigrationConflict| {
                        conflict.logical_start < current.logical_start
                    }) {
                        first = Some(conflict);
                    }
                }
            }
            drop(state);
            let next_boundary = cursor
                .checked_div(REDIRECT_PARTITION_PAGES)?
                .checked_add(1)?
                .checked_mul(REDIRECT_PARTITION_PAGES)?;
            cursor = next_boundary.min(logical_end);
        }
        first
    }

    #[cfg(ktest)]
    fn candidate_extent_visits_for_test(&self) -> usize {
        self.candidate_extent_visits.load(Ordering::Relaxed)
    }

    #[cfg(ktest)]
    pub(crate) fn dirty_ranges(&self, budget: usize) -> Vec<RedirectRange> {
        if budget == 0 {
            return Vec::new();
        }
        let mut candidates = Vec::new();
        for (partition, lock) in self.partitions.iter().enumerate() {
            let state = lock.lock();
            for key in &state.dirty {
                if let Some(handle) = state.committed.get(key).copied() {
                    candidates.push((*key, handle, partition, state.epoch));
                }
            }
        }
        candidates.sort_unstable_by_key(|(key, _, _, _)| *key);

        let mut ranges = Vec::<RedirectRange>::new();
        let mut accepted = 0;
        for (key, handle, partition, epoch) in candidates {
            if accepted == budget {
                break;
            }
            let merge = ranges.last().is_some_and(|range| {
                let previous = *range.pages.last().expect("redirect range is nonempty");
                range.fs_id == key.fs_id
                    && range.inode == key.inode
                    && range.partition == partition
                    && range.epoch == epoch
                    && range.logical_start + range.pages.len() as u64 == key.page_index
                    && previous
                        .reference
                        .slot()
                        .and_then(|slot| slot.checked_add(1))
                        == handle.reference.slot()
                    && previous.state == handle.state
                    && ((previous.ssd_target == 0 && handle.ssd_target == 0)
                        || previous
                            .ssd_target
                            .checked_add(1)
                            .is_some_and(|target| target == handle.ssd_target))
            });
            if merge {
                ranges
                    .last_mut()
                    .expect("merge requires a preceding redirect range")
                    .pages
                    .push(handle);
            } else {
                ranges.push(RedirectRange {
                    fs_id: key.fs_id,
                    inode: key.inode,
                    logical_start: key.page_index,
                    pages: vec![handle],
                    epoch,
                    partition,
                });
            }
            accepted += 1;
        }
        ranges
    }

    fn set_dirty(state: &mut RedirectPartition, key: PageKey, object_state: NvObjectState) {
        if object_state == NvObjectState::NvDirty {
            state.dirty.insert(key);
        } else {
            state.dirty.remove(&key);
        }
    }

    fn key_is_claimed(state: &RedirectPartition, key: PageKey) -> bool {
        state
            .claimed_extents
            .values()
            .any(|indexed| indexed.extent.contains(key))
    }

    fn enqueue_ready_key(state: &mut RedirectPartition, key: PageKey) {
        if state.ready_set.insert(key) {
            state.ready_pages.push_back(key);
        }
    }

    fn refresh_ready_key(state: &mut RedirectPartition, key: PageKey) {
        if state.dirty.contains(&key) && !Self::key_is_claimed(state, key) {
            Self::enqueue_ready_key(state, key);
        } else {
            state.ready_set.remove(&key);
        }
    }

    fn extent_from_seed(
        state: &RedirectPartition,
        partition: usize,
        seed: PageKey,
    ) -> Result<Option<DirtyMigrationExtent>> {
        if !state.dirty.contains(&seed) || Self::key_is_claimed(state, seed) {
            return Ok(None);
        }
        let Some(first) = state.committed.get(&seed).copied() else {
            return Ok(None);
        };
        if first.state != NvObjectState::NvDirty {
            return Ok(None);
        }
        let mut component_start = seed;
        while let Some(page_index) = component_start.page_index.checked_sub(1) {
            let previous_key = PageKey::new(seed.fs_id, seed.inode, page_index);
            if redirect_partition_index(previous_key) != partition
                || !state.dirty.contains(&previous_key)
                || Self::key_is_claimed(state, previous_key)
            {
                break;
            }
            let Some(previous_handle) = state.committed.get(&previous_key).copied() else {
                break;
            };
            let current_handle = state
                .committed
                .get(&component_start)
                .copied()
                .expect("dirty extent component has committed redirects");
            if !dirty_entries_are_contiguous(
                (previous_key, previous_handle),
                (component_start, current_handle),
            ) {
                break;
            }
            component_start = previous_key;
        }
        if !(seed.page_index - component_start.page_index)
            .is_multiple_of(MAX_DIRTY_MIGRATION_EXTENT_PAGES as u64)
        {
            return Ok(None);
        }
        let mut entries = vec![(seed, first)];
        while entries.len() < MAX_DIRTY_MIGRATION_EXTENT_PAGES {
            let previous = *entries.last().expect("migration extent has a seed");
            let Some(page_index) = previous.0.page_index.checked_add(1) else {
                break;
            };
            let key = PageKey::new(seed.fs_id, seed.inode, page_index);
            if redirect_partition_index(key) != partition
                || !state.dirty.contains(&key)
                || Self::key_is_claimed(state, key)
            {
                break;
            }
            let Some(handle) = state.committed.get(&key).copied() else {
                break;
            };
            if !dirty_entries_are_contiguous(previous, (key, handle)) {
                break;
            }
            entries.push((key, handle));
        }
        Ok(Some(DirtyMigrationExtent::try_new(partition, entries)?))
    }

    fn rebuild_partition_ready_pages(
        &self,
        state: &mut RedirectPartition,
        partition: usize,
    ) -> Result<()> {
        #[cfg(ktest)]
        self.dirty_extent_rebuilds.fetch_add(1, Ordering::Relaxed);
        state.ready_pages.clear();
        state.ready_set.clear();
        let dirty = state.dirty.iter().copied().collect::<Vec<_>>();
        for key in dirty {
            if redirect_partition_index(key) != partition {
                return_errno_with_message!(Errno::EUCLEAN, "dirty extent partition mismatch");
            }
            Self::refresh_ready_key(state, key);
        }
        Ok(())
    }

    #[cfg(ktest)]
    fn reset_dirty_extent_rebuilds_for_test(&self) {
        self.dirty_extent_rebuilds.store(0, Ordering::Relaxed);
    }

    #[cfg(ktest)]
    fn dirty_extent_rebuilds_for_test(&self) -> usize {
        self.dirty_extent_rebuilds.load(Ordering::Relaxed)
    }

    fn partitions_for(&self, keys: &[PageKey]) -> Vec<usize> {
        keys.iter()
            .map(|key| self.partition_index(*key))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    fn partition_index(&self, key: PageKey) -> usize {
        redirect_partition_index(key)
    }
}

#[cfg(ktest)]
mod tests {
    use ostd::{prelude::ktest, sync::LocalIrqDisabled};

    use super::*;
    fn dirty_entry(
        fs_id: u64,
        inode: u64,
        logical_start: u64,
        page_count: u16,
        nv_slot_start: u64,
        ssd_block_start: u64,
    ) -> Arc<DirtyNvExtentEntry> {
        let entry = Arc::new(
            DirtyNvExtentEntry::new(
                NvRedirectExtentRecord::new(
                    fs_id,
                    inode,
                    logical_start,
                    page_count,
                    nv_slot_start,
                    NvRedirectLatestState::NvLatestSsdMapped,
                )
                .unwrap(),
            )
            .unwrap(),
        );
        entry.publish_ssd_mapping_start(ssd_block_start).unwrap();
        entry
    }

    fn publishing_entry(
        fs_id: u64,
        inode: u64,
        logical_start: u64,
        page_count: u16,
        nv_slot_start: u64,
        ssd_block_start: u64,
    ) -> Arc<DirtyNvExtentEntry> {
        let entry = Arc::new(
            DirtyNvExtentEntry::new_publishing(
                NvRedirectExtentRecord::new(
                    fs_id,
                    inode,
                    logical_start,
                    page_count,
                    nv_slot_start,
                    NvRedirectLatestState::NvLatestSsdMapped,
                )
                .unwrap(),
            )
            .unwrap(),
        );
        entry.publish_ssd_mapping_start(ssd_block_start).unwrap();
        entry
    }

    #[ktest]
    fn reclaimed_entry_is_a_terminal_retry_not_a_wait_target() {
        let entry = dirty_entry(0x90, 6, 0, 1, 90, 900);
        entry
            .transition(NvExtentEntryState::Dirty, NvExtentEntryState::Migrating)
            .unwrap();
        entry
            .transition(
                NvExtentEntryState::Migrating,
                NvExtentEntryState::IoComplete,
            )
            .unwrap();
        entry
            .transition(NvExtentEntryState::IoComplete, NvExtentEntryState::Clean)
            .unwrap();
        entry
            .transition(NvExtentEntryState::Clean, NvExtentEntryState::Reclaiming)
            .unwrap();
        entry
            .transition(
                NvExtentEntryState::Reclaiming,
                NvExtentEntryState::Reclaimed,
            )
            .unwrap();

        entry
            .wait_for_state_change(NvExtentEntryState::Reclaimed)
            .unwrap();
    }

    fn dirty_nv_entry_preserves_persistent_entry_boundaries() {
        let directory = RedirectDirectory::new().unwrap();
        let first = dirty_entry(0x91, 7, 0, 4, 100, 1000);
        let second = dirty_entry(0x91, 7, 4, 4, 104, 1004);
        directory.publish_dirty_entry(first.clone()).unwrap();
        directory.publish_dirty_entry(second.clone()).unwrap();

        let claimed = directory.claim_ready_entries(0x91, 8).unwrap();
        assert_eq!(claimed.len(), 2);
        assert!(Arc::ptr_eq(claimed[0].entry(), &first));
        assert!(Arc::ptr_eq(claimed[1].entry(), &second));
    }

    fn dirty_nv_entry_crosses_redirect_partition_without_split() {
        let directory = RedirectDirectory::new().unwrap();
        let entry = dirty_entry(0x92, 8, REDIRECT_PARTITION_PAGES - 1, 2, 200, 2000);
        directory.publish_dirty_entry(entry.clone()).unwrap();

        assert!(Arc::ptr_eq(
            &directory
                .lookup_dirty_entry(PageKey::new(0x92, 8, REDIRECT_PARTITION_PAGES))
                .unwrap(),
            &entry
        ));
        let claimed = directory.claim_ready_entries(0x92, 1).unwrap();
        assert_eq!(claimed.len(), 1);
        assert_eq!(claimed[0].entry().page_count(), 2);
    }

    fn dirty_nv_entry_budget_never_splits_entry() {
        let directory = RedirectDirectory::new().unwrap();
        directory
            .publish_dirty_entry(dirty_entry(0x93, 9, 0, 32, 300, 3000))
            .unwrap();

        let claimed = directory.claim_ready_entries(0x93, 8).unwrap();
        assert_eq!(claimed.len(), 1);
        assert_eq!(claimed[0].entry().logical_range(), 0..32);
    }

    fn adjacent_nv_entries_remain_distinct() {
        let directory = RedirectDirectory::new().unwrap();
        directory
            .publish_dirty_entry(dirty_entry(0x94, 10, 0, 2, 400, 4000))
            .unwrap();
        directory
            .publish_dirty_entry(dirty_entry(0x94, 10, 2, 2, 402, 4002))
            .unwrap();

        let claimed = directory.claim_ready_entries(0x94, 4).unwrap();
        assert_eq!(claimed.len(), 2);
        assert_eq!(claimed[0].entry().logical_range(), 0..2);
        assert_eq!(claimed[1].entry().logical_range(), 2..4);
    }

    fn dirty_nv_entry_splits_at_ssd_discontinuity() {
        let directory = RedirectDirectory::new().unwrap();
        directory
            .publish_dirty_entry(dirty_entry(0x95, 11, 0, 2, 500, 5000))
            .unwrap();
        directory
            .publish_dirty_entry(dirty_entry(0x95, 11, 2, 2, 502, 9000))
            .unwrap();

        let claimed = directory.claim_ready_entries(0x95, 4).unwrap();
        assert_eq!(claimed.len(), 2);
        assert_eq!(claimed[0].entry().ssd_block_range(), 5000..5002);
        assert_eq!(claimed[1].entry().ssd_block_range(), 9000..9002);
    }

    fn concurrent_claims_never_duplicate_an_extent_entry() {
        let directory = Arc::new(RedirectDirectory::new().unwrap());
        directory
            .publish_dirty_entry(dirty_entry(0x96, 12, 0, 2, 600, 6000))
            .unwrap();
        directory
            .publish_dirty_entry(dirty_entry(0x96, 12, 2, 2, 602, 6002))
            .unwrap();
        let ready = Arc::new(AtomicUsize::new(0));
        let start = Arc::new(AtomicBool::new(false));
        let claim_count = Arc::new(AtomicUsize::new(0));
        let release = Arc::new(AtomicBool::new(false));
        let claimed = Arc::new(SpinLock::<Vec<u64>, LocalIrqDisabled>::new(Vec::new()));
        let mut workers = Vec::new();
        for _ in 0..2 {
            let directory = directory.clone();
            let ready = ready.clone();
            let start = start.clone();
            let claim_count = claim_count.clone();
            let release = release.clone();
            let claimed = claimed.clone();
            workers.push(
                crate::thread::kernel_thread::ThreadOptions::new(move || {
                    ready.fetch_add(1, Ordering::AcqRel);
                    while !start.load(Ordering::Acquire) {
                        crate::thread::Thread::yield_now();
                    }
                    let lease = directory.claim_ready_entries(0x96, 1).unwrap();
                    assert_eq!(lease.len(), 1);
                    claimed.lock().push(lease[0].entry().logical_start());
                    claim_count.fetch_add(1, Ordering::Release);
                    while !release.load(Ordering::Acquire) {
                        crate::thread::Thread::yield_now();
                    }
                    drop(lease);
                })
                .spawn(),
            );
        }
        while ready.load(Ordering::Acquire) != 2 {
            crate::thread::Thread::yield_now();
        }
        start.store(true, Ordering::Release);
        while claim_count.load(Ordering::Acquire) != 2 {
            crate::thread::Thread::yield_now();
        }
        release.store(true, Ordering::Release);
        for worker in workers {
            worker.join();
        }
        let mut claimed = claimed.lock().clone();
        claimed.sort_unstable();
        assert_eq!(claimed, vec![0, 2]);
    }

    fn dirty_nv_entry_rejects_more_than_128_pages() {
        assert_eq!(
            NvRedirectExtentRecord::new(
                1,
                2,
                0,
                129,
                100,
                NvRedirectLatestState::NvLatestSsdUnallocated,
            )
            .unwrap_err()
            .error(),
            Errno::E2BIG
        );
    }

    fn nv_redirect_extent_record_has_fixed_layout() {
        assert_eq!(size_of::<NvRedirectExtentRecord>(), 64);
        let record = NvRedirectExtentRecord::new(
            1,
            2,
            3,
            2,
            10,
            NvRedirectLatestState::NvLatestSsdUnallocated,
        )
        .unwrap();
        assert_eq!(record.logical_range().unwrap(), 3..5);
        assert_eq!(record.nv_slot_range().unwrap(), 10..12);
    }

    #[ktest]
    fn rnvpce_dirty_nv_entry_index() {
        dirty_nv_entry_preserves_persistent_entry_boundaries();
        dirty_nv_entry_crosses_redirect_partition_without_split();
        dirty_nv_entry_budget_never_splits_entry();
        adjacent_nv_entries_remain_distinct();
        dirty_nv_entry_splits_at_ssd_discontinuity();
        concurrent_claims_never_duplicate_an_extent_entry();
        dirty_nv_entry_rejects_more_than_128_pages();
        nv_redirect_extent_record_has_fixed_layout();
    }

    #[ktest]
    fn rnvpce_inode_owned_migration_scheduling() {
        let fs_id = 0xa1;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();

        let first = dirty_entry(fs_id, 10, 0, 4, 100, 1000);
        directory.publish_dirty_entry(first.clone()).unwrap();
        let first_owner = directory.owner_worker(fs_id, 10).unwrap();

        let same_inode = dirty_entry(fs_id, 10, 4, 4, 104, 1004);
        directory.publish_dirty_entry(same_inode.clone()).unwrap();
        assert_eq!(directory.owner_worker(fs_id, 10), Some(first_owner));

        let other = dirty_entry(fs_id, 11, 0, 4, 200, 2000);
        directory.publish_dirty_entry(other.clone()).unwrap();
        let other_owner = directory.owner_worker(fs_id, 11).unwrap();
        assert_ne!(first_owner, other_owner);

        let first_claims = directory
            .claim_ready_entries_for_worker(fs_id, first_owner, 16)
            .unwrap();
        assert_eq!(first_claims.len(), 2);
        assert!(first_claims.iter().all(|lease| lease.entry().inode() == 10));

        let other_claims = directory
            .claim_ready_entries_for_worker(fs_id, other_owner, 16)
            .unwrap();
        assert_eq!(other_claims.len(), 1);
        assert_eq!(other_claims[0].entry().inode(), 11);

        let first_load = directory
            .migration_worker_load_snapshot(fs_id, first_owner)
            .unwrap();
        assert_eq!(first_load.queued_dirty_pages, 0);
        assert_eq!(first_load.in_flight_pages, 8);
        assert_eq!(first_load.owned_inodes, 1);
    }

    #[ktest]
    fn rnvpce_extension_accounting_stays_on_atomic_fast_path() {
        let fs_id = 0xa6;
        let inode = 60;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 1).unwrap();

        let entry = dirty_entry(fs_id, inode, 0, 1, 600, 6000);
        directory.publish_dirty_entry(entry.clone()).unwrap();
        let lock_acquisitions_before = directory.migration_lock_acquisitions_for_test(fs_id, inode);
        for committed_pages in 2..=4 {
            let extension = entry
                .begin_extension(committed_pages - 1, committed_pages)
                .unwrap();
            directory.finish_entry_extension(extension).unwrap();
        }

        assert_eq!(
            directory.migration_lock_acquisitions_for_test(fs_id, inode),
            lock_acquisitions_before,
            "registered entry extensions must not acquire the inode migration lock"
        );
        let claims = directory
            .claim_ready_entries_for_worker(fs_id, 0, 4)
            .unwrap();
        assert_eq!(claims.len(), 1);
        assert_eq!(claims[0].entry().page_count(), 4);
        let load = directory.migration_worker_load_snapshot(fs_id, 0).unwrap();
        assert_eq!(load.queued_dirty_pages, 0);
        assert_eq!(load.in_flight_pages, 4);
        assert_eq!(load.ready_inode_dequeues, 1);
    }

    #[ktest]
    fn rnvpce_advisory_dirty_page_drift_does_not_abort_claim() {
        let fs_id = 0xb9;
        let inode = 83;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 1).unwrap();

        directory
            .publish_dirty_entry(dirty_entry(fs_id, inode, 0, 4, 2100, 21000))
            .unwrap();
        let inode_map = directory.inode_map(fs_id, inode, false).unwrap().unwrap();

        // queued_dirty_pages is a scheduling hint.  The entry state transition,
        // not this aggregate counter, serializes migration ownership.  A stale
        // hint must therefore not turn a uniquely claimed entry into a fatal
        // migration error.
        inode_map.queued_dirty_pages.store(0, Ordering::Release);

        let claims = directory
            .claim_ready_entries_for_worker(fs_id, 0, 4)
            .unwrap();
        assert_eq!(claims.len(), 1);
        assert_eq!(claims[0].entry().page_count(), 4);
    }

    #[ktest]
    fn rnvpce_entry_snapshot_tracks_published_ssd_mapping() {
        let record = NvRedirectExtentRecord::new(
            0xba,
            91,
            12,
            2,
            2200,
            NvRedirectLatestState::NvLatestSsdUnallocated,
        )
        .unwrap();
        let entry = DirtyNvExtentEntry::new(record).unwrap();

        entry
            .publish_latest_state(NvRedirectLatestState::NvLatestSsdMapped)
            .unwrap();

        assert_eq!(
            entry.record_snapshot().unwrap().latest_state().unwrap(),
            NvRedirectLatestState::NvLatestSsdMapped
        );
    }

    #[ktest]
    fn rnvpce_running_inode_records_rerun_without_duplicate_queue_entry() {
        let fs_id = 0xaa;
        let inode = 62;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 1).unwrap();

        let entry = dirty_entry(fs_id, inode, 0, 1, 800, 8000);
        directory.publish_dirty_entry(entry.clone()).unwrap();
        let inode_map = directory.inode_map(fs_id, inode, false).unwrap().unwrap();
        let workers = directory.migration_worker_set(fs_id).unwrap();

        assert!(workers.pop_ready_inode(0).unwrap().is_some());
        workers.ensure_dirty_ready(&inode_map);
        assert!(
            workers.pop_ready_inode(0).unwrap().is_none(),
            "foreground publication must mark a running inode for rerun instead of queueing it twice"
        );
        workers.finish_inode_turn(&inode_map, 0, false);
        assert!(workers.pop_ready_inode(0).unwrap().is_some());
        workers.finish_inode_turn(&inode_map, 0, false);
        assert!(workers.pop_ready_inode(0).unwrap().is_none());
    }

    #[ktest]
    fn rnvpce_worker_claim_visits_only_ready_entries() {
        let fs_id = 0xab;
        let inode = 63;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 1).unwrap();

        for logical_start in 0..32 {
            directory
                .publish_dirty_entry(dirty_entry(
                    fs_id,
                    inode,
                    logical_start,
                    1,
                    900 + logical_start,
                    9000 + logical_start,
                ))
                .unwrap();
        }
        let active = directory
            .claim_ready_entries_for_worker(fs_id, 0, 32)
            .unwrap();
        assert_eq!(active.len(), 32);

        directory
            .publish_dirty_entry(dirty_entry(fs_id, inode, 32, 1, 932, 9032))
            .unwrap();
        let visits_before = directory.candidate_entry_visits_for_test(fs_id, inode);
        let next = directory
            .claim_ready_entries_for_worker(fs_id, 0, 1)
            .unwrap();
        assert_eq!(next.len(), 1);
        assert_eq!(next[0].entry().logical_start(), 32);
        assert_eq!(
            directory.candidate_entry_visits_for_test(fs_id, inode) - visits_before,
            1,
            "the worker must pop the exact ready entry instead of rescanning active entries"
        );
        drop(active);
    }

    #[ktest]
    fn rnvpce_stale_worker_yields_after_inode_owner_turnover() {
        let fs_id = 0xac;
        let inode = 64;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();

        let entry = dirty_entry(fs_id, inode, 0, 1, 1000, 10000);
        directory.publish_dirty_entry(entry).unwrap();
        let inode_map = directory.inode_map(fs_id, inode, false).unwrap().unwrap();
        let workers = directory.migration_worker_set(fs_id).unwrap();
        let old_owner = workers.owner(&inode_map).unwrap();
        let new_owner = (old_owner + 1) % workers.worker_count();
        inode_map.migration.lock().owner = Some(new_owner);
        inode_map
            .migration_owner
            .store(new_owner, Ordering::Release);

        assert_eq!(
            workers.claim_pages(&inode_map, old_owner, 1).unwrap(),
            false,
            "a stale worker turn must yield instead of failing the filesystem"
        );
        assert_eq!(inode_map.queued_dirty_pages.load(Ordering::Acquire), 1);
    }

    #[ktest]
    fn rnvpce_candidate_diagnostics_distinguish_empty_stale_and_busy_entries() {
        let fs_id = 0xb7;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();
        let workers = directory.migration_worker_set(fs_id).unwrap();

        assert!(workers.pop_ready_inode(0).unwrap().is_none());
        assert_eq!(workers.snapshot(0).unwrap().ready_inode_empty, 1);

        let stale = dirty_entry(fs_id, 80, 0, 1, 1800, 18000);
        directory.publish_dirty_entry(stale).unwrap();
        let stale_map = directory.inode_map(fs_id, 80, false).unwrap().unwrap();
        let stale_owner = workers.owner(&stale_map).unwrap();
        let new_owner = (stale_owner + 1) % workers.worker_count();
        stale_map.migration.lock().owner = Some(new_owner);
        stale_map
            .migration_owner
            .store(new_owner, Ordering::Release);
        assert!(workers.pop_ready_inode(stale_owner).unwrap().is_none());
        assert_eq!(
            workers.snapshot(stale_owner).unwrap().ready_inode_invalid,
            1
        );

        let busy = dirty_entry(fs_id, 81, 0, 1, 1900, 19000);
        directory.publish_dirty_entry(busy.clone()).unwrap();
        let busy_owner = directory.owner_worker(fs_id, 81).unwrap();
        let extension = busy.begin_extension(1, 2).unwrap();
        assert!(
            directory
                .claim_ready_entries_for_worker(fs_id, busy_owner, 1)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            workers.snapshot(busy_owner).unwrap().entry_state_conflicts,
            1
        );
        extension.abort();
    }

    #[ktest]
    fn rnvpce_redirect_publication_reuses_inode_worker_binding() {
        let fs_id = 0xb8;
        let inode = 82;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();

        directory
            .publish_dirty_entry(dirty_entry(fs_id, inode, 0, 1, 2000, 20000))
            .unwrap();
        let lookups_after_first = directory.migration_worker_table_lookups_for_test();
        directory
            .publish_dirty_entry(dirty_entry(fs_id, inode, 1, 1, 2001, 20001))
            .unwrap();

        assert_eq!(
            directory.migration_worker_table_lookups_for_test(),
            lookups_after_first,
            "publishing another entry for the same inode must not revisit the global worker table"
        );
    }

    #[ktest]
    fn rnvpce_pressure_rebalances_one_whole_queued_inode() {
        let fs_id = 0xae;
        let inode = 66;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();

        directory
            .publish_dirty_entry(dirty_entry(fs_id, inode, 0, 8, 1200, 12000))
            .unwrap();
        let old_owner = directory.owner_worker(fs_id, inode).unwrap();
        let helper = (old_owner + 1) % 2;

        assert!(directory.rebalance_migration_inode(fs_id, helper).unwrap());
        assert_eq!(directory.owner_worker(fs_id, inode), Some(helper));
        assert_eq!(
            directory
                .migration_worker_load_snapshot(fs_id, old_owner)
                .unwrap()
                .queued_dirty_pages,
            0
        );
        let helper_load = directory
            .migration_worker_load_snapshot(fs_id, helper)
            .unwrap();
        assert_eq!(helper_load.queued_dirty_pages, 8);
        assert_eq!(helper_load.owned_inodes, 1);
        assert!(
            directory
                .claim_ready_entries_for_worker(fs_id, old_owner, 8)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            directory
                .claim_ready_entries_for_worker(fs_id, helper, 8)
                .unwrap()
                .len(),
            1
        );
    }

    #[ktest]
    fn rnvpce_rebalance_requires_one_batch_of_pressure_reduction() {
        let fs_id = 0xb2;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();

        directory
            .publish_dirty_entry(dirty_entry(fs_id, 70, 0, 8, 1600, 16000))
            .unwrap();
        let helper = directory.owner_worker(fs_id, 70).unwrap();
        directory
            .publish_dirty_entry(dirty_entry(fs_id, 71, 0, 1, 1700, 17000))
            .unwrap();
        let victim_owner = directory.owner_worker(fs_id, 71).unwrap();
        assert_ne!(helper, victim_owner);

        assert!(
            !directory.rebalance_migration_inode(fs_id, helper).unwrap(),
            "moving one page to a worker that already owns the heavier inode increases pressure"
        );
        assert_eq!(directory.owner_worker(fs_id, 71), Some(victim_owner));
    }

    #[ktest]
    fn rnvpce_pressure_rebalance_refuses_running_inode() {
        let fs_id = 0xaf;
        let inode = 67;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();
        directory
            .publish_dirty_entry(dirty_entry(fs_id, inode, 0, 1, 1300, 13000))
            .unwrap();
        let inode_map = directory.inode_map(fs_id, inode, false).unwrap().unwrap();
        let workers = directory.migration_worker_set(fs_id).unwrap();
        let owner = workers.owner(&inode_map).unwrap();
        let helper = (owner + 1) % 2;
        assert!(workers.pop_ready_inode(owner).unwrap().is_some());

        assert!(!directory.rebalance_migration_inode(fs_id, helper).unwrap());
        assert_eq!(directory.owner_worker(fs_id, inode), Some(owner));
    }

    #[ktest]
    fn rnvpce_pressure_rebalance_refuses_in_flight_inode() {
        let fs_id = 0xb0;
        let inode = 68;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();
        directory
            .publish_dirty_entry(dirty_entry(fs_id, inode, 0, 1, 1400, 14000))
            .unwrap();
        directory
            .publish_dirty_entry(dirty_entry(fs_id, inode, 2, 1, 1402, 14002))
            .unwrap();
        let owner = directory.owner_worker(fs_id, inode).unwrap();
        let helper = (owner + 1) % 2;
        let leases = directory
            .claim_ready_entries_for_worker(fs_id, owner, 1)
            .unwrap();
        assert_eq!(leases.len(), 1);

        assert!(!directory.rebalance_migration_inode(fs_id, helper).unwrap());
        assert_eq!(directory.owner_worker(fs_id, inode), Some(owner));
        drop(leases);
    }

    #[ktest]
    fn rnvpce_pressure_rebalance_refuses_completion_or_reclaim_pending_inode() {
        let fs_id = 0xb1;
        let inode = 69;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();
        directory
            .publish_dirty_entry(dirty_entry(fs_id, inode, 0, 1, 1500, 15000))
            .unwrap();
        let owner = directory.owner_worker(fs_id, inode).unwrap();
        let helper = (owner + 1) % 2;
        let inode_map = directory.inode_map(fs_id, inode, false).unwrap().unwrap();

        inode_map.migration.lock().completion_pending_pages = 1;
        assert!(!directory.rebalance_migration_inode(fs_id, helper).unwrap());
        assert_eq!(directory.owner_worker(fs_id, inode), Some(owner));

        {
            let mut migration = inode_map.migration.lock();
            migration.completion_pending_pages = 0;
            migration.reclaim_pending_pages = 1;
        }
        assert!(!directory.rebalance_migration_inode(fs_id, helper).unwrap());
        assert_eq!(directory.owner_worker(fs_id, inode), Some(owner));
    }

    #[ktest]
    fn rnvpce_dirty_index_claims_entries_in_logical_order() {
        let fs_id = 0xad;
        let inode = 65;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 1).unwrap();

        for logical_start in [4, 0, 2] {
            directory
                .publish_dirty_entry(dirty_entry(
                    fs_id,
                    inode,
                    logical_start,
                    1,
                    1100 + logical_start,
                    11000 + logical_start,
                ))
                .unwrap();
        }
        let claims = directory
            .claim_ready_entries_for_worker(fs_id, 0, 3)
            .unwrap();
        assert_eq!(
            claims
                .iter()
                .map(|lease| lease.entry().logical_start())
                .collect::<Vec<_>>(),
            vec![0, 2, 4]
        );
    }

    #[ktest]
    fn rnvpce_abort_requeue_serializes_with_owner_turnover() {
        let fs_id = 0xa7;
        let inode = 61;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();

        let entry = dirty_entry(fs_id, inode, 0, 1, 700, 7000);
        directory.publish_dirty_entry(entry.clone()).unwrap();
        let lock_acquisitions_before = directory.migration_lock_acquisitions_for_test(fs_id, inode);
        let extension = entry.begin_extension(1, 2).unwrap();
        directory.abort_entry_extension(extension, true);

        assert_eq!(
            directory.migration_lock_acquisitions_for_test(fs_id, inode),
            lock_acquisitions_before + 1,
            "abort requeue must serialize ready state with owner release and reassignment"
        );
    }

    #[ktest]
    fn rnvpce_batch_activation_registers_pages_before_dirty_visibility() {
        let fs_id = 0xa5;
        let inode = 50;
        let directory = RedirectDirectory::new().unwrap();
        let entries = [
            publishing_entry(fs_id, inode, 0, 4, 500, 5000),
            publishing_entry(fs_id, inode, 4, 4, 504, 5004),
        ];
        directory.prepare_entries(&entries).unwrap();
        directory.configure_migration_workers(fs_id, 1).unwrap();

        directory
            .activate_prepared_entries_atomically(&entries)
            .unwrap();
        let claims = directory
            .claim_ready_entries_for_worker(fs_id, 0, 8)
            .unwrap();
        assert_eq!(claims.len(), 2);
        let load = directory.migration_worker_load_snapshot(fs_id, 0).unwrap();
        assert_eq!(load.queued_dirty_pages, 0);
        assert_eq!(load.in_flight_pages, 8);
    }

    #[ktest]
    fn rnvpce_orderless_migration_interleavings() {
        let fs_id = 0xa6;
        let inode = 51;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 1).unwrap();
        let entry = dirty_entry(fs_id, inode, 0, 4, 600, 6000);
        directory.publish_dirty_entry(entry.clone()).unwrap();

        let lease = directory
            .claim_ready_entries_for_worker(fs_id, 0, 4)
            .unwrap()
            .remove(0);
        assert_eq!(entry.state(), NvExtentEntryState::Migrating);
        entry.release_migration_io_pin().unwrap();
        assert_eq!(
            entry.begin_extension(4, 5).err().unwrap().error(),
            Errno::EBUSY
        );
        {
            let _foreground = entry.try_write().unwrap();
        }
        assert!(!directory.complete_entry(&lease).unwrap());
        assert_eq!(entry.state(), NvExtentEntryState::Dirty);
        let load = directory.migration_worker_load_snapshot(fs_id, 0).unwrap();
        assert_eq!(load.in_flight_pages, 0);
        assert_eq!(load.queued_dirty_pages, 4);
    }

    #[ktest]
    fn rnvpce_inode_owner_releases_only_after_final_entry() {
        let fs_id = 0xa2;
        let inode = 20;
        let directory = RedirectDirectory::new().unwrap();
        directory.configure_migration_workers(fs_id, 2).unwrap();

        let entry = dirty_entry(fs_id, inode, 0, 2, 300, 3000);
        directory.publish_dirty_entry(entry).unwrap();
        let old_owner = directory.owner_worker(fs_id, inode).unwrap();
        let mut leases = directory
            .claim_ready_entries_for_worker(fs_id, old_owner, 2)
            .unwrap();
        let lease = leases.pop().unwrap();
        directory.complete_entry(&lease).unwrap();
        lease.begin_reclaim_and_wait_for_readers().unwrap();
        directory.remove_reclaimed_entry(&lease).unwrap();
        lease.finish_reclaim().unwrap();
        assert_eq!(directory.owner_worker(fs_id, inode), None);

        let replacement = dirty_entry(fs_id, inode, 2, 2, 302, 3002);
        directory.publish_dirty_entry(replacement).unwrap();
        let new_owner = directory.owner_worker(fs_id, inode).unwrap();
        assert_ne!(
            new_owner, old_owner,
            "tie-breaking must rotate after release"
        );
    }

    #[ktest]
    fn rnvpce_recovered_entries_are_assigned_when_workers_register() {
        let fs_id = 0xa3;
        let directory = RedirectDirectory::new().unwrap();
        directory
            .publish_dirty_entry(dirty_entry(fs_id, 30, 0, 2, 400, 4000))
            .unwrap();
        assert_eq!(directory.owner_worker(fs_id, 30), None);

        directory.configure_migration_workers(fs_id, 2).unwrap();
        let owner = directory.owner_worker(fs_id, 30).unwrap();
        let claimed = directory
            .claim_ready_entries_for_worker(fs_id, owner, 2)
            .unwrap();
        assert_eq!(claimed.len(), 1);
        assert_eq!(
            directory
                .claim_ready_entries_for_worker(fs_id, owner, 2)
                .unwrap()
                .len(),
            0,
            "recovery registration must queue an entry only once"
        );
    }

    fn handle(
        slot: u64,
        allocation_seq: u64,
        logical_version: u64,
        target: u64,
    ) -> DescriptorHandle {
        DescriptorHandle {
            reference: PersistentObjectRef::new(slot, allocation_seq).unwrap(),
            logical_version,
            state: NvObjectState::NvDirty,
            ssd_target: target,
            migration_target: false,
        }
    }

    fn extent_entries(
        fs_id: u64,
        inode: u64,
        logical_start: u64,
        nv_slot_start: u64,
        pages: usize,
    ) -> Vec<(PageKey, DescriptorHandle)> {
        (0..pages)
            .map(|offset| {
                let offset = offset as u64;
                (
                    PageKey::new(fs_id, inode, logical_start + offset),
                    handle(
                        nv_slot_start + offset,
                        1000 + offset,
                        1,
                        10_000 + logical_start + offset,
                    ),
                )
            })
            .collect()
    }

    fn dirty_migration_extent_accepts_one_and_128_pages() {
        for pages in [1, 128] {
            let entries = extent_entries(1, 2, 0, 100, pages);
            let partition = redirect_partition_index(entries[0].0);
            let extent = DirtyMigrationExtent::try_new(partition, entries).unwrap();
            assert_eq!(extent.logical_start(), 0);
            assert_eq!(extent.len(), pages);
            assert_eq!(extent.nv_base_slot(), 100);
        }
    }

    fn dirty_migration_extent_rejects_zero_and_129_pages() {
        assert_eq!(
            DirtyMigrationExtent::try_new(0, Vec::new())
                .unwrap_err()
                .error(),
            Errno::EINVAL
        );
        let entries = extent_entries(1, 2, 0, 100, 129);
        let partition = redirect_partition_index(entries[0].0);
        assert_eq!(
            DirtyMigrationExtent::try_new(partition, entries)
                .unwrap_err()
                .error(),
            Errno::E2BIG
        );
    }

    fn dirty_migration_extent_rejects_discontinuities() {
        let mut logical = extent_entries(1, 2, 0, 100, 3);
        logical[1].0 = PageKey::new(1, 2, 7);
        let partition = redirect_partition_index(logical[0].0);
        assert!(DirtyMigrationExtent::try_new(partition, logical).is_err());

        let mut physical = extent_entries(1, 2, 0, 100, 3);
        physical[1].1.reference = PersistentObjectRef::new(900, 1001).unwrap();
        let partition = redirect_partition_index(physical[0].0);
        assert!(DirtyMigrationExtent::try_new(partition, physical).is_err());

        let mut owner = extent_entries(1, 2, 0, 100, 3);
        owner[1].0 = PageKey::new(1, 3, 1);
        let partition = redirect_partition_index(owner[0].0);
        assert!(DirtyMigrationExtent::try_new(partition, owner).is_err());
    }

    fn dirty_migration_extent_caps_merge_and_splits_on_a_hole() {
        let entries = extent_entries(1, 2, 0, 100, 256);
        let extents = build_dirty_migration_extents(entries.clone()).unwrap();
        assert_eq!(
            extents
                .iter()
                .map(DirtyMigrationExtent::len)
                .collect::<Vec<_>>(),
            vec![128, 128]
        );

        let first_extent: Vec<_> = entries.iter().copied().take(128).collect();
        let without_middle = first_extent
            .iter()
            .copied()
            .filter(|(key, _)| key.page_index != 64)
            .collect();
        let split = build_dirty_migration_extents(without_middle).unwrap();
        assert_eq!(
            split
                .iter()
                .map(DirtyMigrationExtent::len)
                .collect::<Vec<_>>(),
            vec![64, 63]
        );

        let rebuilt = build_dirty_migration_extents(first_extent).unwrap();
        assert_eq!(
            rebuilt
                .iter()
                .map(DirtyMigrationExtent::len)
                .collect::<Vec<_>>(),
            vec![128]
        );
    }

    fn dirty_migration_extent_rejects_partition_crossing() {
        let entries = extent_entries(1, 2, REDIRECT_PARTITION_PAGES - 1, 100, 2);
        let partition = redirect_partition_index(entries[0].0);
        assert_ne!(partition, redirect_partition_index(entries[1].0));
        assert!(DirtyMigrationExtent::try_new(partition, entries).is_err());
    }

    #[ktest]
    fn rnvpce_dirty_migration_extents() {
        dirty_migration_extent_accepts_one_and_128_pages();
        dirty_migration_extent_rejects_zero_and_129_pages();
        dirty_migration_extent_rejects_discontinuities();
        dirty_migration_extent_caps_merge_and_splits_on_a_hole();
        dirty_migration_extent_rejects_partition_crossing();
    }

    fn dirty_extent_index_claims_without_page_scan_or_split() {
        let directory = RedirectDirectory::new().unwrap();
        directory
            .rebuild(extent_entries(0x55, 7, 0, 1000, 256))
            .unwrap();

        assert!(directory.claim_ready_extents(0x55, 127).unwrap().is_empty());
        let mut first = directory.claim_ready_extents(0x55, 128).unwrap();
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].extent().len(), 128);
        assert_eq!(directory.candidate_extent_visits_for_test(), 1);

        let second = directory.claim_ready_extents(0x55, 128).unwrap();
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].extent().logical_start(), 128);
        assert!(directory.claim_ready_extents(0x55, 128).unwrap().is_empty());

        directory.requeue_extent(first.remove(0)).unwrap();
        let retried = directory.claim_ready_extents(0x55, 128).unwrap();
        assert_eq!(retried.len(), 1);
        assert_eq!(retried[0].extent().logical_start(), 0);
    }

    fn dirty_extent_index_updates_only_affected_partition() {
        let directory = RedirectDirectory::new().unwrap();
        for page in 0..3 {
            directory
                .install_committed(
                    PageKey::new(0x66, 8, page),
                    handle(2000 + page, 3000 + page, 1, 4000 + page),
                )
                .unwrap();
        }
        let claimed = directory.claim_ready_extents(0x66, 128).unwrap();
        assert_eq!(claimed.len(), 1);
        assert_eq!(claimed[0].extent().len(), 3);
        assert_eq!(directory.candidate_extent_visits_for_test(), 1);
    }

    fn dirty_extent_batch_remove_does_not_rebuild_partition() {
        let directory = RedirectDirectory::new().unwrap();
        let entries = extent_entries(0x67, 8, 0, 2100, 32);
        directory.rebuild(entries.clone()).unwrap();
        directory.reset_dirty_extent_rebuilds_for_test();

        assert_eq!(directory.compare_remove_batch(&entries), entries.len());
        assert_eq!(directory.dirty_extent_rebuilds_for_test(), 0);
        assert!(directory.claim_ready_extents(0x67, 128).unwrap().is_empty());
    }

    fn dirty_extent_recovery_rebuild_is_order_independent() {
        let directory = RedirectDirectory::new().unwrap();
        let mut shuffled = extent_entries(0x77, 9, 0, 5000, 128);
        shuffled.reverse();
        directory.rebuild(shuffled).unwrap();
        let claimed = directory.claim_ready_extents(0x77, 128).unwrap();
        assert_eq!(claimed.len(), 1);
        assert_eq!(claimed[0].extent().logical_start(), 0);
        assert_eq!(claimed[0].extent().len(), 128);
    }

    fn dirty_extent_lease_blocks_only_its_logical_range() {
        let directory = RedirectDirectory::new().unwrap();
        directory
            .rebuild(extent_entries(0x88, 10, 0, 6000, 4))
            .unwrap();
        let lease = directory.claim_ready_extents(0x88, 4).unwrap().remove(0);
        let conflict = directory
            .first_claimed_overlap(0x88, 10, 0, 4)
            .expect("claimed extent overlaps its exact range");
        assert_eq!((conflict.logical_start, conflict.logical_end), (0, 4));
        assert_eq!(conflict.generation, lease.generation());
        assert!(directory.first_claimed_overlap(0x88, 10, 4, 4).is_none());
        assert_eq!(
            directory
                .reserve_versions(&[PageKey::new(0x88, 10, 2)])
                .unwrap_err()
                .error(),
            Errno::EBUSY
        );
        let outside = directory
            .reserve_versions(&[PageKey::new(0x88, 10, 8)])
            .unwrap();
        directory.abort_reserved(&outside).unwrap();
        directory.requeue_extent(lease).unwrap();
    }

    #[ktest]
    fn rnvpce_dirty_extent_index() {
        dirty_extent_index_claims_without_page_scan_or_split();
        dirty_extent_index_updates_only_affected_partition();
        dirty_extent_batch_remove_does_not_rebuild_partition();
        dirty_extent_recovery_rebuild_is_order_independent();
        dirty_extent_lease_blocks_only_its_logical_range();
    }

    #[ktest]
    fn redirect_reservations_serialize_the_same_page() {
        let directory = RedirectDirectory::new().unwrap();
        let key = PageKey::new(1, 2, 3);
        let first = directory.reserve_versions(&[key]).unwrap();
        assert_eq!(first.logical_version(key), Some(1));
        assert_eq!(
            directory.reserve_versions(&[key]).unwrap_err().error(),
            Errno::EBUSY
        );

        directory.abort_reserved(&first).unwrap();
        let second = directory.reserve_versions(&[key]).unwrap();
        directory
            .commit_reserved(&second, &[(key, handle(11, 101, 1, 1003))])
            .unwrap();
        assert_eq!(directory.lookup(key), Some(handle(11, 101, 1, 1003)));
        let third = directory.reserve_versions(&[key]).unwrap();
        assert_eq!(third.logical_version(key), Some(2));
    }

    #[ktest]
    fn redirect_ranges_merge_only_compatible_contiguous_pages() {
        let directory = RedirectDirectory::new().unwrap();
        let entries: Vec<_> = (0..32)
            .map(|page| {
                (
                    PageKey::new(7, 8, page),
                    handle(100 + page, 1000 + page * 3, 1, 10_000 + page),
                )
            })
            .collect();
        directory.rebuild(entries.clone()).unwrap();

        let ranges = directory.dirty_ranges(64);
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].logical_start, 0);
        assert_eq!(ranges[0].pages.len(), 32);
        for (page, descriptor) in ranges[0].pages.iter().enumerate() {
            assert_eq!(descriptor.reference.slot(), Some(100 + page as u64));
            assert_eq!(
                descriptor.reference.allocation_seq(),
                1000 + page as u64 * 3
            );
        }

        let discontinuous = handle(500, 2000, 2, 20_000);
        directory
            .install_committed(PageKey::new(7, 8, 16), discontinuous)
            .unwrap();
        let ranges = directory.dirty_ranges(64);
        assert_eq!(
            ranges
                .iter()
                .map(|range| range.pages.len())
                .collect::<Vec<_>>(),
            vec![16, 1, 15]
        );
    }

    #[ktest]
    fn redirect_partial_overwrite_splits_only_dram_ranges() {
        let directory = RedirectDirectory::new().unwrap();
        directory
            .rebuild((0..8).map(|page| {
                (
                    PageKey::new(9, 10, page),
                    handle(200 + page, 300 + page, 1, 400 + page),
                )
            }))
            .unwrap();

        directory
            .install_committed(PageKey::new(9, 10, 4), handle(900, 901, 2, 404))
            .unwrap();
        assert_eq!(
            directory
                .dirty_ranges(16)
                .iter()
                .map(|range| range.pages.len())
                .collect::<Vec<_>>(),
            vec![4, 1, 3]
        );
    }

    #[ktest]
    fn redirect_exact_remove_preserves_newer_generation() {
        let directory = RedirectDirectory::new().unwrap();
        let key = PageKey::new(11, 12, 13);
        let old = handle(10, 20, 1, 30);
        let new = handle(11, 21, 2, 30);
        directory.install_committed(key, old).unwrap();
        directory.install_committed(key, new).unwrap();

        assert!(!directory.compare_remove(key, old));
        assert_eq!(directory.lookup(key), Some(new));
        assert!(directory.compare_remove(key, new));
        assert_eq!(directory.lookup(key), None);
    }

    #[ktest]
    fn redirect_dirty_range_splits_at_partition_and_budget_boundaries() {
        let directory = RedirectDirectory::new().unwrap();
        directory
            .rebuild((250..270).map(|page| {
                (
                    PageKey::new(13, 14, page),
                    handle(1000 + page, 2000 + page, 1, 3000 + page),
                )
            }))
            .unwrap();

        let ranges = directory.dirty_ranges(10);
        assert_eq!(
            ranges.iter().map(|range| range.pages.len()).sum::<usize>(),
            10
        );
        assert_eq!(
            ranges
                .iter()
                .map(|range| range.pages.len())
                .collect::<Vec<_>>(),
            vec![6, 4]
        );
        let pages: Vec<_> = ranges
            .iter()
            .flat_map(|range| {
                (0..range.pages.len()).map(move |offset| range.logical_start + offset as u64)
            })
            .collect();
        assert_eq!(pages, (250..260).collect::<Vec<_>>());
    }
}
