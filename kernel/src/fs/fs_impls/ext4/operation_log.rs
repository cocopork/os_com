// SPDX-License-Identifier: MPL-2.0

//! Per-file and per-directory operation logs for delayed cross-media updates.
//!
//! The log is an in-memory ordering boundary.  A checkpoint owns the prefix
//! before its marker and may later persist that prefix in one batch.

use alloc::vec::Vec;
use core::{
    ops::Range,
    sync::atomic::{Ordering, fence},
};

pub(super) const OP_LOG_WINDOW_ENTRIES: usize = 256;
pub(super) const OP_LOG_WINDOW_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum FileOperation {
    Write { range: Range<u64> },
    Truncate { range: Range<u64> },
    Checkpoint { sequence: u64 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct VersionedFileOperation {
    pub(super) version: u64,
    pub(super) operation: FileOperation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct FileCheckpointBatch {
    /// Identity only: this does not preserve data or prove durability.
    pub(super) data_version: u64,
    pub(super) versioned_operations: Vec<VersionedFileOperation>,
    pub(super) sequence: u64,
    pub(super) operations: Vec<FileOperation>,
}

fn range_updated(entries: &[VersionedFileOperation], range: &Range<u64>, version: u64) -> bool {
    entries.iter().any(|entry| {
        if entry.version <= version {
            return false;
        }
        match &entry.operation {
            FileOperation::Write { range: newer } | FileOperation::Truncate { range: newer } => {
                range.start < newer.end && newer.start < range.end
            }
            FileOperation::Checkpoint { .. } => false,
        }
    })
}

/// Retains ownership until the sole consumer explicitly confirms success.
/// These range batches describe live work; they are not recovery records.
#[derive(Debug, Default)]
pub(super) struct FileCheckpointQueue {
    pending: Vec<FileCheckpointBatch>,
    claimed: bool,
}

impl FileCheckpointQueue {
    pub(super) fn range_updated_since(&self, range: &Range<u64>, version: u64) -> bool {
        self.pending
            .iter()
            .any(|batch| range_updated(&batch.versioned_operations, range, version))
    }

    pub(super) fn push(&mut self, batch: FileCheckpointBatch) {
        self.pending.push(batch);
    }

    pub(super) fn claim(&mut self) -> Option<FileCheckpointBatch> {
        if self.claimed {
            return None;
        }
        let batch = self.pending.first()?.clone();
        self.claimed = true;
        Some(batch)
    }

    /// Failure releases the claim while retaining the same oldest batch.
    pub(super) fn finish(&mut self, sequence: u64, success: bool) -> bool {
        if !self.claimed || self.pending.first().map(|b| b.sequence) != Some(sequence) {
            return false;
        }
        if success {
            self.pending.remove(0);
        }
        self.claimed = false;
        true
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum DirectoryOperation {
    Create { inode: u64 },
    Delete { inode: u64 },
    RenameOut { inode: u64, transaction: u64 },
    RenameIn { inode: u64, transaction: u64 },
    Checkpoint { sequence: u64 },
}

#[derive(Debug, Default)]
pub(super) struct FileOperationLog {
    entries: Vec<FileOperation>,
    next_sequence: u64,
    bytes: usize,
    data_version: u64,
    versioned_entries: Vec<VersionedFileOperation>,
}

impl FileOperationLog {
    /// Retires scheduling history after the serialized latest view is durable.
    pub(super) fn retire_durable_view(&mut self) {
        self.entries.clear();
        self.versioned_entries.clear();
        self.bytes = 0;
    }

    pub(super) fn range_updated_since(&self, range: &Range<u64>, version: u64) -> bool {
        range_updated(&self.versioned_entries, range, version)
    }

    pub(super) fn data_version(&self) -> u64 {
        self.data_version
    }

    pub(super) fn append_write(&mut self, range: Range<u64>) {
        self.append(FileOperation::Write { range });
    }

    pub(super) fn append_truncate(&mut self, range: Range<u64>) {
        self.append(FileOperation::Truncate { range });
    }

    pub(super) fn append_checkpoint(&mut self) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        self.append(FileOperation::Checkpoint { sequence });
        sequence
    }

    pub(super) fn pending(&self) -> &[FileOperation] {
        &self.entries
    }

    pub(super) fn checkpoint_needed(&self) -> bool {
        self.entries.len() >= OP_LOG_WINDOW_ENTRIES || self.bytes >= OP_LOG_WINDOW_BYTES
    }

    pub(super) fn take_before_checkpoint(&mut self, sequence: u64) -> Vec<FileOperation> {
        let Some(marker) = self
            .entries
            .iter()
            .position(|entry| *entry == FileOperation::Checkpoint { sequence })
        else {
            return Vec::new();
        };
        let drained: Vec<_> = self.entries.drain(..=marker).collect();
        self.versioned_entries.drain(..=marker);
        self.bytes = self
            .entries
            .len()
            .saturating_mul(core::mem::size_of::<FileOperation>());
        drained
    }

    pub(super) fn seal_checkpoint(&mut self, sequence: u64) -> Option<FileCheckpointBatch> {
        let versioned_prefix = self
            .entries
            .iter()
            .position(|entry| *entry == FileOperation::Checkpoint { sequence })
            .map(|marker| self.versioned_entries[..=marker].to_vec())
            .unwrap_or_default();
        let raw = self.take_before_checkpoint(sequence);
        if raw.is_empty() {
            return None;
        }
        let versioned_operations: Vec<_> = versioned_prefix
            .into_iter()
            .filter(|entry| !matches!(entry.operation, FileOperation::Checkpoint { .. }))
            .collect();
        let data_version = versioned_operations
            .last()
            .map(|entry| entry.version)
            .unwrap_or(self.data_version);
        let operations = coalesce_file_operations(
            &raw.into_iter()
                .filter(|entry| !matches!(entry, FileOperation::Checkpoint { .. }))
                .collect::<Vec<_>>(),
        );
        if operations.is_empty() {
            return None;
        }
        Some(FileCheckpointBatch {
            data_version,
            versioned_operations,
            sequence,
            operations,
        })
    }

    /// Removes and returns the oldest checkpoint prefix, if it contains work.
    /// Marker-only prefixes are consumed and skipped.
    pub(super) fn take_pending_checkpoint(&mut self) -> Option<FileCheckpointBatch> {
        loop {
            let sequence = self.entries.iter().find_map(|entry| match entry {
                FileOperation::Checkpoint { sequence } => Some(*sequence),
                _ => None,
            })?;
            if let Some(batch) = self.seal_checkpoint(sequence) {
                return Some(batch);
            }
        }
    }

    /// Returns checkpoint operations after range coalescing.
    /// A truncate removes the overlapping portion from earlier writes and is
    /// retained for block-mapping reclamation.
    pub(super) fn coalesced(&self) -> Vec<FileOperation> {
        coalesce_file_operations(&self.entries)
    }

    fn append(&mut self, operation: FileOperation) {
        // The ordering fence belongs to the production publication path.  The
        // log itself remains a pure data structure so its merge behavior can
        // be tested without architecture-specific persistence instructions.
        if !matches!(operation, FileOperation::Checkpoint { .. }) {
            self.data_version = self
                .data_version
                .checked_add(1)
                .expect("file data version exhausted");
        }
        self.versioned_entries.push(VersionedFileOperation {
            version: self.data_version,
            operation: operation.clone(),
        });
        self.entries.push(operation);
        self.bytes = self
            .bytes
            .saturating_add(core::mem::size_of::<FileOperation>());
        fence(Ordering::SeqCst);
    }
}

#[derive(Debug, Default)]
pub(super) struct DirectoryOperationLog {
    entries: Vec<DirectoryOperation>,
    next_sequence: u64,
}

impl DirectoryOperationLog {
    pub(super) fn append(&mut self, operation: DirectoryOperation) {
        self.entries.push(operation);
        fence(Ordering::SeqCst);
    }

    pub(super) fn append_checkpoint(&mut self) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        self.entries
            .push(DirectoryOperation::Checkpoint { sequence });
        sequence
    }

    pub(super) fn pending(&self) -> &[DirectoryOperation] {
        &self.entries
    }
}

fn coalesce_file_operations(entries: &[FileOperation]) -> Vec<FileOperation> {
    let mut result = Vec::new();
    for entry in entries.iter().cloned() {
        match entry {
            FileOperation::Write { range } => add_write_range(&mut result, range),
            FileOperation::Truncate { range } => subtract_range(&mut result, range),
            FileOperation::Checkpoint { sequence } => {
                result.push(FileOperation::Checkpoint { sequence });
            }
        }
    }
    result
}

fn add_write_range(result: &mut Vec<FileOperation>, range: Range<u64>) {
    if range.start >= range.end {
        return;
    }
    let mut merged = range;
    // A later write can recreate data removed by truncate. Merge and sort
    // only writes after the last operation that must precede this write.
    let start = result
        .iter()
        .rposition(|op| !matches!(op, FileOperation::Write { .. }))
        .map_or(0, |index| index + 1);
    let mut index = start;
    while index < result.len() {
        let FileOperation::Write { range: current } = &result[index] else {
            index += 1;
            continue;
        };
        if current.end < merged.start || merged.end < current.start {
            index += 1;
            continue;
        }
        merged.start = merged.start.min(current.start);
        merged.end = merged.end.max(current.end);
        result.remove(index);
    }
    result.push(FileOperation::Write { range: merged });
    result[start..].sort_by_key(|entry| match entry {
        FileOperation::Write { range } | FileOperation::Truncate { range } => range.start,
        FileOperation::Checkpoint { .. } => u64::MAX,
    });
}

fn subtract_range(result: &mut Vec<FileOperation>, removed: Range<u64>) {
    if removed.start >= removed.end {
        return;
    }
    let mut replacement = Vec::with_capacity(result.len() + 1);
    for entry in result.drain(..) {
        let FileOperation::Write { range } = entry else {
            replacement.push(entry);
            continue;
        };
        if range.end <= removed.start || removed.end <= range.start {
            replacement.push(FileOperation::Write { range });
            continue;
        }
        if range.start < removed.start {
            replacement.push(FileOperation::Write {
                range: range.start..removed.start,
            });
        }
        if removed.end < range.end {
            replacement.push(FileOperation::Write {
                range: removed.end..range.end,
            });
        }
    }
    *result = replacement;
    result.push(FileOperation::Truncate { range: removed });
}

#[cfg(test)]
mod replay_order_tests {
    use super::*;

    #[test]
    fn later_write_recreates_truncated_bytes() {
        let mut log = FileOperationLog::default();
        log.append_write(0..8);
        log.append_truncate(4..8);
        log.append_write(2..6);
        assert_eq!(
            log.coalesced(),
            vec![
                FileOperation::Write { range: 0..4 },
                FileOperation::Truncate { range: 4..8 },
                FileOperation::Write { range: 2..6 },
            ]
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_splits_prior_writes() {
        let mut log = FileOperationLog::default();
        log.append_write(0..5);
        log.append_write(5..10);
        log.append_truncate(4..7);

        assert_eq!(
            log.coalesced(),
            vec![
                FileOperation::Write { range: 0..4 },
                FileOperation::Write { range: 7..10 },
                FileOperation::Truncate { range: 4..7 },
            ]
        );
    }

    #[test]
    fn checkpoint_owns_only_the_prefix() {
        let mut log = FileOperationLog::default();
        log.append_write(0..4);
        let sequence = log.append_checkpoint();
        log.append_write(4..8);

        assert_eq!(
            log.take_before_checkpoint(sequence),
            vec![
                FileOperation::Write { range: 0..4 },
                FileOperation::Checkpoint { sequence: 0 },
            ]
        );
        assert_eq!(log.pending(), &[FileOperation::Write { range: 4..8 }]);
    }

    #[test]
    fn sealing_checkpoint_returns_coalesced_batch_and_keeps_tail() {
        let mut log = FileOperationLog::default();
        log.append_write(0..4);
        log.append_write(4..8);
        let sequence = log.append_checkpoint();
        log.append_write(8..12);

        assert_eq!(
            log.seal_checkpoint(sequence),
            Some(FileCheckpointBatch {
                data_version: 2,
                versioned_operations: vec![
                    VersionedFileOperation {
                        version: 1,
                        operation: FileOperation::Write { range: 0..4 }
                    },
                    VersionedFileOperation {
                        version: 2,
                        operation: FileOperation::Write { range: 4..8 }
                    },
                ],
                sequence,
                operations: vec![FileOperation::Write { range: 0..8 }],
            })
        );
        assert_eq!(log.pending(), &[FileOperation::Write { range: 8..12 }]);
    }

    #[test]
    fn adjacent_and_overlapping_writes_are_one_range() {
        let mut log = FileOperationLog::default();
        log.append_write(0..4);
        log.append_write(4..8);
        log.append_write(2..10);

        assert_eq!(log.coalesced(), vec![FileOperation::Write { range: 0..10 }]);
    }

    #[test]
    fn checkpoint_window_is_bounded_by_entry_count() {
        let mut log = FileOperationLog::default();
        for index in 0..OP_LOG_WINDOW_ENTRIES {
            log.append_write(index as u64..index as u64 + 1);
        }
        assert!(log.checkpoint_needed());
    }

    #[test]
    fn empty_checkpoint_does_not_create_batch() {
        let mut log = FileOperationLog::default();
        let sequence = log.append_checkpoint();

        assert_eq!(log.seal_checkpoint(sequence), None);
        assert!(log.pending().is_empty());
    }

    #[test]
    fn checkpoint_sequence_can_only_be_consumed_once() {
        let mut log = FileOperationLog::default();
        log.append_write(0..4);
        let sequence = log.append_checkpoint();

        assert!(log.seal_checkpoint(sequence).is_some());
        assert_eq!(log.seal_checkpoint(sequence), None);
    }

    #[test]
    fn pending_checkpoint_returns_batches_in_sequence_order() {
        let mut log = FileOperationLog::default();
        log.append_write(0..4);
        let first = log.append_checkpoint();
        log.append_write(4..8);
        let second = log.append_checkpoint();

        assert_eq!(log.take_pending_checkpoint().unwrap().sequence, first);
        assert_eq!(log.take_pending_checkpoint().unwrap().sequence, second);
        assert_eq!(log.take_pending_checkpoint(), None);
    }
}

#[cfg(test)]
mod checkpoint_queue_tests {
    use super::*;

    #[test]
    fn retries_oldest_and_rejects_out_of_order_confirmation() {
        let mut queue = FileCheckpointQueue::default();
        for sequence in 0..2 {
            queue.push(FileCheckpointBatch {
                data_version: sequence + 1,
                versioned_operations: Vec::new(),
                sequence,
                operations: alloc::vec![FileOperation::Write { range: 0..4096 }],
            });
        }
        assert_eq!(queue.claim().unwrap().sequence, 0);
        assert!(queue.claim().is_none());
        assert!(!queue.finish(1, true));
        assert!(queue.finish(0, false));
        assert_eq!(queue.claim().unwrap().sequence, 0);
        assert!(queue.finish(0, true));
        assert!(!queue.finish(0, true));
        assert_eq!(queue.claim().unwrap().sequence, 1);
        assert!(queue.finish(1, true));
        assert!(queue.claim().is_none());
    }
}

#[cfg(test)]
mod data_version_tests {
    use super::*;
    #[test]
    fn partial_overwrite_and_retry_keep_identity() {
        let mut log = FileOperationLog::default();
        let mut queue = FileCheckpointQueue::default();
        log.append_write(0..4096);
        let marker = log.append_checkpoint();
        queue.push(log.seal_checkpoint(marker).unwrap());
        let batch = queue.claim().unwrap();
        log.append_write(4096..8192);
        assert!(!log.range_updated_since(&(0..4096), batch.data_version));
        log.append_write(2048..3072);
        assert!(log.range_updated_since(&(0..4096), batch.data_version));
        assert!(!log.range_updated_since(&(0..2048), batch.data_version));
        let marker = log.append_checkpoint();
        queue.push(log.seal_checkpoint(marker).unwrap());
        assert!(queue.range_updated_since(&(0..4096), batch.data_version));
        assert!(queue.finish(batch.sequence, false));
        assert_eq!(queue.claim(), Some(batch));
    }
}
