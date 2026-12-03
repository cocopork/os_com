# Native Metadata Block Index Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Remove the global native-metadata directory lock from foreground inode-slot publication without changing persistent keys or crash-consistency semantics.

**Architecture:** Replace `NativeMetadataDirectory` with a 256-partition `NativeMetadataBlockIndex` keyed by the existing `(fs_id, native_block)` identity. Each block entry owns its coordinator, residency reference, and eight slot-index partitions; a transaction resolves the block entry once and performs NVM persistence outside index locks.

**Tech Stack:** Rust, Asterinas `SpinLock`/`WaitQueue`, rNVPC persistent metadata, kernel ktests, OSDK/QEMU, fio.

**Spec:** `docs/os_com_implementation/os_com_refactor_plan/028-native-ext4-metadata-images/README.md`

## Global Constraints

- Keep `NativeMetadataKey = (fs_id, native_block)` and the existing persistent record format.
- The index remains a DRAM acceleration structure rebuilt from NVM records during recovery.
- Block-index and slot-index locks protect only DRAM lookup/publication; no NVM persist or device I/O runs while they are held.
- Preserve block shared/exclusive admission and exact-range slot mutation ordering.
- Do not change rNVPC region allocation, SSD allocation, redirect publication, or migration policy.

## Review Focus

- Two metadata blocks hashing to different block partitions must not share an index lock.
- Disjoint slots in one metadata block must reside in independently selected slot partitions when their hashes differ.
- Recovery must rebuild residency, slot references, coordinators, and generations in the new index.
- Whole-block replacement/removal must collect every slot partition while holding block-exclusive admission.
- A block entry must remain stable after residency removal so an old coordinator cannot be replaced during a concurrent operation.

---

### Task 1: Partitioned block index

**Files:**
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`

**Interfaces:**
- Produces: `NativeMetadataBlockIndex`, `NativeMetadataBlockEntry`, block-entry residency operations, and partitioned slot operations.

- [x] Add ktests for stable block-entry identity and independent block/slot partition selection.
- [x] Run the focused ktest compile and confirm the new tests fail because the new index API is absent.
- [x] Implement the partitioned index and block-local state.
- [x] Run the focused ktest compile and confirm the implementation builds.

### Task 2: Hot-path block-entry reuse and recovery

**Files:**
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`

**Interfaces:**
- Consumes: `NativeMetadataBlockIndex::entry(key)`.
- Produces: native reads, slot publication, snapshot capture, completion, and recovery that use one stable block entry per operation.

- [x] Add recovery and slot-collection tests against the new block-entry API.
- [x] Run the tests and confirm the missing routing behavior fails.
- [x] Replace repeated global directory operations with block-entry-local operations.
- [x] Rebuild recovery state by grouping persistent records into block entries.
- [x] Run formatting and normal/focused-test compilation.

### Task 3: Performance verification and report

**Files:**
- Modify: `docs/os_com_implementation/os_com_refactor_plan/028-native-ext4-metadata-images/README.md`
- Create: `docs/experiments/fio/temporary/rnvpce-native-block-index-20261202/README.md`

**Interfaces:**
- Consumes: the completed block-index implementation and the 2026-12-02 native-commit profiling harness.
- Produces: comparable 1/32-thread append throughput and per-stage latency data.

- [x] Run the existing correctness test set and filesystem check used by the baseline experiment.
- [x] Run three 1-thread and three 32-thread 4 KiB append trials with the baseline configuration.
- [x] Run the detailed native-commit profile and compare Steps 3–5, shared admission, slot load, slot persist, and reclaim.
- [x] Record raw-data paths, means, variability, and the direct comparison with `rnvpce-native-commit-profile-20261202`.

Task 3 completed on 2026-12-03. The rebuilt image no longer reproduces the earlier boot stall; the
successful results and the retained old failure boundary are recorded in
`docs/experiments/fio/temporary/rnvpce-native-block-index-20261202/README.md`.
