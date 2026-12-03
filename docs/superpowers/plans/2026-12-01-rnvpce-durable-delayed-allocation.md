# rNVPCe Native Metadata Residency and Durable Delayed Allocation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Directly replace rNVPCe's custom filesystem metadata and eager foreground SSD allocation with native EXT4 NVM images, residency-scoped latest-copy records, mapping-free foreground writes and migration-time SSD allocation.

**Architecture:** Foreground writes persist NVPage ranges, data redirects and native inode visibility without selecting SSD blocks. A per-worker local metadata undo WAL makes each non-atomic native-object update failure-atomic in place; SSU continues to order dependencies across objects. rTIO later reserves SSD targets, submits data BIOs and publishes native EXT4 allocation/mapping images in parallel; data redirects and metadata residency records are removed only after SSD holds the corresponding latest copy. Existing raw-image, native-block resolver and per-block publication-gate work from plan 028 is reused, while compatibility bridges to the old eager-allocation path are explicitly excluded.

**Tech Stack:** Rust 2024, Asterinas safe-Rust kernel, rNVPCe/NVPool, native EXT4 metadata serializers, OSDK kernel tests, QEMU fault injection and fio on real NVMe.

**Spec:** `docs/os_com_implementation/os_com_refactor_plan/029-durable-delayed-allocation/README.md`

**Implementation status (2026-12-03):** Tasks 1--6 and the Task 7 instrumentation/harness code reached the native-image cutover, but slot CoW publication is now superseded by Task 2A's local metadata undo WAL. Task 2A and the updated integrated acceptance run remain incomplete. Historical custom-record helpers remain available only to `ktest`; production publication and recovery accept the final native-image format only.

## Global Constraints

- Implement only the final pool format; do not preserve runtime compatibility with the old eager-allocation path.
- Reuse existing 4 KiB raw metadata images, `(fs_id, native_block)` resolver and per-block publication gates.
- A metadata residency record exists only while the corresponding native block's latest copy is in NVM.
- Do not persist metadata writeback attempts or permanent SSD-latest records.
- Foreground append and first write must not select SSD blocks or modify allocation/mapping metadata.
- A redirect is published only after its NVPage data is durable; native inode `i_size` is increased only after redirects covering the newly visible range are durable.
- The native EXT4 extent tree is the only persistent SSD physical mapping; redirects do not duplicate SSD block numbers.
- Data BIO and native metadata publication have no ordering edge after volatile target reservation.
- Metadata publication preserves internal soft-update dependencies.
- A metadata WAL record protects only one native metadata object; no cross-worker or cross-object WAL transaction is allowed.
- WAL records exist only for active partial updates and are allocated from owner-worker lanes without a new lock.
- Existing block admission and slot locks retain their current object scope; the WAL introduces no mutex or wider critical section.
- No spinlock, block-group lock or inode lock spans blocking I/O or sleep.
- Ambiguous SSD allocations may leak; code must never free a block that may be referenced by persistent metadata.
- Preserve rNVPC WAL behavior and all unrelated dirty-worktree changes.

## Review Focus

- Crash after redirect publication but before an EOF extension publishes the new native inode image: expose only the redirect intersection below recovered `i_size` and reclaim the unreachable suffix.
- Crash after SSD data reaches PLP but before native mapping publication: retain NVM as latest and do not expose the orphan target.
- Foreground overwrite after data BIO completion but before metadata completion: set `redirtied` and reject stale publication.
- Concurrent workers updating one native bitmap/GDT/extent block: serialize by physical-block gate without losing either update.
- Completion for generation N after generation N+1 is published: do not remove the residency record or reclaim its image.
- `sync` or unmount with mapping-free redirects: migrate data first, then export dependent native metadata.

---

### Task 1: Finalize Metadata Residency Semantics

**Files:**
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Modify: `kernel/src/fs/rnvpc/metadata.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Test: `kernel/src/fs/rnvpc/persistent_tests.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Produces: `NativeMetadataResidencyRecord` keyed by `(fs_id, native_block)`.
- Produces: structural pool scan returning decoded residency records without requiring a mounted `Ext4`.
- Removes: persistent metadata `LatestOnSsd`/`NvmWriteback` states.

- [ ] **Step 1: Add failing layout and state tests**

Add aggregate `rnvpce_native_metadata_residency`. Assert that a raw native image is exactly 4 KiB, a residency record always has a non-null image reference, absence of a record represents SSD-latest, and no persistent metadata writeback state decodes.

- [ ] **Step 2: Add failing crash-boundary tests**

Cover image-before-residency publication, residency-before-image-reclaim removal and a corrupt referenced image. Redirect/EOF visibility boundaries belong to Task 4 because the final redirect format is introduced there.

- [ ] **Step 3: Run the tests and verify RED**

Run:

```bash
cd kernel
cargo osdk test rnvpce_native_metadata_residency --qemu-args="-enable-kvm -cpu host -display none"
```

Expected: compile or assertion failures because the current format retains permanent SSD-latest and writeback states.

- [ ] **Step 4: Implement the final residency record semantics**

Rename the current metadata control record, remove persistent writeback/SSD terminal states and update encode/decode validation. Update existing export callers in `fs.rs` and `migration.rs` to capture a generation, write/flush the native block and conditionally unpublish the residency record without a persistent writeback state. Keep the pool version unchanged on this development branch; Task 6 activates the complete final format and bumps `NV_IMAGE_VERSION` once.

- [ ] **Step 5: Implement structural recovery scanning**

Trace referenced images from residency records and identify unreferenced native metadata images as orphans.

- [ ] **Step 6: Run the focused tests and commit**

Expected: `rnvpce_native_metadata_residency` and affected native metadata export regressions pass.

```bash
git add kernel/src/fs/rnvpc/native_metadata.rs kernel/src/fs/rnvpc/metadata.rs \
  kernel/src/fs/rnvpc/recover.rs kernel/src/fs/fs_impls/ext4/fs.rs \
  kernel/src/fs/fs_impls/ext4/migration.rs kernel/src/fs/rnvpc/persistent_tests.rs \
  kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs kernel/src/fs/fs_impls/ext4/nv_tests.rs
git commit -m "refactor(rnvpce): finalize native metadata residency"
```

### Task 2: Complete Native Inode and Extent Mutation

**Files:**
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Create: `kernel/src/fs/rnvpc/native_write_transaction.rs`
- Modify: `kernel/src/fs/rnvpc/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/extent_manager/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/extent_manager/tree.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/extent_manager/node.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Consumes: Task 1 residency records and the existing native-block resolver/publication gates.
- Produces: `acquire_native_metadata(...)`, `publish_native_mutation(...)` and generation-conditional `remove_native_residency(...)` using final semantics.
- Produces: native inode-table and extent-tree read/modify/publish paths whose child pointers remain SSD block numbers.
- Produces: `NativeRangeWritePlan` and `commit_native_range_write(...)`, the final range-write entry point consumed by Task 4.
- Retires: new mutations through custom `InodeRecord`, `ExtentNodeRecord` and `ExtentRecordEntry`.

- [ ] **Step 1: Add failing native mutation tests**

Add aggregate `rnvpce_native_inode_extent_mutation`. Cover inline-root mutation, external leaf mutation, leaf split, internal split and two inodes sharing one inode-table block.

- [ ] **Step 2: Add fault injection at every split publication edge**

Assert that target block allocation/initialization precedes child publication and that each recovered tree remains traversable with no dangling pointer.

- [ ] **Step 3: Run the aggregate and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_native_inode_extent_mutation --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 4: Implement native inode and extent mutation**

Use existing EXT4 serializers on 4 KiB images. Acquire publication gates by native physical block, update checksums and publish initialized child blocks before parent pointers. Do not add a repair-image or custom extent-tree compatibility layer.

- [ ] **Step 5: Implement the native range-write entry point**

Define `NativeRangeWritePlan` around native inode-table identity, logical range, NVPage/redirect publication and optional existing SSD mapping. Implement `commit_native_range_write(...)` without accepting `LoadedFixedInode`, `ExtentMutation` or a custom persistent extent root. Task 4 switches the production caller; the old `commit_range_write_with_mutation()` receives no new behavior.

- [ ] **Step 6: Implement final residency removal**

After metadata BIO/flush, compare the captured generation; on equality durably unpublish the residency record and then reclaim the image, otherwise return `ESTALE` and retain NVM-latest state.

- [ ] **Step 7: Run the aggregate and commit**

```bash
git add kernel/src/fs/rnvpc/native_metadata.rs kernel/src/fs/rnvpc/native_write_transaction.rs \
  kernel/src/fs/rnvpc/mod.rs kernel/src/fs/fs_impls/ext4/inode/mod.rs \
  kernel/src/fs/fs_impls/ext4/inode/extent_manager/mod.rs \
  kernel/src/fs/fs_impls/ext4/inode/extent_manager/tree.rs \
  kernel/src/fs/fs_impls/ext4/inode/extent_manager/node.rs
git add kernel/src/fs/fs_impls/ext4/nv_tests.rs kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs
git commit -m "refactor(ext4): mutate native inode and extent images"
```

### Task 2A: Replace Slot CoW with Per-worker Local Metadata Undo WAL

**Files:**
- Create: `kernel/src/fs/rnvpc/metadata_wal.rs`
- Modify: `kernel/src/fs/rnvpc/mod.rs`
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Test: `kernel/src/fs/rnvpc/persistent_tests.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Produces: fixed persistent `MetadataWalLane` regions owned by rTIO workers and scanned independently of the worker count selected at the next mount.
- Produces: lock-free record reservation and operation-specific `MetadataUndoRecord` payloads.
- Produces: `prepare_metadata_undo(...)`, in-place native mutation and `commit_metadata_undo(...)`.
- Removes: repeated slot after-image allocation, reference replacement and retirement from the foreground native metadata mutation path.
- Preserves: existing block shared/exclusive admission, slot locks, block freeze, native resolver and SSU edges between distinct metadata objects.

- [x] **Step 1: Add failing layout and ownership tests**

Add aggregate `rnvpce_local_metadata_wal_layout`. Assert that WAL storage consists of a fixed set of independently scanned
lanes; no inode, metadata slot or resident block owns a permanent WAL record. A record contains only its target identity,
image allocation generation, operation kind, field mask, old field bytes, sequence, checksum and aligned state word. The
existing rNVPC data-page WAL types and anchors must not be reused or extended.

- [ ] **Step 2: Add failing crash-boundary tests**

Add aggregate `rnvpce_local_metadata_wal_crash`. For inode `i_size`/`i_blocks`/timestamp/checksum updates, inject failure
before record persistence, after `Prepared`, after every native-field/cache-line update, after the native image fence, after
`Committed` and during record reuse. Recovery must produce either the complete old inode or complete new inode. Repeat the
protocol-level tests for one extent entry, one bitmap word and one group-descriptor update without introducing a cross-object
transaction.

- [ ] **Step 3: Add concurrency and lock-scope tests**

Run independent inode slots in one inode-table block through different foreground threads. Assert that each update acquires
only the existing block shared admission and its target slot lock; WAL reservation uses atomic state/sequence operations and
does not acquire a mutex. Block freeze must wait for active slot writers, form a stable 4 KiB image without scanning WAL and
never acquire every slot lock. Record the maximum simultaneously active records per lane and verify that stable metadata
objects consume no record.

- [x] **Step 4: Implement the local WAL layout and lock-free reservation**

Give every rTIO worker one or more persistent WAL lanes, but make lane enumeration a fixed pool-format property so recovery
still scans records created with a different prior worker count. Reserve a ring slot with atomics. Each record and its 8-byte
state word must be naturally aligned and independently writable. A record is accepted only when its body checksum, sequence,
state word and target image generation agree. Do not add a WAL lock, per-object WAL pointer, persistent head/tail checkpoint
or permanent committed history.

- [x] **Step 5: Implement the single-object undo protocol**

While holding the existing slot lock, copy only the old fields that the operation will overwrite, persist the record and
publish `Prepared(sequence)`. Then update the native object and its native checksum in place, persist all changed ranges and
publish `Committed(sequence)`. Only then may the record be retired/reused and the slot lock released. Keep SSU publication
edges between distinct objects unchanged; do not group records from different objects or lanes into a WAL transaction.

- [x] **Step 6: Integrate recovery before native metadata indexing**

Scan every WAL lane before rebuilding the resident index. Roll back each valid `Prepared` record to its exact target image and
restore the old native checksum; a missing target or allocation-generation mismatch is corruption and returns `EUCLEAN`.
`Committed` records require no replay and can be reclaimed. After repair, no object may retain a partially updated native
representation.

- [x] **Step 7: Remove repeated slot CoW publication**

Keep the first-published stable slot object as the NVM subobject container, but delete repeated foreground allocation,
reference replacement and old-object reclaim. Keep the 4 KiB resident native image, block coordinator, slot locks and block
freeze. Remove any outer mutable payload checksum that would serialize independent slots or require whole-block publication;
retain immutable-header validation, native EXT4 checksums and WAL-record checksums.

- [ ] **Step 8: Run focused gates and commit**

```bash
cd kernel
cargo osdk check --ktests --package aster-kernel
cargo osdk test rnvpce_local_metadata_wal_layout --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_local_metadata_wal_crash --qemu-args="-enable-kvm -cpu host -display none"
```

Expected: all injected boundaries recover an old or new complete object; no whole inode/block CoW remains in the production
mutation path; no new WAL or global metadata lock exists.

```bash
git add kernel/src/fs/rnvpc/metadata_wal.rs kernel/src/fs/rnvpc/mod.rs \
  kernel/src/fs/rnvpc/native_metadata.rs kernel/src/fs/rnvpc/recover.rs \
  kernel/src/fs/fs_impls/ext4/inode/mod.rs kernel/src/fs/fs_impls/ext4/fs.rs \
  kernel/src/fs/fs_impls/ext4/migration.rs kernel/src/fs/rnvpc/persistent_tests.rs \
  kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs kernel/src/fs/fs_impls/ext4/nv_tests.rs
git commit -m "refactor(rnvpce): protect native metadata with local undo WAL"
```

### Task 3: Add SSD Admission Accounting

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/allocator/mod.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Produces: `SsdAdmissionLedger`, `SsdAdmissionReservation` and `Ext4::reserve_delayed_ssd_space(data_blocks)`.
- Produces: checked reservation, transfer, consume, release and recovery-rebuild operations for the final cutover task.
- Does not create a new persistent counter or change the active foreground write path.

- [ ] **Step 1: Add failing admission tests**

Add aggregate `rnvpce_ssd_admission_credits`. Cover concurrent exact-boundary reservations, rollback before redirect publication, ordinary allocator exclusion, recovery reconstruction and checked arithmetic for worst-case extent metadata.

Use the fixed conservative formula for an N-page new range:

```text
data_credit = N
maximum_physical_runs = N
metadata_credit = N * (EXT4_MAX_EXTENT_DEPTH + 1)
```

Migration returns the difference between this bound and the observed physical-run/extent-node consumption.

- [ ] **Step 2: Run the test and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_ssd_admission_credits --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 3: Implement one DRAM admission ledger**

Implement checked reserve/transfer/consume/release operations and make normal allocators honor outstanding credit. Expose recovery reconstruction from the checked sum of logical blocks covered by all visible mapping-free redirect ranges plus native bitmap free space; redirect record count is not a capacity measure. Apply the conservative data/metadata formula to each range and checked-sum the resulting credits. Do not produce `SpaceReservationRecord`; the current producer is deleted at final cutover.

- [ ] **Step 4: Run the aggregate and allocator regressions, then commit**

```bash
git add kernel/src/fs/fs_impls/ext4/fs.rs kernel/src/fs/fs_impls/ext4/allocator/mod.rs \
  kernel/src/fs/rnvpc/recover.rs kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs
git commit -m "feat(ext4): account delayed SSD allocations"
```

### Task 4: Atomically Cut Over Redirect, Foreground and rTIO Paths

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/allocator/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/block_group.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/batch.rs`
- Modify: `kernel/src/fs/rnvpc/descriptor.rs`
- Modify: `kernel/src/fs/rnvpc/persist.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/rnvpc/write_transaction.rs`
- Modify: `kernel/src/fs/rnvpc/redirect_index.rs`
- Modify: `kernel/src/fs/rnvpc/frame/redirect.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Consumes: Task 2 native mutation APIs and Task 3 admission ownership.
- Produces: final redirect format without SSD physical identity and final mapping-free foreground publication order.
- Produces: `PendingSsdMapping`, `MigrationAttempt`, `MigrationIoPin` and `MigrationMetadataResult`.
- Produces: logical candidate coalescing up to 128 pages, migration-time SSD target reservation and conditional join.
- Removes: foreground `allocate_rnvpce_ssd_blocks()` and new production of `SpaceReservationRecord` in the same commit that enables the new rTIO path.
- Consumes: Task 2 `commit_native_range_write(...)`; the old `commit_range_write_with_mutation()` is not extended with the new protocol.

- [ ] **Step 1: Add failing final redirect and foreground tests**

Add aggregates `rnvpce_redirect_mapping_state` and `rnvpce_foreground_delayed_allocation`. Assert no redirect field duplicates SSD physical mappings, and cover 4 KiB/four-page/128 KiB append, partial-copy failure and overwrite. Inject a crash after redirect publication and at every Task 2A inode undo boundary; recovery must activate only the redirect intersection below the recovered `i_size` and reclaim its unreachable suffix. New logical pages must execute zero foreground SSD block allocations and zero bitmap/GDT/extent-tree mapping mutations; an EOF extension must execute exactly one local inode WAL transaction and no inode/block CoW publication.

- [ ] **Step 2: Add failing target-reservation tests**

Add aggregate `rnvpce_migration_target_reservation`. Cover adjacent redirects with noncontiguous NV slots, contiguous target selection, fragmented fallback, two workers in one group and admission-credit consumption/release.

- [ ] **Step 3: Add failing interleaving tests**

Add aggregate `rnvpce_orderless_migration_interleavings`. Cover data-first/metadata-first completion, each branch failure, duplicate selection, BIO-period write blocking, post-BIO redirty, truncate overlap and stale completion.

- [ ] **Step 4: Run all four aggregates and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_migration_target_reservation --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_orderless_migration_interleavings --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_redirect_mapping_state --qemu-args="-enable-kvm -cpu host -display none"
cargo osdk test rnvpce_foreground_delayed_allocation --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 5: Implement the final redirect format and foreground publication**

Remove redirect SSD block identity and `visibility_generation`. Persist NVPage data and publish `LatestOnNvNoSsdMapping`; for an EOF extension, use Task 2A to update the resident native inode's `i_size`, `i_blocks` and checksum in place. Overwrite commits at redirect publication; newly extended bytes commit when the inode WAL record reaches `Committed`. Switch the production inode caller to Task 2 `commit_native_range_write(...)`. Stop foreground SSD target selection and `SpaceReservationRecord` production. Do not commit until the new rTIO backend in the following steps drains these records.

- [ ] **Step 6: Implement candidate coalescing and volatile target reservation**

Coalesce by inode, logical adjacency and compatible redirect state. Publish selected blocks into the group pending-allocation index before releasing group locks; never hold those locks across persistence or I/O.

- [ ] **Step 7: Implement both branches**

Submit scatter-gather BIOs after volatile target reservation. In parallel, update native bitmap/GDT/extent/inode images using Task 2. Publish `LatestOnNvWithSsdMapping` only after the complete native mapping is recoverable.

- [ ] **Step 8: Implement exact-range pin, redirty and join**

Hold `MigrationIoPin` until BIO completion only. Publish `LatestOnSsdPendingFree` when both branches succeed, the current native mapping equals the attempt mapping and `redirtied` is false; otherwise retain NVM-latest state.

- [ ] **Step 9: Run all four aggregates and commit the cutover as one change**

```bash
git add kernel/src/fs/fs_impls/ext4/allocator/mod.rs kernel/src/fs/fs_impls/ext4/block_group.rs \
  kernel/src/fs/fs_impls/ext4/inode/mod.rs kernel/src/fs/fs_impls/ext4/migration.rs \
  kernel/src/fs/fs_impls/ext4/migration/batch.rs kernel/src/fs/rnvpc/descriptor.rs \
  kernel/src/fs/rnvpc/persist.rs kernel/src/fs/rnvpc/recover.rs kernel/src/fs/rnvpc/write_transaction.rs \
  kernel/src/fs/rnvpc/redirect_index.rs kernel/src/fs/rnvpc/frame/redirect.rs \
  kernel/src/fs/fs_impls/ext4/nv_tests.rs
git commit -m "feat(rnvpce): cut over to migration-time SSD allocation"
```

### Task 5: Close Recovery, Reclaim and Sync Protocols

**Files:**
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Modify: `kernel/src/fs/rnvpc/frame/redirect.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Consumes: Tasks 1--4 final records and migration state machine.
- Produces: redirect/native-mapping reconciliation, orphan coordination, generation-conditional reclaim and ordered sync/unmount drain.

- [ ] **Step 1: Add failing recovery and drain tests**

Add aggregate `rnvpce_delayed_allocation_recovery`. Cover every persistent boundary, mapping reuse, ambiguous allocation, sync failure and successful unmount to a standalone SSD image.

- [ ] **Step 2: Run the aggregate and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_delayed_allocation_recovery --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 3: Implement recovery reconciliation and reclaim**

Rebuild DRAM indexes, validate complete native mappings for redirect states, reclaim definitely unpublished objects and quarantine ambiguous allocations. Remove redirect references before freeing NVPages; unpublish metadata residency before freeing images.

- [ ] **Step 4: Implement sync/unmount drain**

Drain mapping-free data before exporting dependent metadata. Return errors rather than reporting a standalone SSD image when drain fails. Do not claim create/unlink/link/rename crash consistency here; their cross-block publication state machines require a separate design and plan.

- [ ] **Step 5: Run the aggregate and commit**

```bash
git add kernel/src/fs/rnvpc/recover.rs kernel/src/fs/rnvpc/native_metadata.rs \
  kernel/src/fs/rnvpc/frame/redirect.rs kernel/src/fs/fs_impls/ext4/fs.rs \
  kernel/src/fs/fs_impls/ext4/migration.rs kernel/src/fs/fs_impls/ext4/inode/mod.rs
git commit -m "feat(rnvpce): recover and drain delayed mappings"
```

### Task 6: Delete Legacy Runtime Paths and Activate the Final Pool Format

**Files:**
- Modify: `kernel/src/fs/rnvpc/metadata.rs`
- Modify: `kernel/src/fs/rnvpc/frame.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/rnvpc/write_transaction.rs`
- Modify: `kernel/src/fs/rnvpc/extent_mutation.rs`
- Modify: `kernel/src/fs/rnvpc/extent_index.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Test: `kernel/src/fs/rnvpc/persistent_tests.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Removes: `InodeRecord`, `ExtentNodeRecord`, `ExtentRecordEntry`, `AllocationGroupDirectoryRecord`, `AllocationBitmapChunkRecord`, `PendingExtentMutationRecord`, `SpaceReservationRecord`, permanent SSD-latest metadata selectors and eager foreground allocation branches.
- Preserves: protocol records still required by the final redirect/residency and recovery design.
- Produces: the single `NV_IMAGE_VERSION` bump that activates the complete final format and rejects every older pool.

- [ ] **Step 1: Add aggregate `rnvpce_final_format_rejects_legacy_records`**

Assert that final pool creation, write, migration and recovery never encode or dispatch a retired metadata kind, and that old pool versions fail before mutation.

- [ ] **Step 2: Run the structural test and verify RED**

```bash
cd kernel
cargo osdk test rnvpce_final_format_rejects_legacy_records --qemu-args="-enable-kvm -cpu host -display none"
```

- [ ] **Step 3: Remove legacy producers, decoders and runtime dispatch**

Delete code only after Tasks 1--5 have no callers. Do not leave dormant fallback branches or aliases that suggest both designs remain valid.

- [ ] **Step 4: Search for stale terminology and paths**

Run:

```bash
rg 'NativeMetadataLatestCopy|LatestOnSsd\b|NvmWriteback\b|SpaceReservationRecord|InodeRecord|ExtentNodeRecord|PendingExtentMutationRecord' kernel/src/fs/rnvpc kernel/src/fs/fs_impls/ext4
```

Expected: no production-path matches; any retained test fixture must explicitly be labeled old-format rejection input.

- [ ] **Step 5: Bump the pool version once and reject older images before mutation**

Do this only after no final-format runtime path can create a retired record. Do not implement online conversion.

- [ ] **Step 6: Run compile and focused regressions, then commit**

```bash
cd kernel
cargo osdk check --ktests --package aster-kernel
cd ..
git add kernel/src/fs/rnvpc/metadata.rs kernel/src/fs/rnvpc/frame.rs \
  kernel/src/fs/rnvpc/recover.rs kernel/src/fs/rnvpc/write_transaction.rs \
  kernel/src/fs/rnvpc/extent_mutation.rs kernel/src/fs/rnvpc/extent_index.rs \
  kernel/src/fs/fs_impls/ext4/migration.rs kernel/src/fs/rnvpc/persistent_tests.rs \
  kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs
git commit -m "refactor(rnvpce): remove transitional metadata paths"
```

### Task 7: End-to-End Correctness and Performance Validation

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/pipeline_profile.rs`
- Modify: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`
- Create: `docs/experiments/validation/temporary/rnvpce-native-delalloc-20261202/README.md`
- Create: `docs/experiments/validation/temporary/rnvpce-native-delalloc-20261202/scripts/`
- Create: `docs/experiments/fio/temporary/rnvpce-native-delalloc-20261202/README.md`
- Create: `docs/experiments/fio/temporary/rnvpce-native-delalloc-20261202/scripts/`

**Interfaces:**
- Consumes: completed Tasks 1--6.
- Produces: crash matrix, native-image equality evidence, fragmentation measurements and five-run fio comparison.

- [ ] **Step 1: Add low-overhead mechanism counters**

Record foreground physical allocation calls, mapping-free pages, admission credits, migration physical runs, pages/run, BIOs/batch, mean BIO size, pin wait, redirty, mapping reuse, residency removals and quarantined targets.

- [ ] **Step 2: Run compile and aggregate regression gates**

```bash
cd kernel
cargo osdk check --ktests --package aster-kernel
```

Run these exact aggregates: `rnvpce_native_metadata_residency`, `rnvpce_native_inode_extent_mutation`,
`rnvpce_local_metadata_wal_layout`, `rnvpce_local_metadata_wal_crash`,
`rnvpce_ssd_admission_credits`, `rnvpce_redirect_mapping_state`, `rnvpce_foreground_delayed_allocation`,
`rnvpce_migration_target_reservation`, `rnvpce_orderless_migration_interleavings`,
`rnvpce_delayed_allocation_recovery` and `rnvpce_final_format_rejects_legacy_records`. Expected: no leaked NVM slot,
duplicate SSD allocation, lost shared-block update, stale publication or dangling extent pointer.

- [ ] **Step 3: Run real-device crash and drain validation**

Use the established QEMU/NVMe harness with a 128 MiB NV pool and 2 GiB workload. Cover append/overwrite at 4 KiB and 128 KiB with 1/16/32 jobs; validate returned data after injected crashes and validate the standalone SSD image after successful sync/unmount.

- [ ] **Step 4: Run five-repetition performance and fragmentation comparison**

Compare the pre-refactor commit and final code using identical prepared-device images. Save every raw point, arithmetic mean and standard deviation for fio-period bandwidth, foreground latency, physical extent count, migration pages/run, BIO count and mean BIO size.

Acceptance gates:

- append foreground physical allocation count is zero;
- four adjacent4 KiB appends produce one SSD run and one BIO when contiguous space exists;
- 128 KiB mapping publication count equals physical-run count, not page count;
- overwrite mean bandwidth at every tested point is at least 95% of the baseline mean;
- append improvements are reported as measured results, not assumed from mechanism counters.

- [ ] **Step 5: Save reports and commit**

```bash
git add kernel/src/fs/fs_impls/ext4/pipeline_profile.rs \
  kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs kernel/src/fs/fs_impls/ext4/nv_tests.rs \
  docs/experiments/validation/temporary/rnvpce-native-delalloc-20261202 \
  docs/experiments/fio/temporary/rnvpce-native-delalloc-20261202
git commit -m "test(rnvpce): validate native delayed allocation"
```
