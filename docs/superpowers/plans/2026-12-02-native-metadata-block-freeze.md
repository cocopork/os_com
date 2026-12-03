# Native Metadata Block Freeze Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Allow unrelated inode slots in one native EXT4 inode-table block to commit concurrently while rTIO obtains one stable, deadlock-free block snapshot.

**Architecture:** A writer-preferred per-native-block admission gate admits foreground slot mutations as readers and migration snapshot/removal as the sole writer. Foreground updates publish native-format slot after-images independently; the immutable 4 KiB image remains their SSD-derived base. Migration takes only the block writer admission, composes the base and current after-images, releases admission before SSD I/O, and removes the residency only when the captured block generation still matches.

**Tech Stack:** Rust, Asterinas `WaitQueue`/`Mutex`, rNVPC persistent metadata records, kernel ktests, OSDK/QEMU.

**Spec:** `docs/os_com_implementation/os_com_refactor_plan/028-native-ext4-metadata-images/README.md`

## Global Constraints

- No foreground or migration path acquires more than one slot lock at a time.
- Admission order is block shared admission before one slot; migration takes block exclusive admission and no slot lock.
- No admission guard survives SSD BIO submission, device flush, capacity wait, or completion wait.
- Slot publication remains crash atomic through CoW after-images; direct partial overwrite of the base image is forbidden.
- The NVM payload of a slot after-image is the exact native EXT4 byte range, not a second semantic inode representation.

## Review Focus

- A migration writer waiting behind active slot writers must prevent later slot writers from barging indefinitely.
- Two disjoint inode slots in one block must not lose either update.
- Two writers to the same slot must serialize and the later committed generation must win recovery.
- A foreground update after snapshot capture must make completion return `ESTALE` and retain NVM residency.
- A crash after a new whole-block base is published but before obsolete slot records are reclaimed must ignore records tied to the old base.

---

### Task 1: Persistent slot after-image and block admission

**Files:**
- Modify: `kernel/src/fs/rnvpc/metadata.rs`
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Modify: `kernel/src/fs/rnvpc/persistent_tests.rs`

**Interfaces:**
- Produces: `mutate_native_metadata_slot_with_loader(...)`, writer-preferred block admission, recovery-visible slot after-images, and generation-checked composed snapshots.

- [x] Add failing ktests for disjoint slot preservation, same-slot replacement, snapshot invalidation, recovery composition, and writer admission ahead of later readers.
- [x] Add the native slot after-image persistent record keyed by native block and byte range.
- [x] Replace the `mutating` set with per-block shared/exclusive admission and exact-range slot ownership.
- [x] Compose base plus applicable slot images for reads and writeback; clear only records associated with the exported base.
- [x] Run focused persistent rNVPC tests and ktest compile checks.

### Task 2: Foreground inode-slot integration and migration validation

**Files:**
- Modify: `kernel/src/fs/rnvpc/native_write_transaction.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `docs/os_com_implementation/os_com_refactor_plan/028-native-ext4-metadata-images/README.md`
- Modify: `docs/os_com_implementation/os_com_refactor_plan/029-durable-delayed-allocation/README.md`

**Interfaces:**
- Consumes: `mutate_native_metadata_slot_with_loader(...)` and composed `NativeMetadataWriteback` from Task 1.
- Produces: EOF inode publication that persists one inode slot and rTIO completion that never acquires slot locks.

- [x] Add a failing range-write test showing two inode offsets sharing one block preserve both native updates.
- [x] Route `commit_native_range_write` through the slot API and retain redirect-before-inode visibility ordering.
- [x] Pass the immutable writeback identity into generation-checked completion removal.
- [x] Update 028/029 with the lock order, snapshot boundary, after-image recovery, and no-I/O-under-freeze rules.
- [x] Run formatting, normal and ktest compilation, focused runtime ktests, then the existing 1/16/32-thread append harness if functional validation is green.
