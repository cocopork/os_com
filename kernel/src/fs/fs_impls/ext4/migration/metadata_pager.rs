// SPDX-License-Identifier: MPL-2.0

//! EXT4-native allocation metadata paging state.
//!
//! This is deliberately separate from rTIO: it manages EXT4 block-group
//! metadata residency rather than data-page migration.

use core::sync::atomic::{AtomicUsize, Ordering};

use crate::prelude::*;

pub(in crate::fs::fs_impls::ext4) struct Ext4MetadataPager {
    trigger: Arc<ostd::sync::WaitQueue>,
    epoch: AtomicUsize,
}

impl Ext4MetadataPager {
    pub(in crate::fs::fs_impls::ext4) fn new() -> Self {
        Self {
            trigger: Arc::new(ostd::sync::WaitQueue::new()),
            epoch: AtomicUsize::new(0),
        }
    }

    pub(super) fn trigger(&self) -> Arc<ostd::sync::WaitQueue> {
        self.trigger.clone()
    }

    pub(super) fn epoch(&self) -> usize {
        self.epoch.load(Ordering::Acquire)
    }

    pub(super) fn request(&self) {
        self.epoch.fetch_add(1, Ordering::Release);
        self.trigger.wake_one();
    }
}
