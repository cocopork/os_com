# HLS-L1: Section Flow Chains — Viyojit

**Paper:** Viyojit: Decoupling Battery and DRAM Capacities for Battery-Backed DRAM
**Authors:** Kateja, Badam, Govindan, Sharma, Ganger (ISCA '17)

---

## Dependency Graph

```dot
digraph section_deps {
    rankdir=TB;
    "1. Introduction\n(problem + insight + contributions)" -> "2. Background & Motivation\n(why NV-DRAM, why batteries can't scale)";
    "2. Background & Motivation\n(why NV-DRAM, why batteries can't scale)" -> "3. Exploiting Access Skew\n(trace analysis validating skew)";
    "3. Exploiting Access Skew\n(trace analysis validating skew)" -> "4. Design Considerations\n(durability/perf/portability goals)";
    "4. Design Considerations\n(durability/perf/portability goals)" -> "5. Implementation\n(3 components + MMU offload)";
    "5. Implementation\n(3 components + MMU offload)" -> "6. Evaluation\n(Redis + YCSB validation)";
    "6. Evaluation\n(Redis + YCSB validation)" -> "7. Related Work\n(positioning)";
    "6. Evaluation\n(Redis + YCSB validation)" -> "8. Additional Benefits\n(availability, battery failure)";
    "7. Related Work\n(positioning)" -> "9. Conclusion\n(takeaway)";
    "8. Additional Benefits\n(availability, battery failure)" -> "9. Conclusion\n(takeaway)";
}
```

---

## Section 1: Introduction

**Purpose:** Motivate the battery scaling problem, state the key insight (write skew), preview the Viyojit mechanism and results, and list contributions.

**Flow Chain:**
A. NVM improves data-intensive systems and battery-backed DRAM is the prevailing NVM form → B. Battery-backed DRAM creates major problems: battery real-estate, cost, cooling, and the fundamental mismatch (battery density +3×/25yr vs DRAM +50,000×/25yr) → C. Key insight: write patterns are skewed, so the write working set is far smaller than capacity — battery can be decoupled from DRAM → D. Viyojit bounds dirty pages to the battery-derived budget, proactively flushes infrequent pages to SSD via an mmap-like API → E. Trace analysis (Microsoft workloads) + Redis/YCSB experiments show battery ≤15% of capacity needed, 11% battery → 7-25% overhead → F. Three contributions: (1) solution to battery scaling via explicit dirty bounding, (2) real Viyojit implementation, (3) trace analyses + real system experiments.

**Figure placements:** None in this section.

**Dependencies:** None (entry point).

---

## Section 2: Background & Motivation

**Purpose:** Establish why NVM matters, why battery-backed DRAM is the practical NVM choice, and quantify why battery scaling is the binding constraint.

**Flow Chain:**
A. Applications need durability; SSDs/HDDs impose block-granularity and 10s-of-µs–ms latencies, while NVM provides cache-line-granularity durability in a few CPU instructions → B. Battery-backed DRAM (NV-DRAM) is a practical NVM in use today — NV-DRAM DIMMs (non-commodity, high $/GB) and commodity server-integrated designs (cheap, custom firmware); even after 3D XPoint arrives, NV-DRAM hides its latency/wear issues → C. Battery scaling challenges: data centers moved from centralized battery rooms to server-level Li-ion batteries; Li-ion density tripled in 25 years vs DRAM +4 orders of magnitude (Fig. 1) → D. Quantify: 4 TB server needs ~300 KJ battery (~10× smartphone), realistically 25× with data-center materials, 50% depth-of-discharge, redundancy, peak-shaving → E. Batteries are expensive ($250+/server), thermally hazardous, and waste is a sustainability problem → F. Poses the research question: "Can we design an NV-DRAM solution where battery capacity need not scale with DRAM capacity?"

**Figure placements:**
- Fig. 1 (P2): DRAM growth vs Lithium growth (1990-2020) — the fundamental scaling disparity.

**Dependencies:** Establishes the problem quantified in Section 1; motivates Section 3's trace analysis.

---

## Section 3: Exploiting Access Skew to Reduce Battery Capacity

**Purpose:** Validate — with real Microsoft data-center traces — that write access skew exists and that battery capacity need only cover a small fraction of NV-DRAM.

**Flow Chain:**
A. Only dirty pages need battery-powered flushing on power loss → B. Skew expectation: some pages updated frequently, most rarely; proactively writing out infrequent pages leaves only the hot set for power-failure flush → C. Trace analysis setup: file-system-level traces from 4 production Microsoft workloads (Azure blob storage, Cosmos, Page rank, Search index serving), adversarial assumption that every write goes to a unique NV-DRAM page (log-structured-file-system behavior) → D. Result 1 (Fig. 2): worst-case data written per interval is <15% of volume for a majority of workloads → E. Result 2 (Figs. 3, 4): write skew within writes — pages accounting for 90-99% of writes range from small fractions (e.g., ~10% of pages for 99% of writes in Cosmos volume F) to high (low-write volumes with mostly unique pages) → F. Zipf analysis (Fig. 5): for skewed workloads the fraction of frequently-written pages *decreases* as total pages grow → G. Conclusion: decoupling battery and DRAM is not just viable but appealing, contingent on workload.

**Figure placements:**
- Fig. 2 (P4): Data written (% of total volume) for 1-min/10-min/1-hr intervals, 4 workloads × volumes
- Fig. 3 (P5): Pages (% of touched pages) for 90/95/99th-percentile writes
- Fig. 4 (P5): Same as Fig. 3 but % of total pages in volume
- Fig. 5 (P5): Zipf distribution — fraction of pages required decreases as total pages increase

**Dependencies:** Uses the problem framing from Section 2; its validated skew is the justification for Viyojit's design in Sections 4-5.

---

## Section 4: Design Considerations

**Purpose:** Define Viyojit's design goals and show how each goal constrains the design.

**Flow Chain:**
A. Goal: decouple battery from DRAM capacity by restricting battery use to a pre-defined backup energy budget → B. **Durability** (strict guarantee): battery energy ∝ data written out on power failure, so a dirty budget is computed from the battery budget; periodic dirty counting is insufficient (budget could be exceeded between checks) — Viyojit maintains a synchronous view of dirty state at all times via a running counter and page addresses → C. **Performability**: (1) throughput must not be bottlenecked by SSD bandwidth — write skew means only a small fraction is frequently dirtied; (2) NV-DRAM writes must never block on SSD writes — proactive copying keeps dirty count below budget, analogous to virtual memory swapping (but keeping the copy in DRAM for reads) → D. **Portability**: unmodified applications must see NV-DRAM as ordinary NVM; shared library with mmap-like API; battery reserved for hot pages while cold pages go to SSD, minimizing SSD write traffic.

**Figure placements:** None in this section.

**Dependencies:** Design goals directly operationalize the validated skew insight from Section 3; Section 5 implements these goals.

---

## Section 5: Implementation

**Purpose:** Describe Viyojit's three key components and an alternative hardware (MMU) design.

**Flow Chain:**
A. Dirty budget computation: peak component power × battery support time × conservative SSD write bandwidth → B. **Component 1 — dirty budget enforcement** (Fig. 6): (1) write-protect all NV-DRAM pages at startup → (2) write raises protection violation → (3) fault handler determines faulting page → (4) increment dirty count, add to dirty list → (5) compare to budget; if equal, select target (6), write-protect and flush to SSD (7), remove from list → (8) unprotect faulting page, retry write. Write-protecting the *target* before flushing prevents concurrent-update races causing data loss. Kernel module manipulates PTEs; TLB entries must be invalidated on protection changes → C. **Component 2 — target selection**: least-recently-updated (not LRU: reads don't matter since copies stay in DRAM); epoch-based dirty-bit check-and-clear via page table walks (1 ms epochs, 64-epoch history); TLB flushes required to read current dirty bits (stale bits can more than halve throughput at small budgets); safe to reset dirty bits because Viyojit keeps its own dirty list → D. **Component 3 — proactive copying**: threshold = budget − predicted pressure, where pressure is an exponentially decaying average (0.75 current epoch weight) of new-dirty-page counts; absorbs bursts without blocking, avoids excessive SSD wear → E. **MMU offload alternative**: MMU increments counter on first write, raises interrupt at budget/threshold, supports shadow dirty bit for safe recency tracking — eliminates trap overhead.

**Figure placements:**
- Fig. 6 (P7): Flowchart of dirty page tracking and dirty budget enforcement

**Dependencies:** Implements Section 4's three design goals; Section 6 evaluates this implementation.

---

## Section 6: Evaluation

**Purpose:** Show that battery capacity can be significantly reduced with comparable performance and acceptable SSD wear.

**Flow Chain:**
A. Setup: Azure VMs (140 GB DRAM, 20 cores, 280 GB SSD), Ubuntu 16.04, 60 GB emulated NV-DRAM; dirty budget used as proxy for battery capacity (proportional under fixed power/bandwidth); Redis (PMEM, persistent heap) as the NV-DRAM application; baseline = full-battery; YCSB A/B/C/D/F workloads, 10M ops, 17.5 GB initial heap; battery % = dirty budget / 17.5 GB (e.g., 2 GB = 11%) → B. Throughput results (Fig. 7): read-heavy (YCSB-B/C) lose only 7-8% at 11% battery; write-heavy (A/D/F) lose 25%/10%/17% at 11% — battery reduction to ~50%+ brings write-heavy within 10% of baseline → C. Latency results (Fig. 8): 99th-percentile always above baseline (write-fault traps, inherent to software implementation); average latencies approach baseline at sufficient budgets → D. Overhead analysis: traps, SSD throttling, TLB flushes (3.5 ms/full flush; disabling TLB flush more than halves throughput at 2-3 GB budgets) → E. SSD wear: average write rate ≤~200 MB/s even for worst case (YCSB-A, 11% battery) — easily sustained → F. Larger heap (52.5 GB, Fig. 10): overheads *decrease* at same battery fraction, confirming increasing skew with dataset size → G. Cloud implications: treat battery as a first-class resource; tenants buy battery by workload; memory-ballooning-like reallocation enables statistical multiplexing.

**Figure placements:**
- Fig. 7 (P9): Throughput (K-ops/s) vs dirty budget for YCSB-A/B/C/D/F + overhead summary
- Fig. 8 (P10): Average and 99th-%-ile latencies for update/read/insert/read-modify-write ops
- Fig. 9 (P11): Average write rate to SSD vs dirty budget
- Fig. 10 (P11): Throughput overhead comparison between 17.5 GB and 52.5 GB heaps

**Dependencies:** Validates the design (Section 5) against the goals (Section 4); uses the workload categories from Section 3's trace analysis; feeds the broader claims of Sections 8-9.

---

## Section 7: Related Work

**Purpose:** Position Viyojit among battery-backed DRAM, dirty-data-limiting, and memory management work.

**Flow Chain:**
A. Battery-backed DRAM lineage: batteries used for DRAM durability for a long time (Safe RAM, Rio Vista, RAMCloud, Conquest, NVDIMMs); commodity integration (No Compromises) faces the DRAM-Lithium gap that Viyojit bridges → B. Limiting dirty data: prior works (Dirty-block Index, Mostly-Clean DRAM cache) limit dirty data in *processor caches*; Viyojit is the first to limit dirty data in *main memory*; finer byte-level tracking possible via Mondrian Memory Protection; compression/deduplication could further cut SSD traffic → C. Memory management: existing managers keep only approximate dirty counts without synchronous visibility; Viyojit's mechanisms provide exact tracking; target-selection policies (LRU/ARC/LIRS/2Q/LRFU) are shared challenges — Viyojit uses LRU-like selection.

**Figure placements:** None in this section.

**Dependencies:** Positions Viyojit against the background established in Section 2.

---

## Section 8: Additional Benefits with Viyojit

**Purpose:** Describe two secondary benefits of decoupling battery from DRAM capacity.

**Flow Chain:**
A. **Increased availability**: flushing 4 TB to SSD at 4 GB/s takes ~17 min shutdown + ~17 min startup; bounding dirty pages bounds the flush time, drastically reducing shutdown/reboot times → B. **Handling battery cell failures**: batteries wear out and lose capacity; the dirty-budget infrastructure enables runtime tuning of the dirty budget to current battery capacity, letting a server degrade gracefully instead of stopping operation.

**Figure placements:** None in this section.

**Dependencies:** Direct consequences of the dirty-budget architecture built in Section 5; contribute to the Conclusion's claims.

---

## Section 9: Conclusion

**Purpose:** Summarize contributions and results, state the vision.

**Flow Chain:**
A. Viyojit significantly reduces battery for NV-DRAM by decoupling battery from DRAM capacity → B. Mechanism recap: exploits write skew, tracks all dirty pages, identifies least-recently-updated pages, proactively copies them to SSD, freeing battery capacity for hot pages → C. Evidence recap: traces show <15% of datasets updated over long durations; with ~11% battery, throughput drops 7% (read-heavy) to 25% (write-heavy) → D. Vision: enables servers to scale to terabytes of NV-DRAM.

**Figure placements:** None in this section.

**Dependencies:** Synthesizes Sections 3 (skew evidence), 5 (mechanism), and 6 (experiments).
