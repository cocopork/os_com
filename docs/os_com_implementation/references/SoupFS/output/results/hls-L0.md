---
type: Research
title: "SoupFS: HLS L0 decomposition"
description: "SoupFS uses semantic dependency tracking and pointer-based dual views to simplify soft updates on byte-addressable non-volatile memory."
tags: [paper-extract, file-systems, persistent-memory, soft-updates]
status: draft
level: L0
generated: { by: paper-extract, at: 2026-11-27 }
sources:
  - id: soupfs-atc17
    resource: /mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild/docs/os_com_implementation/references/SoupFS.pdf
    title: "Soft Updates Made Simple and Fast on Non-volatile Memory"
    retrieved: 2026-11-27
---

# 1. Overview

SoupFS is a Linux, POSIX-compliant file system that adapts soft updates to byte-addressable non-volatile memory (NVM). It separates the file-system namespace into an up-to-date latest view and an always-persistent consistent view, while sharing most objects between the two views and duplicating only selected routing pointers. System calls modify the latest view and record semantic operations; background persisters later advance the consistent view according to dependency rules. This design removes synchronous cache-line flushes from most file-system system-call critical paths while retaining an immediately usable post-crash metadata view. The implementation reports up to 80% lower microbenchmark system-call latency, up to 89% higher Filebench throughput, and 50% higher Postmark throughput than the evaluated NVM file systems.  
**Evidence:** Abstract; §1, pp. 719-720; §4, pp. 727-730.

# 2. Big Background

Emerging NVM technologies combine persistence, byte addressability, and near-memory access latency. A file system can therefore bypass the page cache, block layer, and device driver stack and access persistent structures directly with CPU loads and stores. This shift also moves the persistence boundary from DRAM/disk to CPU-cache/NVM, making cache-line failure atomicity, hardware-controlled eviction, and explicit cache flushes central to crash consistency.  
**Evidence:** §1, p. 719; §2.1, pp. 720-721; Figure 1.

# 3. Small Background

SoupFS builds on traditional soft updates, which preserve metadata consistency by enforcing ordering dependencies rather than journaling every update. On block storage, soft updates require block-oriented dependency structures, delayed-write status tracking, and rollback or roll-forward handling, particularly when multiple logical objects share a block. Prior NVM file systems such as PMFS and NOVA instead place explicit cache-line flushes and persistence fences on critical paths; SoupFS seeks to retain soft updates' delayed persistence while exploiting NVM's pointer-granular access.  
**Evidence:** §2.2-§2.3, pp. 721-722; §5, pp. 730-731.

# 4. Problems

1. **Synchronous persistence raises system-call latency.** Fine-grained failure atomicity and uncontrolled CPU-cache eviction lead prior NVM file systems to issue `clflush` or `clflushopt` plus fences on critical paths.  
   **Evidence:** §2.1-§2.2, pp. 720-721.
2. **Block-oriented soft updates create artificial dependency complexity.** Packing unrelated directory entries into blocks introduces false sharing, cyclic dependencies, and rollback/forward logic.  
   **Evidence:** §2.3, p. 721.
3. **Delayed block writes separate dependency knowledge from enforcement.** The file system understands object semantics, whereas the page cache flushes opaque pages and must carry detailed status and dependency records.  
   **Evidence:** §2.3, pp. 721-722.
4. **NVM capacity must be reclaimed without exposing partially initialized or prematurely reused objects.** Allocation, publication, unlinking, and reclamation must preserve the three soft-update invariants.  
   **Evidence:** §3.3, pp. 723-724; Figures 5-6.

# 5. Root Cause

Traditional soft updates inherit a block-device abstraction whose write granularity and delayed-write machinery do not match the pointer-level dependencies of file-system objects. NVM exposes individual objects through CPU pointers, but cache eviction is outside software control; eagerly forcing every dependency to persistence restores ordering at the cost of synchronous flush latency. SoupFS therefore treats the mismatch between semantic, pointer-granular dependencies and block/page-granular persistence as the common source of both complexity and latency.  
**Evidence:** Abstract; §1, pp. 719-720; §2.1-§2.3, pp. 720-722.

# 6. Key Idea

Maintain a volatile latest routing view and an always-consistent persistent routing view over mostly shared NVM objects, then advance the persistent view asynchronously using semantic file-system operations.  
**Evidence:** §1, p. 720; §3.4-§3.7, pp. 724-726.

# 7. Design Points

1. **NVM-native organization and allocation.** Directories are persistent hash tables with fixed-size dentries and external filenames; a content-oblivious allocator uses persistent allocation bitmaps and per-CPU DRAM free lists for 64-byte and 4 KiB objects.  
   **Evidence:** §3.1-§3.2, pp. 722-723; Figures 3-4.
2. **Pointer-based dual views.** Directory buckets and links have distinct latest and consistent pointers, while immutable names and initialized objects are shared. Epoch-tagged latest pointers become invalid after reboot. File trees use volatile VFS inode roots and sizes for the latest view and persistent SoupFS inode roots and sizes for the consistent view.  
   **Evidence:** §3.4, pp. 724-725; Figure 7.
3. **Semantic dependency tracking.** Per-inode operation lists record `diradd`, `dirrem`, `sizechg`, and `attrchg` operations instead of generic block dependencies; these records identify the objects and old/new values needed for persistence.  
   **Evidence:** §3.5, p. 725; Figure 8; Table 1.
4. **Asynchronous dependency enforcement.** Background persisters process semantic operations in dependency order, publishing initialized objects before references and removing references before reclaiming objects.  
   **Evidence:** §3.7, pp. 725-726; Table 2.
5. **Cache-line atomicity and immediate recovery.** SoupFS relies on atomic pointer updates, keeps 64-byte inode updates failure-atomic with Intel RTM plus a per-CPU cache-line-journal fallback, and exposes the persistent consistent view immediately after a crash; a specialized checker reclaims leaked allocations.  
   **Evidence:** §3.8-§3.9, pp. 726-727.

# 8. System & Experiment

1. **Implementation.** SoupFS is implemented as a Linux file system and is reported to pass a POSIX-compliance suite. Background persistence uses one persister per NUMA node.  
   **Evidence:** §1, p. 720; §3.7, p. 726.
2. **Platform and baselines.** Evaluation uses Linux 4.9.6 on a dual-socket, 16-core Xeon E5 server with 48 GiB DRAM and a 32 GiB NVDIMM-backed persistent-memory device. Baselines include EXT4, EXT4-DAX, PMFS, and NOVA.  
   **Evidence:** §4.1, p. 727; Table 3.
3. **Microbenchmarks.** File and directory creation/deletion tests show 30%-80% lower latency and 43%-405% higher throughput than NOVA across the reported operations.  
   **Evidence:** §4.2, pp. 727-728; Figure 9.
4. **Macrobenchmarks.** Filebench workloads report improvements of up to 89%, and Postmark reports approximately 50% higher throughput; performance falls after eight threads on the dual-NUMA system.  
   **Evidence:** §4.3, pp. 728-729; Figures 10-12.
5. **Persistence-latency sensitivity.** Injecting up to 800 ns after each flush increases PMFS and NOVA latency, whereas SoupFS system-call latency remains nearly unchanged because its critical path omits those flushes.  
   **Evidence:** §4.4, pp. 729-730; Figure 13.
