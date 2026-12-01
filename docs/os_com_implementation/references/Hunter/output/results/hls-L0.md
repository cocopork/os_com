---
type: Research
title: "HUNTER: HLS L0 decomposition"
description: "HUNTER delays PM metadata persistence through decoupled DRAM/PM views and uses flush-on-fail hardware to recover strict integrity."
tags: [paper-extract, file-systems, persistent-memory, crash-consistency, flush-on-fail]
status: draft
level: L0
generated: { by: paper-extract, at: 2026-11-27 }
sources:
  - id: hunter-tcad24
    resource: /mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild/docs/os_com_implementation/references/Hunter.pdf
    title: "Delaying Crash Consistency for Building a High-Performance Persistent Memory File System"
    retrieved: 2026-11-27
---

# 1. Overview

HUNTER 是一个 Linux 内核中的 POSIX 兼容持久内存文件系统，其目标是将小粒度、随机的元数据持久化移出前台 I/O 路径。系统在 DRAM 中维护供前台访问的 latest view，在 PM 中维护掉电后可恢复的 consistent view，并通过资源分离管理消除两者在分配和回收上的空间与时间依赖。文件系统操作被封装为 per-file operation node，由后台 op-worker 周期性批量推进 consistent view；`fsync()` 可以主动同步两种视图。发生掉电时，flush-on-fail（FoF）硬件提供剩余供电窗口，HUNTER 并行持久化尚未处理的 operation node 与分配器状态，从而在延迟一致性的同时恢复严格数据完整性。  
**Evidence:** Abstract, p. 2620; §I, pp. 2620-2622; §III-A, pp. 2624-2625.

# 2. Big Background

持久内存通过内存总线暴露字节寻址、非易失性和接近 DRAM 的访问延迟，使文件系统能够使用处理器 load/store 直接访问存储。但 Optane PM 等设备在内存接口之后仍依赖较粗粒度的介质与内部缓冲，小而随机的写入会污染缓冲、放大 I/O，并暴露后端介质延迟。随着数据访问速度提高，文件系统的软件路径与一致性维护 I/O 由次要成本转变为主要瓶颈。  
**Evidence:** §I, pp. 2620-2622; §II-A, p. 2622.

# 3. Small Background

NOVA 通过 metadata-only logging 避免传统 journaling 的双写，但日志尾更新、顺序持久化和日志回收仍位于关键路径；SplitFS 和 HTMFS 分别通过校验和持久化、持久缓存或硬件事务减少 flush/fence。传统 soft updates 将依赖更新延迟到后台，SoupFS 又利用 PM 字节寻址把依赖跟踪简化为 latest/consistent dual views。然而 SoupFS 仍共享数据索引等资源，使后台持久化可能锁住前台访问；而已有延迟一致性方案的同步路径也可能重新成为瓶颈。  
**Evidence:** §I, pp. 2620-2622; §II-B, p. 2622; §II-E, pp. 2623-2624; §VI, p. 2632.

# 4. Problems

1. **严格一致性在 PM 上产生不匹配设备特性的元数据 I/O。** 属性、空间状态、日志和指针更新通常是小随机写；论文测得多种 PM 文件系统浪费 53%-97% 的原始写带宽，元数据更新可占操作时间的 21%-60%。  
   **Evidence:** §II-C, pp. 2622-2623; Figures 1-2.
2. **latest view 与 consistent view 的共享资源阻塞前台。** 空间上，DRAM 分配器可能依赖 PM 中的日志尾或索引；时间上，旧资源的回收尚未持久化时不能安全复用。  
   **Evidence:** §II-E, pp. 2623-2624.
3. **延迟持久化之后，显式同步可能吞噬异步化收益。** `fsync()` 或 FoF 故障窗口必须快速处理所有在途元数据，但传统逐结构、随机 PM 更新具有较低同步吞吐。  
   **Evidence:** §I, pp. 2621-2622; §II-E, p. 2624; Figure 10.
4. **掉电必须在有限能量窗口内收敛。** 后台尚未 checkpoint 的 operation node、时间戳和资源分配状态必须在 FoF 剩余供电时间内持久化。  
   **Evidence:** §II-D, p. 2623; §III-E-§III-F, pp. 2627-2628; Figure 5.

# 5. Root Cause

现有 PM 文件系统把“前台操作完成”与“对应元数据立即成为 PM 上的 consistent view”绑定在一起，因此每个请求都携带细粒度的持久化与顺序约束；而 PM 内存接口背后的介质和缓冲更适合聚合、局部性良好的写入。单纯把更新放到后台仍不够，因为 latest/consistent view 若共享分配器、索引或回收状态，后台工作仍会阻塞前台，最终把同步 I/O 和锁依赖重新带回关键路径。  
**Evidence:** §I, pp. 2620-2622; §II-A-§II-C, pp. 2622-2623; §II-E, pp. 2623-2624.

# 6. Key Idea

将前台可见状态与 PM 一致状态的资源管理彻底解耦，再利用后台批处理和 FoF 故障窗口推迟一致性点，使前台避免小随机元数据持久化而不放弃最终的严格完整性。  
**Evidence:** Abstract, p. 2620; §I, pp. 2621-2622; §III-A, pp. 2624-2625.

# 7. Design Points

1. **Resource separation management。** inode number、PM data log 和文件索引在 DRAM 中按核维护；资源分配由 latest view 立即执行，资源释放延迟到 consistent view 提交，以消除空间共享和未完成回收造成的时间依赖。  
   **Evidence:** §III-C, pp. 2625-2626.
2. **Per-file asynchronous operation engine。** create、write、delete 等操作生成 operation node 并进入 per-file queue；每个 op-worker 负责一组文件，避免全局哈希队列扫描和多个 worker 竞争同一文件队列。  
   **Evidence:** §III-A, p. 2624; §III-D, pp. 2626-2627; §III-H, pp. 2628-2629.
3. **FoF-aware checkpoint and failure flush。** HUNTER 根据数据写入速率、operation-node 刷写时间和 FoF 窗口推导 checkpoint 周期与批量上限；实现选择每 3 秒处理、单批最多约 `2^21` 个 node，并在故障通知后使用多个 flush worker 排空在途状态。  
   **Evidence:** §III-E-§III-F, p. 2627; Figure 5.
4. **Crash-consistent operation digestion。** 单 inode 更新通过校验和与一次 flush/fence 发布 FDS，多 inode 操作使用 per-core undo transaction；异常恢复撤销未提交事务、扫描 FDSA、重建文件映射并据 inode 权威信息回收陈旧资源。  
   **Evidence:** §III-F, pp. 2627-2628.
5. **Collaborated synchronization。** 前台把 `prev/next FDS` 等 latest-view 路由信息封装进 write operation node，后台据此维护 PM 中有序的单链表，避免双链表头与前驱指针的多次随机 PM 更新；顺序追加理想情况下只需一次 FDS 持久化。  
   **Evidence:** §III-G, p. 2628; Figure 4.

# 8. System & Experiment

1. **实现与平台。** HUNTER 基于 Linux 5.1.0 实现，测试机包含 16 核 Xeon Gold 5218、128 GiB DRAM 和 512 GiB Intel Optane DCPMM；论文同时评估单 PMM 与 interleaved 配置。  
   **Evidence:** §III-H, pp. 2628-2629; §IV-A, p. 2629.
2. **基线与工作负载。** 基线包括 PMFS、NOVA、SplitFS、EXT4-DAX、XFS-DAX、SoupFS 和 HUNTER-naive；使用 FIO、Filebench 和六组 FIU trace，区分不调用 `fsync()` 的 nonstrict 配置和每次隔一次 I/O 同步的 strict 配置，每项重复五次取平均值。  
   **Evidence:** §IV-A, pp. 2629-2630; Table I.
3. **吞吐。** 摘要报告相对现有 PM 文件系统提高 1.35-7.51 倍吞吐，严格工作负载下相对最快基线提高 72%-122%；正文报告 HUNTER 达到 PM 原始带宽的 93%（nonstrict）和 62%（strict）。  
   **Evidence:** Abstract, p. 2620; §I, p. 2622; §IV-B-§IV-D, pp. 2629-2631; Figures 6-9.
4. **同步与 FoF 收敛。** 协同同步在 64 GiB FIO 中相对 HUNTER-naive、HUNTER-orig 和 HUNTER-vheader 分别减少 89.4%、46.3% 和 40.6% 的元数据 I/O 开销；所有被测故障 flush 时间低于 500 ms，满足论文假设的 1 秒 FoF 窗口。  
   **Evidence:** §IV-E-§IV-F, pp. 2631-2632; Figures 10-12.
5. **恢复。** 正常恢复受益于轻量分配器，但故障恢复需要扫描整个 FDSA 和重建链表，因此慢于 NOVA；NOVA 在 64 GiB FIO 上则受 ring buffer 限制，恢复约需 90 秒。  
   **Evidence:** §IV-G, p. 2632; Table II.
