# HLS-L1: Section Flow Chains — Soft Updates

**Paper:** Soft Updates: A Solution to the Metadata Update Problem in File Systems
**Authors:** Ganger, McKusick, Soules, Patt (ACM TOCS, May 2000)

---

## Dependency Graph

```dot
digraph section_deps {
    rankdir=TB;
    "1. Introduction\n(problem + insight + contributions)" -> "2. The Metadata Update Problem\n(problem definition + prior solutions + ideal characteristics)";
    "2. The Metadata Update Problem\n(problem definition + prior solutions + ideal characteristics)" -> "3. Soft Updates\n(mechanism + implementation + semantics + complexity)";
    "3. Soft Updates\n(mechanism + implementation + semantics + complexity)" -> "4. Performance Evaluation\n(validation: micro + macro + real-world + recovery + vs. logging)";
    "4. Performance Evaluation\n(validation: micro + macro + real-world + recovery + vs. logging)" -> "5. Conclusions\n(contributions + deployment status)";
}
```

---

## Section 1: Introduction

**Purpose:** Establish the problem, introduce soft updates as the solution, summarize key results, and outline the paper structure.

**Flow Chain:**
A. Metadata updates are a source of performance, integrity, security, and availability problems for file systems → B. The tension between integrity (requiring ordered updates) and performance (requiring write-back caching) creates a fundamental challenge, worsened by the growing CPU-disk performance gap → C. Soft updates is introduced as a technique that tracks dependencies at per-pointer granularity, uses undo/redo to eliminate dependency cycles, and allows safe delayed writes for almost all operations → D. Key results are previewed: >2× performance improvement (up to 20×), 4–19% better than write-ahead logging, <1 second crash recovery → E. The article describes soft updates, their incorporation into 4.4BSD FFS, and the resulting effects on the system.

**Figure placements:** None in this section.

**Dependencies:** None (entry point).

---

## Section 2: The Metadata Update Problem

**Purpose:** Define the problem formally, survey prior solutions and their limitations, and establish criteria for an ideal solution (against which soft updates will be measured).

**Flow Chain:**
A. Define metadata update dependencies via three rules: (1) never point to uninitialized structures, (2) never reuse a resource before nullifying all previous pointers, (3) never reset the last pointer to a live resource before a new pointer is set → B. Survey five prior solution categories: synchronous writes (slow → implementations skip rules), NVRAM (hardware cost), atomic updates/logging (on-disk format changes, 4–19% overhead), scheduler-enforced ordering (can't handle delayed writes or cycles), interbuffer dependencies (block-level tracking → cyclic dependencies → fallback to sync writes) → C. Define characteristics of an ideal solution: (1) applications never wait for disk writes unless explicitly requested, (2) minimum possible disk writes via aggressive write-back caching, (3) minimal memory overhead for dirty metadata and auxiliary structures, (4) no constraints on write-back ordering or disk scheduling beyond minimal consistency requirements.

**Figure placements:**
- None in this section.

**Dependencies:** Builds on the problem statement in Introduction; sets up the evaluation criteria used throughout Section 3 and 4.

---

## Section 3: Soft Updates

**Purpose:** Describe the soft updates mechanism in detail, its implementation in 4.4BSD FFS, and its effects on availability, semantics, and complexity.

**Flow Chain:**
A. Overview (3.1): The core mechanism — per-field dependency tracking with before/after values and dependency lists; undo/redo to eliminate cycles (with Figure 1 illustrating the cyclic dependency problem and Figure 2 showing the undo/redo solution); design issues (indexing/cross-referencing dependency structures, ISR vs. background processing) → B. 4.4BSD FFS Implementation (3.2): Replace synchronous/asynchronous writes with delayed writes; add dependency-setup code before each sequenced update; modify disk write routines for undo/redo; four structural change types — (1) block allocation (undo/redo on the block pointer until block initialized and bitmap written), (2) block deallocation (defer bitmap update until nullified pointer on disk), (3) link addition (undo/redo on directory entry's inode pointer), (4) link removal (defer inode link count decrement until nullified directory entry on disk) → C. File System Recovery (3.3): Extend protected updates to guarantee safe immediate mount; minor post-crash inconsistencies (unclaimed free space, inflated link counts) handled by optional background fsck; recompute auxiliary counts from bitmaps at mount → D. File System Semantics (3.4): Soft updates uses the same write-back strategies for metadata as for data; deallocated resources don't become available for reuse until after the reinitialized pointer reaches disk; the vulnerability window is the same as what users already accept for data (e.g., 30 seconds) → E. Implementation Complexity and Lessons Learned (3.5): 1800 lines of C for prototype; fsync requires complex cascade (check/write bitmaps → data blocks → indirect blocks → inode → directory entries); unmount requires iterating flushes + background activity; memory for dependency structures ≈ memory used by vnodes+inodes (~300KB for 1000 vnodes); "useless writes" (10–20% of all writes) reduced by >75% via dependency-aware write-back ordering and LRU avoidance of dependent blocks; fsck must be modified to clear (not save) unreferenced inodes under soft updates; soft updates enables fsck to trust allocation bitmaps (check only in-use inodes).

**Figure placements:**
- Fig. 1 (P8): Cyclic dependency illustration — create file A + delete file B in same directory creates block-level cycle
- Fig. 2 (P9): Undo/redo operations — three-write sequence resolving the cycle from Fig. 1
- References to: `output/analysis/figures/fig-01.png`, `output/analysis/figures/fig-02.png`

**Dependencies:** Directly addresses the problems and root cause identified in Section 2; uses the ideal solution criteria from Section 2.2 as a benchmark.

---

## Section 4: Performance Evaluation

**Purpose:** Empirically validate soft updates against baselines using microbenchmarks, system benchmarks, real-world data, recovery time measurements, and comparison with write-ahead logging.

**Flow Chain:**
A. Experimental Setup (4.1): Three FFS configurations — No Order (upper bound, O_ASYNC, all metadata async), Conventional (default, synchronous writes for metadata), Soft Updates; hardware: 300MHz Pentium II, 128MB RAM, 4.5GB Quantum Viking disks, FreeBSD 4.0; Section 4.5 adds Logging-FFS comparison → B. Microbenchmarks (4.2): Create/read/delete 32MB of data, file sizes 2KB–4MB — (1) Create: Soft Updates ≈ No Order, both >> Conventional (factor of 2+ for small files); performance gap closes as file size increases and data writes dominate; (2) Delete: Soft Updates > No Order (deletion pushed to background) >> Conventional (3× for large files); (3) Read: all three identical as expected (no metadata updates); (4) Write counts: Soft Updates ~1.1 writes/file vs. Conventional ~3.1 writes/file for small files → C. Overall System Performance (4.3): (1) Sdet benchmark: Soft Updates within 3% of No Order, 6–8× better than Conventional across concurrencies 1–20; (2) Postmark: Soft Updates 170 tx/s vs. Conventional 45 tx/s (3.7×), within 3% of No Order at 165 tx/s; (3) Central mail server at BSDi: 70% fewer writes (12/s vs. 40/s), sync-to-async ratio dropped from 1:1 to 1:8, tripled mail handling capacity → D. Recovery Time (4.4): Soft Updates: 0.35s regardless of file system fullness; Conventional fsck: 5s empty, 150s for 76% full; 25 random-crash trials: zero inconsistencies beyond unclaimed free space for Soft Updates vs. 96% requiring fsck for others; 30% of No Order trials had unresolvable inconsistencies → E. Soft Updates vs. Write-Ahead Logging (4.5): Logging-FFS prototype — log stored as preallocated circular buffer file (~1% of file system size); Sdet: Logging-FFS 4–19% worse than Soft Updates/No Order; Postmark: Logging-FFS 155 tx/s vs. Soft Updates 170 tx/s (9% gap); extra disk I/O for log writes is the primary overhead.

**Figure placements:**
- Fig. 3 (P18): Create throughput (MB/s) vs. file size
- Fig. 4 (P18): Delete throughput (files/s) vs. file size
- Fig. 5 (P19): Read throughput (MB/s) vs. file size
- Fig. 6 (P20): Total number of disk writes for create microbenchmark
- Fig. 7 (P21): Sdet results (scripts/hour) vs. script concurrency
- Fig. 8 (P24): Sdet results including Logging-FFS
- Table I (P21): Postmark results (tx/s)
- Table II (P22): Mail server disk write counts
- Table III (P22): Recovery times
- Table IV (P24): Postmark results including Logging-FFS

**Dependencies:** Validates that the Section 3 mechanism achieves the Section 2.2 ideal characteristics; all comparisons reference the Section 3 implementation details.

---

## Section 5: Conclusions

**Purpose:** Summarize contributions, state deployment status, and claim broader applicability.

**Flow Chain:**
A. Restate the problem: synchronous writes and offline crash recovery identified as sources of performance, integrity, security, and availability problems → B. Summarize the solution: soft updates achieves memory-based file system performance while providing stronger integrity guarantees (allocation initialization) and higher availability (shorter recovery) → C. Quantify the gains: 100–2000% improvement on metadata-intensive benchmarks, >2 orders of magnitude recovery time improvement, 4–19% better than write-ahead logging → D. Claim broader applicability: applicable to any file system (MPE-XL, CMS, Windows NT, OS/2, VMS all address the same integrity maintenance issue) → E. Discuss practical experience: nonfocal operations (fsync, fsck, unmount) required rethinking; code available in BSD/OS 4.0+ (commercial) and FreeBSD/NetBSD/OpenBSD (noncommercial).

**Figure placements:** None in this section.

**Dependencies:** Synthesizes results from all previous sections; the broader applicability claim depends on the problem definition in Section 2; deployment status relates to Section 3.5 implementation lessons.
