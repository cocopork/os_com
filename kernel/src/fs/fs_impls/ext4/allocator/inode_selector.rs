// SPDX-License-Identifier: MPL-2.0

use core::{
    ops::Range,
    sync::atomic::{AtomicUsize, Ordering},
};

use crate::prelude::*;

/// One bounded inode-bitmap search corresponding to one inode-table block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::fs::fs_impls::ext4) struct InodeAllocationCandidate {
    pub(in crate::fs::fs_impls::ext4) group: usize,
    pub(in crate::fs::fs_impls::ext4) inode_range: Range<u16>,
}

/// Selects inode-table blocks without coupling EXT4 placement to rNVPC/rTIO.
pub(in crate::fs::fs_impls::ext4) struct InodeAllocationSelector {
    next_lane: AtomicUsize,
    nr_groups: usize,
    groups_per_flex: usize,
    table_blocks_per_group: usize,
    inodes_per_block: usize,
    inodes_per_group: usize,
}

impl InodeAllocationSelector {
    pub(in crate::fs::fs_impls::ext4) fn new(
        nr_groups: usize,
        groups_per_flex: usize,
        table_blocks_per_group: usize,
        inodes_per_block: usize,
        inodes_per_group: usize,
    ) -> Self {
        assert!(nr_groups != 0);
        assert!(groups_per_flex != 0);
        assert!(table_blocks_per_group != 0);
        assert!(inodes_per_block != 0);
        assert!(inodes_per_group <= usize::from(u16::MAX));
        Self {
            next_lane: AtomicUsize::new(0),
            nr_groups,
            groups_per_flex,
            table_blocks_per_group,
            inodes_per_block,
            inodes_per_group,
        }
    }

    pub(in crate::fs::fs_impls::ext4) fn candidates(
        &self,
        parent_group: usize,
    ) -> InodeAllocationCandidates<'_> {
        debug_assert!(parent_group < self.nr_groups);
        let flex_first = parent_group / self.groups_per_flex * self.groups_per_flex;
        let flex_end = flex_first
            .saturating_add(self.groups_per_flex)
            .min(self.nr_groups);
        InodeAllocationCandidates {
            selector: self,
            parent_group,
            flex_first,
            flex_len: flex_end - flex_first,
            lane: self.next_lane.fetch_add(1, Ordering::Relaxed) % self.table_blocks_per_group,
            stage: 0,
            group_offset: 0,
            table_offset: 0,
        }
    }
}

pub(in crate::fs::fs_impls::ext4) struct InodeAllocationCandidates<'a> {
    selector: &'a InodeAllocationSelector,
    parent_group: usize,
    flex_first: usize,
    flex_len: usize,
    lane: usize,
    stage: u8,
    group_offset: usize,
    table_offset: usize,
}

impl InodeAllocationCandidates<'_> {
    fn candidate(&mut self, group: usize, group_bias: usize) -> InodeAllocationCandidate {
        let table =
            (self.lane + group_bias + self.table_offset) % self.selector.table_blocks_per_group;
        self.table_offset += 1;
        let start = table * self.selector.inodes_per_block;
        let end = start
            .saturating_add(self.selector.inodes_per_block)
            .min(self.selector.inodes_per_group);
        InodeAllocationCandidate {
            group,
            inode_range: u16::try_from(start).unwrap()..u16::try_from(end).unwrap(),
        }
    }
}

impl Iterator for InodeAllocationCandidates<'_> {
    type Item = InodeAllocationCandidate;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.stage {
                // Tier 1: every inode-table block in the parent group.
                0 => {
                    if self.table_offset < self.selector.table_blocks_per_group {
                        return Some(self.candidate(self.parent_group, 0));
                    }
                    self.stage = 1;
                    self.group_offset = 1;
                    self.table_offset = 0;
                }
                // Tier 2: the remaining groups in the parent's flex group.
                1 => {
                    if self.group_offset >= self.flex_len {
                        self.stage = 2;
                        self.group_offset = 1;
                        self.table_offset = 0;
                        continue;
                    }
                    let parent_in_flex = self.parent_group - self.flex_first;
                    let relative = (parent_in_flex + self.group_offset) % self.flex_len;
                    let group = self.flex_first + relative;
                    if self.table_offset < self.selector.table_blocks_per_group {
                        return Some(self.candidate(group, self.group_offset));
                    }
                    self.group_offset += 1;
                    self.table_offset = 0;
                }
                // Tier 3: all groups outside that flex group, in ring order.
                2 => {
                    while self.group_offset < self.selector.nr_groups {
                        let group =
                            (self.parent_group + self.group_offset) % self.selector.nr_groups;
                        let in_flex =
                            group >= self.flex_first && group < self.flex_first + self.flex_len;
                        if in_flex {
                            self.group_offset += 1;
                            self.table_offset = 0;
                            continue;
                        }
                        if self.table_offset < self.selector.table_blocks_per_group {
                            return Some(self.candidate(group, self.group_offset));
                        }
                        self.group_offset += 1;
                        self.table_offset = 0;
                    }
                    self.stage = 3;
                }
                _ => return None,
            }
        }
    }
}

#[cfg(ktest)]
mod tests {
    use ostd::prelude::ktest;

    use super::*;

    #[ktest]
    fn candidates_follow_parent_flex_global_tiers() {
        let selector = InodeAllocationSelector::new(8, 4, 2, 16, 32);
        let candidates = selector.candidates(2).collect::<Vec<_>>();
        let groups = candidates
            .chunks_exact(2)
            .map(|chunk| chunk[0].group)
            .collect::<Vec<_>>();
        assert_eq!(groups, vec![2, 3, 0, 1, 4, 5, 6, 7]);
        assert_eq!(candidates[0].inode_range, 0..16);
        assert_eq!(candidates[1].inode_range, 16..32);
    }
}
