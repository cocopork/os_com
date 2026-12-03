// SPDX-License-Identifier: MPL-2.0

//! Native EXT4 metadata images and their NVM-residency records.

use core::sync::atomic::{AtomicU64, Ordering};

use ostd::sync::WaitQueue;

use super::{
    frame::Rnvpc,
    index::PageKey,
    metadata::{
        LatestCopyRecord, PersistentMetadataHeader, PersistentMetadataKind,
        PersistentMetadataRecord, PersistentObjectRef,
    },
    metadata_wal::MetadataWalFaultPoint,
};
use crate::prelude::*;

/// Descriptor namespace used for raw native images.
pub(super) const NATIVE_IMAGE_OBJECT_INODE: u64 = u64::MAX - 2;
/// Descriptor namespace used for native-block residency records.
pub(super) const NATIVE_RESIDENCY_LOGICAL_INDEX: u64 = u64::MAX - 2;
const NATIVE_SLOT_LOGICAL_INDEX_BASE: u64 = u64::MAX - (PAGE_SIZE as u64 * 2);
const NATIVE_SLOT_IMAGE_CAPACITY: usize = 2048;

pub(super) const fn native_image_object_key(fs_id: u64, slot: u64) -> PageKey {
    PageKey::new(fs_id, NATIVE_IMAGE_OBJECT_INODE, slot)
}

pub(super) const fn native_residency_object_key(key: NativeMetadataKey) -> PageKey {
    PageKey::new(key.fs_id, key.native_block, NATIVE_RESIDENCY_LOGICAL_INDEX)
}

pub(super) const fn is_native_image_object_key(key: PageKey) -> bool {
    key.inode == NATIVE_IMAGE_OBJECT_INODE
}

pub(super) const fn is_native_residency_object_key(key: PageKey) -> bool {
    key.page_index == NATIVE_RESIDENCY_LOGICAL_INDEX
}

const fn native_slot_object_key(key: NativeMetadataSlotKey) -> PageKey {
    PageKey::new(
        key.block.fs_id,
        key.block.native_block,
        NATIVE_SLOT_LOGICAL_INDEX_BASE + key.offset as u64,
    )
}

const fn is_native_slot_object_key(key: PageKey) -> bool {
    key.page_index >= NATIVE_SLOT_LOGICAL_INDEX_BASE
        && key.page_index < NATIVE_SLOT_LOGICAL_INDEX_BASE + PAGE_SIZE as u64
}

/// Identifies one native EXT4 metadata block independently of its current medium.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct NativeMetadataKey {
    fs_id: u64,
    native_block: u64,
}

impl NativeMetadataKey {
    pub(crate) const fn new(fs_id: u64, native_block: u64) -> Self {
        Self {
            fs_id,
            native_block,
        }
    }

    pub(crate) const fn fs_id(self) -> u64 {
        self.fs_id
    }

    pub(crate) const fn native_block(self) -> u64 {
        self.native_block
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct NativeMetadataSlotKey {
    block: NativeMetadataKey,
    offset: u16,
    length: u16,
}

impl NativeMetadataSlotKey {
    fn new(block: NativeMetadataKey, offset: usize, length: usize) -> Result<Self> {
        let end = offset
            .checked_add(length)
            .filter(|end| *end <= PAGE_SIZE)
            .ok_or_else(|| Error::new(Errno::EINVAL))?;
        if length == 0 || length > NATIVE_SLOT_IMAGE_CAPACITY {
            return_errno_with_message!(Errno::EINVAL, "invalid native metadata slot range");
        }
        Ok(Self {
            block,
            offset: u16::try_from(offset).map_err(|_| Error::new(Errno::EOVERFLOW))?,
            length: u16::try_from(end - offset).map_err(|_| Error::new(Errno::EOVERFLOW))?,
        })
    }

    const fn offset(self) -> usize {
        self.offset as usize
    }

    const fn length(self) -> usize {
        self.length as usize
    }

    fn overlaps(self, other: Self) -> bool {
        self.block == other.block
            && self.offset() < other.offset() + other.length()
            && other.offset() < self.offset() + self.length()
    }
}

/// Classifies the native block for validation and observability only.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub(crate) enum NativeMetadataKind {
    BlockBitmap = 1,
    InodeBitmap = 2,
    GroupDescriptorTable = 3,
    Superblock = 4,
    InodeTable = 5,
    ExtentNode = 6,
    Directory = 7,
    ExtendedAttribute = 8,
    Other = 9,
}

impl NativeMetadataKind {
    fn from_u16(value: u16) -> Result<Self> {
        match value {
            1 => Ok(Self::BlockBitmap),
            2 => Ok(Self::InodeBitmap),
            3 => Ok(Self::GroupDescriptorTable),
            4 => Ok(Self::Superblock),
            5 => Ok(Self::InodeTable),
            6 => Ok(Self::ExtentNode),
            7 => Ok(Self::Directory),
            8 => Ok(Self::ExtendedAttribute),
            9 => Ok(Self::Other),
            _ => return_errno_with_message!(Errno::EINVAL, "invalid native metadata kind"),
        }
    }
}

/// One byte-identical EXT4 metadata block without an embedded rNVPC header.
#[repr(transparent)]
pub(crate) struct NativeMetadataImage {
    bytes: [u8; PAGE_SIZE],
}

impl NativeMetadataImage {
    pub(crate) fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != PAGE_SIZE {
            return_errno_with_message!(Errno::EINVAL, "native metadata image is not page-sized");
        }
        let mut image = Self {
            bytes: [0; PAGE_SIZE],
        };
        image.bytes.copy_from_slice(bytes);
        Ok(image)
    }

    pub(crate) const fn bytes(&self) -> &[u8; PAGE_SIZE] {
        &self.bytes
    }

    pub(crate) fn checksum(&self) -> u32 {
        native_metadata_checksum(&self.bytes)
    }
}

const _: () = assert!(size_of::<NativeMetadataImage>() == PAGE_SIZE);

/// Persistent record that exists exactly while one native EXT4 block is NVM-resident.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Pod)]
pub(crate) struct NativeMetadataResidencyRecord {
    header: PersistentMetadataHeader,
    native_block: u64,
    metadata_kind: u16,
    reserved_state: u16,
    reserved_align: u32,
    image_ref: PersistentObjectRef,
    image_checksum: u32,
    reserved0: u32,
    reserved_generation: u64,
    reserved: [u8; 32],
}

impl NativeMetadataResidencyRecord {
    pub(crate) fn resident(
        key: NativeMetadataKey,
        kind: NativeMetadataKind,
        generation: u64,
        image_ref: PersistentObjectRef,
        image_checksum: u32,
    ) -> Result<Self> {
        let record = Self {
            header: PersistentMetadataHeader::new(
                PersistentMetadataKind::NativeMetadataResidency,
                size_of::<Self>() - size_of::<PersistentMetadataHeader>(),
                key.fs_id,
                key.native_block,
                generation,
            )?,
            native_block: key.native_block,
            metadata_kind: kind as u16,
            reserved_state: 0,
            reserved_align: 0,
            image_ref,
            image_checksum,
            reserved0: 0,
            reserved_generation: 0,
            reserved: [0; 32],
        };
        record.validate()?;
        Ok(record)
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != size_of::<Self>() {
            return_errno_with_message!(Errno::EINVAL, "invalid native metadata residency size");
        }
        let record = Self::from_bytes(bytes);
        record.validate()?;
        Ok(record)
    }

    pub(crate) fn validate(&self) -> Result<()> {
        self.header.validate(
            PersistentMetadataKind::NativeMetadataResidency,
            size_of::<Self>() - size_of::<PersistentMetadataHeader>(),
        )?;
        self.image_ref.validate()?;
        if self.header.generation() == 0 || self.header.inode() != self.native_block {
            return_errno_with_message!(Errno::EINVAL, "invalid native metadata generation");
        }
        if self.image_ref.is_none() {
            return_errno_with_message!(Errno::EUCLEAN, "NVM residency has no native image");
        }
        if self.reserved_state != 0
            || self.reserved_align != 0
            || self.reserved0 != 0
            || self.reserved_generation != 0
            || self.reserved != [0; 32]
        {
            return_errno_with_message!(Errno::EUCLEAN, "native residency reserved fields are set");
        }
        self.kind()?;
        Ok(())
    }

    pub(crate) const fn header(&self) -> &PersistentMetadataHeader {
        &self.header
    }

    pub(crate) const fn key(&self) -> NativeMetadataKey {
        NativeMetadataKey::new(self.header.fs_id(), self.native_block)
    }

    pub(crate) fn kind(&self) -> Result<NativeMetadataKind> {
        NativeMetadataKind::from_u16(self.metadata_kind)
    }

    pub(crate) const fn image_ref(&self) -> PersistentObjectRef {
        self.image_ref
    }

    pub(crate) const fn image_checksum(&self) -> u32 {
        self.image_checksum
    }
}

impl PersistentMetadataRecord for NativeMetadataResidencyRecord {
    fn metadata_header(&self) -> &PersistentMetadataHeader {
        self.header()
    }

    fn validate_record(&self) -> Result<()> {
        self.validate()
    }

    fn decode_record(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }
}

impl LatestCopyRecord for NativeMetadataResidencyRecord {}

/// Crash-atomic native byte after-image for one independently mutable slot.
///
/// The bytes retain their EXT4 on-media layout. `base_image_ref` prevents an
/// obsolete slot record from being applied after a whole-block replacement.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Pod)]
struct NativeMetadataSlotRecord {
    header: PersistentMetadataHeader,
    native_block: u64,
    base_image_ref: PersistentObjectRef,
    offset: u16,
    length: u16,
    metadata_kind: u16,
    reserved0: u16,
    bytes_checksum: u32,
    reserved1: u32,
    bytes: [u8; NATIVE_SLOT_IMAGE_CAPACITY],
}

impl NativeMetadataSlotRecord {
    fn new(
        key: NativeMetadataSlotKey,
        kind: NativeMetadataKind,
        generation: u64,
        base_image_ref: PersistentObjectRef,
        bytes: &[u8],
    ) -> Result<Self> {
        if bytes.len() != key.length() || generation == 0 {
            return_errno_with_message!(Errno::EINVAL, "invalid native metadata slot image");
        }
        let mut image = [0u8; NATIVE_SLOT_IMAGE_CAPACITY];
        image[..bytes.len()].copy_from_slice(bytes);
        let record = Self {
            header: PersistentMetadataHeader::new(
                PersistentMetadataKind::NativeMetadataSlot,
                size_of::<Self>() - size_of::<PersistentMetadataHeader>(),
                key.block.fs_id,
                key.block.native_block,
                generation,
            )?,
            native_block: key.block.native_block,
            base_image_ref,
            offset: key.offset,
            length: key.length,
            metadata_kind: kind as u16,
            reserved0: 0,
            bytes_checksum: native_metadata_checksum(bytes),
            reserved1: 0,
            bytes: image,
        };
        record.validate()?;
        Ok(record)
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != size_of::<Self>() {
            return_errno_with_message!(Errno::EINVAL, "invalid native metadata slot size");
        }
        let record = Self::from_bytes(bytes);
        record.validate()?;
        Ok(record)
    }

    fn validate(&self) -> Result<()> {
        self.header.validate(
            PersistentMetadataKind::NativeMetadataSlot,
            size_of::<Self>() - size_of::<PersistentMetadataHeader>(),
        )?;
        self.base_image_ref.validate()?;
        let key = self.key()?;
        if self.header.inode() != self.native_block
            || self.header.generation() == 0
            || self.reserved0 != 0
            || self.reserved1 != 0
            || self.bytes[key.length()..] != [0; NATIVE_SLOT_IMAGE_CAPACITY][key.length()..]
            || native_metadata_checksum(self.bytes()) != self.bytes_checksum
        {
            return_errno_with_message!(Errno::EUCLEAN, "invalid native metadata slot record");
        }
        NativeMetadataKind::from_u16(self.metadata_kind)?;
        Ok(())
    }

    fn key(&self) -> Result<NativeMetadataSlotKey> {
        NativeMetadataSlotKey::new(
            NativeMetadataKey::new(self.header.fs_id(), self.native_block),
            self.offset as usize,
            self.length as usize,
        )
    }

    const fn header(&self) -> &PersistentMetadataHeader {
        &self.header
    }

    const fn base_image_ref(&self) -> PersistentObjectRef {
        self.base_image_ref
    }

    fn kind(&self) -> Result<NativeMetadataKind> {
        NativeMetadataKind::from_u16(self.metadata_kind)
    }

    fn bytes(&self) -> &[u8] {
        &self.bytes[..self.length as usize]
    }
}

impl PersistentMetadataRecord for NativeMetadataSlotRecord {
    fn metadata_header(&self) -> &PersistentMetadataHeader {
        self.header()
    }

    fn validate_record(&self) -> Result<()> {
        self.validate()
    }

    fn decode_record(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }
}

impl LatestCopyRecord for NativeMetadataSlotRecord {}

pub(crate) fn native_metadata_checksum(bytes: &[u8]) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for byte in bytes {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

const NATIVE_METADATA_BLOCK_PARTITIONS: usize = 256;
const NATIVE_METADATA_SLOT_PARTITIONS: usize = 8;

#[derive(Default)]
struct NativeMetadataAdmissionState {
    readers: usize,
    writer: bool,
    waiting_writers: usize,
}

/// Writer-preferring block admission. The owned guards avoid self-referential
/// structs when a native mutation guard also retains its block coordinator.
struct NativeMetadataAdmission {
    state: Mutex<NativeMetadataAdmissionState>,
    waiters: WaitQueue,
}

impl NativeMetadataAdmission {
    fn new() -> Self {
        Self {
            state: Mutex::new(NativeMetadataAdmissionState::default()),
            waiters: WaitQueue::new(),
        }
    }

    fn read(self: &Arc<Self>) -> NativeMetadataReadAdmission {
        let _ = self.waiters.wait_until(|| {
            let mut state = self.state.lock();
            if state.writer || state.waiting_writers != 0 {
                return None;
            }
            state.readers += 1;
            Some(())
        });
        NativeMetadataReadAdmission { gate: self.clone() }
    }

    fn write(self: &Arc<Self>) -> NativeMetadataWriteAdmission {
        self.state.lock().waiting_writers += 1;
        let _ = self.waiters.wait_until(|| {
            let mut state = self.state.lock();
            if state.writer || state.readers != 0 {
                return None;
            }
            state.waiting_writers -= 1;
            state.writer = true;
            Some(())
        });
        NativeMetadataWriteAdmission {
            gate: self.clone(),
            downgraded: false,
        }
    }
}

struct NativeMetadataReadAdmission {
    gate: Arc<NativeMetadataAdmission>,
}

impl Drop for NativeMetadataReadAdmission {
    fn drop(&mut self) {
        let mut state = self.gate.state.lock();
        state.readers -= 1;
        let wake = state.readers == 0;
        drop(state);
        if wake {
            self.gate.waiters.wake_all();
        }
    }
}

struct NativeMetadataWriteAdmission {
    gate: Arc<NativeMetadataAdmission>,
    downgraded: bool,
}

impl NativeMetadataWriteAdmission {
    /// Atomically converts exclusive admission into shared admission.
    ///
    /// This closes the first-residency publication window: a writeback cannot
    /// remove the newly installed residency between publication and the
    /// foreground writer joining the shared side of the gate.
    fn downgrade(mut self) -> NativeMetadataReadAdmission {
        let mut state = self.gate.state.lock();
        debug_assert!(state.writer);
        state.writer = false;
        state.readers += 1;
        drop(state);
        self.downgraded = true;
        NativeMetadataReadAdmission {
            gate: self.gate.clone(),
        }
    }
}

impl Drop for NativeMetadataWriteAdmission {
    fn drop(&mut self) {
        if self.downgraded {
            return;
        }
        self.gate.state.lock().writer = false;
        self.gate.waiters.wake_all();
    }
}

struct NativeMetadataBlockCoordinator {
    admission: Arc<NativeMetadataAdmission>,
    active_slots: Mutex<BTreeSet<NativeMetadataSlotKey>>,
    slot_waiters: WaitQueue,
    generation: AtomicU64,
}

impl NativeMetadataBlockCoordinator {
    fn new() -> Self {
        Self {
            admission: Arc::new(NativeMetadataAdmission::new()),
            active_slots: Mutex::new(BTreeSet::new()),
            slot_waiters: WaitQueue::new(),
            generation: AtomicU64::new(0),
        }
    }

    fn read(self: &Arc<Self>) -> NativeMetadataReadAdmission {
        self.admission.read()
    }

    fn write(self: &Arc<Self>) -> NativeMetadataWriteAdmission {
        self.admission.write()
    }

    fn lock_slot(self: &Arc<Self>, key: NativeMetadataSlotKey) -> NativeMetadataSlotAdmission {
        let _ = self.slot_waiters.wait_until(|| {
            let mut active = self.active_slots.lock();
            if active.iter().copied().any(|held| held.overlaps(key)) {
                return None;
            }
            active.insert(key);
            Some(())
        });
        NativeMetadataSlotAdmission {
            coordinator: self.clone(),
            key,
        }
    }

    fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    fn next_generation(&self) -> Result<u64> {
        self.generation()
            .checked_add(1)
            .ok_or_else(|| Error::new(Errno::EOVERFLOW))
    }

    fn publish_generation(&self, generation: u64) {
        self.generation.store(generation, Ordering::Release);
    }

    fn advance_generation(&self) -> Result<u64> {
        self.generation
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |generation| {
                generation.checked_add(1)
            })
            .map(|generation| generation + 1)
            .map_err(|_| Error::new(Errno::EOVERFLOW))
    }

    fn recover_generation(&self, generation: u64) {
        self.generation.fetch_max(generation, Ordering::AcqRel);
    }
}

struct NativeMetadataSlotAdmission {
    coordinator: Arc<NativeMetadataBlockCoordinator>,
    key: NativeMetadataSlotKey,
}

impl Drop for NativeMetadataSlotAdmission {
    fn drop(&mut self) {
        self.coordinator.active_slots.lock().remove(&self.key);
        self.coordinator.slot_waiters.wake_all();
    }
}

struct NativeMetadataSlotPartition {
    records: Mutex<BTreeMap<NativeMetadataSlotKey, PersistentObjectRef>>,
}

struct NativeMetadataBlockEntry {
    key: NativeMetadataKey,
    coordinator: Arc<NativeMetadataBlockCoordinator>,
    residency: SpinLock<Option<PersistentObjectRef>>,
    slots: Box<[NativeMetadataSlotPartition]>,
}

impl NativeMetadataBlockEntry {
    fn new(key: NativeMetadataKey) -> Self {
        let mut slots = Vec::new();
        slots.reserve_exact(NATIVE_METADATA_SLOT_PARTITIONS);
        for _ in 0..NATIVE_METADATA_SLOT_PARTITIONS {
            slots.push(NativeMetadataSlotPartition {
                records: Mutex::new(BTreeMap::new()),
            });
        }
        Self {
            key,
            coordinator: Arc::new(NativeMetadataBlockCoordinator::new()),
            residency: SpinLock::new(None),
            slots: slots.into_boxed_slice(),
        }
    }

    fn resident(&self) -> Option<PersistentObjectRef> {
        *self.residency.lock()
    }

    fn install(&self, reference: PersistentObjectRef) {
        *self.residency.lock() = Some(reference);
    }

    fn slot(&self, key: NativeMetadataSlotKey) -> Option<PersistentObjectRef> {
        debug_assert_eq!(key.block, self.key);
        self.slots[NativeMetadataBlockIndex::slot_partition_index(key)]
            .records
            .lock()
            .get(&key)
            .copied()
    }

    fn install_slot(&self, key: NativeMetadataSlotKey, reference: PersistentObjectRef) {
        debug_assert_eq!(key.block, self.key);
        self.slots[NativeMetadataBlockIndex::slot_partition_index(key)]
            .records
            .lock()
            .insert(key, reference);
    }

    fn slots(&self) -> Vec<(NativeMetadataSlotKey, PersistentObjectRef)> {
        let mut slots = Vec::new();
        for partition in self.slots.iter() {
            slots.extend(
                partition
                    .records
                    .lock()
                    .iter()
                    .map(|(key, reference)| (*key, *reference)),
            );
        }
        slots.sort_unstable_by_key(|(key, _)| *key);
        slots
    }

    fn remove_slots(&self) -> Vec<(NativeMetadataSlotKey, PersistentObjectRef)> {
        let mut slots = Vec::new();
        for partition in self.slots.iter() {
            let mut records = partition.records.lock();
            while let Some(record) = records.pop_first() {
                slots.push(record);
            }
        }
        slots.sort_unstable_by_key(|(key, _)| *key);
        slots
    }

    fn remove_if_current(&self, reference: PersistentObjectRef) -> bool {
        let mut residency = self.residency.lock();
        if *residency != Some(reference) {
            return false;
        }
        *residency = None;
        true
    }
}

struct NativeMetadataBlockPartition {
    entries: Mutex<BTreeMap<NativeMetadataKey, Arc<NativeMetadataBlockEntry>>>,
}

/// DRAM acceleration for residency/slot records and per-native-block freeze gates.
pub(super) struct NativeMetadataBlockIndex {
    partitions: Box<[NativeMetadataBlockPartition]>,
}

impl NativeMetadataBlockIndex {
    pub(super) fn new() -> Self {
        let mut partitions = Vec::new();
        partitions.reserve_exact(NATIVE_METADATA_BLOCK_PARTITIONS);
        for _ in 0..NATIVE_METADATA_BLOCK_PARTITIONS {
            partitions.push(NativeMetadataBlockPartition {
                entries: Mutex::new(BTreeMap::new()),
            });
        }
        Self {
            partitions: partitions.into_boxed_slice(),
        }
    }

    fn mix_key(mut value: u64) -> u64 {
        value ^= value >> 30;
        value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value ^= value >> 27;
        value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    }

    fn block_partition_index(key: NativeMetadataKey) -> usize {
        let identity = key.fs_id.rotate_left(17) ^ key.native_block;
        Self::mix_key(identity) as usize % NATIVE_METADATA_BLOCK_PARTITIONS
    }

    fn slot_partition_index(key: NativeMetadataSlotKey) -> usize {
        let identity = u64::from(key.offset) << 16 | u64::from(key.length);
        Self::mix_key(identity) as usize % NATIVE_METADATA_SLOT_PARTITIONS
    }

    fn entry(&self, key: NativeMetadataKey) -> Arc<NativeMetadataBlockEntry> {
        self.partitions[Self::block_partition_index(key)]
            .entries
            .lock()
            .entry(key)
            .or_insert_with(|| Arc::new(NativeMetadataBlockEntry::new(key)))
            .clone()
    }

    fn replace_all(
        &self,
        resident: BTreeMap<NativeMetadataKey, PersistentObjectRef>,
        slots: BTreeMap<NativeMetadataSlotKey, PersistentObjectRef>,
        generations: BTreeMap<NativeMetadataKey, u64>,
    ) {
        for partition in self.partitions.iter() {
            partition.entries.lock().clear();
        }
        for (key, reference) in resident {
            self.entry(key).install(reference);
        }
        for (key, reference) in slots {
            self.entry(key.block).install_slot(key, reference);
        }
        for (key, generation) in generations {
            self.entry(key).coordinator.recover_generation(generation);
        }
    }

    fn keys_for_fs(&self, fs_id: u64) -> Vec<NativeMetadataKey> {
        let mut keys = Vec::new();
        for partition in self.partitions.iter() {
            keys.extend(partition.entries.lock().iter().filter_map(|(key, entry)| {
                (key.fs_id() == fs_id && entry.resident().is_some()).then_some(*key)
            }));
        }
        keys.sort_unstable();
        keys
    }
}

/// Indicates which medium should satisfy a resolved native-block read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum NativeMetadataSource {
    Ssd { native_block: u64 },
    Nvm { image_ref: PersistentObjectRef },
}

/// Owns one native block's publication gate and a private mutable image.
pub(crate) struct NativeMetadataGuard {
    pool: Arc<Rnvpc>,
    key: NativeMetadataKey,
    kind: NativeMetadataKind,
    block: Arc<NativeMetadataBlockEntry>,
    _admission: NativeMetadataWriteAdmission,
    current_residency: Option<PersistentObjectRef>,
    current_image: Option<PersistentObjectRef>,
    image: NativeMetadataImage,
}

impl NativeMetadataGuard {
    pub(crate) const fn key(&self) -> NativeMetadataKey {
        self.key
    }

    pub(crate) const fn bytes(&self) -> &[u8; PAGE_SIZE] {
        self.image.bytes()
    }

    pub(crate) fn bytes_mut(&mut self) -> &mut [u8; PAGE_SIZE] {
        &mut self.image.bytes
    }

    pub(crate) fn image_checksum(&self) -> u32 {
        self.image.checksum()
    }
}

/// Stable payload retained by rTIO while one native block is written to SSD.
pub(crate) struct NativeMetadataWriteback {
    key: NativeMetadataKey,
    generation: u64,
    residency_ref: PersistentObjectRef,
    image_ref: PersistentObjectRef,
    bytes: NativeMetadataImage,
}

impl NativeMetadataWriteback {
    pub(crate) const fn key(&self) -> NativeMetadataKey {
        self.key
    }

    pub(crate) const fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) const fn image_ref(&self) -> PersistentObjectRef {
        self.image_ref
    }

    pub(crate) const fn residency_ref(&self) -> PersistentObjectRef {
        self.residency_ref
    }

    pub(crate) const fn bytes(&self) -> &[u8; PAGE_SIZE] {
        self.bytes.bytes()
    }
}

impl Rnvpc {
    /// Returns native blocks whose latest recoverable image is still in NVM.
    ///
    /// Block bitmaps use the allocation-group state machine and are deliberately
    /// excluded. All other native blocks can share one rTIO batch and one device
    /// durability flush.
    pub(crate) fn native_metadata_writeback_candidates(
        self: &Arc<Self>,
        fs_id: u64,
        limit: usize,
    ) -> Result<Vec<NativeMetadataKey>> {
        let mut candidates = Vec::new();
        for key in self.native_metadata.keys_for_fs(fs_id) {
            if candidates.len() == limit {
                break;
            }
            let Some(residency) = self.native_metadata_residency_record(key)? else {
                continue;
            };
            if residency.kind()? != NativeMetadataKind::BlockBitmap {
                candidates.push(key);
            }
        }
        Ok(candidates)
    }

    pub(crate) fn native_metadata_residency_record(
        self: &Arc<Self>,
        key: NativeMetadataKey,
    ) -> Result<Option<NativeMetadataResidencyRecord>> {
        let block = self.native_metadata.entry(key);
        loop {
            let Some(reference) = block.resident() else {
                return Ok(None);
            };
            let record = match self.read_latest_metadata(reference) {
                Ok(record) => record,
                Err(error)
                    if error.error() == Errno::ESTALE && block.resident() != Some(reference) =>
                {
                    continue;
                }
                Err(error) => return Err(error),
            };
            if block.resident() == Some(reference) {
                return Ok(Some(record));
            }
        }
    }

    /// Returns the persistent image selected for a native block, if any.
    pub(crate) fn native_metadata_ref(
        self: &Arc<Self>,
        key: NativeMetadataKey,
    ) -> Result<Option<PersistentObjectRef>> {
        let Some(residency) = self.native_metadata_residency_record(key)? else {
            return Ok(None);
        };
        if residency.key() != key {
            return_errno_with_message!(Errno::EUCLEAN, "native metadata index key mismatch");
        }
        Ok(Some(residency.image_ref()))
    }

    #[cfg(ktest)]
    pub(crate) fn native_metadata_slot_ref_for_test(
        self: &Arc<Self>,
        key: NativeMetadataKey,
        offset: usize,
        length: usize,
    ) -> Option<PersistentObjectRef> {
        let slot = NativeMetadataSlotKey::new(key, offset, length).ok()?;
        self.native_metadata.entry(key).slot(slot)
    }

    fn native_metadata_slot_record(
        self: &Arc<Self>,
        key: NativeMetadataSlotKey,
        reference: PersistentObjectRef,
    ) -> Result<NativeMetadataSlotRecord> {
        let record = self.read_latest_metadata::<NativeMetadataSlotRecord>(reference)?;
        if record.key()? != key {
            return_errno_with_message!(Errno::EUCLEAN, "native metadata slot identity mismatch");
        }
        Ok(record)
    }

    fn composed_native_metadata_image(
        self: &Arc<Self>,
        block: &NativeMetadataBlockEntry,
        residency: &NativeMetadataResidencyRecord,
    ) -> Result<NativeMetadataImage> {
        let mut image = self
            .read_native_metadata_image(residency.image_ref())
            .map_err(|_| Error::new(Errno::EUCLEAN))?;
        if image.checksum() != residency.image_checksum() {
            return_errno_with_message!(Errno::EUCLEAN, "native metadata image checksum mismatch");
        }
        for (slot, reference) in block.slots() {
            let record = self.native_metadata_slot_record(slot, reference)?;
            if record.base_image_ref() != residency.image_ref() {
                continue;
            }
            let end = slot.offset() + slot.length();
            image.bytes[slot.offset()..end].copy_from_slice(record.bytes());
        }
        Ok(image)
    }

    /// Resolves a native block and copies NVM-resident bytes into `dst`.
    pub(crate) fn read_native_metadata(
        self: &Arc<Self>,
        key: NativeMetadataKey,
        dst: &mut [u8],
    ) -> Result<NativeMetadataSource> {
        if dst.len() != PAGE_SIZE {
            return_errno_with_message!(
                Errno::EINVAL,
                "native metadata destination is not page-sized"
            );
        }
        let block = self.native_metadata.entry(key);
        let _admission = block.coordinator.write();
        loop {
            let Some(residency_ref) = block.resident() else {
                return Ok(NativeMetadataSource::Ssd {
                    native_block: key.native_block(),
                });
            };
            let residency = self
                .read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)
                .map_err(|error| {
                    if block.resident() != Some(residency_ref) {
                        Error::new(Errno::ESTALE)
                    } else {
                        error
                    }
                });
            let residency = match residency {
                Ok(residency) => residency,
                Err(error) if error.error() == Errno::ESTALE => continue,
                Err(error) => return Err(error),
            };
            if residency.key() != key {
                return_errno_with_message!(Errno::EUCLEAN, "native metadata index key mismatch");
            }
            let image = match self.composed_native_metadata_image(&block, &residency) {
                Ok(image) => image,
                Err(_) if block.resident() != Some(residency_ref) => continue,
                Err(error) => return Err(error),
            };
            if block.resident() != Some(residency_ref) {
                continue;
            }
            dst.copy_from_slice(image.bytes());
            return Ok(NativeMetadataSource::Nvm {
                image_ref: residency.image_ref(),
            });
        }
    }

    /// Acquires exclusive publication ownership and materializes a private image.
    pub(crate) fn acquire_native_metadata(
        self: &Arc<Self>,
        fs_id: u64,
        native_block: u64,
        kind: NativeMetadataKind,
        ssd_bytes: &[u8],
    ) -> Result<NativeMetadataGuard> {
        self.acquire_native_metadata_with_fallback(fs_id, native_block, kind, || {
            NativeMetadataImage::from_bytes(ssd_bytes)
        })
    }

    /// Acquires the per-block publication gate before loading an SSD fallback.
    /// The deferred loader prevents a baseline read from becoming stale while
    /// waiting for a concurrent NVM mutation or SSD export of the same block.
    pub(crate) fn acquire_native_metadata_with_loader(
        self: &Arc<Self>,
        fs_id: u64,
        native_block: u64,
        kind: NativeMetadataKind,
        loader: impl FnOnce(&mut [u8; PAGE_SIZE]) -> Result<()>,
    ) -> Result<NativeMetadataGuard> {
        self.acquire_native_metadata_with_fallback(fs_id, native_block, kind, || {
            let mut bytes = [0u8; PAGE_SIZE];
            loader(&mut bytes)?;
            NativeMetadataImage::from_bytes(&bytes)
        })
    }

    fn acquire_native_metadata_with_fallback(
        self: &Arc<Self>,
        fs_id: u64,
        native_block: u64,
        kind: NativeMetadataKind,
        fallback: impl FnOnce() -> Result<NativeMetadataImage>,
    ) -> Result<NativeMetadataGuard> {
        let key = NativeMetadataKey::new(fs_id, native_block);
        let block = self.native_metadata.entry(key);
        let admission = block.coordinator.write();
        (|| {
            let Some(residency_ref) = block.resident() else {
                return Ok(NativeMetadataGuard {
                    pool: self.clone(),
                    key,
                    kind,
                    block,
                    _admission: admission,
                    current_residency: None,
                    current_image: None,
                    image: fallback()?,
                });
            };
            let residency =
                self.read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)?;
            if residency.key() != key || residency.kind()? != kind {
                return_errno_with_message!(
                    Errno::EUCLEAN,
                    "native metadata residency identity mismatch"
                );
            }
            let image = self.composed_native_metadata_image(&block, &residency)?;
            block
                .coordinator
                .recover_generation(residency.header().generation());
            Ok(NativeMetadataGuard {
                pool: self.clone(),
                key,
                kind,
                block,
                _admission: admission,
                current_residency: Some(residency_ref),
                current_image: Some(residency.image_ref()),
                image,
            })
        })()
    }

    /// Persists a private image and atomically publishes its residency record.
    pub(crate) fn publish_native_mutation(
        self: &Arc<Self>,
        guard: NativeMetadataGuard,
        image_checksum: u32,
    ) -> Result<u64> {
        if !Arc::ptr_eq(self, &guard.pool) || image_checksum != guard.image.checksum() {
            return_errno_with_message!(Errno::EINVAL, "native metadata mutation checksum mismatch");
        }
        let generation = guard.block.coordinator.next_generation()?;
        let image_ref = self.persist_native_metadata_image(guard.key, &guard.image, None)?;
        let record = NativeMetadataResidencyRecord::resident(
            guard.key,
            guard.kind,
            generation,
            image_ref,
            image_checksum,
        )?;
        let residency_ref = match guard.current_residency {
            Some(current) => self.replace_latest_metadata(current, &record, None),
            None => {
                self.persist_latest_metadata(native_residency_object_key(guard.key), &record, None)
            }
        };
        let residency_ref = match residency_ref {
            Ok(reference) => reference,
            Err(error) => return Err(error),
        };
        guard.block.install(residency_ref);
        guard.block.coordinator.publish_generation(generation);
        let obsolete_slots = guard.block.remove_slots();
        // Publication has committed at this point. Retirement is opportunistic:
        // a concurrent resolver may still pin the previous generation, and a
        // failed retirement must not turn a committed mutation into an error.
        // Recovery traces selected residency records and reclaims leftovers.
        if let Some(old_image) = guard.current_image {
            let _ = self.reclaim_committed_metadata(old_image);
        }
        if let Some(old_residency) = guard.current_residency {
            let _ = self.reclaim_committed_metadata(old_residency);
        }
        for (_, old_slot) in obsolete_slots {
            let _ = self.reclaim_committed_metadata(old_slot);
        }
        Ok(generation)
    }

    /// Publishes one native slot while admitting unrelated slots in the same
    /// block concurrently. The SSD loader runs only when the block first
    /// becomes NVM-resident. Existing slots currently use the in-place update
    /// local undo WAL; the first publication still allocates the stable slot
    /// object, while later mutations update only its changed byte ranges.
    #[expect(clippy::too_many_arguments)]
    pub(crate) fn mutate_native_metadata_slot_with_loader(
        self: &Arc<Self>,
        fs_id: u64,
        native_block: u64,
        kind: NativeMetadataKind,
        offset: usize,
        length: usize,
        loader: impl FnOnce(&mut [u8; PAGE_SIZE]) -> Result<()>,
        mutation: impl FnOnce(&mut [u8]) -> Result<()>,
    ) -> Result<u64> {
        self.mutate_native_metadata_slot_with_loader_inner(
            fs_id,
            native_block,
            kind,
            offset,
            length,
            loader,
            mutation,
            None,
        )
    }

    #[cfg(ktest)]
    #[expect(clippy::too_many_arguments)]
    pub(crate) fn mutate_native_metadata_slot_with_loader_fault(
        self: &Arc<Self>,
        fs_id: u64,
        native_block: u64,
        kind: NativeMetadataKind,
        offset: usize,
        length: usize,
        loader: impl FnOnce(&mut [u8; PAGE_SIZE]) -> Result<()>,
        mutation: impl FnOnce(&mut [u8]) -> Result<()>,
        fault: MetadataWalFaultPoint,
    ) -> Result<u64> {
        self.mutate_native_metadata_slot_with_loader_inner(
            fs_id,
            native_block,
            kind,
            offset,
            length,
            loader,
            mutation,
            Some(fault),
        )
    }

    #[expect(clippy::too_many_arguments)]
    fn mutate_native_metadata_slot_with_loader_inner(
        self: &Arc<Self>,
        fs_id: u64,
        native_block: u64,
        kind: NativeMetadataKind,
        offset: usize,
        length: usize,
        loader: impl FnOnce(&mut [u8; PAGE_SIZE]) -> Result<()>,
        mutation: impl FnOnce(&mut [u8]) -> Result<()>,
        fault: Option<MetadataWalFaultPoint>,
    ) -> Result<u64> {
        // Step 1: Resolve the native block and mutable slot. Updates larger than
        // one slot use the whole-block mutation protocol.
        let key = NativeMetadataKey::new(fs_id, native_block);
        if length > NATIVE_SLOT_IMAGE_CAPACITY {
            let mut guard =
                self.acquire_native_metadata_with_loader(fs_id, native_block, kind, loader)?;
            let end = offset
                .checked_add(length)
                .filter(|end| *end <= PAGE_SIZE)
                .ok_or_else(|| Error::new(Errno::EINVAL))?;
            mutation(&mut guard.bytes_mut()[offset..end])?;
            let checksum = guard.image_checksum();
            return self.publish_native_mutation(guard, checksum);
        }
        let slot = NativeMetadataSlotKey::new(key, offset, length)?;
        let block = self.native_metadata.entry(key);
        let mut loader = Some(loader);

        // Step 2: Establish the block's NVM-resident base image on first use.
        // The exclusive admission prevents two writers from loading the SSD
        // baseline and publishing competing residency records.
        let shared_admission = loop {
            if block.resident().is_none() {
                let exclusive = block.coordinator.write();
                if block.resident().is_none() {
                    let mut baseline = [0u8; PAGE_SIZE];
                    loader.take().expect("native metadata loader consumed once")(&mut baseline)?;
                    let image = NativeMetadataImage::from_bytes(&baseline)?;
                    let image_ref = self.persist_native_metadata_image(key, &image, None)?;
                    let generation = block.coordinator.next_generation()?;
                    let record = NativeMetadataResidencyRecord::resident(
                        key,
                        kind,
                        generation,
                        image_ref,
                        image.checksum(),
                    )?;
                    let residency_ref = self.persist_latest_metadata(
                        native_residency_object_key(key),
                        &record,
                        None,
                    )?;
                    block.install(residency_ref);
                    block.coordinator.publish_generation(generation);
                }
                break exclusive.downgrade();
            }

            let shared = block.coordinator.read();
            if block.resident().is_some() {
                break shared;
            }
            // A writeback removed residency after the optimistic check but
            // before this reader entered the gate. Retry from the SSD loader.
            drop(shared);
        };

        // Step 3: The shared admission excludes block writeback. Only the
        // overlapping slot range is serialized with another foreground write.
        let slot_admission = block.coordinator.lock_slot(slot);

        // Step 4: Load the latest slot bytes. An existing slot record overrides
        // the base image; otherwise the slot starts from the resident base image.
        let residency_ref = block.resident().ok_or_else(|| {
            Error::with_message(Errno::ESTALE, "native slot residency disappeared")
        })?;
        let residency = self
            .read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)
            .map_err(|error| {
                Error::with_message(error.error(), "native slot residency record became stale")
            })?;
        if residency.key() != key || residency.kind()? != kind {
            return_errno_with_message!(Errno::EUCLEAN, "native slot base identity mismatch");
        }

        let current_slot = block.slot(slot);
        let mutation_guard = current_slot
            .map(|reference| self.lock_metadata_mutation(reference))
            .transpose()?;
        let (mut bytes, slot_generation) = if let Some(reference) = current_slot {
            let record = self
                .native_metadata_slot_record(slot, reference)
                .map_err(|error| {
                    Error::with_message(error.error(), "native slot record became stale")
                })?;
            if record.base_image_ref() != residency.image_ref() || record.kind()? != kind {
                return_errno_with_message!(Errno::ESTALE, "native slot base changed");
            }
            (
                record.bytes().to_vec(),
                record
                    .header()
                    .generation()
                    .checked_add(1)
                    .ok_or_else(|| Error::new(Errno::EOVERFLOW))?,
            )
        } else {
            let image = self.read_native_metadata_image(residency.image_ref())?;
            let end = slot.offset() + slot.length();
            (image.bytes()[slot.offset()..end].to_vec(), 1)
        };

        // Step 5: Apply the filesystem-provided update to the private slot image.
        mutation(&mut bytes)?;

        // Step 6: Persist the new slot generation, then publish its DRAM index
        // entry and advance the native block generation.
        let record = NativeMetadataSlotRecord::new(
            slot,
            kind,
            slot_generation,
            residency.image_ref(),
            &bytes,
        )?;
        let slot_ref = match current_slot {
            Some(current) => self
                .update_native_metadata_with_undo(
                    mutation_guard
                        .as_ref()
                        .expect("existing native slot must hold its mutation guard"),
                    current,
                    key,
                    &record,
                    fault,
                )
                .map_err(|error| {
                    Error::with_message(error.error(), "native slot in-place update lost ownership")
                })?,
            None => self
                .persist_latest_metadata(native_slot_object_key(slot), &record, None)
                .map_err(|error| {
                    Error::with_message(error.error(), "native slot first publication failed")
                })?,
        };
        block.install_slot(slot, slot_ref);
        let generation = block.coordinator.advance_generation()?;

        // Step 7: Release the existing object's mutation right and both admissions.
        drop(mutation_guard);
        drop(slot_admission);
        drop(shared_admission);
        Ok(generation)
    }

    /// Captures an immutable DRAM snapshot for asynchronous SSD writeback.
    ///
    /// Capturing does not change persistent state: the residency record remains
    /// the latest-copy selector until the SSD write is durable and removal wins
    /// the generation check.
    pub(crate) fn capture_native_metadata_writeback(
        self: &Arc<Self>,
        key: NativeMetadataKey,
    ) -> Result<NativeMetadataWriteback> {
        let block = self.native_metadata.entry(key);
        let _admission = block.coordinator.write();
        (|| {
            let residency_ref = block.resident().ok_or_else(|| Error::new(Errno::ENOENT))?;
            let residency =
                self.read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)?;
            if residency.key() != key {
                return_errno_with_message!(Errno::EUCLEAN, "native residency key mismatch");
            }
            let image = self.composed_native_metadata_image(&block, &residency)?;
            Ok(NativeMetadataWriteback {
                key,
                generation: block.coordinator.generation(),
                residency_ref,
                image_ref: residency.image_ref(),
                bytes: image,
            })
        })()
    }

    /// Removes NVM residency only if SSD contains the current generation.
    pub(crate) fn remove_native_metadata_residency(
        self: &Arc<Self>,
        key: NativeMetadataKey,
        generation: u64,
    ) -> Result<()> {
        self.remove_native_metadata_residency_if(key, generation, None)
    }

    pub(crate) fn complete_native_metadata_writeback(
        self: &Arc<Self>,
        writeback: &NativeMetadataWriteback,
    ) -> Result<()> {
        self.remove_native_metadata_residency_if(
            writeback.key(),
            writeback.generation(),
            Some((writeback.residency_ref(), writeback.image_ref())),
        )
    }

    fn remove_native_metadata_residency_if(
        self: &Arc<Self>,
        key: NativeMetadataKey,
        generation: u64,
        expected: Option<(PersistentObjectRef, PersistentObjectRef)>,
    ) -> Result<()> {
        let block = self.native_metadata.entry(key);
        let _admission = block.coordinator.write();
        (|| {
            let residency_ref = block.resident().ok_or_else(|| Error::new(Errno::ESTALE))?;
            let residency =
                self.read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)?;
            if residency.key() != key || block.coordinator.generation() != generation {
                return_errno_with_message!(Errno::ESTALE, "native metadata generation changed");
            }
            if expected.is_some_and(|(expected_residency, expected_image)| {
                residency_ref != expected_residency || residency.image_ref() != expected_image
            }) {
                return_errno_with_message!(Errno::ESTALE, "native metadata base changed");
            }
            if !block.remove_if_current(residency_ref) {
                return_errno_with_message!(Errno::ESTALE, "native residency changed");
            }
            // Stop new volatile readers from acquiring the old reference before
            // clearing it.  SSD is already durable, while a crash before the
            // persistent clear still reconstructs this residency from NVM.
            if let Err(error) = self.reclaim_committed_metadata(residency_ref) {
                block.install(residency_ref);
                return Err(error);
            }
            let obsolete_slots = block.remove_slots();
            let _ = self.reclaim_committed_metadata(residency.image_ref());
            for (_, slot_ref) in obsolete_slots {
                let _ = self.reclaim_committed_metadata(slot_ref);
            }
            Ok(())
        })()
    }

    /// Rebuilds the native-block resolver and reclaims unreferenced raw images.
    pub(super) fn recover_native_metadata(self: &Arc<Self>) -> Result<()> {
        let mut resident = BTreeMap::new();
        let mut slots = BTreeMap::new();
        let mut generations = BTreeMap::new();
        let mut live_images = Vec::new();
        let mut raw_images = Vec::new();
        let mut obsolete_records = Vec::new();
        for reference in self.committed_metadata_refs() {
            let object_key = self.persistent_metadata_key(reference)?;
            if is_native_image_object_key(object_key) {
                raw_images.push(reference);
                continue;
            }
            if !is_native_residency_object_key(object_key) && !is_native_slot_object_key(object_key)
            {
                continue;
            }
            if self.current_metadata_ref(object_key) != Some(reference) {
                obsolete_records.push(reference);
                continue;
            }
            if is_native_slot_object_key(object_key) {
                let slot = self
                    .read_latest_metadata::<NativeMetadataSlotRecord>(reference)
                    .map_err(|_| Error::new(Errno::EUCLEAN))?;
                let key = slot.key()?;
                if native_slot_object_key(key) != object_key
                    || slots.insert(key, reference).is_some()
                {
                    return_errno_with_message!(Errno::EUCLEAN, "duplicate native metadata slot");
                }
                generations
                    .entry(key.block)
                    .and_modify(|generation: &mut u64| {
                        *generation = (*generation).max(slot.header().generation());
                    })
                    .or_insert(slot.header().generation());
                continue;
            }
            let residency = self
                .read_latest_metadata::<NativeMetadataResidencyRecord>(reference)
                .map_err(|_| Error::new(Errno::EUCLEAN))?;
            if native_residency_object_key(residency.key()) != object_key
                || resident.insert(residency.key(), reference).is_some()
            {
                return_errno_with_message!(Errno::EUCLEAN, "duplicate native metadata residency");
            }
            let image = self
                .read_native_metadata_image(residency.image_ref())
                .map_err(|_| Error::new(Errno::EUCLEAN))?;
            if image.checksum() != residency.image_checksum() {
                return_errno_with_message!(
                    Errno::EUCLEAN,
                    "native metadata image checksum mismatch"
                );
            }
            if !live_images.contains(&residency.image_ref()) {
                live_images.push(residency.image_ref());
            }
            generations
                .entry(residency.key())
                .and_modify(|generation: &mut u64| {
                    *generation = (*generation).max(residency.header().generation());
                })
                .or_insert(residency.header().generation());
        }
        slots.retain(|key, reference| {
            let Some(residency_ref) = resident.get(&key.block).copied() else {
                obsolete_records.push(*reference);
                return false;
            };
            let Ok(residency) =
                self.read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)
            else {
                obsolete_records.push(*reference);
                return false;
            };
            let Ok(slot) = self.native_metadata_slot_record(*key, *reference) else {
                obsolete_records.push(*reference);
                return false;
            };
            if slot.base_image_ref() != residency.image_ref() {
                obsolete_records.push(*reference);
                return false;
            }
            true
        });
        self.native_metadata
            .replace_all(resident, slots, generations);
        for reference in raw_images {
            if !live_images.contains(&reference) {
                self.reclaim_committed_metadata(reference)?;
            }
        }
        for reference in obsolete_records {
            self.reclaim_committed_metadata(reference)?;
        }
        Ok(())
    }
}

#[cfg(ktest)]
mod tests {
    use core::sync::atomic::{AtomicUsize, Ordering};

    use ostd::prelude::ktest;

    use super::{
        NativeMetadataAdmission, NativeMetadataBlockIndex, NativeMetadataKey, NativeMetadataSlotKey,
    };
    use crate::{fs::rnvpc::metadata::PersistentObjectRef, prelude::*};

    #[ktest]
    fn native_metadata_block_index_reuses_stable_entry() {
        let index = NativeMetadataBlockIndex::new();
        let key = NativeMetadataKey::new(7, 1234);

        let first = index.entry(key);
        let second = index.entry(key);

        assert!(Arc::ptr_eq(&first, &second));
    }

    #[ktest]
    fn native_metadata_block_entry_partitions_slot_references() {
        let index = NativeMetadataBlockIndex::new();
        let key = NativeMetadataKey::new(9, 4321);
        let entry = index.entry(key);
        let first = NativeMetadataSlotKey::new(key, 0, 256).unwrap();
        let second = (256..PAGE_SIZE - 256)
            .step_by(256)
            .map(|offset| NativeMetadataSlotKey::new(key, offset, 256).unwrap())
            .find(|candidate| {
                NativeMetadataBlockIndex::slot_partition_index(first)
                    != NativeMetadataBlockIndex::slot_partition_index(*candidate)
            })
            .expect("inode-table slots must span more than one slot partition");
        let first_ref = PersistentObjectRef::new(11, 1).unwrap();
        let second_ref = PersistentObjectRef::new(12, 1).unwrap();

        entry.install_slot(first, first_ref);
        entry.install_slot(second, second_ref);

        assert_eq!(entry.slot(first), Some(first_ref));
        assert_eq!(entry.slot(second), Some(second_ref));
    }

    #[ktest]
    fn native_metadata_block_entry_survives_residency_and_slot_removal() {
        let index = NativeMetadataBlockIndex::new();
        let key = NativeMetadataKey::new(10, 8765);
        let entry = index.entry(key);
        let first = NativeMetadataSlotKey::new(key, 0, 256).unwrap();
        let second = (256..PAGE_SIZE - 256)
            .step_by(256)
            .map(|offset| NativeMetadataSlotKey::new(key, offset, 256).unwrap())
            .find(|candidate| {
                NativeMetadataBlockIndex::slot_partition_index(first)
                    != NativeMetadataBlockIndex::slot_partition_index(*candidate)
            })
            .unwrap();
        let residency = PersistentObjectRef::new(20, 1).unwrap();
        entry.install(residency);
        entry.install_slot(first, PersistentObjectRef::new(21, 1).unwrap());
        entry.install_slot(second, PersistentObjectRef::new(22, 1).unwrap());

        assert!(entry.remove_if_current(residency));
        assert_eq!(entry.remove_slots().len(), 2);
        assert!(entry.slot(first).is_none());
        assert!(entry.slot(second).is_none());
        assert!(Arc::ptr_eq(&entry, &index.entry(key)));
    }

    #[ktest]
    fn native_metadata_waiting_writer_precedes_late_reader() {
        let gate = Arc::new(NativeMetadataAdmission::new());
        let existing_reader = gate.read();
        let order = Arc::new(AtomicUsize::new(0));

        let writer_gate = gate.clone();
        let writer_order = order.clone();
        let writer = crate::thread::kernel_thread::ThreadOptions::new(move || {
            let _writer = writer_gate.write();
            assert_eq!(writer_order.swap(1, Ordering::AcqRel), 0);
            for _ in 0..32 {
                crate::thread::Thread::yield_now();
            }
        })
        .spawn();

        while gate.state.lock().waiting_writers == 0 {
            crate::thread::Thread::yield_now();
        }

        let reader_gate = gate.clone();
        let reader_order = order.clone();
        let late_reader = crate::thread::kernel_thread::ThreadOptions::new(move || {
            let _reader = reader_gate.read();
            assert_eq!(reader_order.swap(2, Ordering::AcqRel), 1);
        })
        .spawn();

        for _ in 0..32 {
            crate::thread::Thread::yield_now();
        }
        assert_eq!(order.load(Ordering::Acquire), 0);
        drop(existing_reader);

        writer.join();
        late_reader.join();
        assert_eq!(order.load(Ordering::Acquire), 2);
    }
}
