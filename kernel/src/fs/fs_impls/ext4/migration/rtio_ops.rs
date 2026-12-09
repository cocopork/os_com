// SPDX-License-Identifier: MPL-2.0

//! EXT4 adapter for the filesystem-independent rTIO runtime.

use aster_block::bio::BioStatus;
use io_util::batch::IoBatch;

use super::{
    CompletionQueue, DurabilityArbiter, ReclaimQueue, RtioWorkerRuntime, SsdMappingBatch,
    reclaim_queue,
};
use crate::{
    fs::{
        fs_impls::ext4::{
            block_group::AllocationGroupLease, fs::Ext4, pipeline_profile::RtioQueueProfile,
        },
        rnvpc::rtio::{
            PreparedTargets, RtioCompletion, RtioEntryTargets, RtioFilesystemOps, RtioIoLimits,
            RtioManager, RtioSubmission,
        },
    },
    prelude::*,
};

pub(in crate::fs::fs_impls::ext4) type Ext4RtioManager = RtioManager<Ext4RtioOps>;

/// Restricts the generic runtime to the operations explicitly exposed by EXT4.
pub(in crate::fs::fs_impls::ext4) struct Ext4RtioOps {
    fs: Weak<Ext4>,
}

impl Ext4RtioOps {
    pub(in crate::fs::fs_impls::ext4) const fn new(fs: Weak<Ext4>) -> Self {
        Self { fs }
    }

    pub(super) fn fs(&self) -> Result<Arc<Ext4>> {
        self.fs
            .upgrade()
            .ok_or_else(|| Error::with_message(Errno::ESHUTDOWN, "EXT4 is unmounted"))
    }
}

impl RtioFilesystemOps for Ext4RtioOps {
    type AllocationLease = AllocationGroupLease;
    type MappingBatch = SsdMappingBatch;
    type WorkerRuntime = Arc<RtioWorkerRuntime>;
    type Durability = Arc<DurabilityArbiter>;
    type CompletionQueue = CompletionQueue;
    type ReclaimQueue = ReclaimQueue;
    type Profile = RtioQueueProfile;

    fn io_limits(&self) -> Result<RtioIoLimits> {
        let fs = self.fs()?;
        let metadata = fs.block_device().metadata();
        Ok(RtioIoLimits {
            submission_queues: metadata.nr_submission_queues,
            max_segments_per_bio: metadata.max_nr_segments_per_bio,
        })
    }

    fn make_worker_runtime(
        &self,
        worker_id: usize,
        trigger: Arc<ostd::sync::WaitQueue>,
    ) -> Self::WorkerRuntime {
        RtioWorkerRuntime::new(worker_id, trigger)
    }

    fn make_durability(&self) -> Self::Durability {
        Arc::new(DurabilityArbiter::new())
    }

    fn make_completion_queue(&self) -> Self::CompletionQueue {
        Arc::new(SpinLock::new(VecDeque::new()))
    }

    fn make_reclaim_queue(&self, worker_count: usize) -> Result<Self::ReclaimQueue> {
        reclaim_queue(worker_count)
    }

    fn make_profile(&self, worker_count: usize, submission_queues: u16) -> Self::Profile {
        RtioQueueProfile::new(worker_count, submission_queues)
    }

    fn prepare_ssd_targets(
        &self,
        entries: &[crate::fs::rnvpc::redirect_index::NvExtentEntryLease],
    ) -> Result<PreparedTargets<Self::AllocationLease>> {
        let fs = self.fs()?;
        let allocation_leases = fs.prepare_migration_targets(entries)?;
        let mut prepared = Vec::with_capacity(entries.len());
        for (lease_index, lease) in entries.iter().enumerate() {
            prepared.push(RtioEntryTargets {
                lease_index,
                ranges: lease.entry().ssd_mapping_runs(),
            });
        }
        Ok(PreparedTargets {
            allocation_leases,
            entries: prepared,
        })
    }

    fn install_ssd_mappings(
        &self,
        entries: &[crate::fs::rnvpc::redirect_index::NvExtentEntryLease],
        _targets: &PreparedTargets<Self::AllocationLease>,
    ) -> Result<Self::MappingBatch> {
        let fs = self.fs()?;
        let batch = fs.build_ssd_mapping_batch(entries)?;
        fs.install_ssd_mapping_batch(&batch)?;
        Ok(batch)
    }

    fn commit_ssd_mappings(
        &self,
        entries: &[crate::fs::rnvpc::redirect_index::NvExtentEntryLease],
        mappings: &Self::MappingBatch,
    ) -> Result<()> {
        let fs = self.fs()?;
        fs.commit_ssd_mapping_batch(fs.rtio_ref().pool(), entries, mappings)
    }

    fn submit_data(
        &self,
        submission: RtioSubmission,
        completion: RtioCompletion,
    ) -> Result<()> {
        let fs = self.fs()?;
        let mut batch = IoBatch::new();
        fs.write_segments_on_queue_async(
            submission.target_block,
            submission.segments,
            submission.affinity,
            Some(completion),
            &mut batch,
        )
    }

    fn flush_device(&self) -> Result<()> {
        match self.fs()?.block_device().sync()? {
            BioStatus::Complete => Ok(()),
            _ => return_errno_with_message!(Errno::EIO, "rTIO device flush failed"),
        }
    }
}

#[cfg(ktest)]
mod tests {
    use ostd::prelude::ktest;

    use super::*;

    #[ktest]
    fn rnvpce_rtio_ops_rejects_dropped_ext4() {
        let ops = Ext4RtioOps::new(Weak::new());
        assert_eq!(ops.fs().err().unwrap().error(), Errno::ESHUTDOWN);
        assert_eq!(ops.io_limits().unwrap_err().error(), Errno::ESHUTDOWN);
    }
}
