// SPDX-License-Identifier: MPL-2.0

//! EXT4 metadata writeback control state.
//!
//! This is deliberately separate from rTIO: it schedules writeback of EXT4
//! block-group and other native metadata resident in NVM, rather than migrating
//! file data pages.

use core::sync::atomic::{AtomicUsize, Ordering};

use crate::prelude::*;

pub(in crate::fs::fs_impls::ext4) struct Ext4MetadataWritebackControl {
    trigger: Arc<ostd::sync::WaitQueue>,
    request_seq: AtomicUsize,
}

impl Ext4MetadataWritebackControl {
    pub(in crate::fs::fs_impls::ext4) fn new() -> Self {
        Self {
            trigger: Arc::new(ostd::sync::WaitQueue::new()),
            request_seq: AtomicUsize::new(0),
        }
    }

    pub(super) fn trigger(&self) -> Arc<ostd::sync::WaitQueue> {
        self.trigger.clone()
    }

    pub(super) fn request_seq(&self) -> usize {
        self.request_seq.load(Ordering::Acquire)
    }

    pub(super) fn request(&self) {
        self.request_seq.fetch_add(1, Ordering::Release);
        self.trigger.wake_one();
    }
}
