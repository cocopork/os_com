# Native EXT4 Metadata Images Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace rNVPCe's custom filesystem metadata formats with byte-identical native EXT4 metadata images selected by an independent persistent latest-copy sidecar.

**Architecture:** A 4 KiB NVM image stores one unmodified native EXT4 metadata block. A separate `NativeMetadataLatestCopyRecord`, keyed by `(fs_id, native_block)`, identifies whether NVM or SSD holds the latest copy and carries generation, checksum and image reference. EXT4 metadata pointers remain native SSD block numbers and pass through a resolver that redirects resident blocks to NVM.

**Tech Stack:** Safe Rust, Asterinas EXT4, rNVPC NVBH/NVPool, native EXT4 metadata checksums, kernel ktests, crash fault injection.

**Spec:** `docs/os_com_implementation/os_com_refactor_plan/028-native-ext4-metadata-images/README.md`

## Global Constraints

- Do not change the data redirect extent protocol while implementing 028 alone. Plan 029 subsequently extends that
  protocol with mapping-free redirects and migration-time SSD allocation.
- Store native metadata payloads as exact 4 KiB EXT4 block images without an embedded rNVPC header.
- Keep all rNVPC latest-copy location, generation and recovery fields in separate control records.
- Key persistent latest-copy metadata by `(fs_id, native_block)`; never by a transient DRAM address.
- Never reclaim an NVM image before its latest-copy selector durably names SSD.
- Reject the old pool format after the format-version bump; do not implement online conversion.
- Keep `kernel/` entirely safe Rust and perform no blocking I/O while holding spinlocks.

## Review Focus

- A sidecar published without a complete image must fail recovery with `EUCLEAN`; Task 2 adds the fault test.
- A stale writeback completion must not mark SSD as newer than a later NVM image; Task 4 adds the generation-race test.
- Two inodes sharing one inode-table block must not lose either update; Task 6 adds the interleaving test.
- An unreferenced image left before sidecar publication must be reclaimed on recovery; Task 3 adds the orphan test.
- A native extent child that is resident in NVM must resolve by its SSD block number without rewriting the pointer; Task 7 adds the mixed-location traversal test.

---

### Task 1: Separate persistent control-record traits

**Files:**
- Modify: `kernel/src/fs/rnvpc/metadata.rs`
- Test: `kernel/src/fs/rnvpc/persistent_tests.rs`

**Interfaces:**
- Produces: `ProtocolRecord: PersistentMetadataRecord` and `LatestCopyRecord: PersistentMetadataRecord` marker traits.
- Produces: `PersistentMetadataKind::NativeMetadataLatestCopy`.
- Preserves: current record encoding until the later format-version task removes legacy kinds.

- [ ] **Step 1: Add compile-time and decode tests for the two marker classes and the new metadata kind.**

- [ ] **Step 2: Run the targeted persistent-record tests and confirm they fail before the traits and kind exist.**

Run: `make ktest KTEST_FILTER=rnvpc::persistent_tests`

- [ ] **Step 3: Add `ProtocolRecord`, `LatestCopyRecord` and `NativeMetadataLatestCopy` without changing record payloads.**

- [ ] **Step 4: Classify reservation/allocation-intent records as protocol records; leave legacy filesystem-image records temporarily supported.**

- [ ] **Step 5: Re-run the targeted tests and commit the trait split.**

### Task 2: Add native image and latest-copy sidecar formats

**Files:**
- Create: `kernel/src/fs/rnvpc/native_metadata.rs`
- Modify: `kernel/src/fs/rnvpc/mod.rs`
- Modify: `kernel/src/fs/rnvpc/metadata.rs`
- Test: `kernel/src/fs/rnvpc/persistent_tests.rs`

**Interfaces:**
- Produces: `NativeMetadataKind` and `NativeMetadataLatestCopyState` enums.
- Produces: `NativeMetadataKey { fs_id: u64, native_block: u64 }`.
- Produces: `NativeMetadataLatestCopyRecord::latest_on_nvm(...)`, `latest_on_ssd(...)`, `validate()`.
- Produces: a full-page raw-image allocation/read/write API returning `PersistentObjectRef`.

- [ ] **Step 1: Add layout tests asserting that a raw image payload is exactly `PAGE_SIZE` and contains no rNVPC header.**

- [ ] **Step 2: Add sidecar encode/decode tests for SSD-latest, NVM-latest, checksum mismatch, null image and invalid generation.**

- [ ] **Step 3: Add a fault test that crashes after sidecar publication with a missing image and expects recovery to return `EUCLEAN`.**

- [ ] **Step 4: Implement the enums, key, sidecar record and raw-image slot API.**

- [ ] **Step 5: Run `make ktest KTEST_FILTER=rnvpc::persistent_tests` and commit the new persistent format.**

### Task 3: Build the native metadata latest-copy index and recovery scan

**Files:**
- Modify: `kernel/src/fs/rnvpc/frame.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Consumes: `NativeMetadataKey`, sidecar records and raw-image API from Task 2.
- Produces: `native_metadata_ref(key) -> Result<Option<PersistentObjectRef>>`.
- Produces: `read_native_metadata(key, dst) -> Result<NativeMetadataSource>`.
- Produces: recovered latest-copy DRAM index keyed by `(fs_id, native_block)`.

- [ ] **Step 1: Add tests for committed sidecar recovery, duplicate latest-copy keys and corrupt sidecar/image pairs.**

- [ ] **Step 2: Add an orphan-image crash test that leaves the raw image durable but omits sidecar publication, then verifies recovery reclaims it.**

- [ ] **Step 3: Implement sidecar-first liveness tracing and reconstruction of the native-block latest-copy index.**

- [ ] **Step 4: Keep orphan reclamation after all committed sidecars have been traced; do not infer the latest copy from an image alone.**

- [ ] **Step 5: Run the rNVPCe integrity tests and commit recovery support.**

### Task 4: Implement metadata-block publication and SSD handoff

**Files:**
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Modify: `kernel/src/fs/rnvpc/frame.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Produces: `acquire_native_metadata(fs_id, native_block, kind, ssd_bytes) -> Result<NativeMetadataGuard>`.
- Produces: `publish_native_mutation(guard, checksum) -> Result<u64>` returning the committed generation.
- Produces: `finish_native_handoff(key, generation) -> Result<()>`.

- [ ] **Step 1: Add crash tests before image persistence, before sidecar publication, after SSD write, after flush and after SSD selector publication.**

- [ ] **Step 2: Add a race test in which generation N is written to SSD, generation N+1 modifies NVM, and completion N must return `ESTALE` without changing the latest-copy location.**

- [ ] **Step 3: Implement per-native-block publication gates and generation-checked mutation.**

- [ ] **Step 4: Implement raw 4 KiB SSD writeback, batch-flush coverage, conditional `CleanOnSsd` publication and post-publication image reclaim.**

- [ ] **Step 5: Run targeted crash tests and commit the latest-copy state machine.**

### Task 5: Replace allocation bitmap chunks with one native bitmap image

**Files:**
- Modify: `kernel/src/fs/rnvpc/allocation_metadata.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/block_group.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Consumes: native image acquisition, resolution and handoff from Tasks 3-4.
- Produces: block-bitmap latest-copy location keyed by the bitmap's native SSD block number.
- Retires: new creation of `AllocationGroupDirectoryRecord` and `AllocationBitmapChunkRecord`.

- [ ] **Step 1: Add tests proving the NVM image bytes exactly equal the native EXT4 block bitmap bytes.**

- [ ] **Step 2: Add allocate/free/recover tests that validate the bitmap, native GDT free count and no duplicate allocation.**

- [ ] **Step 3: Replace the two-chunk publication path with one raw bitmap image plus sidecar.**

- [ ] **Step 4: Route mount-time allocation restoration through the native-block resolver.**

- [ ] **Step 5: Route allocation writeback through generation-checked native handoff and remove the chunk-specific runtime path.**

- [ ] **Step 6: Run allocation and rNVPCe integrity tests, then commit phase one.**

### Task 6: Cover shared GDT, superblock, inode bitmap and inode-table blocks

**2026-12-02 implementation note:** Resolver-backed paths now cover mount-time superblock selection,
GDT/block/inode bitmap restoration, and inode-table reads and mutations. Shared inode-table and shared
GDT/superblock ktests plus a device-level multi-block/one-flush check have been added. Group metadata
publication now snapshots under the group lock and performs device/NVM I/O after releasing it. The
new shared-block tests and the affected recovery, candidate-selection, and sync-publication regressions
pass under KVM. Keep the checklist open because the remaining Task 6 crash boundaries and Tasks 7--10
are not implemented yet.

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/block_group.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Consumes: physical-block latest-copy location and publication gates from Task 4.
- Produces: resolver-backed read/modify/write paths for GDT, superblock, inode bitmap and inode-table blocks.

- [ ] **Step 1: Add a shared inode-table test where two inode updates interleave and both survive recovery.**

- [ ] **Step 2: Add shared GDT/superblock tests for block and inode allocation updates, including free-count reconstruction from bitmaps.**

- [ ] **Step 3: Move GDT and superblock reads and mutations to resolver-backed native images under physical-block publication gates; derive exported free-block counts from native bitmaps.**

- [ ] **Step 4: Move inode bitmap and inode-table reads and mutations to the same interface.**

- [ ] **Step 5: Verify raw NVM images and final SSD blocks remain byte-identical, then commit shared-block support.**

### Task 7: Replace custom inode and extent records with native blocks

**2026-12-02 traversal stage:** External native extent nodes are now resolved by their unchanged
SSD physical block number. `NodeBuf::read()` selects an NVM `ExtentNode` image when its sidecar says
NVM is latest and otherwise preserves the existing journal/SSD read funnel. A mixed-location ktest
covers an inode root in the native inode-table image, one external leaf in NVM, and one leaf on SSD.
Native extent mutation, split crash boundaries, and retirement of the custom graph remain open.

**Files:**
- Modify: `kernel/src/fs/rnvpc/write_transaction.rs`
- Modify: `kernel/src/fs/rnvpc/extent_mutation.rs`
- Modify: `kernel/src/fs/rnvpc/extent_index.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/extent_manager/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/extent_manager/tree.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Consumes: native inode-table and metadata-block resolver from Tasks 3 and 6.
- Produces: native extent traversal in which child pointers remain SSD block numbers.
- Retires: new creation of custom `InodeRecord`, `ExtentNodeRecord` and `ExtentRecordEntry` trees.

- [ ] **Step 1: Add a mixed-location traversal test with the inode table on NVM, one extent node on NVM and another child on SSD.**

- [ ] **Step 2: Add extent split crash tests at allocation, child initialization and parent-pointer publication boundaries.**

- [ ] **Step 3: Route inode and extent reads through native physical-block resolution.**

- [ ] **Step 4: Implement native extent mutation using existing EXT4 serializers and soft-update ordering.**

- [ ] **Step 5: Keep data redirect lookup independent of native extent entries and verify overwrite/read/migration behavior.**

- [ ] **Step 6: Run extent, range-write and rNVPCe integrity tests, then commit native inode/extent support.**

### Task 8: Cover directory metadata and namespace operations

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/inode/dir/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Consumes: native directory/inode-table/bitmap latest-copy records from Tasks 4 and 6.
- Produces: explicit soft-update or protocol-record sequences for create, unlink, link and rename.

- [ ] **Step 1: Specify and test create/unlink ordering across inode bitmap, inode table and directory blocks.**

- [ ] **Step 2: Specify and test atomic rename recovery states, including replacement and cross-directory `..` changes.**

- [ ] **Step 3: Route directory block reads and writes through the native metadata resolver.**

- [ ] **Step 4: Implement the namespace persistence sequences without re-enabling JBD2.**

- [ ] **Step 5: Inject crashes at every publication boundary and verify a mountable, semantically valid namespace.**

- [ ] **Step 6: Commit namespace coverage.**

### Task 9: Remove legacy filesystem-image records and bump the pool format

**Files:**
- Modify: `kernel/src/fs/rnvpc/metadata.rs`
- Modify: `kernel/src/fs/rnvpc/frame.rs`
- Modify: `kernel/src/fs/rnvpc/recover.rs`
- Modify: `kernel/src/fs/rnvpc/write_transaction.rs`
- Modify: `kernel/src/fs/rnvpc/extent_mutation.rs`
- Test: `kernel/src/fs/rnvpc/persistent_tests.rs`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`

**Interfaces:**
- Retires: runtime use of `InodeRecord`, `ExtentNodeRecord`, `AllocationGroupDirectoryRecord` and `AllocationBitmapChunkRecord`.
- Produces: a new pool-format version that rejects legacy images with an explicit compatibility error.

- [ ] **Step 1: Add a test that mounts the new format and rejects the old format without mutating it.**

- [ ] **Step 2: Remove legacy creation, recovery and conversion paths after all callers use native images.**

- [ ] **Step 3: Reclassify or remove `PendingExtentMutationRecord` according to the native extent protocol implemented in Task 7.**

- [ ] **Step 4: Bump the pool format version and update format documentation.**

- [ ] **Step 5: Run the complete rNVPC/rNVPCe ktest set and commit cleanup separately from earlier behavior changes.**

### Task 10: Integrate native-image eviction and complete validation

**Files:**
- Modify: `docs/os_com_implementation/os_com_refactor_plan/027-inode-metadata-latest-copy-eviction/README.md`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `kernel/src/fs/rnvpc/native_metadata.rs`
- Modify: `docs/os_com_implementation/os_com_refactor_plan/028-native-ext4-metadata-images/README.md`
- Test: `kernel/src/fs/rnvpc/rnvpce_integrity_tests.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

**Interfaces:**
- Consumes: native-block handoff and reclaim from Tasks 4-9.
- Produces: metadata-capacity eviction based on native image slots rather than custom inode graphs.

- [ ] **Step 1: Rewrite plan 027's candidate and reclaim units from whole custom inode graphs to native metadata blocks and shared-block dependencies.**

- [ ] **Step 2: Add metadata-slot pressure tests with many small files and verify progress without global sync.**

- [ ] **Step 3: Integrate cold native-image selection, generation-checked writeback and post-selector reclaim.**

- [ ] **Step 4: Run full kernel tests, crash matrix, fio overwrite/append scans and small-file filebench validation.**

- [ ] **Step 5: Record raw-image equality, crash outcomes, metadata-slot usage and performance results in the spec, then commit validation artifacts.**
