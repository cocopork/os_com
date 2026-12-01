# Rearchitecting Buffered I/O in the Era of High-Bandwidth SSDs（WSBuffer）— TL;DR

**Venue:** 学术论文（含 shepherd 与匿名审稿人致谢；作者单位为华中科技大学 HUST 与 University of Texas at Arlington）
**Authors:** Yekang Zhan, Tianze Wang, Zheng Peng, Haichuan Hu, Jiahao Wu, Xiangrui Yang, Qiang Cao（通讯作者）, Hong Jiang, Jie Yao
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

重新架构 buffered I/O 的写路径——用 scrap buffer 只缓冲小的/未对齐写（并异步消除 read-before-write 代价），把大而对齐的写直接发往 SSD 以主动利用其带宽，让 page cache 退化为纯只读页缓存以保留读优势，配合机会式两阶段回刷（OTflush）与并发页管理，使 buffered I/O 写吞吐/延迟相比 EXT4/F2FS/BTRFS/XFS 与最新优化 ScaleCache 提升最高 3.91×/82.80×，且内存与 CPU 消耗更低。

---

## Abstract 分解

(1) 现状与问题：基于页缓存的 buffered I/O 因用户友好与高性能被应用广泛使用数十年，但现有 buffered I/O 架构无法有效利用高带宽 SSD，原因有三：1) 昂贵的页缓存在写关键路径上被过度用于缓冲所有进入的写；2) 页管理的并发受限；3) 部分页写的 read-before-write 代价高。
- 原文线索："Buffered I/O via page cache has been prevalently used by applications for decades due to its user-friendliness and high performance. However, the existing buffered I/O architecture fails to effectively utilize high-bandwidth Solid-State Drives (SSDs) caused by 1) costly page caching overused for buffering all incoming writes in the critical path, 2) the limited concurrency of page management, and 3) the high read-before-write penalty for partial-page writes."

(2) 主张：本文重新架构 buffered I/O，提出写剪贴缓冲方案（WSBuffer），以移除上述 buffered I/O 在写上的枷锁、主动利用快速 SSD，同时保留 buffered I/O 在读上的全部优势。
- 原文线索："This paper rearchitects buffered I/O and proposes a write-scrap buffering approach (WSBuffer) to remove the aforementioned shackles of buffered I/O on writes to proactively exploit fast SSDs while retaining all the advantages of buffered I/O on reads."

(3) 技术一：WSBuffer 首先提出新的内存页缓冲结构 scrap buffer，用于高效缓冲"SSD-I/O 不友好"的写与昂贵部分页写。
- 原文线索："WSBuffer first presents a novel memory-page buffering structure, scrap buffer, to efficiently buffer SSD-I/O unfriendly writes and expensive partial-page writes."

(4) 技术二：WSBuffer 进一步提出缓冲区最小化数据访问机制——通过 scrap buffer 部分缓冲用户写的小而未对齐部分，同时把大而对齐的部分直接送往底层 SSD。
- 原文线索："WSBuffer further proposes a buffer-minimized data access mechanism to partially buffer small and unaligned parts of user writes via the scrap buffer while directly sending large and aligned parts to underlying SSDs."

(5) 技术三/四：最后设计机会式两阶段脏数据回刷机制与并发页管理机制，以实现流畅快速的脏数据回刷。
- 原文线索："Finally, WSBuffer devises an opportunistic two-stage dirty-data flushing mechanism and a concurrent page management mechanism to achieve fluent and fast dirty-data flushing."

(6) 结果：实验结果显示 WSBuffer 在吞吐与延迟上分别比 Linux 文件系统 EXT4、F2FS、BTRFS、XFS 以及最新 buffered I/O 优化 ScaleCache 高出最多 3.91× 与 82.80×。
- 原文线索："The experimental results show that WSBuffer outperforms Linux file systems of EXT4, F2FS, BTRFS and XFS, as well as the state-of-the-art buffered I/O optimization of ScaleCache by up to 3.91× and 82.80× in throughput and latency respectively."

---

## Introduction 分解（为何需要 WSBuffer）

(1) 背景：数十年来，经页缓存的 buffered I/O 模式一直是以用户友好且透明的方式弥合内存与存储设备性能差距的最流行方法，是多数应用的首选；其余性能主要来自内核页缓存——页缓存是现代存储栈不可或缺的组件，用于快速响应应用读写，同时把应用与慢几个数量级的存储 I/O 隔离开。
- 原文线索："For decades, the buffered mode of I/O operations via page cache has been the most popular approach to bridge the performance gap between main memory and storage devices in a user-friendly and transparent manner, making it the preferred choice for the majority of applications."

(2) 时代变化：随着 SSD（尤其 NVMe）快速发展，内存与存储的带宽差距正在收窄；在高带宽存储时代，direct I/O 因绕过页缓存、直接在用户缓冲与存储设备间传数据而日益受关注；但使用 direct I/O 必须遵守严格的数据对齐要求，使编程复杂化；且 SSD 访问延迟仍远高于内存，故 buffered I/O 在存储系统中仍保持强势的流行度。
- 原文线索："In the high-bandwidth storage era, direct I/O has been receiving increasing attention, because it bypasses page cache and transfers data between user buffers and storage devices directly. However, utilizing direct I/O necessitates adherence to its strict data alignment requirements for user requests, which complicates programming. Moreover, the access latency of SSDs is still far higher than that of memory. Therefore, the popularity of buffered I/O remains strong in storage systems."

(3) 核心发现：本文揭示 buffered I/O 的写（尤其密集型写）远未达到高带宽 SSD 的性能潜力，原因正是三点：1) 昂贵的页缓存在关键路径上被过度用于缓冲所有进入的写、2) 页管理操作并发受限造成内存低效、3) 部分页写的 read-before-write 代价高（§2.3）。且已有研究报告页缓存已成为运行于快 SSD 上数据密集型应用的性能瓶颈。
- 原文线索："However, this work reveals that buffered I/O writes, particularly intensive writes, fall far short of reaching the performance potentials offered by high-bandwidth SSDs due to 1) costly page caching overused for buffering all incoming writes, 2) limited concurrency of page management operations causing memory-inefficiency, and 3) high read-before-write penalty for partial-page writes... Prior studies have also reported that page cache becomes a performance bottleneck of data-intensive applications running on fast SSDs."

(4) 既有方案两侧各有短板：既有解法大致两条路线——优化页缓存，与部分/完全绕过页缓存。前者提升页缓存以增强 buffered I/O 性能，但把缓冲区放在写关键路径缓冲所有写的传统架构严重阻碍有效利用现代 SSD 高带宽；后者部分或完全放弃 buffered I/O 的优势来绕过页缓存，因而需要额外的程序修改与维护，尤其对遗留代码。
- 原文线索："Existing solutions approach the problem largely from two angles: optimizing page cache, and bypassing page cache partially or completely. The former improves page cache to enhance buffered I/O performance. However, the conventional buffered I/O architecture, which puts the buffer in the write critical path to buffer all writes, severely hinders the effective exploitation of the high bandwidth of modern SSDs. The latter partially or completely abandons the advantages of buffered I/O to bypass page cache, thus requiring additional program modifications and maintenance, especially for legacy codes."

(5) 提议（四项技术）：为突破高带宽 SSD 下 buffered I/O 的性能约束，本文提出通过引入写剪贴缓冲（WSBuffer）重新架构 buffered I/O。第一，提出新的写缓冲结构 scrap buffer，从页缓存接管写缓冲处理并实现高效部分页写（§3.2）。第二，提出缓冲区最小化数据访问机制（§3.3），通过 scrap buffer 部分缓冲用户写、直接把 SSD 友好的大且对齐的部分送往 SSD，以主动有效利用其高带宽并节省写用内存，同时保证 scrap buffer、页缓存与 SSD 之间的数据一致性。第三，设计机会式两阶段脏数据回刷机制（OTflush, §3.4）与并发页管理机制（§3.5），以实现流畅的脏数据回刷、在密集型写下最小化阻塞，并进一步利用 SSD 带宽。此外，WSBuffer 让页缓存专注于读方面的优势，从而保留 buffered I/O 的读效率；WSBuffer 节省的内存还可被页缓存用于进一步加速读。
- 原文线索："First, WSBuffer presents a novel write buffering structure, scrap buffer, to take over the write buffer handling from page cache and achieve efficient partial-page writes. Second, WSBuffer proposes a buffer-minimized data access mechanism to partially buffer user writes via the scrap buffer and directly send SSD-friendly large and aligned parts of writes to SSDs to proactively and effectively leverage their high bandwidth and save memory used for writes, while ensuring the data consistency between scrap buffer, page cache, and SSDs. Finally, WSBuffer devises an opportunistic two-stage dirty-data flushing mechanism (OTflush) and a concurrent page management mechanism to achieve fluent dirty-data flushing."

(6) 实现与结果：在 Linux 内核 6.8 上基于 XFS 实现 WSBuffer 并在多种负载下评估；结果显示相比代表性文件系统（EXT4/F2FS/BTRFS/XFS）与最新 buffered I/O 优化（ScaleCache），WSBuffer 在吞吐与延迟上分别获得最高 3.91× 与 82.80× 的提升。
- 原文线索："We implement the WSBuffer architecture based on XFS under Linux kernel 6.8, and evaluate it under a variety of workloads. The experimental results show that, compared to representative file systems (EXT4, F2FS, BTRFS and XFS) and the state-of-the-art buffered I/O optimization (ScaleCache), WSBuffer gains up to 3.91× and 82.80× improvements in throughput and latency respectively."

(7) 贡献：三贡献为——（1）实验分析 buffered I/O 在高带宽 SSD 上写性能差的根因；（2）提出 WSBuffer 架构与若干新颖赋能技术；（3）在 Linux 内核实现 WSBuffer 原型，并在多种负载与真实应用下与代表性文件系统及最新 buffered I/O 优化对比评估。
- 原文线索："• We experimentally analyze the root causes of poor write performance of buffered I/O on high-bandwidth SSDs. • We propose the WSBuffer architecture and present several novel enabling techniques to enhance buffered I/O. • We implement a WSBuffer prototype in Linux kernel and evaluate it against representative file systems and the state-of-the-art buffered I/O optimization under a variety of workloads and real-world applications."

---

## 结论性定位（与后文关系的预告，不展开）

核心是"高带宽 SSD 时代下 buffered I/O 写路径的重构"：先以实证建立三大挑战（§2：C1 过度页缓存、C2 页管理并发受限、C3 部分页写 read-before-write），再引出设计目标（G1 最小化缓冲用户写、G2 流畅脏数据回刷、G3 高效部分页写）与架构（§3：scrap buffer → buffer-minimized data access → OTflush 两阶段回刷 → 并发页管理 SXArray + per-page lock → 实现与 fsync 语义），评估（§4：微基准/宏基准/真实应用/CPU/内存/敏感性），相关工作（§5）与结论（§6）。正文将按背景与动机（§2）→ 设计与实现（§3）→ 评估（§4）→ 相关工作（§5）→ 结论（§6）组织。
