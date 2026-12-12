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

#[derive(Debug, Eq, PartialEq)]
pub(super) struct FileCheckpointBatch {
    pub(super) sequence: u64,
    pub(super) operations: Vec<FileOperation>,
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
}

impl FileOperationLog {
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
        self.bytes = self
            .entries
            .len()
            .saturating_mul(core::mem::size_of::<FileOperation>());
        drained
    }

    pub(super) fn seal_checkpoint(&mut self, sequence: u64) -> Option<FileCheckpointBatch> {
        let raw = self.take_before_checkpoint(sequence);
        if raw.is_empty() {
            return None;
        }
        let operations = coalesce_file_operations(
            &raw.into_iter()
                .filter(|entry| !matches!(entry, FileOperation::Checkpoint { .. }))
                .collect::<Vec<_>>(),
        );
        if operations.is_empty() {
            return None;
        }
        Some(FileCheckpointBatch {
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
    let mut index = 0;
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
    result.sort_by_key(|entry| match entry {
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
