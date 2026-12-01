# HLS-L0 — Boosting File Systems Elegantly: A Transparent NVM Write-ahead Log for Disk File Systems (NVLog)

**Venue:** 23rd USENIX Conference on File and Storage Technologies (FAST 2025), pp. 19–31
**Authors:** Guoyu Wang, Xilong Che, Haoyang Wei, Shuo Chen, Puyi He, Juncheng Hu（吉林大学）
**Source:** `research1/related_work/NVLog.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-14

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

NVLog 是一个面向**磁盘文件系统**的 NVM 写前日志（write-ahead log），目标是透明地把 NVM 的高性能接入传统存储栈，从而加速现有成熟磁盘文件系统（如 Ext-4、XFS）。它提供"按需、字节粒度"的同步吸收：**只**把同步写记录进 NVM 日志，其余正常读写仍走 DRAM page cache 快路径，且 NVM 空间仅被临时占用（可回收复用）。为此，NVLog 设计了高效的日志结构（superlog + 每 inode 日志、OOP/IP 条目）、处理 NVM 与磁盘异构设备间的崩溃一致性（write-back 记录维持全局时钟）、针对小写优化（active sync 动态切换 O_SYNC）、以及崩溃恢复与垃圾回收。实验显示 NVLog 最高可将磁盘文件系统加速 15.09×，并在多种场景下分别优于 NOVA 与 SPFS 最高达 3.72× 与 324.11×；相比此前方案更轻、更稳、性能更高，且不要求应用或底层文件系统改动、无数据迁移开销。

- 证据：Abstract (P2) "We propose NVLog, an NVM-based write-ahead log for disk file systems, designed to transparently harness the high performance of NVM within the legacy storage stack… Experimental results demonstrate that NVLog can accelerate disk file systems by up to 15.09x and outperform NOVA and SPFS in various scenarios by up to 3.72x and 324.11x, respectively."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **非易失内存（NVM）进入存储层级**：NVM（NVDIMM-P，如 Intel Optane；以及 NVDIMM-N、未来的 CXL 内存）兼具持久与字节可寻址特性，性能/容量/价格介于 DRAM 与 SSD 之间，被视为新的存储层级；但其与 DRAM、磁盘构成的异构系统给软件设计带来机会与挑战。
- 证据：§2.1 (P3) "NVM is a type of byte-addressable memory that can persist data… NVM offers intermediate performance, capacity, and price characteristics between DRAM and SSDs."

(2) **三类利用 NVM 的主流路径**：①直接暴露给用户空间（性能最高但需程序迁移）；②作为慢速第二层内存做冷数据缓存（利用价格/容量但不利用持久性）；③在内核集成 NVM 文件系统（与现有应用无缝衔接，是"最平衡"路径）。
- 证据：§2.1 (P3-4) "The most efficient method is to expose NVM directly to user-space programs… A simpler concept is to use NVM as a slow second-tier memory… A more balanced approach is to incorporate NVM file systems within the kernel."

(3) **磁盘文件系统的同步写瓶颈**：数据库等强一致负载中，同步写因"立即持久 + 慢磁盘 I/O"成为主要瓶颈；而 DRAM page cache 命中时性能恒优于 NVM（Figure 1）——这促使"用 NVM 透明加速现有磁盘文件系统"的研究方向。
- 证据：§2.3 (P4) "An approach is to use NVM to transparently accelerate the synchronous writes of existing disk file systems, which are inherently slow… they often become the main bottleneck of disk file systems"; §3 (P4) "operations performed on the DRAM page cache can always achieve higher performance than those on NVM."

---

## 3. Small Background（直接延伸的具体前作）

(1) **NVM 专用文件系统（NOVA、Ext-4-DAX 等）**：为 NVM 字节可寻址特性专门设计、性能高，但 NVM 容量远小于块存储限制了普及；且 Figure 1 显示因 NVM 速度低于 DRAM，NOVA 在不少场景反而不如带 DRAM page cache 的传统文件系统。
- 证据：§2.2 (P3) "the significantly lower capacity of NVM compared to block storage devices limits the widespread adoption of NVM-specialized file systems"; §2.2 (P4) "NOVA sometimes performs worse than traditional file systems with DRAM page cache due to the relatively lower speed of NVM."

(2) **跨介质文件系统（Strata、Ziggurat）**：在 DRAM/NVM/SSD/HDD 多层级上做整体设计，能平衡速度/容量/价格，但单体设计复杂、难以定制部署、验证修改成本高，且与在线系统现有文件系统不兼容、迁移成本高。
- 证据：§2.2 (P4) "the monolithic design of these systems makes them difficult to tailor and deploy… a significant amount of time may be required for verification and modification before they reach maturity."

(3) **磁盘文件系统加速器（SPFS、P2CACHE）**：在传统磁盘文件系统之上叠一层 NVM 加速同步写。SPFS 通过预测吸收同步写但引入二次索引开销、预测前仍慢、数据被吸收后读需走 NVM；P2CACHE 把 NVM 与 DRAM 缓存同级、连异步写也吸收以保证强一致，反而拖慢异步写，且作为实验系统缺少页状态管理/锁/回收等必需功能。
- 证据：§2.3 (P4-5) "SPFS introduces a second indexing overhead… before a successful prediction is made, the system still suffers from the low performance of synchronous I/O… P2CACHE absorbs not only synchronous but also normal write operations to its NVM layer to provide strong consistency… writing to NVM is still slower than writing to DRAM"; 另见 P5 对二者缺点的总结。

---

## 4. Problems（论文解决的具体问题）

(1) **磁盘文件系统同步写慢**：数据库等强一致负载的同步写因立即持久 + 慢磁盘 I/O 成为主要瓶颈；NVM 专用文件系统/加速器未能很好解决（或引入二次索引、或连异步写也吸收、或预测失败）。
- 证据：§2.3/§3 (P4) "synchronous writes… often become the main bottleneck of disk file systems… the main limitation of current disk file systems lies in sync writes and cache-missing operations."

(2) **NVM 文件系统/跨介质系统与现有栈不兼容、迁移成本高**：重新设计每层介质架构使其无法与在线系统现有文件系统兼容，用户迁移成本高。
- 证据：§1 (P2) "the redesigned architecture for each media tier renders them incompatible with current file systems used by online systems, leading to high data migration costs for potential users."

(3) **既有加速器（SPFS/P2CACHE）有副作用**：SPFS 双索引开销 + 数据被吸收后读走 NVM（降速）+ 预测失败仍慢；P2CACHE 连异步写也吸收（拖慢异步）+ 缺少页状态/锁/回收等生产必需功能；二者都把 NVM 放在次优位置。
- 证据：§2.3 (P5) "Overall, these overlay file systems fail to put NVM into the proper position of the memory hierarchy and do not fully exploit its advantages."

(4) **NVM 与磁盘异构设备间的一致性难**：不同设备的访问粒度、速度、时序不同，需在"只写必要字节到 NVM"的前提下保证崩溃一致（避免版本回滚/数据混乱）。
- 证据：§1 (P3) "ensuring consistency across heterogeneous devices can be challenging, especially when writes are performed on different devices with varying timing and granularity"; §4.5 (P9) 一致性挑战详述。

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

现有加速方案的共同症结在于**没能把 NVM 放在存储层级中的正确位置**：要么让 NVM 承担"读取/索引/全量持久"职责（SPFS/P2CACHE），要么干脆抛弃 DRAM page cache（NVM 专用文件系统），导致要么二次索引、要么异步写被拖慢、要么 NVM 速度低于 DRAM 反而降性能。论文的核心观察（Figure 1）：**性能退化只在"更快的存储层（DRAM cache）缺失"时发生**，而同步写与 cache-missing 正是这类路径。因此根本解法是：**保留高效 DRAM 快路径，只把"慢的 cache-missing 路径"（同步写）交给 NVM 吸收**——即 NVLog 只吸收同步写、其余保持 DRAM，并且通过严格定义"NVM 同步记录 vs 磁盘异步写回"的时序（write-back 记录维持全局时钟）来保证一致性。
- 证据：§3 (P5) "We believe that preserving an efficient, high-speed DRAM cache, while accelerating cache-missing paths—sync writes and cache-absent operations—with NVM, presents a promising approach"; §3 (P5) 两条 insight I1/I2 与四原则 P1–P4。

---

## 6. Key Idea（1 句话）

NVLog 只在 VFS page cache 侧旁挂一个 NVM 写前日志、**仅吸收同步写**（其余读写保留 DRAM 快路径），并用"磁盘写回即过期 NVM 记录"的全局时钟机制（write-back entries）在 NVM 与磁盘版本之间建立严格时序，从而以透明、轻量、零降级的方式加速磁盘文件系统。

- 证据：§1 (P3) "NVLog is implemented as a log lying aside current VFS page cache, rather than an overlay file system… records, and only records, synchronous writes into its NVM log structure, while preserving the DRAM cache"; §4.5 (P9) "we persist disk write-back events on NVM… to maintain a global clock."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — 日志结构与 OOP/IP 双条目**：superlog（根，首页固定在 NVM 物理 0 地址）+ 每 inode 日志（64B 条目、4KB 页、链表串联）。条目分两种：OOP（out-of-place，整页对齐数据存独立数据页，免拷贝旧数据）与 IP（in-place，非对齐小段按实际长度存条目内数据区，利用字节可寻址避免写放大）。免去运行时索引（I1），数据可回收（P4）。
- 证据：§4.1 (P6) "This log-based design offers two major benefits… eliminates the need for indexing, allowing for fast append-only writes… out-of-date data can be easily recycled"; §4.1.3 (P7) "For whole-page data, NVLog employs OOP entries… For smaller, unaligned write segments… NVLog uses IP entries… this method helps to avoid write amplification."

(2) **DP2 — 同步写事务化记录 + 主动同步（Active Sync）**：每个同步写视为一个事务（自增 tid），按页边界切分后用 OOP/IP 条目记录；事务完整性由 committed_log_tail 原子更新保证。Active Sync 依据"两次同步间写入字节数与脏页数之比"预测未来访问模式，动态为未标 O_SYNC 的文件应用/撤销 O_SYNC 标志，把小写 fsync 的整页写放大降到字节级。
- 证据：§4.3 (P8) "each sync write operation is regarded as a transaction in NVLog, and is assigned an auto-increment id"; §4.4 (P8-9) Algorithm 1（MARKSYNC/CLEARSYNC）"predict whether subsequent synchronous writes will be more efficient if performed on full pages or at the byte level… dynamically apply or withdraw the O_SYNC flag."

(3) **DP3 — NVM 与磁盘间的一致性（write-back 记录全局时钟）**：磁盘页面始终是 DRAM cache 页的检查点（正确），但磁盘可能持久旧版本。为重建最新版本，NVLog 在每次磁盘写回时往 inode 日志追加"write-back 记录"，把此前同一页面的 NVM 记录标记为过期；恢复时只重放未过期操作。这避免版本回滚与数据混乱（解决 P2），也是 NVLog 超越此前工作的关键。
- 证据：§4.5 (P9) "we persist disk write-back events on NVM… to maintain a global clock. Whenever a disk write-back occurs… a write-back entry is appended to the inode log, marking the previous writes on this page as expired. During recovery, only unexpired operations are replayed"; (P9) "this algorithm is a key factor in enabling NVLog's performance to outperform previous works."

(4) **DP4 — 崩溃恢复与垃圾回收**：恢复时多遍扫描每 inode 日志，用 last_write 字段把同一数据页偏移的条目串联并建立索引，从最新条目回溯重放到磁盘；未提交部分（committed_log_tail 之后）丢弃，保证跨页写 all-or-nothing。GC 内核线程后台无锁扫描回收过期的 log 页/数据页，NVM 占用受限（容量受限时回退到磁盘同步写并等待 GC）。
- 证据：§4.6 (P9) "the recovery process… traverses the entire inode log… the latest write entry for each data page is saved into an index… any uncommitted partial writes after this point will be dropped"; §4.7 (P10) "a garbage collector is provided as a kernel thread… A log entry becomes obsolete when it expires… does not require any locks."

(5) **DP5 — 透明接入内核栈（VFS + MM）**：NVLog 在 `vfs_fsync_range` 内吸收同步写（而非叠一层文件系统），不改变应用/文件系统 API 语义（P1/P2）；把同步磁盘写回转为周期性异步写回，并可聚合元数据更新、优化块分配；额外页标志跟踪"已被 NVLog 吸收"的脏页，避免重复记录。
- 证据：§4.2 (P7) "NVLog absorbs sync writes within vfs_fsync_range… does not alter the existing functions of the DRAM page cache… converts synchronous disk write-backs into asynchronous ones"; §5 (P10) 实现细节（VFS 0.3K / MM 6.2K / drivers 0.8K LOC）。

---

## +1 System & Experiment（如何实现与评估）

**实现规模与形态**：NVLog 在 Linux 内核 5.15 (LTS) 实现，约 7.3K 行内核代码 + 不超过 1K 行辅助工具；改动集中在 VFS（0.3K LOC）、内存管理 MM（6.2K LOC，主体工作）与驱动（0.8K LOC）。新增驱动模块初始化 DAX NVM 设备并配置 NVLog；提供用户态工具初始化/配置/监控。开源：`https://github.com/BugJLU/NVLog`。
- 证据：§5 (P10) "NVLog is implemented in the Linux kernel 5.15 (LTS) with 7.3K lines of kernel code and no more than 1K lines of code for auxiliary tools… The memory management system (MM) contains the majority of our work."

**评估设置**：Intel Xeon 5218R（20 核）、128GB DRAM、256GB Intel Optane PMEM（128GB×2 interleaved）、Samsung PM9A3 1.92TB NVMe SSD、Ubuntu 20.04；对比 NOVA（NVM 文件系统）与 SPFS（NVM 叠加加速器）；测试数据预载入 cache 以凸显常见场景优势；论文注明"只装两条 PMEM 模块导致 NVM 带宽受限，结果是加速下限"。
- 证据：§6 (P10) "equipped with Intel Xeon 5218R (20 cores), 128GB DRAM, 256GB Intel Optane PMEM… Samsung PM9A3 1.92TB NVMe SSD… our experiments roughly represent the lower bound of acceleration."

**关键结果**：
- 混合读写测试（4KB 随机，0–100% 同步比例）：非同步负载下最高比 NOVA/NVLog(AS)/SPFS 快 3.72×/2.93×/1.24×；部分同步下比磁盘 FS/NOVA/SPFS 快最高 4.44×/2.62×/324.11×（SPFS 97% 时间花在索引上）；NVLog 是唯一不拖慢传统磁盘 FS 的方案（Figure 6）。
- 纯同步不同 I/O 大小：对 Ext-4 最高 15.09×、XFS 13.54×；比"日志放 NVM"方法（+NVM-j）最高 7.73×；小写（4KB 以下）最高比 NOVA 快 4.13×（Figure 7）。
- Active Sync：比 vanilla 快最高 1.62×、比 NOVA 最高 3.22×；使 fsync 达到 O_SYNC 的 86.21%–94.17% 性能（Figure 8）。
- 可扩展性：1–16 线程 4KB 随机读写，Ext-4 基线比 NOVA/Ext-4/SPFS 最高 1.94×/3.11×/8.87×，XFS 基线 1.91×/2.93×/28.18×（Figure 9）。
- GC：80GB 同步写测试，NVM 占用不超 22GB 且最终趋近零，性能不受明显影响（Figure 10）。
- 宏基准：Filebench（fileserver 比 NOVA 3.55×、webserver 2.10×、varmail 比 Ext-4/SPFS 2.84×/2.65× 但比 NOVA 慢 25.98%）；RocksDB（fillseq 比 Ext-4 5.23×、readseq 与 Ext-4 相当且优于 NOVA、readrandomwriterandom 比 Ext-4/NOVA 1.38×/1.24×）；SQLite+YCSB（写负载比 Ext-4 最高 1.91×、比 NOVA 最高 1.33×）。
- 证据：§6.1–6.2 (P10-14) 各子节与 Figure 6–13、Table 1。

**局限/边界**：NVM 满时回退到磁盘同步写并等待 GC；对 16KB 大同步写不如 NOVA/SPFS（无法消除底层 FS 与 page cache 软件开销、需双写 DRAM+NVM）；varmail 中双写导致比 NOVA 慢；依赖 NVM 为同步写提供快速持久。
- 证据：§4.7 (P10) 容量回退；§6.1.2 (P11) 16KB 大写对比；§6.2.1 (P13) varmail 双写说明。

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P2) |
| Big Background | §2.1 (P3-4), §2.3 (P4) |
| Small Background | §2.2 (P3-4), §2.3 (P4-5) |
| Problems | §1 (P2-3), §2.3 (P4-5), §3 (P4) |
| Root Cause | §3 (P5), Figure 1 (P5) |
| Key Idea | §1 (P3), §4.5 (P9) |
| Design Points | §4.1–4.5 (P6-9), §4.6–4.7 (P9-10), §5 (P10) |
| System & Experiment | §5 (P10), §6 (P10-14), Figure 6–13, Table 1 |
