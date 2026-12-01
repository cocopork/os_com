# TLDR — Viyojit: Decoupling Battery and DRAM Capacities for Battery-Backed DRAM

**Authors:** Rajat Kateja, Anirudh Badam, Sriram Govindan, Bikash Sharma, Greg Ganger
**Venue:** ISCA '17, June 24-28, 2017, Toronto

## Overview
(1) Battery-backed DRAM (NV-DRAM) provides NVM performance today, but provisioning battery backup for large memories (up to 4 TB) is infeasible because battery size, hardware, and cooling costs grow with DRAM capacity.
(2) Viyojit decouples battery capacity from DRAM capacity by bounding the number of dirty pages in DRAM according to the provisioned battery's backup budget, and proactively writing out infrequently written pages to an SSD.
(3) Even for write-heavy workloads with less skew than real traces, Viyojit cuts required battery capacity to 11% of the original with only 7-25% performance overhead, enabling servers with terabytes of battery-backed DRAM.

## Big Background
(1) NVM significantly improves performance of data-intensive systems — as cache in storage, file, and database servers it reduces response times, device traffic, I/O cost, and flash wear — and its use in data centers is growing.
(2) The prevailing NVM approach is battery-backed DRAM, which delivers DRAM latency without the endurance problems of emerging NVM technologies like 3D XPoint.
(3) The inflection point: server DRAM capacity is scaling rapidly (4 TB/RU servers exist), while battery energy density has grown only ~3× in 25 years versus DRAM's >50,000× growth — making the battery the binding constraint.

## Small Background
(1) NV-DRAM DIMMs (DRAM + NAND + controller + battery) are non-commodity parts with high $/GB cost and remain battery-limited in capacity.
(2) Commodity server-integrated NV-DRAM (custom firmware on commodity boards) is cheap but still requires battery to scale with DRAM — the gap Viyojit bridges.
(3) Prior works limiting dirty data (Dirty-block Index, Mostly-Clean DRAM cache) targeted processor caches, not main memory; no prior mechanism bounded dirty data in main memory.

## Problems
(1) Batteries are co-located with servers and must be enclosed and cooled for thermal/safety reasons; their size is a major data center problem and a long-term sustainability issue.
(2) Battery capacity must be over-provisioned for worst cases (peak needs, redundancy, depth-of-discharge, aging), adding multipliers to an already unsustainable battery size.
(3) Batteries cost over $250 per server, adding millions of dollars in capital expenditure per data center, plus disposal and carbon costs.

## Root Cause
(1) Battery provisioning is coupled to total DRAM capacity because NV-DRAM systems assume the worst case where the entire DRAM must be flushed on power failure.
(2) Battery energy density scales ~3× per 25 years while DRAM scales >50,000× per 25 years — a fundamental battery chemistry limitation that would forever bound NV-DRAM capacity.
(3) The constraint to relax: only dirty pages need battery-powered flushing, so battery should be provisioned against the write working set, not the total capacity.

## Key Idea
(1) Write access patterns are skewed: only a small fraction of NV-DRAM pages are updated frequently, so the write working set is much smaller than total capacity.
(2) This differs from prior assumptions of worst-case full-capacity backup, which over-provisions batteries by an order of magnitude.
(3) Bounding dirty pages to the battery-derived budget and keeping infrequently written pages clean via proactive SSD writes preserves durability while cutting battery requirements dramatically.

## Design Points
(1) Strict dirty budget enforcement: write-protect all NV-DRAM pages; a fault handler on first write increments a dirty counter and tracks page addresses, enforcing the budget exactly (periodic counting can't guarantee durability between checks).
(2) Least-recently-updated target selection: epoch-based checking/clearing of x86-64 dirty bits builds a 64-epoch history; pages are sorted by write recency and the least recently updated are flushed to SSD.
(3) Proactive copying with adaptive threshold: an exponentially decaying average of per-epoch new-dirty-page counts predicts "dirty page pressure"; the flush threshold is budget minus pressure, absorbing write bursts without blocking.
(4) Portability: a 1500-line shared library exposing an mmap-like API, so unmodified applications see NV-DRAM as ordinary NVM; battery is reserved for frequently written pages, minimizing SSD write traffic.

## System & Experiment
(1) Implemented as a Linux shared library (1500 lines C) using software page-table management (write-protect bits, TLB, dirty bits) plus a kernel module; Redis modified with Intel PMEM to persist in NV-DRAM (60 GB emulated).
(2) Evaluated on Azure VMs (140 GB DRAM, 20 cores, 280 GB SSD) with YCSB workloads A/B/C/D/F (10M ops each) against a full-battery baseline, varying the dirty budget 1–19 GB.
(3) At 11% battery: throughput drops 7–8% for read-heavy workloads (YCSB-B/C) and 10–25% for write-heavy (YCSB-A: 25%); overheads shrink with larger heap sizes (52.5 GB) as write skew grows; SSD write rates ≤200 MB/s are easily sustained.
