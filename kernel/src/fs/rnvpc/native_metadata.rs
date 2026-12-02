// SPDX-License-Identifier: MPL-2.0

//! Native EXT4 metadata images and their independent latest-copy selectors.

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
/// Descriptor namespace used for native-block latest-copy sidecars.
pub(super) const NATIVE_SIDECAR_LOGICAL_INDEX: u64 = u64::MAX - 2;

pub(super) const fn native_image_object_key(fs_id: u64, slot: u64) -> PageKey {
    PageKey::new(fs_id, NATIVE_IMAGE_OBJECT_INODE, slot)
}

pub(super) const fn native_sidecar_object_key(key: NativeMetadataKey) -> PageKey {
    PageKey::new(key.fs_id, key.native_block, NATIVE_SIDECAR_LOGICAL_INDEX)
}

pub(super) const fn is_native_image_object_key(key: PageKey) -> bool {
    key.inode == NATIVE_IMAGE_OBJECT_INODE
}

pub(super) const fn is_native_sidecar_object_key(key: PageKey) -> bool {
    key.page_index == NATIVE_SIDECAR_LOGICAL_INDEX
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

/// Selects which medium contains the latest recoverable native block.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub(crate) enum NativeMetadataLatestCopyState {
    LatestOnSsd = 1,
    LatestOnNvm = 2,
    NvmWriteback = 3,
}

impl NativeMetadataLatestCopyState {
    fn from_u16(value: u16) -> Result<Self> {
        match value {
            1 => Ok(Self::LatestOnSsd),
            2 => Ok(Self::LatestOnNvm),
            3 => Ok(Self::NvmWriteback),
            _ => {
                return_errno_with_message!(
                    Errno::EINVAL,
                    "invalid native metadata latest-copy state"
                )
            }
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

/// Persistent sidecar selecting the latest copy of one native EXT4 block.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Pod)]
pub(crate) struct NativeMetadataLatestCopyRecord {
    header: PersistentMetadataHeader,
    native_block: u64,
    metadata_kind: u16,
    latest_copy_state: u16,
    reserved_align: u32,
    image_ref: PersistentObjectRef,
    image_checksum: u32,
    reserved0: u32,
    ssd_durable_generation: u64,
    reserved: [u8; 32],
}

impl NativeMetadataLatestCopyRecord {
    pub(crate) fn latest_on_nvm(
        key: NativeMetadataKey,
        kind: NativeMetadataKind,
        generation: u64,
        image_ref: PersistentObjectRef,
        image_checksum: u32,
        ssd_durable_generation: u64,
    ) -> Result<Self> {
        Self::new(
            key,
            kind,
            generation,
            NativeMetadataLatestCopyState::LatestOnNvm,
            image_ref,
            image_checksum,
            ssd_durable_generation,
        )
    }

    pub(crate) fn nvm_writeback(
        key: NativeMetadataKey,
        kind: NativeMetadataKind,
        generation: u64,
        image_ref: PersistentObjectRef,
        image_checksum: u32,
        ssd_durable_generation: u64,
    ) -> Result<Self> {
        Self::new(
            key,
            kind,
            generation,
            NativeMetadataLatestCopyState::NvmWriteback,
            image_ref,
            image_checksum,
            ssd_durable_generation,
        )
    }

    pub(crate) fn latest_on_ssd(
        key: NativeMetadataKey,
        kind: NativeMetadataKind,
        generation: u64,
    ) -> Result<Self> {
        Self::new(
            key,
            kind,
            generation,
            NativeMetadataLatestCopyState::LatestOnSsd,
            PersistentObjectRef::NONE,
            0,
            generation,
        )
    }

    #[expect(clippy::too_many_arguments)]
    fn new(
        key: NativeMetadataKey,
        kind: NativeMetadataKind,
        generation: u64,
        state: NativeMetadataLatestCopyState,
        image_ref: PersistentObjectRef,
        image_checksum: u32,
        ssd_durable_generation: u64,
    ) -> Result<Self> {
        let record = Self {
            header: PersistentMetadataHeader::new(
                PersistentMetadataKind::NativeMetadataLatestCopy,
                size_of::<Self>() - size_of::<PersistentMetadataHeader>(),
                key.fs_id,
                key.native_block,
                generation,
            )?,
            native_block: key.native_block,
            metadata_kind: kind as u16,
            latest_copy_state: state as u16,
            reserved_align: 0,
            image_ref,
            image_checksum,
            reserved0: 0,
            ssd_durable_generation,
            reserved: [0; 32],
        };
        record.validate()?;
        Ok(record)
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != size_of::<Self>() {
            return_errno_with_message!(Errno::EINVAL, "invalid native metadata sidecar size");
        }
        let record = Self::from_bytes(bytes);
        record.validate()?;
        Ok(record)
    }

    pub(crate) fn validate(&self) -> Result<()> {
        self.header.validate(
            PersistentMetadataKind::NativeMetadataLatestCopy,
            size_of::<Self>() - size_of::<PersistentMetadataHeader>(),
        )?;
        self.image_ref.validate()?;
        let state = self.state()?;
        if self.header.generation() == 0
            || self.header.inode() != self.native_block
            || self.ssd_durable_generation > self.header.generation()
        {
            return_errno_with_message!(Errno::EINVAL, "invalid native metadata generation");
        }
        match state {
            NativeMetadataLatestCopyState::LatestOnSsd => {
                if !self.image_ref.is_none()
                    || self.image_checksum != 0
                    || self.ssd_durable_generation != self.header.generation()
                {
                    return_errno_with_message!(
                        Errno::EUCLEAN,
                        "SSD-latest native metadata retains an NVM image"
                    );
                }
            }
            NativeMetadataLatestCopyState::LatestOnNvm
            | NativeMetadataLatestCopyState::NvmWriteback => {
                if self.image_ref.is_none() {
                    return_errno_with_message!(
                        Errno::EUCLEAN,
                        "NVM-latest native metadata has no image"
                    );
                }
            }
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

    pub(crate) fn state(&self) -> Result<NativeMetadataLatestCopyState> {
        NativeMetadataLatestCopyState::from_u16(self.latest_copy_state)
    }

    pub(crate) const fn image_ref(&self) -> PersistentObjectRef {
        self.image_ref
    }

    pub(crate) const fn image_checksum(&self) -> u32 {
        self.image_checksum
    }

    pub(crate) const fn ssd_durable_generation(&self) -> u64 {
        self.ssd_durable_generation
    }
}

impl PersistentMetadataRecord for NativeMetadataLatestCopyRecord {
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

impl LatestCopyRecord for NativeMetadataLatestCopyRecord {}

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
    latest: BTreeMap<NativeMetadataKey, PersistentObjectRef>,
    mutating: BTreeSet<NativeMetadataKey>,
}

/// DRAM acceleration for persistent sidecars and per-native-block publication gates.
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

    fn latest(&self, key: NativeMetadataKey) -> Option<PersistentObjectRef> {
        self.state.lock().latest.get(&key).copied()
    }

    fn install(&self, key: NativeMetadataKey, reference: PersistentObjectRef) {
        self.state.lock().latest.insert(key, reference);
    }

    fn replace_all(&self, latest: BTreeMap<NativeMetadataKey, PersistentObjectRef>) {
        self.state.lock().latest = latest;
    }

    fn keys_for_fs(&self, fs_id: u64) -> Vec<NativeMetadataKey> {
        self.state
            .lock()
            .latest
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
    current_sidecar: Option<PersistentObjectRef>,
    current_image: Option<PersistentObjectRef>,
    generation: u64,
    ssd_durable_generation: u64,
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
            let Some(sidecar) = self.native_metadata_latest_record(key)? else {
                continue;
            };
            if sidecar.kind()? != NativeMetadataKind::BlockBitmap
                && sidecar.state()? != NativeMetadataLatestCopyState::LatestOnSsd
            {
                candidates.push(key);
            }
        }
        Ok(candidates)
    }

    pub(crate) fn native_metadata_latest_record(
        self: &Arc<Self>,
        key: NativeMetadataKey,
    ) -> Result<Option<NativeMetadataLatestCopyRecord>> {
        self.native_metadata
            .latest(key)
            .map(|reference| self.read_latest_metadata(reference))
            .transpose()
    }

    /// Returns the persistent image selected for a native block, if any.
    pub(crate) fn native_metadata_ref(
        self: &Arc<Self>,
        key: NativeMetadataKey,
    ) -> Result<Option<PersistentObjectRef>> {
        let Some(sidecar_ref) = self.native_metadata.latest(key) else {
            return Ok(None);
        };
        let sidecar = self.read_latest_metadata::<NativeMetadataLatestCopyRecord>(sidecar_ref)?;
        if sidecar.key() != key {
            return_errno_with_message!(Errno::EUCLEAN, "native metadata index key mismatch");
        }
        match sidecar.state()? {
            NativeMetadataLatestCopyState::LatestOnSsd => Ok(None),
            NativeMetadataLatestCopyState::LatestOnNvm
            | NativeMetadataLatestCopyState::NvmWriteback => Ok(Some(sidecar.image_ref())),
        }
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
            let Some(sidecar_ref) = self.native_metadata.latest(key) else {
                return Ok(NativeMetadataSource::Ssd {
                    native_block: key.native_block(),
                });
            };
            let sidecar = self
                .read_latest_metadata::<NativeMetadataLatestCopyRecord>(sidecar_ref)
                .map_err(|error| {
                    if self.native_metadata.latest(key) != Some(sidecar_ref) {
                        Error::new(Errno::ESTALE)
                    } else {
                        error
                    }
                });
            let sidecar = match sidecar {
                Ok(sidecar) => sidecar,
                Err(error) if error.error() == Errno::ESTALE => continue,
                Err(error) => return Err(error),
            };
            if sidecar.key() != key {
                return_errno_with_message!(Errno::EUCLEAN, "native metadata index key mismatch");
            }
            if sidecar.state()? == NativeMetadataLatestCopyState::LatestOnSsd {
                if self.native_metadata.latest(key) == Some(sidecar_ref) {
                    return Ok(NativeMetadataSource::Ssd {
                        native_block: key.native_block(),
                    });
                }
                continue;
            }
            let image_ref = sidecar.image_ref();
            let image = match self.read_native_metadata_image(image_ref) {
                Ok(image) => image,
                Err(_) if self.native_metadata.latest(key) != Some(sidecar_ref) => continue,
                Err(_) => return_errno!(Errno::EUCLEAN),
            };
            if image.checksum() != sidecar.image_checksum() {
                return_errno_with_message!(
                    Errno::EUCLEAN,
                    "native metadata image checksum mismatch"
                );
            }
            if self.native_metadata.latest(key) != Some(sidecar_ref) {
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
            let Some(sidecar_ref) = self.native_metadata.latest(key) else {
                return Ok(NativeMetadataGuard {
                    pool: self.clone(),
                    key,
                    kind,
                    current_sidecar: None,
                    current_image: None,
                    generation: 0,
                    ssd_durable_generation: 0,
                    image: fallback,
                });
            };
            let sidecar =
                self.read_latest_metadata::<NativeMetadataLatestCopyRecord>(sidecar_ref)?;
            if sidecar.key() != key || sidecar.kind()? != kind {
                return_errno_with_message!(
                    Errno::EUCLEAN,
                    "native metadata sidecar identity mismatch"
                );
            }
            let (image, current_image) = match sidecar.state()? {
                NativeMetadataLatestCopyState::LatestOnSsd => (fallback, None),
                NativeMetadataLatestCopyState::LatestOnNvm
                | NativeMetadataLatestCopyState::NvmWriteback => {
                    let image = self
                        .read_native_metadata_image(sidecar.image_ref())
                        .map_err(|_| Error::new(Errno::EUCLEAN))?;
                    if image.checksum() != sidecar.image_checksum() {
                        return_errno_with_message!(
                            Errno::EUCLEAN,
                            "native metadata image checksum mismatch"
                        );
                    }
                    (image, Some(sidecar.image_ref()))
                }
            };
            Ok(NativeMetadataGuard {
                pool: self.clone(),
                key,
                kind,
                current_sidecar: Some(sidecar_ref),
                current_image,
                generation: sidecar.header().generation(),
                ssd_durable_generation: sidecar.ssd_durable_generation(),
                image,
            })
        })();
        if acquired.is_err() {
            self.native_metadata.release(key);
        }
        acquired
    }

    /// Persists a private image and atomically publishes it through the sidecar.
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
        let record = NativeMetadataLatestCopyRecord::latest_on_nvm(
            guard.key,
            guard.kind,
            generation,
            image_ref,
            image_checksum,
            guard.ssd_durable_generation,
        )?;
        let sidecar_ref = match guard.current_sidecar {
            Some(current) => self.replace_latest_metadata(current, &record, None),
            None => {
                self.persist_latest_metadata(native_sidecar_object_key(guard.key), &record, None)
            }
        };
        let sidecar_ref = match sidecar_ref {
            Ok(reference) => reference,
            Err(error) => return Err(error),
        };
        self.native_metadata.install(guard.key, sidecar_ref);
        // Publication has committed at this point. Retirement is opportunistic:
        // a concurrent resolver may still pin the previous generation, and a
        // failed retirement must not turn a committed mutation into an error.
        // Recovery traces the selected sidecars and reclaims any leftovers.
        if let Some(old_image) = guard.current_image {
            let _ = self.reclaim_committed_metadata(old_image);
        }
        if let Some(old_sidecar) = guard.current_sidecar {
            let _ = self.reclaim_committed_metadata(old_sidecar);
        }
        Ok(generation)
    }

    /// Marks a native NVM image as being written to its final SSD block.
    pub(crate) fn begin_native_handoff(
        self: &Arc<Self>,
        key: NativeMetadataKey,
    ) -> Result<NativeMetadataWriteback> {
        self.native_metadata.acquire(key);
        let result = (|| {
            let sidecar_ref = self
                .native_metadata
                .latest(key)
                .ok_or_else(|| Error::new(Errno::ENOENT))?;
            let sidecar =
                self.read_latest_metadata::<NativeMetadataLatestCopyRecord>(sidecar_ref)?;
            let state = sidecar.state()?;
            if state == NativeMetadataLatestCopyState::LatestOnSsd {
                return_errno_with_message!(Errno::ESTALE, "native metadata is already SSD-latest");
            }
            let image = self
                .read_native_metadata_image(sidecar.image_ref())
                .map_err(|_| Error::new(Errno::EUCLEAN))?;
            if image.checksum() != sidecar.image_checksum() {
                return_errno_with_message!(
                    Errno::EUCLEAN,
                    "native metadata image checksum mismatch"
                );
            }
            if state == NativeMetadataLatestCopyState::LatestOnNvm {
                let writeback = NativeMetadataLatestCopyRecord::nvm_writeback(
                    key,
                    sidecar.kind()?,
                    sidecar.header().generation(),
                    sidecar.image_ref(),
                    sidecar.image_checksum(),
                    sidecar.ssd_durable_generation(),
                )?;
                let replacement = self.replace_latest_metadata(sidecar_ref, &writeback, None)?;
                self.native_metadata.install(key, replacement);
                let _ = self.reclaim_committed_metadata(sidecar_ref);
            }
            Ok(NativeMetadataWriteback {
                key,
                generation: sidecar.header().generation(),
                image_ref: sidecar.image_ref(),
                bytes: image,
            })
        })();
        self.native_metadata.release(key);
        result
    }

    /// Publishes SSD as latest only if the completed generation is still current.
    pub(crate) fn finish_native_handoff(
        self: &Arc<Self>,
        key: NativeMetadataKey,
        generation: u64,
    ) -> Result<()> {
        self.native_metadata.acquire(key);
        let result = (|| {
            let sidecar_ref = self
                .native_metadata
                .latest(key)
                .ok_or_else(|| Error::new(Errno::ESTALE))?;
            let sidecar =
                self.read_latest_metadata::<NativeMetadataLatestCopyRecord>(sidecar_ref)?;
            if sidecar.header().generation() != generation
                || sidecar.state()? != NativeMetadataLatestCopyState::NvmWriteback
            {
                return_errno_with_message!(Errno::ESTALE, "native metadata generation changed");
            }
            let clean =
                NativeMetadataLatestCopyRecord::latest_on_ssd(key, sidecar.kind()?, generation)?;
            let replacement = self.replace_latest_metadata(sidecar_ref, &clean, None)?;
            self.native_metadata.install(key, replacement);
            let _ = self.reclaim_committed_metadata(sidecar.image_ref());
            let _ = self.reclaim_committed_metadata(sidecar_ref);
            Ok(())
        })();
        self.native_metadata.release(key);
        result
    }

    /// Rebuilds the native-block resolver and reclaims unreferenced raw images.
    pub(super) fn recover_native_metadata(self: &Arc<Self>) -> Result<()> {
        let mut latest = BTreeMap::new();
        let mut live_images = Vec::new();
        let mut raw_images = Vec::new();
        let mut obsolete_sidecars = Vec::new();
        for reference in self.committed_metadata_refs() {
            let object_key = self.persistent_metadata_key(reference)?;
            if is_native_image_object_key(object_key) {
                raw_images.push(reference);
                continue;
            }
            if !is_native_sidecar_object_key(object_key) {
                continue;
            }
            if self.current_metadata_ref(object_key) != Some(reference) {
                obsolete_sidecars.push(reference);
                continue;
            }
            let sidecar = self
                .read_latest_metadata::<NativeMetadataLatestCopyRecord>(reference)
                .map_err(|_| Error::new(Errno::EUCLEAN))?;
            if native_sidecar_object_key(sidecar.key()) != object_key
                || latest.insert(sidecar.key(), reference).is_some()
            {
                return_errno_with_message!(Errno::EUCLEAN, "duplicate native metadata sidecar");
            }
            if sidecar.state()? != NativeMetadataLatestCopyState::LatestOnSsd {
                let image = self
                    .read_native_metadata_image(sidecar.image_ref())
                    .map_err(|_| Error::new(Errno::EUCLEAN))?;
                if image.checksum() != sidecar.image_checksum() {
                    return_errno_with_message!(
                        Errno::EUCLEAN,
                        "native metadata image checksum mismatch"
                    );
                }
                if !live_images.contains(&sidecar.image_ref()) {
                    live_images.push(sidecar.image_ref());
                }
            }
        }
        self.native_metadata.replace_all(latest);
        for reference in raw_images {
            if !live_images.contains(&reference) {
                self.reclaim_committed_metadata(reference)?;
            }
        }
        for reference in obsolete_sidecars {
            self.reclaim_committed_metadata(reference)?;
        }
        Ok(())
    }
}
