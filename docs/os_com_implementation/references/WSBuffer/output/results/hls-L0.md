# HLS-L0 — WSBuffer 7+1 Core Points（反向 HLS 分解）

**Paper:** Rearchitecting Buffered I/O in the Era of High-Bandwidth SSDs（WSBuffer）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Yekang Zhan, Tianze Wang, Zheng Peng, Haichuan Hu, Jiahao Wu, Xiangrui Yang, Qiang Cao, Hong Jiang, Jie Yao（华中科技大学 HUST / University of Texas at Arlington）

> 本文件为描述性（非评价性）分解。每条要点：claim → evidence（引文/章节）→ `[MISSING]`。

---

## 1. Overview（一段话，≤5 句）

WSBuffer 重新架构 buffered I/O 的写路径，提出**写剪贴缓冲（write-scrap buffering）**：把大部分缓冲移出写关键路径，主动利用高带宽 SSD 同时保留 buffered I/O 在**读**上的全部优势。它包含四项技术：**(1) scrap buffer**——新的内存页结构（128B header + 256KB data-zone、批量 32 页分配、merge-friendly 写入）高效缓冲小写与部分页写；**(2) buffer-minimized data access**——只把小的/未对齐部分交给 scrap buffer，大而对齐的部分直接发往 SSD（256KB 对齐粒度，抗碎片）；**(3) OTflush**——机会式两阶段脏数据回刷（Stage-1 从 SSD 读填页、Stage-2 满页写回，带 per-SSD 忙闲感知）；**(4) 并发页管理**——SXArray + per-scrap-page lock，让页缓存只管理只读干净页。在 Linux 6.8 + XFS 上实现（~4500 LoC），相比 EXT4/F2FS/BTRFS/XFS 与最新 buffered I/O 优化 ScaleCache，吞吐最高 **3.91×**、延迟最高 **82.80×** 提升，同时内存与 CPU 消耗更低。

---

## 2. Big Background（广义研究浪潮/趋势）

- **趋势 1：SSD 带宽指数增长、内存-存储带宽差距收窄。** NVMe SSD 带宽随多通道/芯片/Die 并行持续扩展（PCIe3.0 的 <3GB/s → PCIe5.0 的 >10GB/s），未来 PCIe6.0 将再翻倍；内存与快速 SSD 的带宽差已收窄至一个数量级内（对比 SATA SSD/HDD 时代的 2-3 个数量级）。证据：§2.1（P2）"the write bandwidth of SSDs has increased from less than 3GB/s to over 10GB/s... the bandwidth gap between memory and fast SSD has gradually narrowed to within one order of magnitude"。
- **趋势 2：direct I/O 因高带宽存储而受关注（含大规模部署）。** 为利用高带宽，一些定制系统采用 direct I/O 绕过页缓存；例如 DeepSeek 的 fire-flyer 文件系统（3FS）实例含 180 个存储节点、每节点 16 块 NVMe SSD，通过 direct I/O 达 6.6TB/s 聚合吞吐。证据：§1/§2.2（P1/P2）"DeepSeek's fire-flyer file system (3FS) instance includes 180 storage nodes, each equipped with 16 NVMe SSDs, achieving 6.6TB/s aggregate throughput via direct I/O"。
- **趋势 3：page cache 在现代快存储上成为性能瓶颈（已被多项研究报告）。** 但 buffered I/O 因用户友好（无需对齐约束）与读性能优势仍是主流；Linux folio 模块等长期优化（批量页分配，对读友好）已集成。证据：§1/§2.3.1（P1/P3）"prior studies have also reported that page cache becomes a performance bottleneck of data-intensive applications running on fast SSDs"；§2.2"the folio module of Linux kernel improves page management efficiency, e.g., supporting batch page allocation, which is particularly friendly to reads"。

---

## 3. Small Background（直接延伸的具体前作）

- **优化 page cache 路线（直接对照）：** ScaleCache [45]（ccXArray 并发数据结构，提升页索引/更新/回刷并行）、StreamCache [38]（提升高强度文件扫描的页管理效率与并发）、Uncached buffered I/O [5]（访问完成后立即回收触碰范围的内存页）。这些有效增强页缓存，但因内存-存储带宽差收窄而潜力有限；更关键的是**全缓冲架构仍在写关键路径上过度使用页缓存**。证据：§2.4（P4）"these efforts effectively enhance the performance of page cache but with a limited potential due to the narrowing bandwidth gap... the existing full buffering architecture of buffered I/O overuses page cache on the write critical path, which causes the high bandwidth of modern SSDs to be underutilized"。
- **部分/完全绕过 page cache 路线（对照）：** BeeGFS [7]（固定阈值切换 buffered/direct）、Lustre AutoIO [46]（按 I/O 大小/锁争用/内存约束动态切换）、UserspaceOrchFS [73]（用 NVM 处理未对齐写、SSD 页对齐写走 direct I/O）、用户态 I/O 引擎（SPDK [71] 等完全绕过内核）。代价是需改程序 + 维护成本，牺牲适用性与可移植性（buffered I/O 已被大量应用与遗留代码使用）。证据：§2.4（P4）。
- **存储 I/O 栈优化 / 主动利用 SSD 性能（相关）：** Falcon [31]（块层 per-drive I/O 并行）、AIOS [35]（异步 I/O 栈）、λ-IO [70]（统一 I/O 栈）、OPIMQ [28]（保序多队列 I/O 栈）、Barrier-Enabled IO [65]；NHC [67]（把过量负载重定向到下层存储）、OrchFS [73]、SPDK [71]、GPU-centric 存储方案 [43,48,49]。证据：§5（P13）。
- **SSD 缓存系统（相关）：** AFCM [11]（NVM 加速同步操作）、P2Cache [40]（NVM 缓存所有写请求）、分层文件系统 [32,47,66,76]、CSAL [77]（高性能 SSD 作 QLC SSD 的写缓冲）。证据：§5（P13）"WSBuffer focuses on buffered I/O while its insights can be applied to these systems based on a hierarchical architecture"。

---

## 4. Problems（论文解决的具体问题）

1. **C1——昂贵的页缓存在写关键路径被过度使用以缓冲所有写入：** buffered I/O 的全缓冲设计把 page cache 放在写关键路径上缓冲所有进入的写，使现代 SSD 的高带宽无法被有效利用——即便理想条件下（无限内存、关闭后台回刷），direct I/O 带宽仍比 buffered I/O 高 1.10×-4.46×。证据：§2.3.1（P2-3）、Figure 1"the bandwidth advantage of the memory over SSDs is insufficient to offset, much less overshadow, the cost of page cache management... overused page cache becomes the write bottleneck of buffered I/O on high-bandwidth SSDs"。
2. **C2——页管理并发受限导致内存低效：** 页缓存的 XArray 用不可扩展自旋锁 `xa_lock`，且每个树节点维护 tag 字段标记脏页/flushing 页——每次页状态更新都需获取锁（dirty→writeback→clean 多次获取），加剧锁争用；简单增加 flusher 数量无法解决（根因是锁机制阻碍页级并发更新）。结果是高强度写下频繁页替换、写吞吐高度依赖内存供给（70% 供给比 100% 低最多 54.0%）。证据：§2.3.2（P3）、Figure 2"the non-scalable spinlock of XArray (i.e., xa_lock) limits the concurrency of tree updates... the root cause of this issue lies in the non-scalable lock mechanism, which hinders page-level concurrent updates"。
3. **C3——部分页写的高 read-before-write 代价：** 对页缓存 miss 的部分页写，页缓存先触发 page fault 执行慢速 SSD 读填页（read-before-write）再更新；部分页写延迟是 full-page 写的 1.51×-84.37×（额外代价几乎完全归于慢速 SSD 读，即使大写也如此，因 SSD 小访问延迟高、无法受益于内部并行）。证据：§2.3.3（P3）、Figure 3"the latency of the partial-page writes is 1.51×-84.37× that of the corresponding full-page writes... it is almost entirely attributed to the slow SSD-reads"。
4. **现有方案均不彻底：** 优化 page cache 潜力有限（带宽差收窄）且未解决全缓冲架构在写关键路径的问题；绕过 page cache（hybrid/direct/用户态引擎）需改程序与维护、牺牲适用性与可移植性，且 direct I/O 有严格对齐约束。证据：§2.4（P4）。

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

**根因：** buffered I/O 的**全缓冲架构**——把 page cache 放在写关键路径上缓冲所有进入的写，并让同一 XArray（含不可扩展 `xa_lock` 与页状态 tag 维护）统一管理干净页/脏页/flushing 页——在高带宽 SSD 时代导致三重叠加的低效：(a) 每个写都要承担页缓存管理成本（分配/查找/状态维护/LRU），而内存对 SSD 的带宽优势已不足以抵消该成本；(b) 页状态更新需多次获取同一不可扩展锁，阻碍页级并发，使写吞吐依赖大量内存；(c) 任何未命中的部分页写都必须先慢速读 SSD 填页。证据：§2.4（P4）"buffered I/O's write process cannot effectively exploit the performance potentials of high-bandwidth SSDs due to page caching with three main challenges: C1 costly page caching overused for buffering all incoming writes, C2 limited concurrency of page management causing memory-inefficiency, and C3 high read-before-write penalty for partial-page writes"。

---

## 6. Key Idea（1 句话）

**把 buffering 移出写关键路径——用新的 scrap buffer 只缓冲"SSD 不友好"的小写与部分页写（并异步完成 read-before-write），把大而对齐的写直接发往 SSD 以主动利用其带宽，同时让 page cache 退化为纯只读干净页缓存以保留读优势，并用机会式两阶段回刷（OTflush）与并发页管理（SXArray + per-page lock）保证流畅回刷。**

---

## 7. Design Points（2–5 个技术贡献）

1. **scrap buffer（scrap-page 结构 + merge-friendly 写入）：** 从 page cache 接管写缓冲；scrap-page = 128B header（4B counter 有效字节数、1B number 段数、2B SSD-id、1B tag 回刷状态、158B index entries 各记 offset+size）+ data-zone（默认 256KB = 2×128KB，为通道数×SSD 页大小的整数倍以最大化 SSD 内部并行）；每次分配 32 个 scrap-page 且 header 与 data-zone 分离布局（4KB header area + 8MB data-zone area）以避免碎片与跨页访问；写入按 offset 切分并**合并地址重叠的 data-segment**（例：offset=131KB/size=276KB 跨两页并合并），页状态变更时更新 tag 并通知 OTflush。证据：§3.2（P5-6）、Figure 5。
2. **buffer-minimized data access（Algorithm 1）：** 写机制——小于阈值（默认 1MB）的写全部由 scrap buffer 缓冲；大写切分为"部分 scrap-page 部分"（走 scrap buffer）与"大且对齐部分"（直接发 SSD），对齐粒度为 scrap-page data-zone 大小（256KB）而非内存页大小（4KB），以实现抗文件碎片 + OTflush 友好（每个 scrap-page 对应 SSD 上一段连续地址）；读机制——先查 scrap buffer（数据总是最新），剩余部分经 page cache/SSD；一致性——scrap-pages 持脏数据、memory-pages 始终干净只用于读缓存，从而简化一致性；obsolete 页后台回收。证据：§3.3（P6-7）、Figure 6。
3. **OTflush（机会式两阶段脏数据回刷）：** SSD 忙闲感知（每 SSD 维护 Bcount 字节计数，submit_bio 增、bi_end_io 减，默认阈值 4MB 判忙）；Stage-1 用专用环队列 Queue-1 异步从 SSD 读填未满 scrap-page（跳过已满页、SSD 忙则回队尾延后）；Stage-2 用 Queue-2 把满页写回（跳过失效页、SSD-id=0 时延迟分配选"最不忙 SSD"）；回刷完成即回收页；可通过拆分队列 + 每子队列一线程实现并发回刷。证据：§3.4（P7-8）、Algorithm 2。
4. **并发页管理（SXArray + per-scrap-page lock）：** 读路径的 memory-pages 用原 XArray（因只读，无需维护页状态，只需管理页替换，页故障引起的树更新只阻碍本线程）；写路径的 scrap-pages 用 SXArray（插入正常；删除只把索引项置 NULL 并引入**索引项级轻量锁**而非 xa_lock，树结构更新延迟到机会式时机如文件负载轻或关闭）；per-scrap-page 细粒度锁让多个 scrap-page 并发写与 OTflush（Stage-1 与页更新只需 per-page 锁、Stage-2 回刷后仅需对应索引项锁）。证据：§3.5（P8）、Figure 7。
5. **（系统集成与适配）Linux 6.8 + XFS 原型 + fsync 语义：** ~4500 LoC，作为内核文件系统模块编译；scrap buffer 与文件系统交互逻辑类似 page cache，不破坏文件系统完整性；fsync() 先查相关 scrap-page（不含 memory-pages）并唤醒专用 fsync 线程回刷，因 OTflush 高效 + SSD 带宽高，多数 scrap-page 已填满甚至已刷完，故 fsync 快；**数据持久性与崩溃一致性委托给底层文件系统（如 journaling）**。证据：§3.6（P9）。

---

## +1 System & Experiment（如何实现与评估）

- **实现：** Linux 内核 6.8 + XFS 原型，~4500 LoC，编译为内核文件系统模块；实现 scrap buffer、OTflush、并发页管理的新函数；继承并扩展 page cache 写的元数据维护流程。证据：§3.6（P9）。
- **平台：** 2×Intel Xeon Gold 6348（2.60GHz，共 56 CPU）+ 256GB DDR4；8×PCIe4.0 Samsung 990 PRO SSD（7GB/s 读、6.9GB/s 写）配 Linux 软件 RAID0（默认 512KB stripe）；Ubuntu 22.04 + Linux 6.8（ScaleCache 在 5.4）；绑核、关频率调节、每次清缓存、至少 5 次平均。证据：§4.1（P9）。
- **基线：** EXT4、F2FS、BTRFS、XFS + ScaleCache-XFS（最新 buffered I/O 优化）+ XFS-AutoIO（用户态实现 AutoIO 原则代表 hybrid I/O）。证据：§4.1（P9）。
- **微基准（FIO）：** 全页写延迟比基线高 1.03×-3.29×（小写走 scrap buffer、≥1MB 全走 SSD）；部分页写高 1.70×-82.80×（<1MB 时 2.11×-82.80×，消除 read-before-write）；1MB/2MB/4MB 写分别有 32.4%/82.3%/91.1% 数据直写 SSD；vs direct I/O 与 hybrid 高 1.59×-231.28×；多线程（bsrange 4k-4m）1.21×-3.91×（峰值受 SSD 总带宽 ~55GB/s 与内存拷贝限制）。证据：§4.2（P9-10）、Figure 8-10。
- **宏基准（Filebench）与真实应用：** 充足内存下 Fileserver 1.23×-2.51×、Webproxy 1.08×-1.65×（读密集时略逊 XFS，因禁用 OTflush 致二次索引/二次树更新）、Varmail 1.06×-2.84×（>60% 时间在 fsync）；受限内存下 Fileserver 1.23×-4.48×、Webproxy 1.07×-4.37×；LevelDB+YCSB 1.32×-2.02×；Graph processing（GridGraph/Pagerank）1.09×-4.37×；Nek5000（科学计算）1.74×-3.09×。证据：§4.3-4.4（P10-12）、Table 1-2。
- **开销与敏感性：** CPU 利用率比基线低 3.2%-28.4%（>80% 数据直发 SSD，受益于 DMA）；内存消耗极低（图处理 0.34%-1.67%、Nek5000 1.67%，因大写直发、小写常被后续大覆盖而变 obsolete 回收）；性能优势独立于 RAID stripe size、随 SSD 数提升。证据：§4.5-4.7（P12-13）、Table 3-5、Figure 16。

---

## 证据台账速查（本文件引用定位）

| 要点 | 主要证据位置 |
|---|---|
| Overview | Abstract（P1）+ §1（P1-2） |
| Big Background | §2.1/§2.2（P2）+ §1（P1） |
| Small Background | §2.4（P4）+ §5（P13） |
| Problems | §2.3.1-2.3.3（P2-3）+ §2.4（P4） |
| Root Cause | §2.4（P4） |
| Key Idea | Abstract（P1）+ §3.1（P5） |
| Design Points | §3.2-3.6（P5-9）+ Algorithm 1-2 |
| System & Experiment | §4（P9-13）+ Table 1-5 |
