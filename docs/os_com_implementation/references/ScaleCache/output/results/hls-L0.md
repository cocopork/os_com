# HLS-L0 — ScaleCache 7+1 Core Points（反向 HLS 分解）

**Paper:** ScaleCache: A Scalable Page Cache for Multiple Solid-State Drives（EuroSys 2024）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Kiet Tuan Pham, Seokjoo Cho, Sangjin Lee, Lan Anh Nguyen, Hyeongi Yeo, Ipoom Jeong, Sungjin Lee, Nam Sung Kim, Yongseok Son（Chung-Ang Univ. / DGIST / UIUC）

> 本文件为描述性（非评价性）分解。每条要点：claim → evidence（引文/章节）→ `[MISSING]`。

---

## 1. Overview（一段话，≤5 句）

ScaleCache 是一个可扩展页缓存，用于提升多 SSD（RAID 配置）下 Linux 内核文件系统的 I/O 可扩展性——因为 buffered I/O 的吞吐不随 SSD 数量扩展（瓶颈是 XArray 的粗粒度锁 `xa_lock` 与单一延迟串行化的 flusher）。它提出两项技术：**(1) ccXArray**，基于 XArray 的并发数据结构，用 CAS 原子指令替代 `xa_lock` 自旋锁，使应用线程能并发插入/删除/扩展节点与页面而不加锁（含 winner strategy、lazy node deletion/reuse、per-thread node tracking 四策略）；**(2) dflush**，直接页回刷，让应用线程在脏页率高时以多消费者/多生产者方式直接并行回刷脏页而非被阻塞。ScaleCache 实现于 Linux 5.4.147，在 64 核 + 8×Intel Optane 900P SSD 上用 EXT4/XFS 评估，将文件系统性能提升最高 **6.81×**（相对现有方案）与 **4.50×**（相对可扩展方案 Falcon）。

---

## 2. Big Background（广义研究浪潮/趋势）

- **趋势 1：NVMe SSD 与 RAID 部署成为企业标配。** GB/s 级带宽的高性能 NVMe SSD 广泛用于企业服务器；为处理海量数据，用多 SSD RAID 提升 I/O 性能/可靠性/容量已成为超算、大数据、图分析、ML、云服务的常见选择。证据：§1（P1）"High-performance storage devices such as NVMe-based solid-state drives (SSDs) with GB/s-level I/O bandwidth have been widely adopted in enterprise servers... it is attractive to use multiple SSDs in a RAID configuration"。
- **趋势 2：多核 CPU 普及、内核数据结构可扩展性成瓶颈。** 现代服务器多核/众核，内核中共享数据结构的锁争用成为性能扩展的关键障碍；Linux 内核持续用 RCU、无锁数据结构、per-core 化应对。证据：§6（P14）引用 Valois [55]、Sundell [52]、Natarajan [35] 的无锁数据结构研究"inspired by these works in terms of reducing the lock contention"。
- **趋势 3：SSD 多通道高并行 vs 单一串行内核机制。** 多 SSD 提供多通道高并行（8 SSD 理想吞吐 16GB/s），但内核存储栈中"单 flusher 线程""单 xa_lock"等串行机制无法利用该并行。证据：§1/§2.3（P1/P4）"multiple SSDs... provide high parallelism with multiple channels"。

---

## 3. Small Background（直接延伸的具体前作）

- **多 SSD I/O 并行方案（直接竞争者）：** Zheng et al. [64] 提出用户态页缓存 + 每 SSD 专用 I/O 线程；Falcon [20] 在块层做 per-drive I/O 处理。它们并行化了 I/O 但页缓存仍有锁、平衡脏页仍单 flusher。证据：§1/§4.6（P1/P13）"Zheng et al. [64] provide a parallel user-space page cache and dedicated I/O threads for each SSD. Falcon [20] proposes a design of per-drive I/O processing in the block layer"；§4.6"there is still only one flusher thread when balancing dirty pages"。
- **文件系统/块层扩展（相关路线）：** SpanFS（微文件系统服务）、ScaleFS（解耦内存/盘上文件系统）、ScaleXFS、Z-Journal（per-core journaling）、Max（多核加速日志结构 FS）、Linux 多队列块层 [4]、SWAN（全闪阵列空间分离）、stRAID（条带线程奇偶 RAID）。证据：§6（P14）。
- **无锁数据结构（方法论来源）：** Valois 无锁链表、Sundell 无锁优先级队列、Natarajan 无锁二叉搜索树（标记边 + 原子指令）。证据：§6（P14）"Our study is inspired by these works [35,52,55] in terms of reducing the lock contention"。
- **XArray 背景：** Linux 内核用 XArray 取代 radix tree 作为页缓存 per-file 数据结构（Matthew Wilcox 2018），提供 RCU 查找但插入/删除需 `xa_lock`。证据：§2.2（P3）"XArray has become a main data structure within the Linux kernel [59], replacing the radix-tree data structure [58]"。

---

## 4. Problems（论文解决的具体问题）

1. **多 SSD 下 buffered I/O 不可扩展：** Figure 1 显示直接 I/O 与 raw 设备吞吐随 SSD 数增加而上升，但 buffered I/O 在多数文件系统上不扩展甚至下降——尽管 buffered I/O 给应用带来诸多好处（减少 I/O、延长 SSD 寿命）。证据：§1（P1）"the performance of buffered I/O with most file systems does not scale well or decreases... buffered I/O which provides many advantages to applications can hinder the SSD scalability"。
2. **瓶颈一——页缓存数据结构锁争用：** 多个应用线程在 I/O 操作与页回收下并发对 XArray 插入/删除页面，受粗粒度 `xa_lock` 自旋锁保护，导致高锁争用、限制并发。证据：§1/§2.3（P1/P4）"coarse-grained locking to the data structure (i.e., XArray) of page cache"；"multiple application threads concurrently try to insert and delete pages... under a coarse-grained lock"。
3. **瓶颈二——延迟且串行化的回刷：** 单一 flusher 线程串行地把脏页回刷到存储设备；它阻塞应用线程（throttling），对多 SSD 的高并行造成三重负面影响（单通道利用、阻塞失时机、阻塞时长超低延迟 SSD 的 I/O 时长）。证据：§1/§3.3（P1/P9）"a single flusher thread flushes dirty pages to the storage devices"；"the blocking time... can be longer than the time required for I/O operation in the case of low-latency SSDs"。
4. **现有并行方案不彻底：** Zheng/Falcon 并行化 I/O（块层/用户态）但页缓存仍 `xa_lock` 锁、脏页平衡仍单 flusher，无法充分扩展。证据：§4.6（P13）"Even if the I/O operation is parallelized in the block layer, there is still only one flusher thread... the lock-based XArray limits the concurrency of the page cache level"。

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

**根因：** Linux 页缓存的两个"单点串行机制"——(1) 保护 XArray 数据结构的单个粗粒度自旋锁 `xa_lock`（所有并发写者须排队持锁）与 (2) 全局唯一的串行 flusher 线程 + 阻塞式 throttling（同一时刻只有一条 I/O 通道、应用线程被阻塞）——无法利用多 SSD 提供的多通道高并行，成为 buffered I/O 在多核多 SSD 上的可扩展性天花板。证据：§2.3（P4）"There are the root causes as follows. Limited concurrency: Application threads frequently update... the page cache structure (i.e., XArray) with a non-scalable spinlock (xa_lock)... Limited I/O parallelism: Only a single flusher can perform the I/O operation at a time while blocking multiple application threads. This serialized I/O strategy limits the I/O parallelism offered by a group of SSDs"。

---

## 6. Key Idea（1 句话）

**用无锁并发数据结构（ccXArray，CAS 原子指令替代 xa_lock）消除页缓存访问的锁争用，并用"应用线程直接并行回刷"（dflush，多消费者/多生产者替代单 flusher+阻塞）最大化 I/O 并行，使 buffered I/O 在多 SSD 上线性扩展、性能逼近乃至超过 direct I/O，同时保留 buffered I/O 的全部优势。**

---

## 7. Design Points（2–5 个技术贡献）

1. **ccXArray——并发 XArray（消除锁争用）：** 用 CAS/原子指令让应用线程并发执行 xas_store（插入/删除页面）、节点创建/扩展/收缩/搜索，无需 `xa_lock`；满足四条性质（P1 节点唯一、P2 逻辑删除节点不可见可重用、P3 空节点仅当无插入/搜索才物理删除、P4 dflush 并行不牺牲一致性）。证据：§3.1-3.2（P4-8）、Algorithm 1-5、Figure 5。
2. **ccXArray 四策略（正确性保障）：** winner strategy（CAS 竞争线程中胜者插入其节点/页，败者销毁并复用胜者节点，保证 P1）；lazy node deletion and reuse（逻辑删除标记 + 物理延迟删除 + 节点复用，保证 P2/P3）；per-thread node access tracking list（无锁记录每线程访问节点以避读写/写写冲突并管理 refcnt）；ccXArray node 结构（del/ldflag/refcnt 嵌入未用空间，节点仍 576 字节）。证据：§3.2（P5-6）、Algorithm 3、Figure 5。
3. **dflush——直接页回刷（最大化 I/O 并行）：** 脏页率高时应用线程作为"多消费者"直接回刷脏页（每 inode 映射一个 consumer、完整回刷后置 clean），flusher 仅启动 delayed work；无 io_schedule_timeout 阻塞，消除串行化与上下文切换开销；以多消费者/多生产者替代单消费者（kworker）/多生产者，保持 P4 一致性。证据：§3.3（P9-10）、Figure 10。
4. **平衡脏页去阻塞化：** 复用现有 RDP（dirty ratio）平衡算法但去掉 throttling 阻塞机制；线程不再被 io_schedule_timeout 暂停，而是直接把脏页刷出。证据：§3.3（P9）"ScaleCache performs the balancing dirty pages operations without blocking by eliminating this throttling mechanism but uses the existing balancing algorithm with the existing RDP"。
5. **（系统集成）Linux 内核实现：** 在 Linux 5.4.147 实现 ccXArray（页缓存 XArray 替换）+ dflush，兼容 EXT4/XFS 与软件 RAID（MD-RAID），只影响页缓存层、不改文件系统/块层。证据：§1/§4（P1/P10）"We implement ScaleCache with two techniques in Linux kernel 5.4.147"。

---

## +1 System & Experiment（如何实现与评估）

- **实现：** 在 Linux 内核 5.4.147 实现 ccXArray 与 dflush；以 EXT4 和 XFS 为被测文件系统（Linux 常用、作存储后端）；支持 Linux 软件 RAID（MD-RAID）RAID-0/5/10。证据：§1/§4（P1/P10）。
- **平台：** 64 核（4×Intel Xeon Gold 6242，关超线程）64GB DRAM；8×Intel Optane 900P NVMe SSD（每 SSD 稳定写 2GB/s，理想 16GB/s）；Ubuntu 20.04。证据：§4（P10）。
- **基准：** FIO（微基准，64 线程/3GB/线程/4KB 请求）；Filebench（fileserver/varmail/videoserver）与 FFSB（宏基准）；YCSB 负载 A/F + RocksDB（真实应用）。证据：§4.1-4.3（P10-12）。
- **关键结果：** 随机/顺序写最高 3.87×/3.30×（8 SSD）；fileserver 最高 6.81×；varmail 1.92×、videoserver 2.85×、FFSB 2.04×；RocksDB YCSB A 2.17×、F 2.06×；RAID-5 4.72×、RAID-10 6.81×；vs Falcon 2.59×（FIO）/4.5×（fileserver）。证据：§4.1-4.6（P10-13）。
- **延迟与开销：** 平均延迟降最高 67.7%（SC-XFS 8 SSD 31.63µs）；99.9th 尾延迟降 99.7%/99.8%；性能分解（Table 2）：io_schedule_timeout 90.24%→0%、xa_lock 0.05%→(dflush)9.25%→(ccXArray)0%、do_writepages 占 38-43%；slab 内存增 <5%。证据：§4.5/§4.7/§4.8（P12-14）、Table 1-3。
- **核心可扩展性：** 固定 8 SSD 增核数，SC-EXT4 随机写线性扩展而现有页缓存不扩展；fileserver 4 核起 SC-XFS 核心扩展。证据：§4.5（P12-13）、Figure 17。

---

## 证据台账速查（本文件引用定位）

| 要点 | 主要证据位置 |
|---|---|
| Overview | Abstract（P1）+ §1（P1-2） |
| Big Background | §1（P1）+ §6（P14） |
| Small Background | §1/§4.6（P1/P13）+ §6（P14） |
| Problems | §1（P1）+ §2.3（P4）+ §4.6（P13） |
| Root Cause | §2.3（P4） |
| Key Idea | §1（P1-2）+ §3.1（P4） |
| Design Points | §3.1-3.3（P4-10）+ Algorithm 1-5 |
| System & Experiment | §4（P10-14）+ Table 1-3 |
