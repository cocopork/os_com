// SPDX-License-Identifier: MPL-2.0

//! Foreground NVPage staging has separate workers from rTIO. Publishing a
//! mapping may sleep for capacity that only rTIO can release.

use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use ostd::sync::WaitQueue;

use super::{Ext4, Inode, prelude::*};

const WORKERS: usize = 4;
pub(super) const BATCH_PAGES: usize = 128;
const MAX_DELAY: Duration = Duration::from_millis(1);

#[derive(Default)]
pub(super) struct DrainWorkers {
    queues: Vec<Arc<DrainQueue>>,
    next_owner: AtomicUsize,
}

struct DrainQueue {
    // Retain the mount until the queued inode has finished publishing.
    ready: SpinLock<VecDeque<(Arc<Ext4>, Arc<Inode>)>>,
    pending: AtomicUsize,
    trigger: WaitQueue,
    stopping: AtomicBool,
    urgent: AtomicBool,
    failed: AtomicBool,
}

impl DrainWorkers {
    pub(super) fn new(enabled: bool) -> Self {
        let mut workers = Self::default();
        if enabled {
            workers.start();
        }
        workers
    }

    fn start(&mut self) {
        for _ in 0..WORKERS {
            let queue = Arc::new(DrainQueue {
                ready: SpinLock::new(VecDeque::new()),
                pending: AtomicUsize::new(0),
                trigger: WaitQueue::new(),
                stopping: AtomicBool::new(false),
                urgent: AtomicBool::new(false),
                failed: AtomicBool::new(false),
            });
            self.queues.push(queue.clone());
            crate::thread::kernel_thread::ThreadOptions::new(move || queue.run()).spawn();
        }
    }

    pub(super) fn request_progress(&self) -> Result<()> {
        for queue in &self.queues {
            if queue.failed.load(Ordering::Acquire) {
                return_errno!(Errno::EIO);
            }
            if queue.pending.load(Ordering::Acquire) != 0 {
                queue.urgent.store(true, Ordering::Release);
                queue.trigger.wake_one();
            }
        }
        Ok(())
    }

    fn owner(&self, inode: &Inode) -> &DrainQueue {
        // Inode-table allocation can stride by a whole block. Using the
        // low bits of ino would then put every writer on the same worker.
        let owner = inode
            .drain_owner
            .call_once(|| self.next_owner.fetch_add(1, Ordering::Relaxed) % self.queues.len());
        &self.queues[*owner]
    }

    // Called under async_pages, so a consumer cannot retire an uncounted page.
    pub(super) fn added(&self, inode: &Inode) {
        let queue = self.owner(inode);
        if queue.pending.fetch_add(1, Ordering::AcqRel) + 1 == BATCH_PAGES {
            queue.trigger.wake_one();
        }
    }

    pub(super) fn retired(&self, inode: &Inode, pages: usize) {
        if pages != 0 {
            self.owner(inode).pending.fetch_sub(pages, Ordering::AcqRel);
        }
    }
}

impl Drop for DrainWorkers {
    fn drop(&mut self) {
        for queue in &self.queues {
            queue.stopping.store(true, Ordering::Release);
            queue.trigger.wake_all();
        }
    }
}

impl Ext4 {
    pub(super) fn schedule_async_write(self: &Arc<Self>, inode: &Inode) {
        if !inode.mark_async_write_queued() {
            return;
        }
        let queue = self.drains.owner(inode);
        let Some(inode) = inode.self_arc() else {
            return;
        };
        let mut ready = queue.ready.lock();
        let wake = ready.is_empty();
        ready.push_back((self.clone(), inode));
        drop(ready);
        if wake {
            queue.trigger.wake_one();
        }
    }
}

impl DrainQueue {
    fn run(&self) {
        loop {
            self.trigger.wait_until(|| {
                (self.stopping.load(Ordering::Acquire) || !self.ready.lock().is_empty())
                    .then_some(())
            });
            if self.stopping.load(Ordering::Acquire) {
                return;
            }
            // Delay only the first small batch after idle. Once active, serve
            // ready inodes round-robin without a timer between batches.
            if self.pending.load(Ordering::Acquire) < BATCH_PAGES {
                let _ = self.trigger.wait_until_or_timeout(
                    || {
                        (self.urgent.load(Ordering::Acquire)
                            || self.pending.load(Ordering::Acquire) >= BATCH_PAGES)
                            .then_some(())
                    },
                    &MAX_DELAY,
                );
            }
            self.urgent.store(false, Ordering::Release);
            loop {
                let item = self.ready.lock().pop_front();
                let Some((fs, inode)) = item else {
                    break;
                };
                let result = inode.drain_async_batch();
                inode.clear_async_write_queued();
                if let Err(error) = result {
                    self.failed.store(true, Ordering::Release);
                    error!("EXT4 asynchronous foreground drain failed: {error:?}");
                } else if inode.has_async_writes() {
                    fs.schedule_async_write(&inode);
                }
            }
        }
    }
}
