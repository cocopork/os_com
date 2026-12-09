// SPDX-License-Identifier: MPL-2.0

//! Filesystem-independent runtime state for rNVPC-to-block-device migration.
//!
//! The manager owns scheduling and queue state.  Filesystem-specific target
//! allocation, metadata publication, cache handling, and I/O submission are
//! supplied by [`RtioFilesystemOps`].

mod filesystem_ops;
mod manager;
mod reclaim;

pub(crate) use filesystem_ops::{
    PreparedTargets, RtioCompletion, RtioEntryTargets, RtioFilesystemOps, RtioIoLimits,
    RtioSubmission, RtioWalPageMapping,
};
pub(crate) use manager::{
    MigrationGate, MigrationPermit, MigrationQuiesceGuard, RtioConfig, RtioManager,
};
pub(crate) use reclaim::ReclaimQueueSet;
#[cfg(ktest)]
pub(crate) use reclaim::assert_queue_contract;
