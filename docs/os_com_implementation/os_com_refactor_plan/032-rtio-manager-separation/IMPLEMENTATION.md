# rTIO Manager Separation Implementation Plan

**实施状态（2026-12-09）：已完成。** 本文件保留最初的逐步实施清单；实际提交把可独立验证的步骤
合并为三次结构提交，并避免为满足预设文件名而重复搬运原有状态机。任务对应关系和最终验证证据见
[VERIFICATION-2026-12-09.md](./VERIFICATION-2026-12-09.md)。

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Move rTIO runtime ownership out of `Ext4` while preserving the existing migration protocol and exposing EXT4-specific allocation, mapping, I/O and cache operations through `Ext4RtioOps`.

**Architecture:** A generic `RtioManager<O: RtioFilesystemOps>` under `fs/rnvpc/rtio` owns workers, queues, completion, durability and reclaim state and binds directly to one rNVPC pool and filesystem ID. `Ext4RtioOps`, backed by `Weak<Ext4>`, implements the filesystem hooks; EXT4 retains cache pressure, block capacity and native allocation-metadata paging.

**Tech Stack:** Rust 2024, Asterinas safe-Rust kernel, rNVPC WAL/rNVPCe, EXT4, OSDK kernel tests and QEMU.

**Spec:** `docs/os_com_implementation/os_com_refactor_plan/032-rtio-manager-separation/README.md`

## Global Constraints

- This is a structural refactor; preserve migration behavior, persistence ordering and error semantics.
- Do not add `unsafe` code or new external dependencies.
- `fs/rnvpc/rtio` must not import types from `fs_impls::ext4`.
- `RtioManager` binds one `Arc<Rnvpc>` and one `fs_id`; new migration code must not query the global pool.
- EXT4 retains `cache_pressure`, `block_capacity` and allocation-metadata paging.
- Support both rNVPC WAL and rNVPCe without merging their distinct candidate and completion objects into one enum-heavy hot path.
- rTIO constructs physical BIO layout from generic target ranges and `RtioIoLimits`; EXT4 allocates targets and submits each constructed request.
- Do not hold an rTIO spinlock while invoking a filesystem hook, submitting I/O or sleeping.
- Preserve all unrelated dirty-worktree changes.

## Review Focus

- `Ext4RtioOps::fs()` fails during unmount: workers stop without retaining an `Arc<Ext4>` or leaving capacity waiters asleep.
- rNVPC WAL mode still completes per-page SSD mapping publication through its separate serial pipeline.
- One data BIO fails after sibling BIOs complete: the whole batch remains NVM-latest and its entry leases return to the dirty queue.
- Metadata commit or device flush fails: fail-stop remains set and no affected SSD-latest redirect is published.
- A foreground overwrite redirties an in-flight entry: successful durability does not publish stale data as clean.

---

### Task 1: Introduce the rTIO Core Interfaces

**Files:**
- Create: `kernel/src/fs/rnvpc/rtio/mod.rs`
- Create: `kernel/src/fs/rnvpc/rtio/filesystem_ops.rs`
- Create: `kernel/src/fs/rnvpc/rtio/manager.rs`
- Modify: `kernel/src/fs/rnvpc/mod.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Produces: `RtioConfig`, `RtioFilesystemOps`, `PreparedTargets`, `RtioEntryTargets`, `RtioIoLimits`, `RtioWalPageMapping`, `RtioSubmission`, `RtioCompletion` and `RtioManager::new(Arc<Rnvpc>, u64, RtioConfig, O)`.
- Produces: read-only `RtioManager::pool()`, `fs_id()` and `profile_snapshot()` accessors.
- Consumes: existing `Rnvpc`, `NvExtentEntryLease`, block BIO types and error types.

- [ ] **Step 1: Add a compile-time boundary test**

Add `rnvpce_rtio_manager_binds_pool_and_fs`. Construct a test ops implementation, create a manager with a fixture pool and `fs_id`, and assert that accessors return the bound instances without consulting the global pool.

- [ ] **Step 2: Run the focused test and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_rtio_manager_binds_pool_and_fs --qemu-args="-enable-kvm -cpu host -display none"
```

Expected: compile failure because the rTIO module and interfaces do not exist.

- [ ] **Step 3: Define the interfaces and inert manager shell**

Create the exact public-to-crate interfaces from the spec. Keep manager fields private. Associated types carry filesystem allocation leases and mapping batches; do not use `Any` or expose EXT4 types.

- [ ] **Step 4: Run the focused test and kernel check**

```bash
cd kernel
cargo osdk check --ktests --package aster-kernel
cargo osdk test rnvpce_rtio_manager_binds_pool_and_fs --qemu-args="-enable-kvm -cpu host -display none"
```

Expected: both commands pass.

- [ ] **Step 5: Commit**

```bash
git add kernel/src/fs/rnvpc/mod.rs kernel/src/fs/rnvpc/rtio \
  kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs
git commit -m "Add generic rTIO manager interfaces"
```

### Task 2: Add the EXT4 Adapter Without Moving Runtime State

**Files:**
- Create: `kernel/src/fs/fs_impls/ext4/migration/rtio_ops.rs`
- Move: `kernel/src/fs/fs_impls/ext4/migration.rs` to `kernel/src/fs/fs_impls/ext4/migration/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Consumes: Task 1 `RtioFilesystemOps`.
- Produces: `Ext4RtioOps::new(Weak<Ext4>)`, private `fs() -> Result<Arc<Ext4>>`, and a delegating implementation for the current EXT4 migration methods.
- Produces: `Ext4::install_rtio(...)` and `Ext4::rtio() -> Result<&Arc<...>>`.

- [ ] **Step 1: Add adapter lifetime tests**

Add `rnvpce_rtio_ops_rejects_dropped_ext4`. Assert that a live weak reference returns its block-device `RtioIoLimits` and a dropped filesystem returns `ESHUTDOWN` without panic.

- [ ] **Step 2: Run the focused test and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_rtio_ops_rejects_dropped_ext4 --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 3: Implement the adapter as delegation only**

Move no runtime state in this task. Each hook delegates to the existing `Ext4` method so behavior remains unchanged. Move the root module from `migration.rs` to `migration/mod.rs` without changing its contents or symbol visibility before adding `rtio_ops.rs`.

- [ ] **Step 4: Install the manager after `Arc<Ext4>` creation**

Initialize `Ext4RtioOps` from `Arc::downgrade(&fs)`, construct `RtioManager` with the mounted pool and `rnvpc_fs_id`, and store it in the set-once field. Do not start workers through the manager yet.

- [ ] **Step 5: Run adapter and mount regressions**

```bash
cd kernel
cargo osdk check --ktests --package aster-kernel
cargo osdk test rnvpce_rtio_ops_rejects_dropped_ext4 --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 6: Commit**

```bash
git add kernel/src/fs/fs_impls/ext4/mod.rs kernel/src/fs/fs_impls/ext4/fs.rs \
  kernel/src/fs/fs_impls/ext4/migration \
  kernel/src/fs/fs_impls/ext4/nv_tests.rs
git commit -m "Add EXT4 adapter for rTIO operations"
```

### Task 3: Move Worker and Wakeup Ownership

**Files:**
- Create: `kernel/src/fs/rnvpc/rtio/worker.rs`
- Create: `kernel/src/fs/rnvpc/rtio/wal_pipeline.rs`
- Create: `kernel/src/fs/rnvpc/rtio/redirect_pipeline.rs`
- Modify: `kernel/src/fs/rnvpc/rtio/manager.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/worker.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Produces: `RtioManager::start_workers()`, `request_worker(usize)`, `request_all_workers()`, `stop_workers()` and worker load/profile accessors.
- Moves: triggers, epochs, wake-pending flags, worker runtimes, capacity/progress waiter counts and failure state.

- [ ] **Step 1: Add worker ownership and shutdown tests**

Add `rnvpce_rtio_manager_worker_lifecycle`. Assert one wake is coalesced per pending epoch, all configured workers stop after fail-stop, and dropping the external EXT4 reference does not leave a worker-owned strong filesystem reference.

- [ ] **Step 2: Run the focused test and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_rtio_manager_worker_lifecycle --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 3: Move runtime types and worker loop**

Move `RtioWorkerRuntime` and generic wake accounting under `fs/rnvpc/rtio`. Keep the rNVPC WAL per-page pipeline and rNVPCe redirect-entry pipeline as separate internal modules. Replace direct `Ext4` field accesses with manager methods and `RtioFilesystemOps` calls. Keep queue affinity selection and worker-count defaults unchanged.

- [ ] **Step 4: Route EXT4 wake and wait entry points through the manager**

Convert foreground capacity waiting, explicit migration progress waiting, unmount wakeups and failure notifications to manager methods. Remove the corresponding atomic fields from `Ext4` only after all direct callers are gone.

- [ ] **Step 5: Run worker and capacity regressions**

```bash
cd kernel
cargo osdk check --ktests --package aster-kernel
cargo osdk test rnvpce_rtio_manager_worker_lifecycle --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_capacity --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 6: Commit**

```bash
git add kernel/src/fs/rnvpc/rtio kernel/src/fs/fs_impls/ext4/fs.rs \
  kernel/src/fs/fs_impls/ext4/migration/mod.rs kernel/src/fs/fs_impls/ext4/migration/worker.rs \
  kernel/src/fs/fs_impls/ext4/nv_tests.rs
git commit -m "Move rTIO worker runtime into manager"
```

### Task 4: Move Batch, Completion and Durability Runtime

**Files:**
- Create: `kernel/src/fs/rnvpc/rtio/batch.rs`
- Create: `kernel/src/fs/rnvpc/rtio/completion.rs`
- Create: `kernel/src/fs/rnvpc/rtio/durability.rs`
- Modify: `kernel/src/fs/rnvpc/rtio/manager.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/batch.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/durability.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Produces: manager-owned `MigrationBatch`, `CompletionJob`, completion queues and `DurabilityArbiter`.
- Produces: `RtioManager::submit_round(...)`, `process_completions()`, `try_advance_durability()` and `drain_in_flight()`.
- Consumes: Task 2 filesystem hooks for target preparation, metadata mapping, data submission and device flush.

- [ ] **Step 1: Add mixed-result batch tests**

Add `rnvpce_rtio_manager_mixed_batch_failure`. Put two redirect entries in one batch, complete one BIO successfully and one with `IoError`, then assert both remain NVM-latest and return to `Dirty` after lease release.

- [ ] **Step 2: Add durability and redirty tests**

Cover metadata failure, device-flush failure and foreground redirty after data completion. Preserve the current whole-batch and whole-epoch failure rules.

- [ ] **Step 3: Add the rNVPC WAL pipeline regression**

Add `rnvpc_rtio_manager_wal_page_completion`. Migrate one WAL-mode page through the serial pipeline and assert that the EXT4 SSD mapping is published, the NVM record reaches its existing reclaimable state and no rNVPCe redirect entry is created.

- [ ] **Step 4: Run focused tests and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_rtio_manager_mixed_batch_failure --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 5: Move batch and durability code**

Move runtime-only code without changing counters, ready thresholds, durability leadership or callback ordering. Manager obtains `RtioIoLimits` from the adapter, converts prepared target ranges plus rNVPC segments into physically sorted `RtioSubmission`s, and passes one completion callback with each submission. Replace global pool lookups with `self.pool` and filesystem operations with `self.ops`.

- [ ] **Step 6: Remove migrated fields from `Ext4`**

Remove completion lock/queue/trigger, in-flight count, durability arbiter and related worker runtime fields after all callers route through the manager.

- [ ] **Step 7: Run migration failure regressions**

```bash
cd kernel
cargo osdk check --ktests --package aster-kernel
cargo osdk test rnvpc_rtio_manager_wal_page_completion --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_cross_queue_mixed_data_error_preserves_failed_entry --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_cross_queue_flush_error_preserves_all_entries --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 8: Commit**

```bash
git add kernel/src/fs/rnvpc/rtio kernel/src/fs/fs_impls/ext4/fs.rs \
  kernel/src/fs/fs_impls/ext4/migration/mod.rs kernel/src/fs/fs_impls/ext4/migration/batch.rs \
  kernel/src/fs/fs_impls/ext4/migration/durability.rs kernel/src/fs/fs_impls/ext4/nv_tests.rs
git commit -m "Move rTIO completion and durability into manager"
```

### Task 5: Move Reclaim Runtime and Separate the EXT4 Metadata Writeback Worker

**Files:**
- Create: `kernel/src/fs/rnvpc/rtio/reclaim.rs`
- Create: `kernel/src/fs/fs_impls/ext4/migration/metadata_writeback.rs`
- Modify: `kernel/src/fs/rnvpc/rtio/manager.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/reclaim.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Produces: manager-owned `ReclaimQueue`, `ReclaimWorkItem`, `help_reclaim()` and reclaim-pending accounting.
- Produces: EXT4-owned `Ext4MetadataWritebackControl` with the writeback trigger and request sequence.
- Consumes: `RtioFilesystemOps::publish_clean_cache` and `detach_reclaimed_cache`.

- [ ] **Step 1: Add reclaim ownership tests**

Add `rnvpce_rtio_manager_reclaim_lifecycle`. Assert successful completion enters the manager reclaim queue, an uncached entry can be released immediately, and a cached entry invokes the EXT4 detach hook before NV slots become free.

- [ ] **Step 2: Add metadata-writeback-worker separation test**

Assert metadata pressure wakes the thread through `Ext4MetadataWritebackControl` without increasing rTIO data in-flight or reclaim counters.

- [ ] **Step 3: Run focused tests and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_rtio_manager_reclaim_lifecycle --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 4: Move reclaim runtime and route cache operations through hooks**

Preserve current batch reclaim size, owner-worker queueing and capacity wakeups. Do not move PageCache lookup or inode cache operations into the generic module.

- [ ] **Step 5: Extract `Ext4MetadataWritebackControl`**

Move the allocation-metadata writeback trigger, request sequence and thread lifecycle into the EXT4 migration adapter directory. Keep native metadata writeback implementation and pressure thresholds unchanged.

- [ ] **Step 6: Remove reclaim and metadata-writeback runtime fields from `Ext4` and run tests**

```bash
cd kernel
cargo osdk check --ktests --package aster-kernel
cargo osdk test rnvpce_rtio_manager_reclaim_lifecycle --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_native_metadata --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 7: Commit**

```bash
git add kernel/src/fs/rnvpc/rtio kernel/src/fs/fs_impls/ext4/fs.rs \
  kernel/src/fs/fs_impls/ext4/migration/mod.rs kernel/src/fs/fs_impls/ext4/migration/reclaim.rs \
  kernel/src/fs/fs_impls/ext4/migration/metadata_writeback.rs kernel/src/fs/fs_impls/ext4/nv_tests.rs
git commit -m "Separate rTIO reclaim from EXT4 metadata paging"
```

### Task 6: Complete the Module Cutover and Verify Behavior

**Files:**
- Create: `kernel/src/fs/rnvpc/rtio/profile.rs`
- Modify: `kernel/src/fs/rnvpc/rtio/mod.rs`
- Modify: `kernel/src/fs/rnvpc/rtio/manager.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/pipeline_profile.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/mod.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Produces: final `RtioManager` lifecycle and read-only profile snapshot API.
- Removes: direct EXT4 ownership of rTIO runtime fields and all new-path calls to global `rnvpc::pool()`.
- Preserves: experiment-facing profile field names and output format.

- [ ] **Step 1: Add structural boundary checks**

Add a source-level repository check that rejects imports of `fs_impls::ext4` below `fs/rnvpc/rtio` and rejects the removed rTIO field names in `Ext4`. Keep it as a documented verification script or test using the repository's existing lint conventions.

- [ ] **Step 2: Move profiling ownership**

Move queue and worker profile storage into rTIO while retaining EXT4 pipeline instrumentation call sites through manager methods. Existing experiment parsers must continue to recognize the same output keys.

- [ ] **Step 3: Delete compatibility delegation and dead runtime paths**

Remove old `impl Ext4` worker/completion/reclaim orchestration after the manager path is the only production path. Do not delete legacy rNVPC WAL functionality or unrelated test helpers.

- [ ] **Step 4: Run compile and focused kernel-test gates**

```bash
cd kernel
cargo osdk check --ktests --package aster-kernel
cargo osdk test rnvpce --qemu-args="-enable-kvm -cpu host -display none"
```

Expected: all rNVPC WAL and rNVPCe tests pass with no migration runtime fields left directly on `Ext4`.

- [ ] **Step 5: Run the end-to-end regression matrix**

Use the existing full-e2e harness with 2 GiB data and the configured NVM pool. Run 4 KiB append at 1, 16 and 32 jobs. Compare bandwidth, mean latency, rTIO migrated pages, merged BIO size and failure counters with the latest pre-refactor result.

Expected: all runs complete, no new migration/recovery error appears, and no structural throughput regression is introduced.

- [ ] **Step 6: Update the design status and commit**

Mark the spec implemented and link the verification report.

```bash
git add kernel/src/fs/rnvpc/rtio kernel/src/fs/rnvpc/mod.rs \
  kernel/src/fs/fs_impls/ext4 docs/os_com_implementation/os_com_refactor_plan/032-rtio-manager-separation
git commit -m "Complete rTIO manager separation"
```
