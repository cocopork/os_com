// SPDX-License-Identifier: MPL-2.0

//! Native EXT4 metadata images and their NVM-residency records.

use ostd::sync::WaitQueue;

use super::{
    frame::Rnvpc,
    index::PageKey,
    metadata::{
        LatestCopyRecord, PersistentMetadataHeader, PersistentMetadataKind,
        PersistentMetadataRecord, PersistentObjectRef,
    },
};
use crate::prelude::*;

/// Descriptor namespace used for raw native images.
pub(super) const NATIVE_IMAGE_OBJECT_INODE: u64 = u64::MAX - 2;
/// Descriptor namespace used for native-block residency records.
pub(super) const NATIVE_RESIDENCY_LOGICAL_INDEX: u64 = u64::MAX - 2;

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

pub(crate) fn native_metadata_checksum(bytes: &[u8]) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for byte in bytes {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

#[derive(Default)]
struct NativeMetadataDirectoryState {
    resident: BTreeMap<NativeMetadataKey, PersistentObjectRef>,
    mutating: BTreeSet<NativeMetadataKey>,
}

/// DRAM acceleration for residency records and per-native-block publication gates.
pub(super) struct NativeMetadataDirectory {
    state: Mutex<NativeMetadataDirectoryState>,
    waiters: WaitQueue,
}

impl NativeMetadataDirectory {
    pub(super) fn new() -> Self {
        Self {
            state: Mutex::new(NativeMetadataDirectoryState::default()),
            waiters: WaitQueue::new(),
        }
    }

    fn resident(&self, key: NativeMetadataKey) -> Option<PersistentObjectRef> {
        self.state.lock().resident.get(&key).copied()
    }

    fn install(&self, key: NativeMetadataKey, reference: PersistentObjectRef) {
        self.state.lock().resident.insert(key, reference);
    }

    fn remove_if_current(&self, key: NativeMetadataKey, reference: PersistentObjectRef) -> bool {
        let mut state = self.state.lock();
        if state.resident.get(&key).copied() != Some(reference) {
            return false;
        }
        state.resident.remove(&key);
        true
    }

    fn replace_all(&self, resident: BTreeMap<NativeMetadataKey, PersistentObjectRef>) {
        self.state.lock().resident = resident;
    }

    fn keys_for_fs(&self, fs_id: u64) -> Vec<NativeMetadataKey> {
        self.state
            .lock()
            .resident
            .keys()
            .copied()
            .filter(|key| key.fs_id() == fs_id)
            .collect()
    }

    fn acquire(&self, key: NativeMetadataKey) {
        loop {
            if self.state.lock().mutating.insert(key) {
                return;
            }
            let _ = self
                .waiters
                .wait_until(|| (!self.state.lock().mutating.contains(&key)).then_some(()));
        }
    }

    fn release(&self, key: NativeMetadataKey) {
        self.state.lock().mutating.remove(&key);
        self.waiters.wake_all();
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
    current_residency: Option<PersistentObjectRef>,
    current_image: Option<PersistentObjectRef>,
    generation: u64,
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

impl Drop for NativeMetadataGuard {
    fn drop(&mut self) {
        self.pool.native_metadata.release(self.key);
    }
}

/// Stable payload retained by rTIO while one native block is written to SSD.
pub(crate) struct NativeMetadataWriteback {
    key: NativeMetadataKey,
    generation: u64,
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
        self.native_metadata
            .resident(key)
            .map(|reference| self.read_latest_metadata(reference))
            .transpose()
    }

    /// Returns the persistent image selected for a native block, if any.
    pub(crate) fn native_metadata_ref(
        self: &Arc<Self>,
        key: NativeMetadataKey,
    ) -> Result<Option<PersistentObjectRef>> {
        let Some(residency_ref) = self.native_metadata.resident(key) else {
            return Ok(None);
        };
        let residency =
            self.read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)?;
        if residency.key() != key {
            return_errno_with_message!(Errno::EUCLEAN, "native metadata index key mismatch");
        }
        Ok(Some(residency.image_ref()))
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
        loop {
            let Some(residency_ref) = self.native_metadata.resident(key) else {
                return Ok(NativeMetadataSource::Ssd {
                    native_block: key.native_block(),
                });
            };
            let residency = self
                .read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)
                .map_err(|error| {
                    if self.native_metadata.resident(key) != Some(residency_ref) {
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
            let image_ref = residency.image_ref();
            let image = match self.read_native_metadata_image(image_ref) {
                Ok(image) => image,
                Err(_) if self.native_metadata.resident(key) != Some(residency_ref) => continue,
                Err(_) => return_errno!(Errno::EUCLEAN),
            };
            if image.checksum() != residency.image_checksum() {
                return_errno_with_message!(
                    Errno::EUCLEAN,
                    "native metadata image checksum mismatch"
                );
            }
            if self.native_metadata.resident(key) != Some(residency_ref) {
                continue;
            }
            dst.copy_from_slice(image.bytes());
            return Ok(NativeMetadataSource::Nvm { image_ref });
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
        let key = NativeMetadataKey::new(fs_id, native_block);
        let fallback = NativeMetadataImage::from_bytes(ssd_bytes)?;
        self.native_metadata.acquire(key);
        let acquired = (|| {
            let Some(residency_ref) = self.native_metadata.resident(key) else {
                return Ok(NativeMetadataGuard {
                    pool: self.clone(),
                    key,
                    kind,
                    current_residency: None,
                    current_image: None,
                    generation: 0,
                    image: fallback,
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
            let image = self
                .read_native_metadata_image(residency.image_ref())
                .map_err(|_| Error::new(Errno::EUCLEAN))?;
            if image.checksum() != residency.image_checksum() {
                return_errno_with_message!(
                    Errno::EUCLEAN,
                    "native metadata image checksum mismatch"
                );
            }
            Ok(NativeMetadataGuard {
                pool: self.clone(),
                key,
                kind,
                current_residency: Some(residency_ref),
                current_image: Some(residency.image_ref()),
                generation: residency.header().generation(),
                image,
            })
        })();
        if acquired.is_err() {
            self.native_metadata.release(key);
        }
        acquired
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
        let generation = guard
            .generation
            .checked_add(1)
            .ok_or_else(|| Error::new(Errno::EOVERFLOW))?;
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
        self.native_metadata.install(guard.key, residency_ref);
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
        self.native_metadata.acquire(key);
        let result = (|| {
            let residency_ref = self
                .native_metadata
                .resident(key)
                .ok_or_else(|| Error::new(Errno::ENOENT))?;
            let residency =
                self.read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)?;
            if residency.key() != key {
                return_errno_with_message!(Errno::EUCLEAN, "native residency key mismatch");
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
            Ok(NativeMetadataWriteback {
                key,
                generation: residency.header().generation(),
                image_ref: residency.image_ref(),
                bytes: image,
            })
        })();
        self.native_metadata.release(key);
        result
    }

    /// Removes NVM residency only if SSD contains the current generation.
    pub(crate) fn remove_native_metadata_residency(
        self: &Arc<Self>,
        key: NativeMetadataKey,
        generation: u64,
    ) -> Result<()> {
        self.native_metadata.acquire(key);
        let result = (|| {
            let residency_ref = self
                .native_metadata
                .resident(key)
                .ok_or_else(|| Error::new(Errno::ESTALE))?;
            let residency =
                self.read_latest_metadata::<NativeMetadataResidencyRecord>(residency_ref)?;
            if residency.key() != key || residency.header().generation() != generation {
                return_errno_with_message!(Errno::ESTALE, "native metadata generation changed");
            }
            // Removing the persistent selector is the commit point: its absence
            // means SSD is latest. A crash before this point retains the NVM
            // image; a crash after it may only leak an unreferenced image.
            self.reclaim_committed_metadata(residency_ref)?;
            if !self.native_metadata.remove_if_current(key, residency_ref) {
                return_errno_with_message!(Errno::ESTALE, "native residency changed");
            }
            let _ = self.reclaim_committed_metadata(residency.image_ref());
            Ok(())
        })();
        self.native_metadata.release(key);
        result
    }

    /// Rebuilds the native-block resolver and reclaims unreferenced raw images.
    pub(super) fn recover_native_metadata(self: &Arc<Self>) -> Result<()> {
        let mut resident = BTreeMap::new();
        let mut live_images = Vec::new();
        let mut raw_images = Vec::new();
        let mut obsolete_residencies = Vec::new();
        for reference in self.committed_metadata_refs() {
            let object_key = self.persistent_metadata_key(reference)?;
            if is_native_image_object_key(object_key) {
                raw_images.push(reference);
                continue;
            }
            if !is_native_residency_object_key(object_key) {
                continue;
            }
            if self.current_metadata_ref(object_key) != Some(reference) {
                obsolete_residencies.push(reference);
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
        }
        self.native_metadata.replace_all(resident);
        for reference in raw_images {
            if !live_images.contains(&reference) {
                self.reclaim_committed_metadata(reference)?;
            }
        }
        for reference in obsolete_residencies {
            self.reclaim_committed_metadata(reference)?;
        }
        Ok(())
    }
}
