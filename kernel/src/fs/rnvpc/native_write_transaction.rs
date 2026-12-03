// SPDX-License-Identifier: MPL-2.0

//! Mapping-free foreground range-write publication for rNVPCe.
//!
//! This module deliberately knows neither the retired custom inode/extent
//! graph nor SSD allocation records. The caller first persists NVPage data and
//! redirects, then this transaction optionally publishes the native inode-table
//! image that makes an EOF extension visible.

use core::ops::Range;

use super::{
    frame::Rnvpc,
    native_metadata::{NativeMetadataKey, NativeMetadataKind},
};
use crate::{fs::fs_impls::ext4::pipeline_profile as pp, prelude::*};

/// An SSD mapping that already existed before this foreground write.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct NativeSsdMapping {
    logical_blocks: Range<u64>,
    physical_start: u64,
}

impl NativeSsdMapping {
    pub(crate) fn new(logical_blocks: Range<u64>, physical_start: u64) -> Result<Self> {
        if logical_blocks.is_empty() || physical_start == 0 {
            return_errno_with_message!(Errno::EINVAL, "invalid native SSD mapping");
        }
        Ok(Self {
            logical_blocks,
            physical_start,
        })
    }

    pub(crate) fn logical_blocks(&self) -> Range<u64> {
        self.logical_blocks.clone()
    }

    pub(crate) const fn physical_start(&self) -> u64 {
        self.physical_start
    }
}

/// Foreground identity and visibility plan without an SSD allocation target.
#[derive(Debug)]
pub(crate) struct NativeRangeWritePlan {
    fs_id: u64,
    inode: u64,
    inode_table_block: u64,
    inode_offset: usize,
    inode_size: usize,
    byte_range: Range<u64>,
    old_file_size: u64,
    new_file_size: u64,
    existing_ssd_mappings: Vec<NativeSsdMapping>,
    publish_inode: bool,
}

impl NativeRangeWritePlan {
    #[expect(clippy::too_many_arguments)]
    pub(crate) fn new(
        fs_id: u64,
        inode: u64,
        inode_table_block: u64,
        inode_offset: usize,
        inode_size: usize,
        byte_range: Range<u64>,
        old_file_size: u64,
        existing_ssd_mappings: Vec<NativeSsdMapping>,
        publish_inode: bool,
    ) -> Result<Self> {
        if fs_id == 0
            || inode == 0
            || byte_range.is_empty()
            || inode_size == 0
            || inode_offset
                .checked_add(inode_size)
                .is_none_or(|end| end > PAGE_SIZE)
        {
            return_errno_with_message!(Errno::EINVAL, "invalid native range-write plan");
        }
        let new_file_size = old_file_size.max(byte_range.end);
        if new_file_size > old_file_size && !publish_inode {
            return_errno_with_message!(
                Errno::EINVAL,
                "an EOF-extending native write must publish its inode image"
            );
        }
        Ok(Self {
            fs_id,
            inode,
            inode_table_block,
            inode_offset,
            inode_size,
            byte_range,
            old_file_size,
            new_file_size,
            existing_ssd_mappings,
            publish_inode,
        })
    }

    pub(crate) const fn fs_id(&self) -> u64 {
        self.fs_id
    }

    pub(crate) const fn inode(&self) -> u64 {
        self.inode
    }

    pub(crate) const fn inode_key(&self) -> NativeMetadataKey {
        NativeMetadataKey::new(self.fs_id, self.inode_table_block)
    }

    pub(crate) fn byte_range(&self) -> Range<u64> {
        self.byte_range.clone()
    }

    pub(crate) const fn old_file_size(&self) -> u64 {
        self.old_file_size
    }

    pub(crate) const fn new_file_size(&self) -> u64 {
        self.new_file_size
    }

    pub(crate) fn existing_ssd_mappings(&self) -> &[NativeSsdMapping] {
        &self.existing_ssd_mappings
    }
}

/// Result of the final native foreground publication sequence.
pub(crate) struct CommittedNativeRangeWrite<T> {
    redirect_result: T,
    inode_generation: Option<u64>,
}

impl<T> CommittedNativeRangeWrite<T> {
    pub(crate) fn into_redirect_result(self) -> T {
        self.redirect_result
    }

    pub(crate) const fn inode_generation(&self) -> Option<u64> {
        self.inode_generation
    }
}

/// Persists NV data/redirects before publishing an inode-table image.
///
/// `publish_redirects` is the data commit point for an overwrite. For an EOF
/// extension, `patch_inode` publishes a crash-atomic after-image for the exact
/// native inode slot; that slot publication is the visibility commit point.
/// Failure after redirect publication leaves only an unreachable suffix above
/// the old `i_size`, which recovery can discard.
pub(crate) fn commit_native_range_write<T>(
    pool: &Arc<Rnvpc>,
    plan: &NativeRangeWritePlan,
    load_ssd_inode_table: impl FnOnce(&mut [u8; PAGE_SIZE]) -> Result<()>,
    publish_redirects: impl FnOnce() -> Result<T>,
    patch_inode: impl FnOnce(&mut [u8]) -> Result<()>,
) -> Result<CommittedNativeRangeWrite<T>> {
    let redirect_started = pp::now();
    let redirect_result = publish_redirects()?;
    pp::NV_COMMIT_REDIRECT.record_since(redirect_started, 1);
    let inode_generation = if plan.publish_inode {
        let inode_slot_started = pp::now();
        let generation = pool.mutate_native_metadata_slot_with_loader(
            plan.fs_id,
            plan.inode_table_block,
            NativeMetadataKind::InodeTable,
            plan.inode_offset,
            plan.inode_size,
            load_ssd_inode_table,
            patch_inode,
        )?;
        pp::NV_COMMIT_INODE_SLOT.record_since(inode_slot_started, 1);
        Some(generation)
    } else {
        None
    };
    Ok(CommittedNativeRangeWrite {
        redirect_result,
        inode_generation,
    })
}
