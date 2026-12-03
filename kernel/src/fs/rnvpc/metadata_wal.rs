// SPDX-License-Identifier: MPL-2.0

//! Per-worker local undo records for native metadata object updates.

use core::{
    ops::Range,
    sync::atomic::{AtomicU64, Ordering},
};

use super::{
    backend::NvMemoryBackend,
    layout::{
        METADATA_WAL_BODY_BYTES, METADATA_WAL_LANE_COUNT, METADATA_WAL_RECORD_BYTES,
        METADATA_WAL_RECORDS_PER_LANE, METADATA_WAL_STATE_BYTES, metadata_wal_record_offset,
    },
    metadata::PersistentObjectRef,
    native_metadata::NativeMetadataKey,
};
use crate::prelude::*;

const METADATA_WAL_MAGIC: u64 = 0x4d45_5441_554e_444f;
const METADATA_WAL_VERSION: u16 = 1;
const METADATA_WAL_OPERATION_NATIVE_SLOT: u16 = 1;
const METADATA_WAL_MAX_FRAGMENTS: usize = 8;
const METADATA_WAL_UNDO_BYTES: usize = 768;
const METADATA_WAL_PREPARED_XOR: u64 = 0x5052_4550_4152_4544;
const METADATA_WAL_COMMITTED_XOR: u64 = 0x434f_4d4d_4954_5445;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MetadataWalFaultPoint {
    AfterPrepare,
    AfterTargetFragment(usize),
    AfterTargetPersist,
    AfterCommit,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Pod)]
#[repr(C)]
struct UndoFragment {
    target_offset: u16,
    length: u16,
    undo_offset: u16,
    reserved: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Pod)]
#[repr(C)]
pub(crate) struct MetadataUndoBody {
    magic: u64,
    version: u16,
    operation: u16,
    fragment_count: u16,
    undo_len: u16,
    sequence: u64,
    target: PersistentObjectRef,
    fs_id: u64,
    native_block: u64,
    checksum: u32,
    reserved0: u32,
    fragments: [UndoFragment; METADATA_WAL_MAX_FRAGMENTS],
    undo: [u8; METADATA_WAL_UNDO_BYTES],
    reserved: [u8; 64],
}

const _: () = {
    assert!(size_of::<MetadataUndoBody>() == METADATA_WAL_BODY_BYTES);
    assert!(METADATA_WAL_BODY_BYTES + METADATA_WAL_STATE_BYTES == METADATA_WAL_RECORD_BYTES);
};

impl MetadataUndoBody {
    fn new(
        sequence: u64,
        target: PersistentObjectRef,
        key: NativeMetadataKey,
        old: &[u8],
        new: &[u8],
    ) -> Result<Self> {
        if old.len() != new.len() || old.len() > PAGE_SIZE {
            return_errno_with_message!(Errno::EINVAL, "invalid metadata WAL images");
        }
        let ranges = changed_ranges(old, new)?;
        let undo_len = ranges.iter().try_fold(0usize, |total, range| {
            total
                .checked_add(range.end - range.start)
                .ok_or_else(|| Error::new(Errno::EOVERFLOW))
        })?;
        if ranges.len() > METADATA_WAL_MAX_FRAGMENTS || undo_len > METADATA_WAL_UNDO_BYTES {
            return_errno_with_message!(Errno::E2BIG, "metadata update exceeds local WAL record");
        }
        let mut body = Self {
            magic: METADATA_WAL_MAGIC,
            version: METADATA_WAL_VERSION,
            operation: METADATA_WAL_OPERATION_NATIVE_SLOT,
            fragment_count: ranges.len() as u16,
            undo_len: undo_len as u16,
            sequence,
            target,
            fs_id: key.fs_id(),
            native_block: key.native_block(),
            checksum: 0,
            reserved0: 0,
            fragments: [UndoFragment::default(); METADATA_WAL_MAX_FRAGMENTS],
            undo: [0; METADATA_WAL_UNDO_BYTES],
            reserved: [0; 64],
        };
        let mut undo_offset = 0usize;
        for (index, range) in ranges.into_iter().enumerate() {
            let length = range.end - range.start;
            body.fragments[index] = UndoFragment {
                target_offset: u16::try_from(range.start)
                    .map_err(|_| Error::new(Errno::EOVERFLOW))?,
                length: u16::try_from(length).map_err(|_| Error::new(Errno::EOVERFLOW))?,
                undo_offset: u16::try_from(undo_offset)
                    .map_err(|_| Error::new(Errno::EOVERFLOW))?,
                reserved: 0,
            };
            body.undo[undo_offset..undo_offset + length].copy_from_slice(&old[range]);
            undo_offset += length;
        }
        body.checksum = body_checksum(&body);
        body.validate()?;
        Ok(body)
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != size_of::<Self>() {
            return_errno_with_message!(Errno::EINVAL, "invalid metadata WAL body size");
        }
        let body = Self::from_bytes(bytes);
        body.validate()?;
        Ok(body)
    }

    fn validate(&self) -> Result<()> {
        self.target.validate()?;
        let fragments = usize::from(self.fragment_count);
        let undo_len = usize::from(self.undo_len);
        if self.magic != METADATA_WAL_MAGIC
            || self.version != METADATA_WAL_VERSION
            || self.operation != METADATA_WAL_OPERATION_NATIVE_SLOT
            || self.sequence == 0
            || self.target.is_none()
            || fragments == 0
            || fragments > METADATA_WAL_MAX_FRAGMENTS
            || undo_len > METADATA_WAL_UNDO_BYTES
            || self.reserved0 != 0
            || self.reserved != [0; 64]
            || self.checksum != body_checksum(self)
        {
            return_errno_with_message!(Errno::EUCLEAN, "invalid metadata WAL body");
        }
        let mut expected_undo_offset = 0usize;
        for fragment in &self.fragments[..fragments] {
            let target_offset = usize::from(fragment.target_offset);
            let length = usize::from(fragment.length);
            if length == 0
                || fragment.reserved != 0
                || usize::from(fragment.undo_offset) != expected_undo_offset
                || target_offset
                    .checked_add(length)
                    .is_none_or(|end| end > PAGE_SIZE)
                || expected_undo_offset
                    .checked_add(length)
                    .is_none_or(|end| end > undo_len)
            {
                return_errno_with_message!(Errno::EUCLEAN, "invalid metadata WAL fragment");
            }
            expected_undo_offset += length;
        }
        if expected_undo_offset != undo_len
            || self.fragments[fragments..]
                != [UndoFragment::default(); METADATA_WAL_MAX_FRAGMENTS][fragments..]
            || self.undo[undo_len..] != [0; METADATA_WAL_UNDO_BYTES][undo_len..]
        {
            return_errno_with_message!(Errno::EUCLEAN, "invalid metadata WAL tail");
        }
        Ok(())
    }

    pub(crate) const fn target(&self) -> PersistentObjectRef {
        self.target
    }

    pub(crate) const fn key(&self) -> NativeMetadataKey {
        NativeMetadataKey::new(self.fs_id, self.native_block)
    }

    pub(crate) fn fragments(&self) -> impl Iterator<Item = (usize, &[u8])> {
        self.fragments[..usize::from(self.fragment_count)]
            .iter()
            .map(|fragment| {
                let undo_offset = usize::from(fragment.undo_offset);
                let length = usize::from(fragment.length);
                (
                    usize::from(fragment.target_offset),
                    &self.undo[undo_offset..undo_offset + length],
                )
            })
    }
}

fn changed_ranges(old: &[u8], new: &[u8]) -> Result<Vec<Range<usize>>> {
    let mut ranges = Vec::new();
    let mut index = 0usize;
    while index < old.len() {
        if old[index] == new[index] {
            index += 1;
            continue;
        }
        let start = index;
        while index < old.len() && old[index] != new[index] {
            index += 1;
        }
        ranges.push(start..index);
    }
    if ranges.is_empty() {
        return_errno_with_message!(Errno::EINVAL, "metadata WAL update changes no bytes");
    }
    while ranges.len() > METADATA_WAL_MAX_FRAGMENTS {
        let (merge_at, _) = ranges
            .windows(2)
            .enumerate()
            .min_by_key(|(_, pair)| pair[1].start - pair[0].end)
            .ok_or_else(|| Error::new(Errno::EUCLEAN))?;
        let merged = ranges[merge_at].start..ranges[merge_at + 1].end;
        ranges.splice(merge_at..=merge_at + 1, [merged]);
    }
    Ok(ranges)
}

fn body_checksum(body: &MetadataUndoBody) -> u32 {
    let mut copy = *body;
    copy.checksum = 0;
    let mut hash = 0x811c_9dc5u32;
    for byte in copy.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

fn prepared_word(sequence: u64) -> u64 {
    sequence.rotate_left(17) ^ METADATA_WAL_PREPARED_XOR
}

fn committed_word(sequence: u64) -> u64 {
    sequence.rotate_left(17) ^ METADATA_WAL_COMMITTED_XOR
}

pub(crate) enum RecoveredMetadataUndo {
    Prepared(MetadataUndoBody),
    Committed,
}

pub(crate) struct MetadataWal {
    backend: Arc<dyn NvMemoryBackend>,
    capacity_pages: usize,
    next_sequence: AtomicU64,
    reservations: Box<[AtomicU64]>,
}

impl MetadataWal {
    pub(crate) fn new(backend: Arc<dyn NvMemoryBackend>, capacity_pages: usize) -> Self {
        let records = METADATA_WAL_LANE_COUNT * METADATA_WAL_RECORDS_PER_LANE;
        Self {
            backend,
            capacity_pages,
            next_sequence: AtomicU64::new(1),
            reservations: (0..records).map(|_| AtomicU64::new(0)).collect(),
        }
    }

    pub(crate) fn prepare(
        &self,
        key: NativeMetadataKey,
        target: PersistentObjectRef,
        old: &[u8],
        new: &[u8],
        fault: Option<MetadataWalFaultPoint>,
    ) -> Result<PreparedMetadataUndo<'_>> {
        let sequence = self
            .next_sequence
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |next| {
                next.checked_add(1)
            })
            .map_err(|_| Error::new(Errno::EOVERFLOW))?;
        let lane = metadata_wal_lane(key);
        let (runtime_index, record_index) = self.reserve(lane, sequence)?;
        let body = match MetadataUndoBody::new(sequence, target, key, old, new) {
            Ok(body) => body,
            Err(error) => {
                self.reservations[runtime_index].store(0, Ordering::Release);
                return Err(error);
            }
        };
        let record_offset = metadata_wal_record_offset(self.capacity_pages, lane, record_index)?;
        let result = (|| {
            self.backend.write_control(record_offset, body.as_bytes())?;
            self.backend
                .persist_control(record_offset, METADATA_WAL_BODY_BYTES)?;
            self.backend.fence()?;
            let state_offset = record_offset + METADATA_WAL_BODY_BYTES;
            self.backend
                .store_control_u64(state_offset, prepared_word(sequence))?;
            self.backend
                .persist_control(state_offset, size_of::<u64>())?;
            self.backend.fence()?;
            inject_fault(fault, MetadataWalFaultPoint::AfterPrepare)
        })();
        if let Err(error) = result {
            self.reservations[runtime_index].store(0, Ordering::Release);
            return Err(error);
        }
        Ok(PreparedMetadataUndo {
            wal: self,
            body,
            runtime_index,
            record_offset,
            committed: false,
        })
    }

    fn reserve(&self, lane: usize, sequence: u64) -> Result<(usize, usize)> {
        let first = (sequence as usize) % METADATA_WAL_RECORDS_PER_LANE;
        for step in 0..METADATA_WAL_RECORDS_PER_LANE {
            let record = (first + step) % METADATA_WAL_RECORDS_PER_LANE;
            let index = lane * METADATA_WAL_RECORDS_PER_LANE + record;
            if self.reservations[index]
                .compare_exchange(0, sequence, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                return Ok((index, record));
            }
        }
        return_errno_with_message!(Errno::EAGAIN, "metadata WAL lane has no free record");
    }

    pub(crate) fn recover_records(&self) -> Result<Vec<(usize, RecoveredMetadataUndo)>> {
        let mut recovered = Vec::new();
        for lane in 0..METADATA_WAL_LANE_COUNT {
            for record in 0..METADATA_WAL_RECORDS_PER_LANE {
                let offset = metadata_wal_record_offset(self.capacity_pages, lane, record)?;
                let state = self
                    .backend
                    .load_control_u64(offset + METADATA_WAL_BODY_BYTES)?;
                if state == 0 {
                    continue;
                }
                let mut bytes = [0u8; METADATA_WAL_BODY_BYTES];
                self.backend.read_control(offset, &mut bytes)?;
                let sequence = u64::from_ne_bytes(bytes[16..24].try_into().unwrap());
                let decoded_state = if state == prepared_word(sequence) {
                    Some(true)
                } else if state == committed_word(sequence) {
                    Some(false)
                } else {
                    None
                };
                let Some(prepared) = decoded_state else {
                    continue;
                };
                let body = MetadataUndoBody::decode(&bytes)?;
                recovered.push((
                    offset,
                    if prepared {
                        RecoveredMetadataUndo::Prepared(body)
                    } else {
                        RecoveredMetadataUndo::Committed
                    },
                ));
            }
        }
        Ok(recovered)
    }

    pub(crate) fn clear_recovered(&self, record_offset: usize) -> Result<()> {
        let state_offset = record_offset + METADATA_WAL_BODY_BYTES;
        self.backend.store_control_u64(state_offset, 0)?;
        self.backend
            .persist_control(state_offset, size_of::<u64>())?;
        self.backend.fence()
    }

    #[cfg(ktest)]
    pub(crate) fn active_records(&self) -> usize {
        self.reservations
            .iter()
            .filter(|reservation| reservation.load(Ordering::Acquire) != 0)
            .count()
    }
}

pub(crate) struct PreparedMetadataUndo<'a> {
    wal: &'a MetadataWal,
    body: MetadataUndoBody,
    runtime_index: usize,
    record_offset: usize,
    committed: bool,
}

impl PreparedMetadataUndo<'_> {
    pub(crate) fn fragments(&self) -> impl Iterator<Item = (usize, &[u8])> {
        self.body.fragments()
    }

    pub(crate) fn commit(&mut self, fault: Option<MetadataWalFaultPoint>) -> Result<()> {
        let state_offset = self.record_offset + METADATA_WAL_BODY_BYTES;
        self.wal
            .backend
            .store_control_u64(state_offset, committed_word(self.body.sequence))?;
        self.wal
            .backend
            .persist_control(state_offset, size_of::<u64>())?;
        self.wal.backend.fence()?;
        self.committed = true;
        inject_fault(fault, MetadataWalFaultPoint::AfterCommit)?;
        // Clearing the working copy is safe without another durability fence:
        // a crash may retain `Committed`, which recovery simply discards.
        self.wal.backend.store_control_u64(state_offset, 0)
    }

    pub(crate) const fn is_committed(&self) -> bool {
        self.committed
    }

    pub(crate) fn rollback(
        &self,
        restore: impl FnOnce(&MetadataUndoBody) -> Result<()>,
    ) -> Result<()> {
        restore(&self.body)?;
        self.wal.clear_recovered(self.record_offset)
    }
}

impl Drop for PreparedMetadataUndo<'_> {
    fn drop(&mut self) {
        self.wal.reservations[self.runtime_index].store(0, Ordering::Release);
    }
}

fn metadata_wal_lane(key: NativeMetadataKey) -> usize {
    let hash = key.fs_id().wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ key.native_block().wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    hash as usize % METADATA_WAL_LANE_COUNT
}

pub(crate) fn inject_fault(
    active: Option<MetadataWalFaultPoint>,
    point: MetadataWalFaultPoint,
) -> Result<()> {
    #[cfg(ktest)]
    if active == Some(point) {
        return_errno_with_message!(Errno::EIO, "injected metadata WAL fault");
    }
    let _ = (active, point);
    Ok(())
}
