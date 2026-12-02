# rNVPCe Durable Delayed Allocation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Move first-write SSD block allocation and extent publication out of synchronous rNVPCe writes and into an orderless rTIO migration branch without weakening recovery semantics.

**Architecture:** Foreground writes persist NVPage ranges, SSD-mapping-free redirect records and inode visibility while charging recoverable SSD admission credits. rTIO later reserves physical targets, submits zero-copy data BIOs and persists native EXT4 allocation/mapping images in parallel; it publishes SSD as the latest copy only after both branches succeed without a redirty.

**Tech Stack:** Rust 2024, Asterinas safe-Rust kernel, rNVPCe persistent image, native EXT4 metadata images from plan 028, OSDK kernel tests, QEMU fault injection and fio on a real NVMe partition.

**Spec:** `docs/os_com_implementation/os_com_refactor_plan/029-durable-delayed-allocation/README.md`

**Hard prerequisite:** Before Task 1, complete plan 028 Tasks 2--7 and verify that the tree contains raw native images, the `(fs_id, native_block)` resolver, `acquire_native_metadata(...)`, `publish_native_mutation(...)`, native bitmap/GDT access and native inode/extent mutation. The current custom `AllocationGroupDirectoryRecord` and `ExtentNodeRecord` are not an accepted substitute. If these APIs are absent, stop this plan and execute `docs/os_com_implementation/os_com_refactor_plan/028-native-ext4-metadata-images/IMPLEMENTATION_PLAN.md` first.

## Global Constraints

- An inode generation may expose a range only after its NVPage data and redirect are durable.
- Foreground append and first write must not select SSD blocks or mutate SSD allocation/mapping metadata.
- Existing-mapping overwrite reuses its native SSD mapping and does not consume delayed-allocation credit.
- A redirect is the NVM recovery identity; the native EXT4 extent tree is the only persistent SSD block mapping.
- A zero-copy migration BIO holds exact-range write protection until BIO completion; no spinlock or inode lock spans I/O or sleep.
- Data BIO and NVM native metadata publication have no ordering edge after volatile target reservation.
- Metadata publication retains its internal soft-update order: bitmap allocation, GDT count, initialized extent nodes, leaf/parent/inode references.
- SSD becomes the latest copy only after both branches complete and `redirtied == false`.
- Ambiguous allocations may leak for Achilles recovery/fsck; code must never free a block that may be named by persistent metadata.
- Preserve rNVPC WAL behavior and unrelated dirty-worktree changes.

## Review Focus

- A crash after mapping-free redirect publication but before inode publication discards the redirect and releases its admission credit on recovery.
- A crash after SSD data reaches PLP but before allocation metadata publication retains NVM as the latest copy and never exposes the orphan block.
- A foreground overwrite immediately after BIO completion but before metadata completion sets `redirtied` and prevents SSD latest-copy publication.
- Two workers selecting from one block group never reserve overlapping blocks after releasing the group lock.
- Two batches updating one native bitmap/GDT/extent block serialize through its physical-block publication gate and preserve both updates.
- An inode with a mapping-free redirect cannot be exported to SSD; sync/unmount drains data before exporting dependent inode metadata.

---

### Task 1: Remove SSD Block Identity from Redirect Records

**Files:**
- Modify: `kernel/src/fs/rnvpc/descriptor.rs`
- Modify: `kernel/src/fs/rnvpc/persist.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/rnvpc/redirect_index.rs`
- Modify: `kernel/src/fs/rnvpc/frame/redirect.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Produces: `NvRedirectLatestCopy::{LatestOnNvNoSsdMapping, LatestOnNvWithSsdMapping, LatestOnSsdPendingFree}`.
- Produces: `NvRedirectExtentRecord::new_without_ssd_mapping(...)` and `NvRedirectExtentRecord::with_ssd_mapping()`.
- Produces: `ResolvedSsdMapping { logical: Range<u64>, physical: Range<Ext4Bid>, kind: ExtentKind }` and
  `Ext4::resolve_redirect_ssd_mappings(inode, logical_range) -> Result<Vec<ResolvedSsdMapping>>`.
- Produces: `Rnvpc::scan_redirects() -> Result<PendingRedirectReconciliation>` and
  `Ext4::reconcile_redirect_mappings(pending) -> Result<()>` as separate recovery phases.
- Removes: redirect `ssd_block_start`, `ssd_block_range()` and all duplicated persistent SSD target identity.

- [ ] **Step 1: Write the failing format and fragmented-mapping test**

Add aggregate ktest `rnvpce_redirect_mapping_state`. Assert the record remains64 bytes, the three states encode/decode, an NVM range may resolve through two native SSD extents, recovery rejects SSD-latest without a complete native mapping, and no redirect field duplicates either physical extent.

- [ ] **Step 2: Run the focused test and verify RED**

Run: `cd kernel && cargo osdk test rnvpce_redirect_mapping_state --qemu-args="-enable-kvm -cpu host -display none"`

Expected: compile/assertion failure because the current redirect requires one contiguous `ssd_block_start`.

- [ ] **Step 3: Implement mapping-state-only redirects**

Bump `NV_IMAGE_VERSION`, replace the latest-copy enum, remove SSD target accessors and preserve the 64-byte record using reserved bytes. `scan_redirects()` performs only structural validation and returns pending records without an `Ext4` reference. After the native resolver and inodes exist, `reconcile_redirect_mappings()` requires written mappings with no holes/overlap whose ordered logical ranges exactly cover every `WithSsdMapping`/`LatestOnSsdPendingFree` redirect.

- [ ] **Step 4: Keep the existing foreground-allocation system runnable**

Before delayed allocation is enabled, existing foreground writes still build native SSD mappings. Change migration submission to call `resolve_redirect_ssd_mappings()` and construct one BIO per contiguous SSD run, with scatter-gather NV segments. Update every unconditional `ssd_block_range()` caller in this task so the intermediate commit builds and boots.

- [ ] **Step 5: Run the focused test and current rNVPCe migration aggregate**

Run the Step 2 command, then run:

```bash
cd kernel
cargo osdk test rnvpce_nv_entry_claim --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_recovery_keeps_all_redirect_latest_copy_states --qemu-args="-enable-kvm -cpu host -display none"
```

Expected: mapping-state tests pass and the still-eager foreground path migrates correctly.

- [ ] **Step 6: Commit Task 1**

```bash
git add kernel/src/fs/rnvpc/descriptor.rs kernel/src/fs/rnvpc/persist.rs \
  kernel/src/fs/rnvpc/recover.rs kernel/src/fs/rnvpc/redirect_index.rs \
  kernel/src/fs/rnvpc/frame/redirect.rs kernel/src/fs/fs_impls/ext4/migration.rs \
  kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs
git commit -m "Decouple redirects from SSD block mappings"
```

### Task 2: Add Global SSD Admission Credits

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/allocator/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/extent_manager/node.rs`
- Modify: `kernel/src/fs/rnvpc/frame.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Produces: `SsdAdmissionLedger`, `SsdAdmissionReservation` and `Ext4::reserve_delayed_ssd_space(data_blocks)`.
- Produces: `delayed_extent_metadata_blocks(data_blocks) = data_blocks * (MAX_DEPTH + 1)` with checked arithmetic; this
  deliberately assumes one physical run per page until migration proves a smaller run count.
- Produces: allocator admission `physical_free - outstanding_delayed_credit`, with a migration token allowed to consume its own reserved data and metadata blocks.

- [ ] **Step 1: Write failing global-admission tests**

Add aggregate ktest `rnvpce_ssd_admission_credits`. Cover concurrent reservations at the exact free-space boundary, reservation drop, an N-page redirect reserving `N * (MAX_DEPTH + 1)` metadata blocks, a normal allocator racing outstanding delayed credit, migration consuming its own token, unused metadata credit release and mount reconstruction.

- [ ] **Step 2: Run the focused test and verify RED**

Run: `cd kernel && cargo osdk test rnvpce_ssd_admission_credits --qemu-args="-enable-kvm -cpu host -display none"`

Expected: failure because normal allocator paths do not honor outstanding delayed commitments.

- [ ] **Step 3: Implement one global admission ledger**

Define the ledger in `fs.rs` with checked reserve/release/consume operations. `SsdAdmissionReservation` returns credit on drop until transferred to a visible redirect. Route every data and metadata allocator entry through the outstanding-credit floor; migration allocation receives the reservation token and may consume only its own credit.

- [ ] **Step 4: Rebuild credits from persistent state**

Reconstruct data and conservative metadata commitments from visible `LatestOnNvNoSsdMapping` redirects and native bitmap free counts. Do not add a second persistent global counter. Keep existing `SpaceReservationRecord` production behavior unchanged until Task 4 activates the new pool format.

- [ ] **Step 5: Run focused admission and allocator tests**

Run the Step 2 command and `cd kernel && cargo osdk test rnvpce_group_lease_disjoint_groups_progress_concurrently --qemu-args="-enable-kvm -cpu host -display none"`.

Expected: no oversubscription and no overlap with ordinary allocator consumers.

- [ ] **Step 6: Commit Task 2**

```bash
git add kernel/src/fs/fs_impls/ext4/fs.rs kernel/src/fs/fs_impls/ext4/allocator/mod.rs \
  kernel/src/fs/fs_impls/ext4/inode/extent_manager/node.rs kernel/src/fs/rnvpc/frame.rs \
  kernel/src/fs/rnvpc/recover.rs kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs
git commit -m "Reserve SSD capacity for delayed mappings"
```

### Task 3: Build Migration-Time Allocation Before Enabling It

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/allocator/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/block_group.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/batch.rs`
- Modify: `kernel/src/fs/rnvpc/redirect_index.rs`
- Modify: `kernel/src/fs/rnvpc/frame/redirect.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Consumes: Task 2 `SsdAdmissionReservation` and plan 028 native metadata APIs.
- Produces: `PendingSsdMapping`, `Ext4::reserve_migration_mapping(entries, admission)`, and `Ext4::persist_migration_mapping(mapping)`.
- Produces: `MigrationAttempt`, `MigrationIoPin`, `MigrationMetadataResult` and entry-level `redirtied` handling.
- Production constraint: mapping-free foreground publication remains disabled until Task 4; this task tests the backend through direct ktest fixtures.

- [ ] **Step 1: Write failing reservation and interleaving tests**

Add aggregate ktests `rnvpce_migration_target_reservation` and `rnvpce_orderless_migration_interleavings`. Cover logical coalescing across four redirect generations with noncontiguous NV slots, one contiguous SSD result, fragmented greedy fallback, two-worker overlap, data-first/metadata-first completion, each branch failure, pre-BIO and post-BIO overlapping writes, truncate overlap, duplicate selection and stale completion.

- [ ] **Step 2: Run both tests and verify RED**

Run:

```bash
cd kernel
cargo osdk test rnvpce_migration_target_reservation --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_orderless_migration_interleavings --qemu-args="-enable-kvm -cpu host -display none"
```

Expected: failures because mapping-free candidates, pending allocation and split IO/attempt lifetimes do not exist.

- [ ] **Step 3: Implement logical candidate coalescing and pending allocation**

Coalesce by `(fs_id, inode, logical adjacency, stable mapping state)` up to 128 pages; do not require NV-slot adjacency. Add a per-group pending-allocation index under the existing group lock. Select the largest available contiguous run, repeat with a bounded greedy fallback, publish the volatile claims, then release all group locks before persistence or I/O.

- [ ] **Step 4: Implement the native metadata branch**

Use plan 028 `acquire_native_metadata(...)`, `publish_native_mutation(...)`, native bitmap/GDT/superblock access and native extent mutation. Publish bitmap allocation before GDT and superblock counts, initialize any new extent node before its parent pointer, and publish leaf/parent/inode references last. Shared physical metadata blocks serialize through their publication gates. Publish `LatestOnNvWithSsdMapping` only after the complete native mapping is recoverable; return unused worst-case metadata credit after observing the actual run/node count.

- [ ] **Step 5: Implement the data branch and exact-range IO pin**

Submit BIOs immediately after volatile target selection, before waiting for Step 4. `MigrationIoPin` prevents overlapping NVPage writes until BIO completion and then wakes them without waiting for metadata. `MigrationAttempt` remains unavailable for reselection until join. Post-BIO in-place overwrite sets `redirtied`; split/replace/extend/truncate waits for attempt closure.

- [ ] **Step 6: Implement conditional join and mapping reuse**

Before publication, resolve the current native extent tree and compare its ordered `(logical, physical, kind)` runs with the exact runs recorded by `MigrationAttempt`; require full written coverage and equality. Publish `LatestOnSsdPendingFree` only when that comparison succeeds, both branches succeed and `redirtied` is clear. On redirty, retain `LatestOnNvWithSsdMapping`, mark Dirty and reuse the native mapping next round. On uncertain metadata failure, retain the allocation for Achilles orphan coordination rather than freeing it.

- [ ] **Step 7: Run both tests and verify GREEN**

Run the Step 2 commands.

Expected: every ordering retains readable latest data, shared metadata updates are not lost, no duplicate BIO exists and nonoverlapping writes proceed.

- [ ] **Step 8: Commit Task 3**

```bash
git add kernel/src/fs/fs_impls/ext4/allocator/mod.rs kernel/src/fs/fs_impls/ext4/block_group.rs \
  kernel/src/fs/fs_impls/ext4/migration.rs kernel/src/fs/fs_impls/ext4/migration/batch.rs \
  kernel/src/fs/rnvpc/redirect_index.rs kernel/src/fs/rnvpc/frame/redirect.rs \
  kernel/src/fs/fs_impls/ext4/nv_tests.rs
git commit -m "Prepare delayed SSD mappings in rTIO"
```

### Task 4: Enable Mapping-Free Foreground Writes

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/rnvpc/write_transaction.rs`
- Modify: `kernel/src/fs/rnvpc/extent_mutation.rs`
- Modify: `kernel/src/fs/rnvpc/metadata.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Consumes: Tasks 1--3 complete redirect, admission and migration capabilities.
- Produces: `commit_range_write_with_mutation()` that publishes NV data, mapping-free redirect and inode state without SSD allocation or a new SSD extent.
- Removes: new-format production use and recovery of `SpaceReservationRecord`.

- [ ] **Step 1: Write failing foreground protocol tests**

Add aggregate ktest `rnvpce_foreground_delayed_allocation`. Cover a 4 KiB append, four adjacent appends, a 128 KiB append, partial-copy rollback, admission exhaustion, overwrite of an existing SSD mapping and overwrite of an existing NVM redirect. Assert zero physical allocator/extent-mutation calls for new pages, correct `i_size/i_blocks`, redirect-first readback and every NV data/redirect/inode fault boundary.

- [ ] **Step 2: Run the focused test and verify RED**

Run: `cd kernel && cargo osdk test rnvpce_foreground_delayed_allocation --qemu-args="-enable-kvm -cpu host -display none"`

Expected: allocator and extent counters are nonzero because eager allocation is still active.

- [ ] **Step 3: Publish new mappings only on NVM**

Remove `Inode::allocate_rnvpce_ssd_blocks()` from foreground Step 5. For holes/new EOF, reserve global admission, persist NV data and `LatestOnNvNoSsdMapping`, then publish inode generation/size/block-count last. Do not call native extent mutation. For overwrite with an existing native SSD mapping, retain `LatestOnNvWithSsdMapping` and reuse that mapping.

- [ ] **Step 4: Activate the new pool format atomically**

Bump the final pool version only after Task 3 is available. Stop creating and recovering `SpaceReservationRecord`; reject older pool images explicitly. Transfer admission ownership to a redirect only after its selector and inode generation make it visible, and rebuild the ledger on mount.

- [ ] **Step 5: Run focused foreground and migration tests**

Run the Step 2 command plus the two Task 3 commands.

Expected: foreground new mappings perform zero SSD allocations, and the already-implemented rTIO backend drains them.

- [ ] **Step 6: Commit Task 4**

```bash
git add kernel/src/fs/fs_impls/ext4/inode/mod.rs kernel/src/fs/rnvpc/write_transaction.rs \
  kernel/src/fs/rnvpc/extent_mutation.rs kernel/src/fs/rnvpc/metadata.rs \
  kernel/src/fs/rnvpc/recover.rs kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs
git commit -m "Enable rNVPCe durable delayed allocation"
```

### Task 5: Integrate Recovery, Metadata Export and Drain

**Files:**
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Modify: `kernel/src/fs/rnvpc/frame/redirect.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Consumes: Tasks 1--4 and plan 028 native handoff primitives. This task implements the minimum synchronous metadata
  export/drain needed here; plan 027's asynchronous eviction scheduler is not a prerequisite.
- Produces: Achilles orphan reconciliation, mapping-free-inode export exclusion, and ordered `sync`/unmount drain.

- [ ] **Step 1: Write failing recovery and drain tests**

Add aggregate ktest `rnvpce_delayed_allocation_recovery`. Cover crashes before/after each metadata soft-update edge, data completion in both orders, `WithSsdMapping` retry, ambiguous allocation, inode export while mapping-free, sync failure and successful unmount to a standalone SSD image.

- [ ] **Step 2: Run the focused test and verify RED**

Run: `cd kernel && cargo osdk test rnvpce_delayed_allocation_recovery --qemu-args="-enable-kvm -cpu host -display none"`

Expected: export/drain assertions fail because metadata eviction does not yet consult mapping-free redirects.

- [ ] **Step 3: Implement Achilles orphan reconciliation**

During recovery, trace visible redirects, native extents and allocation intents. Keep allocations named by complete mappings, reclaim definitely unpublished pending allocations, and quarantine uncertain allocations until a consistent native metadata image can be exported. Do not delegate NVM sidecar interpretation to e2fsck.

- [ ] **Step 4: Gate metadata export and implement drain order**

Reject inode/extent export while any `LatestOnNvNoSsdMapping` redirect exists for that inode. `sync` and unmount first drain data mappings and BIOs, then publish SSD latest-copy state, then export inode/extent/bitmap/GDT and a bitmap-reconciled superblock free count in dependency order. Return the migration error instead of reporting a standalone SSD image on failure.

- [ ] **Step 5: Run recovery and all new aggregate tests**

Run the Step 2 command and the exact aggregate names from Tasks 1--4.

Expected: every crash image remounts through Achilles; successful drain leaves no mapping-free redirect and a consistent standalone SSD image.

- [ ] **Step 6: Commit Task 5**

```bash
git add kernel/src/fs/rnvpc/recover.rs kernel/src/fs/rnvpc/native_metadata.rs \
  kernel/src/fs/rnvpc/frame/redirect.rs kernel/src/fs/fs_impls/ext4/fs.rs \
  kernel/src/fs/fs_impls/ext4/migration.rs kernel/src/fs/fs_impls/ext4/nv_tests.rs
git commit -m "Recover and drain delayed SSD mappings"
```

### Task 6: End-to-End Validation and Performance Evidence

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/pipeline_profile.rs`
- Modify: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`
- Create: `docs/experiments/validation/temporary/rnvpce-durable-delalloc-20261201/README.md`
- Create: `docs/experiments/validation/temporary/rnvpce-durable-delalloc-20261201/scripts/`
- Create: `docs/experiments/fio/temporary/rnvpce-durable-delalloc-20261201/README.md`
- Create: `docs/experiments/fio/temporary/rnvpce-durable-delalloc-20261201/scripts/`

**Interfaces:**
- Consumes: complete Tasks 1--5.
- Produces: crash matrix and before/after correctness, fragmentation and performance evidence.

- [ ] **Step 1: Add low-overhead mechanism counters**

Record foreground physical allocations, mapping-free redirect pages, admission data/metadata credit, migration allocation runs, pages per run, BIOs per batch, IO-pin wait time, redirty attempts, mapping reuse and quarantined targets. Counters are relaxed-atomic and disabled outside profiling builds.

- [ ] **Step 2: Run compile and kernel regression gates**

Run: `cd kernel && cargo osdk check --ktests --package aster-kernel`

Expected: exit 0.

Run the six exact aggregates defined by Tasks 1--5.

Expected: all pass with no leaked NVM slot, duplicate SSD allocation, lost shared metadata update or stale latest-copy publication.

- [ ] **Step 3: Run real-device correctness validation**

Use the established privileged QEMU/NVMe harness with a 128 MiB NV pool and 2 GiB workload. Cover append and overwrite at 4 KiB/128 KiB and 1/16/32 jobs; run sync, unmount and the retained SSD consistency check.

Expected: all returned data survives, sync drains all mapping-free redirects and no duplicate allocation is reported.

- [ ] **Step 4: Run five-repetition performance and fragmentation comparison**

Compare the parent commit and new code using the same prepared-device image per repetition. Report arithmetic mean, standard deviation and every raw point for fio-period bandwidth, foreground latency stages, physical extent count, migration pages per allocation run, BIO count and mean BIO size.

Expected mechanism gates: append foreground physical-allocation count is zero; deterministic four-adjacent-append test produces one SSD allocation run and one BIO when contiguous space exists; 128 KiB produces at most one mapping publication per physical run.

Expected regression gate: overwrite mean bandwidth at each tested point is at least 95% of the parent mean; any miss blocks acceptance. Append improvement is reported rather than claimed when its five-run mean does not exceed the parent standard-deviation band.

- [ ] **Step 5: Save the reports and commit Task 6**

```bash
git add kernel/src/fs/fs_impls/ext4/pipeline_profile.rs \
  kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs kernel/src/fs/fs_impls/ext4/nv_tests.rs \
  docs/experiments/validation/temporary/rnvpce-durable-delalloc-20261201 \
  docs/experiments/fio/temporary/rnvpce-durable-delalloc-20261201
git commit -m "Validate rNVPCe durable delayed allocation"
```
