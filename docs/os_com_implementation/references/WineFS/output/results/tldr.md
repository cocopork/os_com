# WineFS: a hugepage-aware file system for persistent memory that ages gracefully — TL;DR

**Venue:** ACM SIGOPS 28th Symposium on Operating Systems Principles（SOSP '21）
**Authors:** Rohan Kadekodi, Saurabh Kadekodi, Soujanya Ponnapalli, Harshad Shirwadkar, Gregory R. Ganger, Aasheesh Kolli, Vijay Chidambaram（University of Texas at Austin / Carnegie Mellon University / Google / VMware Research）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

把"保留 2MB 对齐大页"升格为 PM 文件系统的首要设计约束——用对齐感知分配器（大请求吃对齐 extent、小请求吃 holes、释放时合并回对齐 extent）配合受控碎片化的数据布局、per-CPU 元数据结构与 journaling（取代 log-structuring/CoW 以保住布局），使文件系统在老化到 90% 占用时仍几乎总能使用大页，内存映射性能不随老化下降且不牺牲 system call 性能。

---

## Abstract 分解

(1) 现状与问题：现代 PM 文件系统在 benchmark 环境（文件系统刚创建且为空）下表现良好，但经过使用而老化后——这在实践中将是常态——其内存映射性能显著下降。
- 原文线索："Modern persistent-memory (PM) file systems perform well in benchmark settings, when the file system is freshly created and empty. But after being aged by usage, as will be the normal mode in practice, their memory-mapped performance degrades significantly."

(2) 根因：本文指出原因是这些文件系统在老化后无法使用 2MB 大页来映射文件，只能改用 4KB 页，从而承受大量额外的 page fault 与 TLB miss。
- 原文线索："This paper shows that the cause is their inability to use 2MB hugepages to map files when aged, having to use 4KB pages instead and suffering many extra page faults and TLB misses as a result."

(3) 主张：本文提出 WineFS，一个新的、大页感知的 PM 文件系统，基本消除了这一效应。
- 原文线索："We introduce WineFS, a novel hugepage-aware PM file system that largely eliminates this effect."

(4) 技术：WineFS 把一个新的对齐感知分配器，与"避免碎片的"一致性及并发方法结合起来，以保住使用大页的能力。
- 原文线索："WineFS combines a new alignment-aware allocator with fragmentation-avoiding approaches to consistency and concurrency to preserve the ability to use hugepages."

(5) 结果：实验显示 WineFS 能抵抗老化的影响，在老化与未老化设置下都优于最先进的 PM 文件系统；例如在老化设置下，LMDB 内存映射数据库在 WineFS 上的写吞吐是 NOVA 的 2 倍、比 ext4-DAX 高 70%；读取内存映射的持久基数树时，WineFS 的中位延迟比 NOVA 低 56%。
- 原文线索："Experiments show that WineFS resists the effects of aging and outperforms state-of-the-art PM file systems in both aged and un-aged settings. For example, in an aged setup, the LMDB memory-mapped database obtains 2× higher write throughput on WineFS compared to NOVA, and 70% higher throughput compared to ext4-DAX. When reading a memory-mapped persistent radix tree, WineFS results in 56% lower median latency than NOVA."

---

## Introduction 分解（为何需要 WineFS）

(1) 背景：PM 指提供非易失性、低延迟、高带宽的存储级内存；研究者已开发新文件系统以利用 PM 的独特特性并展现出优异性能；但与多数文件系统研究一样，它们的评估都在**新建**文件系统上进行。
- 原文线索："Persistent memory (PM) refers to storage-class memory that offers non-volatility, low latency, and high bandwidth. Researchers have developed new file systems to exploit unique characteristics of PM and shown excellent performance. Like most file system research, their evaluations benchmark on newly created file systems."

(2) 现实：实际上多数文件系统都是老化的——经历多次分配与释放、且高度利用；企业努力让文件系统接近满占用（例如 Google 表示"对于基于磁盘的存储，我们要让磁盘保持满且繁忙，以避免多余库存和浪费的磁盘 IO"）；因此确保 PM 文件系统在老化和高利用设置下有良好性能很重要。
- 原文线索："In reality, most file systems are aged, having undergone multiple allocations and de-allocations, and highly utilized. Companies try hard to keep file systems close to fully utilized (e.g., Google: 'For disk-based storage, we want to keep disks full and busy to avoid excess inventory and wasted disk IOPs'). Thus, it is important to ensure that PM file systems have good performance in the aged and utilized setting."

(3) 核心问题：既有 PM 文件系统在老化后性能显著下降，而受影响的恰是"性能最关键"的 PM 使用场景——内存映射文件并直接操作 PM 数据的 PM 原生应用；Figure 1 显示 ext4-DAX 与 NOVA 在未老化时能提供峰值带宽，老化后即便仅 60% 满带宽也下降约 50%。
- 原文线索："Unfortunately, existing PM file systems provide much lower performance, when aged, for arguably the most performance-critical PM use case: PM-native applications that memory-map files and directly manipulate PM data... even when just 60% full, bandwidth drops by ≈50%."

(4) 根因定位：追根到文件是用 4KB 基页还是 2MB 大页做内存映射——使用基页导致 512 倍的 page fault 与 TLB miss；在 PM 上，处理一次 page fault（1–2µs）远高于一次 64 字节 PM 读写（100-200ns），若 page fault 出现在关键路径上性能显著下降；即使页被预故障，TLB miss 也需遍历 DRAM 页表并把页表项缓存在处理器缓存中（从而挤占应用可用缓存）。
- 原文线索："Drilling down, we trace the difference to whether files are memory-mapped using 4KB base pages or 2MB hugepages. Using base pages results in 512× more page faults and TLB misses. With PM, the cost of handling a page fault (1–2µs) is significantly higher than the cost of a 64 byte PM read or write (100-200ns)... Even if the pages are pre-faulted, the TLB misses significantly reduce performance, since they require walking the DRAM page table and caching page table entries in processor caches (thus reducing cache space for applications)."

(5) 机制：只有当内存映射文件分配到 2MB 对齐的 PM extent 时才会使用大页；当既有 PM 文件系统老化后，文件布局与空闲空间趋于碎片化，阻碍大页使用；碎片整理工具是诱人选择但对 PM 不如对磁盘现实——PM 的吞吐意味着老化在 PM 上发生得快得多，且非空闲时碎片整理会与前台应用线程争抢 PM 带宽而造成显著性能下降。
- 原文线索："Hugepages are used whenever the memory-mapped files are allocated using aligned 2MB PM extents. When existing PM file systems are aged, file layouts and free space tend to be fragmented, preventing use of hugepages. Some sort of defragmentation tool is a tempting option, but is less realistic for PM file systems than disk-based systems—PM throughput means that aging will happen much more quickly in PM file systems, and non-idle-time de-fragmentation would cause significant performance degradation by competing for PM bandwidth with foreground application threads."

(6) 提议：本文提出 WineFS——一个为大页感知而设计的 PM 文件系统，确保即使文件系统老化且大部分已满，内存映射文件也几乎总能使用大页；这需要一个整体设计，既避免引发碎片的算法，又在分配时主动考虑大页边界；WineFS 贯穿端到端地设计以避免打断大页使用——从分配策略到崩溃一致性方案再到并发，许多相互关联的方面都影响其随老化继续使用大页的能力；WineFS 使用新的对齐感知分配器尽力保住 2MB 对齐的 2MB extent（大分配请求用对齐 extent，较小请求用"holes"），用 journaling（而非 system call 导向的 PM 文件系统中流行的 log-structuring）做崩溃一致性以避免数据重定位打断精心规划的布局，并用 per-CPU journal（而非 per-file log）实现并发。
- 原文线索："This paper presents WineFS, a novel hugepage-aware PM file system designed to ensure that hugepages can almost always be used for memory-mapped files, even when the FS is aged and mostly full. Doing so requires a holistic design that both avoids fragmentation-inducing algorithms and proactively considers hugepage boundaries during allocations... WineFS is designed, end-to-end, to avoid disruption of hugepage usage. Many inter-related aspects of a file system, from allocation policies to crash-consistency schemes to concurrency, affect its ability to keep using hugepages as it ages. WineFS uses a novel alignment-aware allocator that tries to preserve 2MB-aligned 2MB extents that can be mapped using hugepages. Large allocation requests are satisfied using aligned extents, while smaller allocations are satisfied using 'holes'. WineFS uses journaling for crash consistency, rather than the log-structuring popular in system-call-focused PM file systems, to avoid data re-locations that disrupt its carefully planned layouts."

(7) 结果与应用：在 Intel Optane DC PM 上用多种微基准、宏基准和应用评估（老化用 Geriatrix 创建）；对 RocksDB、LMDB、PmemKV 等通过内存映射文件访问 PM 的应用，WineFS 在老化设置下比 NOVA 高最多 2×、比 ext4-DAX 高最多 70%；对通过 POSIX 系统调用访问 PM 的应用（Filebench、PostgreSQL、WiredTiger），WineFS 性能大致与 NOVA 及 ext4-DAX 相当并提供相同保证，说明 WineFS 不必为内存映射性能牺牲系统调用性能；与 NOVA 类似，WineFS 随线程数良好扩展；在九个测试应用中，无论老化与否，WineFS 都稳定匹配或优于既有 PM 文件系统。
- 原文线索："For applications like RocksDB, LMDB, and PmemKV, that access PM via memory-mapped files, WineFS outperforms NOVA on an aged setup by up-to 2× and ext4-DAX by up-to 70%. For applications like Filebench, PostgreSQL, and WiredTiger, that access PM via POSIX system calls, WineFS roughly equals the performance of NOVA and ext4-DAX while providing the same guarantees, showing that WineFS does not have to trade system call performance for memory-map performance... Across nine tested applications, WineFS consistently matches or outperforms existing PM file systems, whether aged or not."

(8) 贡献：四项主要贡献——（1）证明既有 PM 文件系统在老化（非新格式化）时内存映射访问性能低得多；（2）揭示性能下降的根因是这些系统老化后无法保持大页使用；（3）提出对齐感知分配作为 PM 文件系统的关键技术，并用 WineFS 展示如何把它与避免碎片的一致性及并发机制结合；（4）用 Intel PM 实验证明：无论文件系统老化与否、也不牺牲系统调用应用性能，内存映射应用都能获得良好性能。
- 原文线索："• It demonstrates that existing PM file systems provide much lower performance for memory-mapped access when aged... • It exposes that the root cause of the performance degradation is the failure of these PM file systems to maintain use of hugepages when aged. • It introduces alignment-aware allocation as a key technique for PM file systems and shows, using WineFS, how it can be combined with fragmentation-avoiding consistency and concurrency mechanisms... • It demonstrates with experiments on Intel persistent memory that it is possible to obtain good performance for applications using memory-mapped files, whether the file system is aged or not, without sacrificing performance for applications using system calls."

---

## 结论性定位（与后文关系的预告，不展开）

核心是"以老化视角重构 PM 文件系统"：先讲清 PM/内存映射/大页/老化的背景与既有方案为何不足（§2），再给出 WineFS 的目标、保证、大页感知设计（对齐感知分配、受控碎片化布局、journaling、per-CPU 结构、混合数据原子性）与 system call 路径适配（细粒度 undo journaling、DRAM 索引）（§3），讨论（§4：保留布局 vs 省额外写、主动 vs 被动、给既有系统加对大页友好的尝试、不同大页大小与不同老化画像），评估（§5：正确性/读写吞吐/mmap 应用/系统调用应用/可扩展性/资源消耗），相关工作（§6）。正文将按背景与动机（§2）→ WineFS 设计（§3）→ 讨论（§4）→ 评估（§5）→ 相关工作（§6）组织。
