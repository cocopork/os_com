# HLS-L0: Core Points Decomposition — Viyojit

**Paper:** Viyojit: Decoupling Battery and DRAM Capacities for Battery-Backed DRAM
**Authors:** Rajat Kateja, Anirudh Badam, Sriram Govindan, Bikash Sharma, Greg Ganger
**Venue:** ISCA '17, Toronto, ON, Canada, June 24-28, 2017, 14 pages

---

## 1. Overview

The paper presents **Viyojit**, a system that decouples the required battery capacity from DRAM capacity for battery-backed DRAM (NV-DRAM). Modern servers can be provisioned with up to 4 TB of DRAM, but provisioning battery backup to write out such large memories is infeasible due to battery size, cost, and cooling. Viyojit exploits the skew in write working sets of applications: only "dirty" pages need to be flushed on power failure, and in real workloads only a small fraction of pages are frequently written. Viyojit bounds the number of dirty pages in NV-DRAM based on the provisioned battery capacity (a "dirty budget"), and proactively writes out infrequently written pages to an SSD. It exposes an mmap-like API, tracks dirty pages via page-table write protection and fault handling, and enforces the dirty budget strictly. Trace analysis of Microsoft data-center workloads shows battery is needed for less than 15% of NV-DRAM capacity in most cases; experiments with Redis under YCSB workloads show battery capacity can be reduced to 11% of original with only 7-25% performance overhead.

**Evidence:** Abstract (P1 L22–37): "We present Viyojit, a system that exploits the skew in write working sets of applications to provision substantially smaller batteries while still ensuring durability for the entire DRAM capacity... Viyojit reduces the required battery capacity to 11% of the original size, with a performance overhead of 7-25%."

---

## 2. Big Background

Non-volatile memory (NVM) can significantly improve the performance of data-intensive systems — used as cache in storage, file, and database servers it greatly reduces request response times, storage device traffic, I/O cost, and flash wear. The prevailing NVM approach in data centers is battery-backed DRAM (NV-DRAM): a server's DRAM is made effectively non-volatile by provisioning battery capacity sufficient to write out all DRAM contents to a Flash SSD after a power loss. This approach has been used in storage systems for years and is becoming common for general-purpose servers. Breakthrough NVM technologies like 3D XPoint are expected, but even then battery-backed DRAM remains important for hiding their latencies and wear concerns. NV-DRAM offers DRAM-latency performance without the endurance problems of emerging NVM technologies, and its cost has dropped as commodity server parts (DRAM + SSD + Li-ion battery) can be integrated at low added cost.

**Evidence:** Introduction (P1 L61–66): "Availability of non-volatile memory (NVM) enables significant performance improvements in data-intensive systems... some NVM is used in most data centers and its use is growing." Section 2.1 (P2 L184–186): "battery-backed DRAM (NV-DRAM) is a practical form of NVM available and in use today."

---

## 3. Small Background

Closest prior work and its gaps:

- **NV-DRAM DIMMs** (Agigaram, Netlist NVvault, SMART, Viking): DRAM chips + NAND + controller + battery/super-capacitor on one DIMM. Gap: non-commodity parts make cost ($/GB) quite high, and capacity is still battery-limited.
- **Commodity server-integrated NV-DRAM** (Dragojević et al., "No Compromises"): uses commodity DRAM DIMMs, SSDs, and batteries with custom firmware. Gap: faces the "uphill challenge of bridging the gap between DRAM and Lithium capacities inside servers" — battery must scale with DRAM.
- **Limiting dirty data in processor caches** (Dirty-block Index, Seshadri et al. 2014; Mostly-Clean DRAM cache, Sim et al. 2012): prior works limited dirty data in processor caches to improve cache performance. Gap: none applied this idea to main memory dirty data for battery provisioning — Viyojit is "the first work which proposes a mechanism for limiting dirty data in main memory" (P12 L1169–1170).
- **Memory managers** (Linux VMM): keep approximate counts of dirty data but have no synchronous visibility into pages being dirtied. Gap: Viyojit's fault-based tracking provides exact synchronous dirty state needed for a hard durability bound.

**Evidence:** Section 2.1 (P2 L190–202), Related Work (P12 L1147–1187).

---

## 4. Problems

1. **Battery scaling cannot keep pace with DRAM scaling**: Battery energy density has grown only ~3.3× in 25 years, while DRAM density grew by more than four orders of magnitude (50,000×). Backing up a 4 TB server requires ~300 KJ of battery energy (about 10× a smartphone battery volume), and with real-world factors (30% lower density for data-center material, 50% depth-of-discharge for 3–4 year lifetime, redundancy, peak-shaving, brownouts) a realistic 25× smartphone-battery volume is needed per server — "the real-estate equivalent of 10–15 smart phones". (P3 L241–283, Fig. 1)

2. **Battery real-estate and cost in data centers**: Batteries must be co-located with servers, enclosed and cooled for thermal and safety hazards; this becomes a major problem as size grows and a long-term sustainability issue. Battery cost per server may exceed $250, adding several million dollars of capital expenditure per data center, plus disposal and carbon footprint costs. (P1 L77–89, P3 L284–288)

3. **Battery capacity varies dynamically**: External power fluctuations, aging, temperature, humidity, and depth of discharge cause available battery capacity to change over time, requiring over-provisioning for peak and worst-case conditions — adding another multiplier to battery size. (P3 L250–261)

**Evidence:** Section 2.2 (P2–3 L219–291) "Battery Scaling Challenges" provides the full quantified problem statement.

---

## 5. Root Cause

The fundamental bottleneck is that **battery provisioning is coupled to total DRAM capacity, but only dirty data actually needs battery-powered flushing**. Current NV-DRAM designs provision battery for the worst case where the entire DRAM must be written out on power failure, making battery capacity proportional to DRAM capacity. Since battery energy density scales ~3×/25 years while DRAM scales ~50,000×/25 years, this coupling means NV-DRAM capacity is forever bounded by battery chemistry — a fundamental physical limitation. The constraint that must be relaxed is the assumption that the battery must cover the whole DRAM: because power-failure flushing only needs to cover *dirty* pages, the battery should be provisioned against the dirty working set, not the total capacity.

**Evidence:** Section 2.2 (P3 L219–241): "Current NV-DRAM designs expect DRAM and battery to scale proportionately. But, in reality, battery scaling poses lot of challenges... the battery scaling issue is known to be a fundamental limitation associated with the battery chemistry." Section 3 (P3 L296–301): "only 'dirty' pages—pages that are not already present on the backing device—need to be flushed from DRAM to the backing device upon a power outage."

---

## 6. Key Idea

Exploit **write access skew**: in real workloads, most data is written infrequently or not at all, so the NV-DRAM write working set is much smaller than total capacity. By bounding the number of dirty pages in NV-DRAM to a "dirty budget" derived from the provisioned battery capacity, and proactively writing out infrequently written pages to an SSD, a file/system can present the illusion of full-sized battery-backed DRAM at a fraction of the battery needs — decoupling battery capacity from DRAM capacity.

**Evidence:** Introduction (P1 L90–99): "The key insight is that skewed write patterns allow most pages to be kept in a clean state without excessive overhead. The NV-DRAM write working set is generally much smaller than the total NV-DRAM capacity. So, it is possible to decouple the amount of provisioned battery capacity from server DRAM capacity."

---

## 7. Design Points

1. **Dirty budget enforcement via page-table write protection** (durability): All NV-DRAM pages are write-protected at startup; the first write to a page traps to a fault handler that increments a running dirty-page count and adds the page to a dirty list. If the count equals the budget, a target page is write-protected, flushed to SSD, and removed from the dirty list before the faulting page is unprotected and the write retried. This gives a synchronous, exact view of dirty state at all times — periodic counting cannot guarantee durability because dirty pages could exceed the budget between checks. (P6 L537–569, P7 L648–709, Fig. 6)

2. **Least-recently-updated target selection**: Uses the x86-64 dirty bit with an epoch-based mechanism: every epoch boundary (1 ms), a page table walk checks and clears dirty bits, building a 64-epoch update history per page. Pages are sorted by update recency to select the least recently updated as flush targets. Unlike virtual memory LRU (which tracks reads+writes), Viyojit tracks only writes because it always keeps a copy of every page in NV-DRAM. TLB flushes are required to read current dirty bits (stale bits degrade throughput by >2× at small budgets, verified empirically). (P7 L711–755)

3. **Proactive copying with online threshold tuning** (performability): To prevent application writes from blocking on SSD writes when the dirty count hits the budget, Viyojit proactively flushes before reaching the budget. The threshold is set adaptively: the number of new dirty pages per epoch is fed into an exponentially decaying average (weight 0.75 current, 0.25 previous) to predict "dirty page pressure", and the flush threshold is set to budget − pressure, ensuring bursts can be absorbed. (P8 L756–786)

4. **Portability via mmap-like API**: Implemented as a 1500-line shared library exposing an mmap-like API (mmap/munmap functions), so NV-DRAM appears to applications exactly like any other NVM with no application modification. The design reserves the battery for the most frequently written pages while less frequently written pages are copied to SSD, minimizing SSD write traffic. (P6 L608–624, P8 L786–789)

5. **Alternative MMU offload (future)**: A hardware design where the MMU checks the dirty bit before setting it, increments a counter, raises an interrupt at the dirty budget/threshold, and supports a "shadow dirty bit" for safe recency tracking — eliminating the write-fault trap overhead that causes tail latency. (P8 L786–810)

**Evidence:** Section 4 (P5–6 L501–624) design goals and Section 5 (P6–8 L625–810) implementation details.

---

## +1. System & Experiment

**Implementation**: 1500 lines of C, Linux shared library manipulating x86-64 page tables (write protection bits, TLB management, dirty-bit tracking); kernel module for PTE manipulation; Redis modified to store all data and metadata persistently in NV-DRAM via Intel PMEM, with Linux persistent memory emulation. (P6 L625–626, P8 L786–789, P8 L844–847)

**Evaluation setup**: Microsoft Azure VMs — 140 GB DRAM, 20 cores, 280 GB SSD (625 K-IOPS max), Ubuntu 16.04 (kernel 4.4.0-45); 60 GB emulated NV-DRAM; baseline = battery sufficient for full 60 GB NV-DRAM; Viyojit = battery varied via dirty budget 1–19 GB (expressed as % of the 17.5 GB initial Redis heap, e.g., 2 GB = 11% battery). YCSB workloads A (50/50 update), B (95/5 read), C (read-only), D (read-latest + inserts), F (read-modify-write); 10M operations each, 3-run averages. (P8–9 L819–935)

**Key results**:
- At 11% battery (2 GB dirty budget): throughput overhead 7–8% for read-heavy workloads (YCSB-B: 8%, YCSB-C: 7%), 10–25% for write-heavy (YCSB-A: 25%, YCSB-D: 10%, YCSB-F: 17%). (P10 L986–1000, Fig. 7)
- 99th-percentile latencies always slightly above baseline due to write-fault traps (even at ≥100% battery); average latencies approach baseline at sufficient budgets. (P10 L1017–1033, Fig. 8)
- With larger heap (52.5 GB, 3× size), overheads *decrease* for the same battery fraction, confirming the hypothesis of increasing write skew with dataset size. (P11 L1121–1144, Fig. 10)
- Average SSD write rate at most ~200 MB/s (write-heavy YCSB-A at 11% battery) — easily sustained by modern SSDs, acceptable wear. (P11 L1103–1114, Fig. 9)
- Overhead sources: first-write traps, SSD-write throttling, TLB flushes for the LRU list (TLB flush ~3.5 ms, write-protect bit set/clear ~3 ms each on Nehalem i7). (P10–11 L1034–1065)

**Evidence:** Section 6 (P8–12 L811–1144) full evaluation.
