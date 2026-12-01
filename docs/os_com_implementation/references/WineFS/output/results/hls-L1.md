# HLS-L1 — WineFS Section Flow Chain Reconstruction

**Paper:** WineFS: a hugepage-aware file system for persistent memory that ages gracefully（SOSP 2021）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Rohan Kadekodi, Saurabh Kadekodi, Soujanya Ponnapalli, Harshad Shirwadkar, Gregory R. Ganger, Aasheesh Kolli, Vijay Chidambaram（UT Austin / CMU / Google / VMware Research）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P1–2）— 目的：用"老化"视角建立问题与四贡献

- **A** PM 是非易失低延迟高带宽的存储级内存，已有大量新 PM 文件系统性能优异——但都在**新建**文件系统上评估；现实中文件系统是老化且高占用的（Google："让磁盘保持满且繁忙"），故必须保证老化/高占用下性能。
- **B** 既有 PM 文件系统老化后性能大幅下降，且受损的是最关键的 PM 用法（mmap 文件直接操作 PM 数据）：Figure 1 显示 ext4-DAX/NOVA 老化后即使仅 60% 满带宽仍降约 50%。根源是文件能否用 2MB 大页映射——基页导致 512× 更多 page fault 与 TLB miss（PM 页故障 1–2µs vs 64B 读写 100–200ns），即使预故障也因 TLB miss 走 DRAM 页表并挤占缓存。
- **C** 大页需 2MB 对齐 extent，而老化使其碎片化；碎片整理对 PM 不现实（老化更快、后台争抢 PM 带宽）。提出 WineFS：整体设计避免引碎片算法 + 分配时主动考虑大页边界——对齐感知分配器（大请求吃对齐 extent、小请求吃 holes）+ journaling（非 log-structuring，保住布局）+ per-CPU journal（非 per-file log）并发；预告结果（LMDB 2×/70%、P-ART 延迟低 56%）与四贡献。
- **图表**：Figure 1（P1，老化对三个 PM 文件系统 mmap 写带宽的影响：un-aged vs aged）。
- **依赖**：→ §2（背景与动机）。

## §2 Background and Motivation（P2–4）— 目的：铺垫 PM/mmap 开销/老化/既有方案不足

- **§2.1 Persistent Memory（P2–3）**
  - **A** PM 字节可寻址、挂内存总线、load/store 访问；读延迟是 DRAM 的 2–3×、读带宽 1/3、写带宽约 0.17×；典型部署约 6TB/服务器。
  - **B** 传统应用经 POSIX 系统调用访问 PM，但陷入内核 + VFS 等软件层开销显著；更好的方式是 mmap 后直接 load/store——顺序写 1GB 文件 mmap 比系统调用快 2×（系统调用时应用在内核中多花 11× 时间）。
  - **C** mmap 是 PM 原生应用的首选访问方式。
- **§2.2 Performance Overhead of Memory-mapping（P3）**
  - **A** mmap 需建立页表项，开销取决于是否用大页——实验（mmap 并写 2MB 文件）显示：用大页大部分时间花在拷贝数据，不用大页则三分之二时间花在处理 page fault 与建页表（Figure 2），用大页使写文件快 2×。
  - **B** 获得大页的条件：页故障时底层文件必须在 2MB 对齐物理块上且未碎片化——**一个字节的偏移就迫使 OS 退回基页并承受高页故障代价**。
  - **C** 大页条件严苛，构成设计约束。
- **§2.3 Impact of Aging（P3）**
  - **A** 干净文件系统较易把文件放在 2MB 对齐未碎片区域，但随老化越来越难维持；文件系统实例常使用数年，老化带来文件与空闲空间碎片化是公认问题（Figure 3：用 Geriatrix 对 100GB 分区施加 40TB 文件创建/删除后，ext4-DAX 与 NOVA 都无法维持对齐 2MB extent；NOVA 在约 70% 占用时几乎为零）。
  - **B** 观察到空闲空间碎片化**不影响**经 POSIX 系统调用访问 PM 的应用（PM 对顺序与随机访问带宽相近）。
  - **C** 结论：mmap 应用性能最多比系统调用应用好 2×，但会因碎片化随老化显著劣化；系统调用应用性能恒定不随老化变化。
- **§2.4 Pre-faulting Pages（P4）**
  - **A** 能否在关键路径外预故障所有页？——不能：LMDB 等应用用稀疏映射按需分配，预故障会造成不可接受的空间开销。
  - **B** 即使全部预故障，大页仍因减少 TLB miss 带来收益——实验（mmap 大数组随机读，全预故障）显示中位延迟差 10×：用基页时数组元素因页表项被踢出处理器缓存（Figure 4）。
  - **C** 预故障不能替代大页。
- **§2.5 Hugepages without File System Support（P4）**
  - **A** 无文件系统支持时只能靠碎片整理（把 extent 重新对齐到 2MB 边界）——但无法保证大分配请求用对齐 extent；且观察到 ext4-DAX 与 NOVA 即使有对齐 extent 可用也不总是使用（Figure 1b：ext4-DAX 在 60% 占用时有 12K 对齐 extent，只用了 3K，而工作负载需 8K）。
  - **B** 全局碎片整理工具不以回收大页为目标、后台消耗 PM 带宽、只对已整理的文件有效且耗时。
  - **C** 全 2MB 分配（ext4 bigalloc）会带来显著空间浪费与内部碎片（多数用户文件小）——均非良策。
- **§2.6 The Need for a Hugepage-aware PM File System（P4–5）**
  - **A** 应**主动**保住大页而非**被动**整理文件；这需要文件系统支持守恒对齐 extent，而现有 PM 文件系统不以此为优化目标。
  - **B** Strata/NOVA 的 log 结构使 mmap 大页更难（NOVA 改造需非平凡改动且损性能：per-file journal 专用 PM 区增加 GC 负载与前台干扰；CoW 粒度改大页会造成写与空间放大）；ext4-DAX/xfs-DAX 分配器重连续性而非对齐，且为兼顾遗留与新型 PM 应用需改多个基础组件。
  - **C** 设计大页感知 PM 文件系统需从大页视角重审**所有**方面，而非修补一两个组件。
- **图表**：Figure 2（P3，mmap 开销：有大页 vs 无大页的时间分解）；Figure 3（P3，老化下空闲空间碎片化与可得大页数）；Figure 4（P4，TLB miss 开销：预故障数组随机读的延迟 CDF）。
- **依赖**：← §1；→ §3（设计）。

## §3 WineFS Goals, Overview & Guarantees（P4–5）— 目的：给出目标、双组设计选择概览与两种保证模式

- **§3.1 Goals（P4）**
  - **A** 目标：POSIX 兼容且不要求应用改动；为 mmap 文件尽量提供 2MB 对齐大页 extent；不牺牲 system call 应用性能；新文件系统上也不牺牲性能；尽可能保住大页；提供强保证（原子、同步操作）。
  - **B** 目标之间需权衡（保大页 vs 系统调用性能 vs 强保证）。
  - **C** 目标集定义了设计约束。
- **§3.2 Overview（P4–5）**
  - **A** 第一组选择（大页感知）：对齐感知分配器（大请求用对齐 extent、小请求用 unaligned holes）；受控碎片化的 PM 数据布局（元数据与 journal 原地更新）；journaling 做崩溃一致性（保住布局，代价是元数据写两次）；per-CPU 元数据结构（journal/inode table/对齐与非对齐池）而非 per-file log；以及按布局选择的混合数据原子性（对齐 extent 用 data journaling、holes 用 CoW）。
  - **B** 第二组选择（system call 性能，须与第一组"组合良好"）：细粒度 PM 优化 journaling；DRAM 元数据索引加速目录查找等操作。
  - **C** Figure 5：文件系统按逻辑 CPU 分区，每逻辑 CPU 有独立 journal/inode table/对齐与非对齐 free list；DRAM 索引用于元数据；VFS 共享锁协调多 journal。
- **§3.3 Guarantees（P5）**
  - **A** 两种模式（挂载选项切换，默认 strict）：strict——所有数据与元数据操作原子且同步，write() 完成即持久（与 NOVA/SplitFS-strict/Strata 同）；relaxed——元数据操作原子同步、数据操作不原子且崩溃时可能部分完成（与 ext4-DAX/xfs-DAX/PMFS 同）。
  - **B** 两种模式覆盖不同应用对一致性的需求。
  - **C** WineFS 提供与最优 PM 文件系统同级的保证。
- **图表**：Figure 5（P4-5，WineFS 架构：按逻辑 CPU 分区 + 对齐/非对齐池 + inode table + journal + DRAM 索引 + VFS 共享锁）。
- **依赖**：← §2；→ §4（大页感知细节）。

## §4 Hugepage Awareness（P5–6）— 目的：展开大页感知的五项核心设计

- **A** 数据布局（受控碎片化）：元数据结构分配专用位置并原地更新、空间在元数据结构间回收——避免 NOVA per-file log 那种"吃对齐 extent"的元数据碎片。
- **B** 并发（per-CPU 数据池与元数据结构）：并发单位是逻辑 CPU 而非文件；每逻辑 CPU 有 journal、inode table、对齐/非对齐池（DRAM 维护 free list）；常见情况下分配在本地完成、无需跨 CPU 通信——获得高并发且不引入碎片。协调：VFS 层提供 namespace 共享与目录 inode 共享锁，文件修改操作（write/fallocate）由 WineFS 持锁，一个 inode 同时只被一个逻辑 CPU 锁定 → 一个文件同时只属于一个 per-CPU journal，不同文件可被不同 CPU 并发 journal。
- **C** 崩溃一致性（journaling）：在 journaling 与 CoW/log-structuring 间权衡——journaling 元数据写两次但**保住数据布局**；CoW/log-structuring 只需单次写但会把元数据写到分区各处、位置随更新变化。WineFS 明确选择"用额外一次写换取布局保留"（"trading off an extra write for preserving the data layout is the right trade-off given how small metadata is"）。
- **D** 分配（对齐感知分配器）：分区切分为对齐大页大小 extent；请求被拆为"大页大小或更小"；大请求用对齐 extent、小请求用更小的非对齐 extent、必要时拆分一个对齐 extent；策略：优先本地数据池 → 本地满则跨 CPU 选（大请求选"最多空闲对齐 extent"的 CPU、小请求选"最多空闲非对齐 extent"的 CPU）；释放时插回原池并与相邻空闲 extent 合并，若可合并为对齐 extent 则归入对齐池。
- **E** 数据原子性（混合技术）：对齐 extent 用 data journaling（原子更新不丢大页）；非对齐 holes 用 CoW（写到分配器给的新 hole，此时保留布局不重要）——在"值得多写一次"与"不值得"之间取平衡。
- **图表**：Figure 5（P4-5，架构图含对齐/非对齐池、journal、inode table）。
- **依赖**：← §3；→ §5（system call 适配与实现）。

## §5 System-call Path & Implementation（P6–8）— 目的：保证系统调用性能并落地实现

- **§5.1 Ensuring Good Performance for POSIX System Calls（P6–7）**
  - **A** 细粒度 journaling：per-CPU、undo journal、每条 entry 仅一个 cache line；元数据操作同步故 entry 立即持久、空间可在操作完成后立即回收；选 undo 而非 redo——redo 写事务延迟低（写 journal 无需锁）但原地更新需全局/组锁、延迟高；undo 写事务需锁（原地更新数据）但**提交后无任何延迟且可立即丢弃日志**，故降低尾部延迟、性能更确定。
  - **B** DRAM 索引：用红黑树遍历目录项、维护 per-CPU inode free list（类似 NOVA）——对比 PMFS 顺序扫描目录项与 inode free list 导致显著降速。
  - **C** 这些技术与大页感知设计"组合良好"是关键挑战（若用 log-structuring 加速元数据更新则无法组合）。
- **§5.2 Implementation（P7–8）**
  - **A** 基于 PMFS 代码库（6K LOC）在 Linux 5.1 实现，总计约 10K LOC；新增 per-CPU journaling 1K、对齐感知分配器与大页处理 1K、辅助元数据索引 700、NUMA 感知 300、崩溃恢复 1K、混合数据原子性 500。
  - **B** 细节：两个池（对齐用链表头取尾插、非对齐用红黑树按 block offset 键 first-fit 且删除时尝试合并、可合并则升级对齐池）；池在 unmount 时写 PM、crash 后扫描 used inodes 重建；事务 = START/COMMIT/DATA 三类 64B entry + 全局 transaction ID + per-CPU wraparound counter；每事务预留最多 10 条 entry（640B）；线程迁移后事务仍用原 per-CPU journal；恢复按全局 transaction ID 顺序回滚"有 START 无 COMMIT"的事务；NUMA 感知基于"远程写比远程读更贵"（进程 home node 取最多空闲、写路由本地、读不迁移进程以免抖动、子进程继承 home node）。
  - **C** 另支持用扩展属性持久化"文件已用对齐 extent"的信息（便于 rsync/cp 跨分区/文件系统转移后仍分配对齐 extent），并支持目录级扩展属性继承。
- **图表**：无新图。
- **依赖**：← §4；→ §6（讨论与评估）。

## §6 Discussion & Evaluation（P8–13）— 目的：讨论设计取舍并全面验证

- **§6.1 Discussion（§4，P8–9）**
  - **A** "保留布局比省额外写更重要"；"主动优于被动"（碎片整理只有暂时效果、需高频运行、偷取设备带宽——实测碎片整理进行时前台 mmap 读降 25–40%）。
  - **B** 给既有文件系统加对大页友好的尝试：改 ext4-DAX 多块分配器 + 细粒度 journaling → 干净设置下可可靠获得大页，但**老化时分配器搜索对齐 extent 耗时而性能下降**；NOVA 的 log 结构需频繁昂贵 GC 才能保住连续性。
  - **C** 支持不同大页大小（可为每种大页尺寸加一个对齐感知分配器 + 一个 hole 填充分配器）；不同老化画像（除 Agrawal 外测 Wang HPC 画像：ext4-DAX 在 50% 占用时仅 28% 空闲空间对齐未碎片，而 WineFS >90%）。
- **§6.2 Evaluation（§5，P9–13）**
  - **A** 平台：双 socket 28 核/112 线程 + 500GB Intel Optane PM，Fedora-30 + Linux 5.1，单 socket 且禁用 WineFS NUMA 感知；老化用 Geriatrix + Agrawal profile（500GB 分区 165TB 写活动、56% 容量大文件），利用率提到 75%；PMFS 以 clean 作上界（老化需数周）。
  - **B** 正确性：改版 CrashMonkey + ACE 穷举系统调用内在途写重排（在途写少故可穷举）全过，并验证多线程崩溃一致性（全局 namespace + VFS 锁 ⇒ 崩溃后任一文件最多一个 per-CPU journal 有 pending 更新）；POSIX 测试套件全过；恢复 675GB/3.5M 文件用 7.8s（取决于文件数而非数据量）。
  - **C** 结果：mmap（50GB memcpy）——顺序/随机写比 NOVA 高 2.6×、顺序读 2.3×、随机读 2.7×（WineFS 页故障占 3% 时间 vs NOVA 60%）；system call 写比 NOVA 高最多 25%；应用（mmap）：YCSB/RocksDB 比 ext4-DAX 与 NOVA 平均高 50%（页故障少最多 56×）、LMDB 比 ext4-DAX 高 54%/NOVA 2×（页故障少 200×/250×）、PMemKV 比 NOVA 高 20%/ext4-DAX 70%/xfs-DAX 45%、P-ART 中位延迟比 ext4-DAX 低 35%/NOVA 低 60%（LLC miss 少 400×、TLB miss 2×）；应用（system call）：PostgreSQL 比 NOVA 高 15%、WiredTiger FillRandom 比 NOVA 快 60%/ext4-DAX 20%、Filebench 与 NOVA-relaxed 均比 ext4-DAX 高最多 5×；可扩展性与 NOVA 并列最佳（16 线程后受 VFS 瓶颈）；资源：目录项 <64B/项、50 万个 4KB 文件填满 500GB 需 <10GB DRAM、后台线程通常不占用。
- **图表**：Figure 6（P10，系统调用与 mmap 顺序/随机读写吞吐）；Figure 7（P11，老化文件系统上各应用性能）；Figure 8（P11，P-ART 查找延迟分布）；Figure 9（P12，clean 文件系统上系统调用应用性能）；Figure 10（P13，可扩展性微基准）；Table 1（P11，评估应用与负载）；Table 2（P12，各应用的 page fault 数）。
- **依赖**：← §5；→ §7（相关工作定位）。

## §7 Related Work（P13–14）— 目的：定位 WineFS 的独特位置

- **A** 大页友好性：既有工作研究 PM 文件系统中页故障高代价并**提议改动内存子系统**（WineFS 不需改内存子系统）；PMDK 建议用 ext4-DAX/xfs-DAX 配 2MB 块以保证大页友好，但代价是小于 2MB 文件的高空间放大；NOVA 尝试分配大页对齐物理 extent，但要求请求恰好是 2MB 倍数，且其 log 结构碎片化空闲空间、不设法防止。
  - 原文线索："Prior work studied the high cost of page faults in PM file systems and proposed changes to the memory sub-system; in contrast, WineFS does not require any changes to the memory subsystem."
- **B** 其他 PM 文件系统的空闲空间分配器忽略碎片化与物理对齐，导致大页减少。
- **C** 定位：WineFS 是**第一个把大页友好当作首要设计关注**且证明可在不引入高空间放大的前提下获得大页的 PM 文件系统。
- **图表**：无。
- **依赖**：← §6；→ 结束。

---

## 依赖图（dot）

```dot
digraph WineFS_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(老化问题+四贡献)"];
  s2 [label="§2 Background\n(PM/mmap/老化/既有方案)"];
  s3 [label="§3 Goals & Overview\n(双组选择+两模式保证)"];
  s4 [label="§4 Hugepage Awareness\n(布局/并发/日志/分配/原子性)"];
  s5 [label="§5 System-call Path\n& Implementation"];
  s6 [label="§6 Discussion\n& Evaluation"];
  s7 [label="§7 Related Work"];

  s1 -> s2 -> s3 -> s4 -> s5 -> s6 -> s7;
  s2 -> s3 [style="dotted", label="根因→设计约束"];
  s4 -> s5 [style="dotted", label="组合良好"];
  s6 -> s7 [style="dotted"];
}
```

---

## 图表索引（E0 提取，10 图 + 4 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | 老化对三个 PM 文件系统 mmap 写带宽的影响（un-aged vs aged） | P1 | `figures/fig-01.png` ✅ |
| Figure 2 | mmap 开销（有大页 vs 无大页的时间分解） | P3 | `figures/fig-02.png` ✅ |
| Figure 3 | 老化下空闲空间碎片化（各文件系统可得大页数） | P3 | `figures/fig-03.png` ✅ |
| Figure 4 | TLB miss 开销（预故障数组随机读延迟 CDF） | P4 | `figures/fig-04.png` ✅ |
| Figure 5 | WineFS 架构（按逻辑 CPU 分区 + 池 + journal + DRAM 索引） | P4-5 | `figures/fig-05.png` ✅ |
| Figure 6 | 系统调用与 mmap 的顺序/随机读写吞吐 | P10 | `figures/fig-06.png` ✅ |
| Figure 7 | 老化文件系统（75%）上各应用性能 | P11 | `figures/fig-07.png` ✅ |
| Figure 8 | P-ART 查找延迟分布 | P11 | `figures/fig-08.png` ✅ |
| Figure 9 | clean 文件系统上系统调用应用性能 | P12 | `figures/fig-09.png` ✅ |
| Figure 10 | 可扩展性微基准 | P13 | `figures/fig-10.png` ✅ |
| Table 1 | 评估应用与负载（mmap 与 system call 两组） | P11 | 文本内联 |
| Table 2 | 各应用在各文件系统上的 page fault 数 | P12 | 文本内联 |
| Table 3-4 | 其他（补充/附录） | 文本 | 文本内联 |

> 注：E0 提取 10 图（fig-01~fig-10），表格在文本内联（figures.md 列为 Table 1–4）。
