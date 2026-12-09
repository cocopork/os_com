// SPDX-License-Identifier: MPL-2.0

use core::ops::Range;

use aster_block::bio::{BioQueueAffinity, BioSegment, BioStatus};

use crate::{fs::rnvpc::redirect_index::NvExtentEntryLease, prelude::*};

/// Block-device limits used by the generic submission builder.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RtioIoLimits {
    pub(crate) submission_queues: u16,
    pub(crate) max_segments_per_bio: usize,
}

/// SSD ranges assigned to one redirect entry.
pub(crate) struct RtioEntryTargets {
    pub(crate) lease_index: usize,
    pub(crate) ranges: Vec<Range<u64>>,
}

/// Filesystem-owned allocation leases plus their generic target description.
pub(crate) struct PreparedTargets<L> {
    pub(crate) allocation_leases: Vec<L>,
    pub(crate) entries: Vec<RtioEntryTargets>,
}

/// One physical request constructed by rTIO.
pub(crate) struct RtioSubmission {
    pub(crate) target_block: u64,
    pub(crate) segments: Vec<BioSegment>,
    pub(crate) affinity: BioQueueAffinity,
}

/// Completion callback passed to the filesystem's block submission hook.
pub(crate) type RtioCompletion = Box<dyn FnOnce(BioStatus) + Send + Sync + 'static>;

/// SSD mapping publication requested by the legacy WAL pipeline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RtioWalPageMapping {
    pub(crate) inode: u64,
    pub(crate) page_index: u64,
    pub(crate) target_block: u64,
}

/// Filesystem-specific operations and opaque runtime object factories.
///
/// Associated runtime types keep EXT4 allocation and cache types out of the
/// generic rTIO module while allowing the manager to own their queues.
pub(crate) trait RtioFilesystemOps: Send + Sync + Sized + 'static {
    type AllocationLease: Send + 'static;
    type MappingBatch: Send + 'static;
    type WorkerRuntime: Send + Sync + 'static;
    type Durability: Send + Sync + 'static;
    type CompletionQueue: Send + Sync + 'static;
    type ReclaimQueue: Send + Sync + 'static;
    type Profile: Send + Sync + 'static;

    fn io_limits(&self) -> Result<RtioIoLimits>;

    fn make_worker_runtime(
        &self,
        worker_id: usize,
        trigger: Arc<ostd::sync::WaitQueue>,
    ) -> Self::WorkerRuntime;
    fn make_durability(&self) -> Self::Durability;
    fn make_completion_queue(&self) -> Self::CompletionQueue;
    fn make_reclaim_queue(&self, worker_count: usize) -> Result<Self::ReclaimQueue>;
    fn make_profile(&self, worker_count: usize, submission_queues: u16) -> Self::Profile;

    fn prepare_ssd_targets(
        &self,
        _entries: &[NvExtentEntryLease],
    ) -> Result<PreparedTargets<Self::AllocationLease>> {
        return_errno_with_message!(Errno::ENOSYS, "rTIO target preparation is not installed")
    }

    fn install_ssd_mappings(
        &self,
        _entries: &[NvExtentEntryLease],
        _targets: &PreparedTargets<Self::AllocationLease>,
    ) -> Result<Self::MappingBatch> {
        return_errno_with_message!(Errno::ENOSYS, "rTIO mapping installation is not installed")
    }

    fn commit_ssd_mappings(
        &self,
        _entries: &[NvExtentEntryLease],
        _mappings: &Self::MappingBatch,
    ) -> Result<()> {
        return_errno_with_message!(Errno::ENOSYS, "rTIO mapping commit is not installed")
    }

    fn submit_data(
        &self,
        _submission: RtioSubmission,
        _completion: RtioCompletion,
    ) -> Result<()> {
        return_errno_with_message!(Errno::ENOSYS, "rTIO data submission is not installed")
    }

    fn flush_device(&self) -> Result<()>;

    fn publish_wal_page_mapping(&self, _mapping: &RtioWalPageMapping) -> Result<()> {
        return_errno_with_message!(Errno::ENOSYS, "rTIO WAL publication is not installed")
    }

    fn publish_clean_cache(&self, _entries: &[NvExtentEntryLease]) -> Result<usize> {
        Ok(0)
    }

    fn detach_reclaimed_cache(&self, _entries: &[NvExtentEntryLease]) -> Result<()> {
        Ok(())
    }
}
