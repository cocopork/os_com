# Achilles Write Scalability Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Remove per-write global metadata-frame/index churn from append and reduce capacity-sufficient overwrite coordination cost without changing Achilles latest-copy publication ordering.

**Architecture:** Each inode owns two permanently indexed allocation-intent frames. The foreground append transaction rewrites the inactive frame, atomically publishes it with an aligned 8-byte commit word, and deactivates it after redirect and SSD-baseline publication. Recovery accepts only a complete committed payload. Existing inode-local ESTree, redirect index, and latest-copy state records remain the hot-path indexes; overwrite changes are admitted only when probes identify actual shared-state work.

**Tech Stack:** Rust kernel, Asterinas OSDK, rNVPCe/EXT4, ktests, QEMU/fio.

**Spec:** [`docs/superpowers/specs/2026-11-26-write-scalability-design.md`](../specs/2026-11-26-write-scalability-design.md)

## Constraints

- NV redirect remains data latest-copy state until rTIO durable migration and conditional latest-copy state publication.
- Allocation intents describe SSD resource ownership; they do not publish SSD data latest-copy state.
- No lock covering multiple inodes may be held during payload copy, persist/fence, SSD I/O, or waiting.
- New writes must not allocate/free a metadata frame or insert/remove a metadata-index key per allocation range.
- Preserve recovery support for legacy `AllocationRecord` objects.
- Add a failing test before each behavior change.

### Task 1: Double-Version Allocation Intent Format

**Files:**
- Modify: `kernel/src/fs/rnvpc/metadata.rs`
- Test: `kernel/src/fs/rnvpc/metadata.rs`

- [x] Add failing tests for maximum 128-range payload, active/inactive commit decoding, torn payload, mismatched generation, checksum corruption, and two-frame newest-active selection.
- [x] Add the fixed-size allocation-intent record, range entry, commit-word helpers, validation, and persistent metadata kind.
- [x] Verify every simulated crash prefix is interpreted as no intent or one complete intent.

### Task 2: Stable Per-Inode Intent Frames

**Files:**
- Modify: `kernel/src/fs/rnvpc/frame.rs`
- Modify: `kernel/src/fs/rnvpc/extent_mutation.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Test: `kernel/src/fs/rnvpc/nv_tests.rs`

- [x] Add a failing test proving repeated transactions for one inode retain the same two persistent references and do not grow metadata-frame/index counts after initialization.
- [x] Lazily open or create the two fixed logical keys once and cache both references in the live inode.
- [x] Add guarded payload-range and commit-word persistence APIs; never clear/free stable intent frames in the write hot path.
- [x] Reopen the same slots after simulated recovery, validate the interrupted
  active generation, close it after graph reconciliation, and reuse the same slot.

### Task 3: Append Transaction Integration

**Files:**
- Modify: `kernel/src/fs/rnvpc/write_transaction.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Test: `kernel/src/fs/rnvpc/nv_tests.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

- [x] Add tests showing one 128-range transaction uses one intent payload and
  repeated transactions preserve the two stable metadata identities.
- [x] Replace per-range `AllocationRecord` creation with prepare/publish/deactivate on the selected stable intent frame.
- [x] Preserve unused-allocation cleanup and extend recovery to validate and
  close active intents while retaining legacy records. Orphan SSD allocations
  remain reserved as a safe leak until allocator reconciliation is added.
- [ ] Add crashes after commit clear, payload persist, intent activation, bitmap persist, redirect publication, inode publication, and intent deactivation.

### Task 4: Capacity-Sufficient Overwrite Hot Path

**Files:**
- Modify only the files identified by the probes in `kernel/src/fs/fs_impls/ext4/inode/` or `kernel/src/fs/rnvpc/`.
- Test: matching focused unit/ktest files.

- [x] Re-run 4/16/32 capacity-isolated probes and confirm zero capacity wait;
  bandwidth rises from 610.98 to 1036.44 MiB/s.
- [ ] Reuse the already located ESTree/redirect result across write plan and span prepare if duplicate lookup is proven.
- [ ] Cache immutable latest-copy state identity through the inode publication epoch if a global metadata lookup remains in the measured path.
- [x] Do not add a second route cache or optimize broad wall time that is only scheduler delay.

The capacity-sufficient probe did not prove a structural overwrite-index
bottleneck, so the two conditional changes above were deliberately not made.

### Task 5: Verification And Performance

**Files:**
- Update: `docs/experiments/fio/temporary/write-scalability-goal-20261126/README.md`
- Update: `docs/os_com_implementation/rNVPC-rTIO/implementation.md`

- [x] Run formatting, normal and ktest-config checks, focused allocation,
  recovery, and short-write tests. The exhaustive crash-point matrix remains
  an explicit follow-up item in Task 3.
- [x] Run append and capacity-isolated overwrite at 4/16/32 jobs with identical pool/device/affinity settings.
- [x] Report metadata allocation, allocation-intent publish/deactivate, plan, span, publication, persist, capacity wait, throughput, and latency.
- [x] Confirm stable intent metadata identities, append aggregate scaling, and overwrite aggregate scaling with no regression.
- [x] Record latest-copy-model invariants and exact remaining bottlenecks.
