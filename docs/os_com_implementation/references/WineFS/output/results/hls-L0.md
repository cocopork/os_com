# HLS-L0 — WineFS 7+1 Core Points（反向 HLS 分解）

**Paper:** WineFS: a hugepage-aware file system for persistent memory that ages gracefully（SOSP 2021）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Rohan Kadekodi, Saurabh Kadekodi, Soujanya Ponnapalli, Harshad Shirwadkar, Gregory R. Ganger, Aasheesh Kolli, Vijay Chidambaram（UT Austin / CMU / Google / VMware Research）

> 本文件为描述性（非评价性）分解。每条要点：claim → evidence（引文/章节）→ `[MISSING]`。

---

## 1. Overview（一段话，≤5 句）

WineFS 是一个**大页感知（hugepage-aware）的 PM 文件系统**，解决既有 PM 文件系统在**老化（aging）**后内存映射性能显著下降的问题——根因是老化导致空闲空间碎片化，使文件无法再用 2MB 对齐大页映射而被迫退回 4KB 基页，造成 512× 更多 page fault 与 TLB miss（即使 60% 占用率带宽也降约 50%）。WineFS 通过一组以大页感知为首要设计关注的技术消除该效应：**对齐感知分配器**（大请求用 2MB 对齐 extent、小请求用 unaligned holes、释放时尝试合并）、**受控碎片化**的数据布局（元数据专用位置原地更新、空间回收）、用 **journaling 而非 log-structuring** 做崩溃一致性以保留布局、**per-CPU 元数据结构**（每个逻辑 CPU 独立 journal/inode table/对齐与非对齐池，经 VFS 共享锁协调）获得并发而不碎片化、以及对不同布局采用**混合数据原子性**（对齐 extent 用 data journaling、unaligned holes 用 CoW）；另以 fine-grained per-CPU undo journaling 与 DRAM 元数据索引保证 system call 路径性能。在 Intel Optane PM 上（用 Geriatrix 老化至 75% 占用）评估：LMDB 写吞吐比 NOVA 高 2×、比 ext4-DAX 高 70%，P-ART 读中位延迟比 NOVA 低 56%，system call 应用性能与最优 PM 文件系统持平。

---

## 2. Big Background（广义研究浪潮/趋势）

- **趋势 1：持久内存（PM）作为新存储级内存被广泛研究。** PM 提供非易失、低延迟、高带宽，通过 load/store 访问；研究者已开发大量新 PM 文件系统并展现优异性能。证据：§1（P1）"Persistent memory (PM) refers to storage-class memory that offers non-volatility, low latency, and high bandwidth. Researchers have developed new file systems to exploit unique characteristics of PM and shown excellent performance"。
- **趋势 2：PM 原生应用依赖内存映射直接操作 PM。** 应用（PmemKV、Redis-pmem、RocksDB-pmem、Memcached、Pelikan、Memhive-PostgreSQL、PMDK 结构库）倾向 mmap 文件并直接用 load/store 访问，以减少陷入内核与软件层开销（顺序写 1GB 文件 mmap 比系统调用快 2×）。证据：§2.1/§2.2（P3）"applications designed specifically for PM tend to use this method to access data"。
- **趋势 3：生产环境文件系统是"老化且高占用"的。** 企业努力让文件系统接近满占用（Google："we want to keep disks full and busy"），文件系统实例常使用数年；老化带来文件与空闲空间碎片化是公认问题。证据：§1/§2.3（P1/P3）"In reality, most file systems are aged, having undergone multiple allocations and de-allocations, and highly utilized"。

---

## 3. Small Background（直接延伸的具体前作）

- **PM 文件系统（直接对照）：** NOVA（log-structured、per-file log、高并发但碎片化空闲空间、GC）、Strata（跨介质、per-process log、数据拷贝开销）、PMFS（journaling、顺序扫描目录项与 inode free list）、SplitFS（用户态、依赖 ext4-DAX 的 JBD2）、ext4-DAX/xfs-DAX（成熟文件系统 + DAX，分配器重连续性而非对齐）。证据：§2.5/§2.6（P4-5）。
- **大页友好的既有尝试（本研究直接延伸）：** PMDK 建议用 ext4-DAX/xfs-DAX 配 2MB 块以保证大页友好，但代价是小于 2MB 文件的高空间放大；NOVA 尝试分配大页对齐的物理 extent，但要求请求恰好是 2MB 倍数，且其 log 结构设计碎片化空闲空间；有工作研究 PM 中页故障高成本并提议改动内存子系统。证据：§6（P13-14）"WineFS is the first PM file system that has hugepage-friendliness as a primary design concern and shows that hugepages can be achieved without high space amplification"。
- **文件系统老化研究（评估方法来源）：** Geriatrix（老化框架）、Agrawal profile（被广泛引用的老化画像）、Wang 等的 HPC 画像。证据：§5.1（P9）。
- **崩溃一致性测试与 POSIX 合规（验证方法来源）：** CrashMonkey + ACE（崩溃一致性测试）、Linux POSIX 文件系统测试套件。证据：§5.2（P10）。

---

## 4. Problems（论文解决的具体问题）

1. **既有 PM 文件系统在老化后内存映射性能大幅下降：** Figure 1 显示 ext4-DAX 与 NOVA 未老化时性能优异，老化后（即使仅 60% 满）带宽下降约 50%；而内存映射是"性能最关键"的 PM 使用方式。证据：§1（P2）"existing PM file systems provide much lower performance, when aged, for arguably the most performance-critical PM use case... even when just 60% full, bandwidth drops by ≈50%"。
2. **根因——老化后无法使用 2MB 大页映射文件：** 使用 4KB 基页导致 512× 更多 page fault 与 TLB miss；PM 上一次页故障代价（1–2µs）远高于 64B PM 读写（100–200ns）；即使页被预故障，TLB miss 仍需走 DRAM 页表并占用处理器缓存（Figure 4：中位延迟差 10×）。证据：§1/§2.2/§2.4（P2-4）"Using base pages results in 512× more page faults and TLB misses... even if all pages are pre-faulted, using hugepages to map files on PM improves performance"。
3. **老化使 2MB 对齐、连续、未碎片的 extent 消失：** Figure 3 显示随占用率上升 ext4-DAX 与 NOVA 都无法维持对齐 2MB extent，NOVA 在约 70% 占用时几乎没有 2MB extent 剩余；而既有文件系统即使有对齐 extent 可用也不总是使用（ext4-DAX 在 60% 占用时有 12K 对齐 extent 可用却只用了 3K，而工作负载需要 8K）。证据：§2.3/§2.5（P3-4）。
4. **既有替代方案均不令人满意：** (a) 用户态碎片整理——无文件系统支持则无法保证大分配用对齐 extent，后台运行消耗 PM 带宽且只对已整理的文件有效；(b) 全 2MB 分配（ext4 bigalloc）——空间浪费与内部碎片严重（多数用户文件小）；(c) 预故障所有页——对稀疏映射应用（如 LMDB）不可能，且即使预故障也无法消除 TLB miss（§2.4）。证据：§2.4/§2.5（P4）。

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

**根因：** 大页的获得条件是"文件必须落在 2MB 对齐的物理块上且未被碎片化"（任一字节偏移即迫使 OS 退回基页），而既有 PM 文件系统的**核心设计选择本身就在破坏这一条件**——log-structuring/CoW（NOVA/Strata）使元数据位置随更新频繁变动、per-file log 直接吃掉对齐 extent、GC 干扰前台；成熟文件系统（ext4-DAX/xfs-DAX）的分配器优化"连续性"而非"对齐"；这些系统都**没有把大页保留当作首要设计目标**，因此老化必然牺牲大页，而大页丢失直接转化为 page fault 与 TLB miss 的成倍开销。结论是：**必须以"大页感知"为贯穿设计重构文件系统，而非在既有系统上修补一两个组件**。证据：§2.6（P4-5）"we believe that it is a better approach to be proactive about conserving hugepages, rather than reactively defragmenting files... Designing a hugepage-aware PM file system requires revisiting all aspects of file system design from the lens of hugepage-awareness, rather than tweaking one or two aspects of an existing file system"。

---

## 6. Key Idea（1 句话）

**把"保留 2MB 对齐大页"升格为贯穿整个文件系统的首要设计约束——用对齐感知分配器（大请求吃对齐 extent、小请求吃 holes、释放时合并回对齐 extent）配合受控碎片化的数据布局（元数据专用位置原地更新）与 per-CPU 元数据结构（并发而不碎片化），并以 journaling 取代 log-structuring/CoW 来保住布局，从而在老化与高占用下仍几乎总能使用大页，且不牺牲 system call 路径性能。**

---

## 7. Design Points（2–5 个技术贡献）

1. **对齐感知分配器（alignment-aware allocator）：** 把整个分区切分为对齐的 2MB extent；大请求（=大页大小）用对齐 extent，小请求（<大页）用 unaligned holes（必要时拆分一个对齐 extent）；本地优先（同一逻辑 CPU 的池），池空则按请求类型跨 CPU 取（大请求选"最多空闲对齐 extent"的 CPU、小请求选"最多空闲非对齐 extent"的 CPU）；释放时插回原池并尝试与相邻空闲 extent 合并、可合并则升级为对齐 extent 并归入对齐池——整套策略以"保住对齐 extent"为优先。证据：§3.4（P6）"It always tries to satisfy the request locally... It chooses an aligned extent from the data pool of the logical CPU with the most free aligned extents to satisfy a large (hugepage-sized) allocation request"。
2. **受控碎片化的数据布局 + journaling（而非 log-structuring）：** 元数据结构分配专用位置、在这些位置内原地更新、空间在元数据结构间回收（而非 NOVA per-file log 那样吃掉对齐 extent）；崩溃一致性选 journaling（代价是元数据写两次），因为它**保留数据布局**，而 CoW/log-structuring 会把元数据写到分区各处、位置随更新变化——论文明确这是与 NOVA/Strata 的"根本不同决定"（"trading off an extra write for preserving the data layout is the right trade-off"）。证据：§3.4（P5-6）。
3. **per-CPU 元数据结构（并发而不碎片化）：** 每个逻辑 CPU 拥有自己的 journal、inode table、以及对齐池与非对齐池（在 DRAM 维护 free list）；并发单位是**逻辑 CPU 而非文件**，本地分配无需跨 CPU 通信；经 VFS 共享锁协调（namespace 共享、目录 inode 用 VFS 共享锁、文件修改操作由 WineFS 持锁、一个 inode 同时只被一个逻辑 CPU 锁，故一个文件同时只属于一个 per-CPU journal，不同文件可被不同 CPU 并发 journal）——得到与 NOVA per-file log 相当的可扩展性而无碎片化副作用。证据：§3.4（P5-6）。
4. **混合数据原子性（按布局选机制）：** 对齐 extent 用 **data journaling** 原子更新（保留布局 → 文件不会因原子更新而丢失大页）；unaligned holes 用 **copy-on-write** 更新（写到新的 unaligned hole，此时保留布局不重要）——在"保留布局值得多写一次"与"不值得"之间取得平衡。证据：§3.4（P6）"WineFS uses data journaling to update aligned extents, preserving their data layout. As a result, atomically updating a file will not cause it to lose its hugepages. WineFS uses copy-on-write to update unaligned extents"。
5. **system call 路径的两项适配（保证不牺牲）：** (a) **fine-grained per-CPU undo journaling**——每条 log entry 仅一个 cache line、元数据操作同步故立即可回收 journal 空间；选 undo 而非 redo 因为 undo 写事务延迟更高但提交后无延迟、可立即丢弃日志，**降低尾部延迟并提供更确定的性能**；(b) **DRAM 元数据索引**（红黑树遍历目录项、维护 inode free list）——对比 PMFS 顺序扫描目录项与 inode free list 造成的显著降速。证据：§3.5（P6-7）。

---

## +1 System & Experiment（如何实现与评估）

- **实现：** 基于 PMFS 代码库（6K LOC）在 Linux 5.1（内核 5.1）实现，总计约 10K LOC；新增：(a) PM 优化的 per-CPU journaling 1K、(b) 对齐感知分配器 + 页故障时大页处理 1K、(c) 辅助元数据索引 700、(d) NUMA 感知 300、(e) 崩溃恢复 1K、(f) 混合数据原子性 500。细节：两个池（对齐/非对齐，unmount 时写 PM、crash 后扫描 used inodes 重建）；对齐池用链表（头取尾插）、非对齐池用红黑树（按 block offset 键、first-fit、删除时尝试合并）；事务由 START/COMMIT/DATA 三类 64B entry 组成，配全局 transaction ID + per-CPU wraparound counter；每事务预留最多 10 条 entry（640B）；线程迁移后仍用原 per-CPU journal；恢复时按全局 transaction ID 顺序回滚"有 START 无 COMMIT"的事务；NUMA 感知基于"远程写比远程读更贵"（进程 home NUMA node、写路由本地、读不迁移进程、子进程继承）。证据：§3.6（P7-8）。
- **保证（§3.3）：** strict mode（默认）——所有数据与元数据操作原子且同步，write() 完成即数据持久（与 NOVA/SplitFS-strict/Strata 相同）；relaxed mode——元数据操作原子同步，数据操作不原子、崩溃时可能部分完成（与 ext4-DAX/xfs-DAX/PMFS 相同）；模式经挂载选项切换。证据：§3.3（P5）。
- **平台与老化设置：** 双 socket 28 核/112 线程 + 500GB Intel Optane DC PM，Fedora-30 + Linux 5.1，单 socket 且禁用 WineFS 的 NUMA 感知（因 NOVA/PMFS 无法多 NUMA 运行）；用 Geriatrix 老化、Agrawal profile（500GB 分区 165TB 写活动、56% 容量为大文件），利用率提升至 75%；PMFS 用 clean 设置作上界（其老化需数周）。证据：§5.1（P9）。
- **正确性：** 用改版 CrashMonkey + ACE 生成元数据修改负载并穷举系统调用内 in-flight 写的所有重排（在途写很少故可穷举），WineFS 全过；并检查多线程崩溃一致性（全局 namespace + VFS 锁保证任一文件在崩溃后最多只有一个 per-CPU journal 有 pending 更新）；Linux POSIX 测试套件全过；恢复时间：675GB 数据 / 3.5M 文件用时 7.8s（恢复时间取决于文件数而非数据量）。证据：§5.2（P10）。
- **关键结果（老化 75%）：** 内存映射（50GB 文件 memcpy）——顺序/随机写比 NOVA 高 2.6×、顺序读 2.3×、随机读 2.7×；WineFS 仅 3% 时间用于 page fault 而 NOVA 为 60%。system call——写比 NOVA 高最多 25%，整体与最优 PM 文件系统持平或更好。应用（mmap）：YCSB/RocksDB 比 ext4-DAX 与 NOVA 平均高 50%（page fault 少最多 56×）；LMDB 比 ext4-DAX 高 54%、NOVA 2×（page fault 少 200×/250×）；PMemKV 比 NOVA 高 20%、ext4-DAX 70%、xfs-DAX 45%；P-ART 中位延迟比 ext4-DAX 低 35%、NOVA 低 60%（LLC miss 少 400×、TLB miss 2×）。应用（system call）：PostgreSQL 比 NOVA 高 15%；WiredTiger FillRandom 比 NOVA 快 60%、ext4-DAX 20%；Filebench 与 NOVA-relaxed 均比 ext4-DAX 高最多 5×；可扩展性与 NOVA 并列最佳（16 线程后受 VFS 层限制而持平）；资源消耗——目录项 <64B/项、50 万个 4KB 文件填满 500GB 仅需 <10GB DRAM，后台线程通常不占用。证据：§5.3-5.7（P10-13）。

---

## 证据台账速查（本文件引用定位）

| 要点 | 主要证据位置 |
|---|---|
| Overview | Abstract（P1）+ §1（P1-2） |
| Big Background | §1/§2.1（P1/P3）+ §2.2（P3） |
| Small Background | §2.5/§2.6（P4-5）+ §6（P13-14） |
| Problems | §1（P2）+ §2.3/§2.4/§2.5（P3-4） |
| Root Cause | §2.6（P4-5） |
| Key Idea | §3/§3.1（P5） |
| Design Points | §3.4/§3.5（P5-7）+ §3.6（P7-8） |
| System & Experiment | §5（P9-13）+ Table 1-2 |
