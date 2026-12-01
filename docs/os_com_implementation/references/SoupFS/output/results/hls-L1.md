---
type: Research
title: "SoupFS: section-flow architecture"
description: "Argument flow, section dependencies, and figure placement for SoupFS."
tags: [paper-extract, file-systems, persistent-memory, soft-updates]
status: draft
level: L1
generated: { by: paper-extract, at: 2026-11-27 }
sources:
  - id: soupfs-atc17
    resource: /mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild/docs/os_com_implementation/references/SoupFS.pdf
    title: "Soft Updates Made Simple and Fast on Non-volatile Memory"
    retrieved: 2026-11-27
---

## Section Dependency Graph

```mermaid
graph TD
    A["§1 Introduction: thesis and contributions"] --> B["§2 Background and Motivation"]
    B --> C["§3.1-3.3: structures, allocator, invariants"]
    C --> D["§3.4: pointer-based dual views"]
    D --> E["§3.5-3.7: semantic tracking and enforcement"]
    E --> F["§3.8-3.10: atomicity, recovery, endurance"]
    F --> G["§4 Evaluation"]
    B --> H["§5 Related Work"]
    G --> I["§6 Conclusions"]
    H --> I
```

## Section-by-Section Flow

### §1 Introduction

- **Purpose:** Establish that synchronous persistence dominates NVM file-system latency and present dual views as a way to recover soft updates without their block-era complexity.
- **A→B→C Chain:**
  - **A:** NVM removes traditional storage latency and software layers.
  - **B:** Existing NVM file systems still synchronously flush critical metadata because CPU-cache eviction is uncontrolled, while traditional soft updates carry block-oriented dependency complexity.
  - **C:** SoupFS combines semantic dependency tracking with pointer-based latest/consistent views and claims lower latency and higher throughput.
- **Figure refs:** [Figure 1](../analysis/figures/fig-01.png), storage-stack comparison.
- **Dependencies:** None; defines the paper's thesis and contribution list.

### §2 Background and Motivation

- **Purpose:** Derive the mechanism requirements from NVM hardware behavior and explain why traditional soft updates are unnecessarily complex on a pointer-addressable medium.
- **A→B→C Chain:**
  - **A:** NVM provides byte addressing, persistence, cache-line failure atomicity, and near-DRAM latency.
  - **B:** Hardware-managed caches require explicit persistence operations, while block-oriented soft updates create false sharing, cyclic dependencies, and a page-cache semantic gap.
  - **C:** A suitable NVM design should express dependencies at object/pointer granularity and remove synchronous flushes from the syscall path.
- **Figure refs:** [Figure 1](../analysis/figures/fig-01.png), storage path; [Figure 2](../analysis/figures/fig-02.png), create-file dependency comparison.
- **Dependencies:** Expands the two deficiencies asserted in §1.

### §3.1-§3.3 Directory Organization, Allocator, and Dependencies

- **Purpose:** Define the persistent objects, allocation model, and safety invariants on which dual views operate.
- **A→B→C Chain:**
  - **A:** Use a persistent hash-table directory with fixed-size dentries and external names to avoid block-level coupling.
  - **B:** Allocate 64-byte and 4 KiB objects through persistent bitmaps plus per-CPU DRAM free lists.
  - **C:** Restate soft-update ordering as three object-level constraints: initialize before publish, unlink before reuse, and install a new live pointer before removing the old one.
- **Figure refs:** [Figure 3](../analysis/figures/fig-03.png), directory layout; [Figure 4](../analysis/figures/fig-04.png), long filename; [Figure 5](../analysis/figures/fig-05.png), create dependencies; [Figure 6](../analysis/figures/fig-06.png), removal dependencies.
- **Dependencies:** Uses §2's pointer-granularity argument to define SoupFS's state space.

### §3.4 Pointer-based Dual Views

- **Purpose:** Present the central mechanism that lets current operations proceed independently of the crash-consistent persistent namespace.
- **A→B→C Chain:**
  - **A:** A single in-place pointer graph can expose an accidentally evicted, partially updated namespace.
  - **B:** Maintain latest and consistent routing pointers but share immutable or fully initialized objects; distinguish stale volatile pointers with an epoch.
  - **C:** System calls traverse the latest view, recovery traverses the consistent view, and background persistence moves reachability from the former to the latter.
- **Figure refs:** [Figure 7](../analysis/figures/fig-07.png), directory dual views.
- **Dependencies:** Requires the object model and dependency invariants of §3.1-§3.3.

### §3.5-§3.7 Dependency Tracking, POSIX Operations, and Enforcement

- **Purpose:** Map POSIX-visible mutations to a small semantic operation set and specify how persisters commit each operation safely.
- **A→B→C Chain:**
  - **A:** Record `diradd`, `dirrem`, `sizechg`, and `attrchg` in per-inode operation lists.
  - **B:** Express create, unlink, rename, write, truncate, and attribute changes as instances or ordered combinations of these operations.
  - **C:** Background persisters initialize and publish additions, unlink and reclaim removals, and persist file-tree/size changes in dependency order.
- **Figure refs:** [Figure 8](../analysis/figures/fig-08.png), operation-list organization; Tables 1-2, POSIX mapping and enforcement steps.
- **Dependencies:** Operationalizes the dual-view transition introduced by §3.4.

### §3.8-§3.10 Atomicity, Checking, and Endurance

- **Purpose:** Close the design by explaining atomic update units, crash-time availability, leak repair, and expected write-amplification behavior.
- **A→B→C Chain:**
  - **A:** Pointer updates fit cache-line failure atomicity; a 64-byte inode update uses RTM with a per-CPU cache-line-journal fallback.
  - **B:** After failure, the consistent view is immediately traversable, while a specialized checker can recover unreachable allocated objects by rebuilding bitmaps.
  - **C:** Removing a general journal reduces NVM writes, although maintaining latest routing pointers adds some extra writes.
- **Figure refs:** No dedicated figure; the section closes the correctness and durability assumptions behind Figures 3-8.
- **Dependencies:** Completes the mechanism and recovery story before evaluation.

### §4 Evaluation

- **Purpose:** Test whether moving persistence off the critical path reduces latency and improves throughput, and identify hardware/topology sensitivity.
- **A→B→C Chain:**
  - **A:** Compare SoupFS with EXT4, EXT4-DAX, PMFS, and NOVA on a dual-socket NVDIMM machine.
  - **B:** Measure file/directory operation latency and throughput, then run Filebench and Postmark across thread counts.
  - **C:** Inject additional flush latency to show that SoupFS's syscall latency is insensitive to NVM write latency because persistence is asynchronous.
- **Figure refs:** [Figure 9](../analysis/figures/fig-09.png), microbenchmarks; [Figure 10](../analysis/figures/fig-10.png), Postmark; [Figure 11](../analysis/figures/fig-11.png), Filebench scaling; [Figure 12](../analysis/figures/fig-12.png), NUMA binding; [Figure 13](../analysis/figures/fig-13.png), flush-latency sensitivity.
- **Dependencies:** Evaluates the critical-path claim from §1 and the mechanism from §3.

### §5 Related Work

- **Purpose:** Position SoupFS against journaling and soft updates, prior NVM file systems, dual-view structures, persistent-memory programming models, and persistent data structures.
- **A→B→C Chain:**
  - **A:** Contrast dependency ordering with logging, copy-on-write, and backpointer-based consistency.
  - **B:** Distinguish SoupFS from PMFS/NOVA-style eager persistence and from systems that use broader duplicate snapshots or transactional abstractions.
  - **C:** Characterize SoupFS as selective pointer duplication plus semantic soft-update tracking for NVM file-system metadata.
- **Figure refs:** None.
- **Dependencies:** Uses §2's problem statement and §3's mechanism to establish differentiation.

### §6 Conclusions

- **Purpose:** Restate that NVM's byte addressability makes soft updates simpler and that dual views can remove synchronous metadata persistence from syscall paths.
- **A→B→C Chain:**
  - **A:** Conventional soft updates are complex because they target block interfaces and delayed block writes.
  - **B:** SoupFS expresses dependencies through semantic operations and pointer-based dual views.
  - **C:** The implementation and measurements support the claimed latency and throughput benefits.
- **Figure refs:** None.
- **Dependencies:** Synthesizes §§2-5.
