# HLS-L0 — OPIMQ: Order Preserving IO stack for Multi-Queue Block Device

**Venue:** 23rd USENIX Conference on File and Storage Technologies (FAST 2025), pp. 425–436
**Authors:** Jieun Kim, Juwon Kim, Seung Won Yoo, Youjip Won (KAIST); Joontaek Oh (University of Wisconsin–Madison)
**Source:** `research1/related_work/OPIMQ.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-18

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

OPIMQ 是一个面向**多队列块设备**的顺序保持（order-preserving）IO 栈，解决在多队列 IO 栈中保证存储顺序（storage order）的问题——即让应用所需的写请求持久化顺序约束得以满足，同时彻底摆脱昂贵的 Transfer-and-Flush 机制。OPIMQ 由四个组件构成：**Epoch Pinning**（保证流内顺序依赖跨队列成立）、**Dual-Stream Write**（保证跨线程的流间顺序依赖）、**Order-Preserving Mapping Table Update**（让 FTL 按存储顺序更新映射表）、**Sibling-Aware Delayed Mapping**（仅当双流写满足两流存储顺序时才更新映射表）。OPIMQ 基于 cache barrier 命令，是文件系统无关的（文中把 EXT4 移植为 OP-EXT4 作示范）。评估显示，Linux IO 栈接入 OPIMQ 后在 Filebench varmail、dbench、sysbench 上分别比原生 Linux IO 栈快 2.9×、2.8×、2.9×，而顺序保持 FTL（OPFTL）相比传统 FTL 的地址转换开销仅 1.1%。

- 证据：Abstract (P2) "In this work, we address the issue of ensuring the storage order in the multi-queue IO stack and propose OPIMQ, an Order-Preserving IO Stack for Multi-Queue Block Devices. OPIMQ consists of four key components: Epoch Pinning, Dual-Stream Write, Order-Preserving Mapping Table Update and Sibling-aware Delayed Mapping… Linux IO stack with OPIMQ outperforms the vanilla Linux IO stack by 2.9×, 2.8×, and 2.9× under Filebench varmail, dbench, and sysbench, respectively. The order-preserving FTL accompanies a 1.1% performance penalty in address translation compared to legacy FTL."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **存储设备性能与并行性的飞跃**：过去几十年存储性能提升了约 1800×（从 300 IOPS 的 HDD 到 550K IOPS 的 Intel Optane 900P），得益于存储设备的多命令队列（NVMe 最多 64K 对 SQ/CQ）以及更宽的通道/路并行存储控制器架构。
- 证据：§1 (P2) "the storage performance has increased by 1800× (from 300 IOPS HDD to 550K IOPS Intel Optane 900P). It is thanks to the concurrency and parallelism introduced in storage devices: multiple command queues, as well as the wider channel/way parallelism of storage controllers."

(2) **多队列 IO 栈成为现代标配**：自 Linux 4.16 起内核在块设备层定义多个请求队列（每个 CPU 核一个请求队列，静态绑定），NVMe/UFS 等接口向主机导出多个命令队列；这是为了缓解多核对请求队列的锁竞争。
- 证据：§2.1 (P3) "Since Linux 4.16, the Linux kernel has defined more than one request queue at the block device layer… In the current implementation, the Linux OS creates a request queue for each CPU core and statically binds a request queue to each core."

(3) **存储顺序（storage order）是端到端需求**：文件系统 journaling、log-structured 文件系统、soft-update、数据库事务都需要保证"一组块按序变持久"；而严格的层状 IO 栈使得把排序约束逐层传递并在各层强制执行几乎不可能，于是应用只能采用昂贵的 Transfer-and-Flush。
- 证据：§2.2 (P4) "Ensuring the storage order is an end-to-end requirement… the strict layered organization of the modern IO stack makes it practically impossible to pass the ordering constraint from one layer to another… Due to this reason, the applications need to enforce the storage order using a highly expensive method: interleaving write requests with the costly Transfer-and-Flush mechanism."

---

## 3. Small Background（直接延伸的具体前作）

(1) **BarrierFS**：顺序保持 IO 栈的开创性工作，把存储顺序建模为 issue order、dispatch order、transfer order、persist order 的合取，并用 cache barrier 命令保证存储顺序、消除 Transfer-and-Flush；但**只适用于单命令队列设备**（eMMC、SATA），无法用于多队列 IO 栈。
- 证据：§3.4/§2 (P6/P2) "BarrierFS is the seminal work on order-preserving IO stack… It uses the cache barrier command to ensure the storage order. BarrierIO stack is designed for a single command queue block device and cannot be used in the multi-queue IO stack."

(2) **HORAE / RIO / ccNVMe（NVMe PMR 方案）**：把排序约束与数据块分离，记录到 NVMe 设备的持久内存缓冲（PMR）。HORAE 把所有线程的写请求聚合到单一全局流（会对无关请求施加不必要的顺序约束）；RIO 扩展 HORAE 到存储节点间、有同样局限；ccNVMe 允许每线程自己的流并解决 HORAE 局限，但**无法表达流间顺序依赖**——其移植文件系统 MQFS 因无专用 journal 线程，每个 fsync 单独提交事务，大量并发 fsync 会以过量 flush 命令淹没设备，吞吐无法扩展。
- 证据：§3.4 (P6) "HORAE may unnecessarily impose ordering constraints on unrelated write requests… ccNVMe allows each thread to have its own stream. ccNVMe prevents the inter-stream storage order… In the absence of a dedicated journaling thread, it becomes impossible to commit multiple file operations with a single transaction, and each fsync() separately commits its own transaction… the storage device is flooded with an excessive number of flush commands, and the journaling throughput fails to scale."

(3) **OPTR**：给每个写请求分配唯一 ID 并存储到 flash 页的备用区，崩溃恢复时按 ID 恢复文件系统状态；它把所有 IO 归入全局单流，无法充分利用多队列设备的并行性。
- 证据：§3.4 (P6) "OPTR assigns a unique id to the write requests, imposing the global order on all of them… It associates all IO requests in the global single stream. This approach fails to fully exploit the parallelism of the multi-queue block device."

---

## 4. Problems（论文解决的具体问题）

(1) **Transfer-and-Flush 开销极其严重**：为确保存储顺序，应用在写请求之间插入 Transfer-and-Flush，只有前一请求的数据块已传输到设备并持久后才派发下一个请求——这抵消了现代存储设备的深命令队列、大写回缓存、多通道/路控制器等并发/并行特性。实验中，用 Transfer-and-Flush 保证顺序时，随机写吞吐只有理想吞吐的 3.4%。
- 证据：§1/Figure 1 (P2-3) "It dispatches the following request only after the data blocks associated with the preceding request have been transferred to the storage device and made durable… When Transfer-and-Flush is used to ensure the storage order, random write throughput renders only 3.4% of the ideal throughput."

(2) **单队列方案无法扩展**：BarrierFS 等 cache-barrier 方案仅适用于单队列；Wait-on-Dispatch 配单一命令队列时，吞吐只有理想的 47%。现代 IO 栈的多队列组织下，单队列顺序保持机制无法利用底层设备的固有并行与可扩展性。
- 证据：§1 (P2-3) "BarrierFS works only in a single-queue IO stack… The performance of Wait-On-Dispatch with a single queue reaches only 47% of that of the ideal throughput… Single-queue-based order-preserving mechanisms leave substantial room for improvement in leveraging the inherent parallelism and scalability of multi-queue IO stacks."

(3) **多队列下的两类顺序保持难题**：①**流内（intra-stream）**——work-stealing 使同一流（同一线程）的写请求散落到不同队列（streambounce），导致 epoch 被拆分（epoch split）、存储顺序被破坏；②**流间（inter-stream）**——不同线程（如 fsync 调用者与 JBD journal 线程）的写请求之间存在顺序依赖（可多对一），各队列独立无协调地调度使该依赖极易被破坏。
- 证据：§3.2/§3.3 (P5) "The write requests in a stream can be placed in different queues due to the work stealing, and a stream can be split over multiple queues… In inter-stream storage order, a following stream can have more than one preceding stream; a write request from a stream needs to be made durable after a set of write requests from multiple streams all become durable."

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

存储顺序难以廉价保证的根本症结在于：**严格分层的 IO 栈无法跨层传递/强制排序约束，而设备侧调度器（按各命令队列独立调度、round-robin 等）可随意重排来自不同队列的命令顺序**。因此宿主必须用"等前一请求持久再派发下一请求"的 Transfer-and-Flush 来强制顺序——它把每个写请求都串行化，抵消了多队列与设备内部并行性。要突破，必须改变思路：**让"何时可持久化"由设备端 FTL 按顺序约束来控制，而宿主编排队列放置与顺序标记**——即把顺序保证从"派发端串行等待"转移到"持久端（FTL 映射表更新）按需排序"，从而让命令可并行派发、数据块可并行传输，只在映射表更新处保持顺序。这正是 OPIMQ 借助 cache barrier + stream/epoch 抽象 + 顺序保持 FTL 的实现路径。
- 证据：§2.2/§4.1 (P4/P6) "the strict layered organization of the modern IO stack makes it practically impossible to pass the ordering constraint from one layer to another and to enforce the other layers to preserve the partial order…"; §4.2/§5.1 (P7/P9) "OPFTL flushes the writeback cache entries as the legacy storage controller does in any order, fully exploiting its internal parallelism. However, OPFTL controls the order in which the mapping table entries are updated so that the data blocks become durable in order from the host's point of view."

---

## 6. Key Idea（1 句话）

OPIMQ 把存储顺序保证从"派发端用 Transfer-and-Flush 串行等待"转移到"宿主用 cache barrier + stream/epoch 标记并行派发、设备端顺序保持 FTL 只在映射表更新处按序持久化"，从而在多队列 IO 栈上既保证存储顺序又充分利用设备并行性。

- 证据：Abstract/§4 (P2/P6) "OPIMQ is grounded upon the cache barrier command to ensure the storage order…"; §5.1 (P9) "OPFTL flushes the writeback cache entries as the legacy storage controller does in any order, fully exploiting its internal parallelism. However, OPFTL controls the order in which the mapping table entries are updated so that the data blocks become durable in order from the host's point of view."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — Epoch Pinning（流内顺序，宿主侧）**：work-stealing 可能把同一 epoch 的写请求散落到多个请求队列（epoch split）。Epoch Pinning 保证同一 epoch 的写请求都放在同一个请求队列：把请求队列从"绑定 CPU"改为"绑定线程"（线程维护 current request queue CRQ）；线程迁移时若有活跃 epoch 则不更新 CRQ，等 epoch 被定界后再更新。请求队列/命令队列用 spinlock 保护，避免竞态与明显锁竞争。
- 证据：§4.5/§4.4 (P8) "EpochPinning guarantees that the write requests at the same epoch are placed at the same request queue. EpochPinning decouples the request queue from the CPU and instead binds the request queue to the thread… The request queue and command queue are protected by the spinlock, so that Epoch Pinning does not cause race conditions."

(2) **DP2 — Dual-Stream Write（流间顺序，宿主侧）**：一种特殊的有序写请求，携带两对 `<stream id, epoch id>`，同时属于两个流；用它表达"前导流（preceding stream）的 epoch 必须在跟随流（following stream）的 epoch 之前持久"的顺序依赖。多对一流间依赖可分解为多个一对一的 dual-stream write 的合取。宿主把前导流的写请求增强上跟随流的 `<stream id, epoch id>`，并把 dual-stream write 放入前导流的请求队列。
- 证据：§4.6 (P8-9) "Dual stream write is an ordered write with two pairs of <stream id, epoch id>. Having two pairs of id's, the dual stream write belongs to the two streams simultaneously… We can represent the many-to-one inter-stream order dependency using the dual stream write. This is because many-to-one inter-stream order dependency can be expressed as a conjunction of multiple one-to-one dependencies."

(3) **DP3 — Order-Preserving Mapping Table Update（设备端顺序持久）**：OPFTL 以任意顺序冲刷写回缓存（充分利用设备内部并行），但控制映射表条目的更新顺序：对有序写，仅当同流前导 epoch 的所有映射表条目都已更新后才更新；对 dual-stream write，仅当前导流与跟随流两流的前导 epoch 的映射表条目都更新后才更新。epoch 有 active/closed/durable/mapped 四状态，mapped 状态表示"数据块已落盘且映射表已更新"。
- 证据：§5.1/§5.2 (P9-10) "For an ordered write, OPFTL updates the associated mapping table entry only when the mapping table entries associated with the preceding epochs are all updated. For a dual stream write, OPFTL updates the associated mapping table entry only when the mapping table entries with the preceding epochs in both streams are all updated… An epoch reaches the mapped state only after all its data blocks are flushed and the mapping table entries are updated accordingly."

(4) **DP4 — Sibling-Aware Delayed Mapping（设备端双流协调）**：数据块已落盘但映射表暂不能更新的映射信息，暂存于每流 delayed mapping list（`<LPN, PPN, epoch id, sibling>`）。对 dual-stream write，在前后两流的 delayed mapping 列表各插一条互为 sibling 的条目；OPFTL 周期性扫描各流，仅当前导 epoch 为 mapped 且（对 dual-stream）两流对应条目的 sibling 关系都满足时才更新映射表并删除条目。以此保证映射表只在双流写满足两流顺序时才更新。
- 证据：§5.3 (P10-11) "OPFTL inserts two delayed mapping entries… at the lists: one for the preceding stream and the other for the following stream, respectively… the 'sibling' field of each entry refers to the other entry in the pair… the mapping table entry is updated only when both epochs associated with the preceding stream and the following stream become mapped. This is called sibling-aware delayed mapping."

(5) **DP5 — barrier write 命令（cache barrier 的廉价实现）**：OPIMQ 不用独立的 cache barrier 命令，而是利用 NVMe 命令中 8 字节未用空间分配一个位作 barrier 标志（barrier write），节省命令队列空间与派发延迟；设备端把 barrier write 当作"紧跟同流 cache barrier 命令"来服务。文件系统接口提供 `fbarrier()`/`fdatabarrier()`（fsync/fdatasync 的顺序保持对应物，只保证派发完不保证持久）。
- 证据：§4.2/§4.3 (P7) "Instead of implementing a cache barrier as a separate command, OPIMQ uses the barrier write command… It allocates an unused bit in the NVMe command as a barrier flag… OP-EXT4 provides the file system interfaces fbarrier() and fdatabarrier()… fbarrier() and fdatabarrier() return after they dispatch all the associated commands to the storage device without waiting for them to become durable."

---

## +1 System & Experiment（如何实现与评估）

**实现**：在 Linux 5.18.18 上实现 OPIMQ，由文件系统（OP-EXT4）、块设备层、设备驱动与 FTL（OPFTL）组成；块设备层为每个写请求分配 `<stream id, epoch id>`（有序写用进程 ID 作 stream id，无序写为 0），epoch 计数器放于 task_struct；驱动利用 NVMe 命令 8 字节未用空间存两对 `<stream id, epoch id>`；文件系统无关，可移植 F2FS/XFS。
- 证据：§4.4/§4.2/§4.6.3 (P8/P7/P9) "OPIMQ consists of a filesystem, a block device layer, a device driver, and FTL… the block layer assigns the process id as its stream id… We allocate the 8-byte unused space in the NVMe command object for two pairs of <stream id, epoch id>… OPIMQ is filesystem agnostic."

**评估平台**：40 核服务器（DELL R740XD，双路 Intel Xeon Gold 6230 2.1G，20 核/socket）；Samsung 980 Pro NVMe SSD（2TB，本身无顺序保持 FTL，人为加 1.05% 开销模拟）；OPFTL 在 Cosmos+OpenSSD（230GB、8 通道、1 核）上实测。
- 证据：§7/§7.5 (P11/P13) "We use a 40 core server (DELL R740XD, 20 core/socket, Intel Xeon). We use a Samsung 980 Pro NVMe SSD (2TB). Samsung 980 Pro does not have order-preserving FTL. We add a 1.05% performance penalty… We use the Cosmos OpenSSD (230 GByte, 8 channels, and 1 core)."

**评估三轴**：
- 吞吐（§7.1，Figure 11）：云环境用 Docker 多容器（每个容器单线程跑 varmail/dbench/sysbench OLTP-insert，容器数递增到性能饱和）。varmail 下 40 容器时 OPIMQ 比 EXT4/BFS-SQ/MQFS 快 1.1×/3.0×/5.2×；dbench 2.8×/6.1×；sysbench 2.9×/1.4×；OPIMQ 饱和吞吐约为 MQFS 的 1.8 倍。
- 延迟（§7.2）：fsync() 延迟 OPIMQ 2.2ms vs EXT4 6.7ms（约 1/3）；OPIMQ 免去 T_FUA（EXT4 的 FUA 占 fsync 总延迟 63%，T_FUA=4.2ms）；平均 fsync 延迟在 varmail/dbench/sysbench 较 EXT4 降 67.7%/69.5%/60.9%；99.99 百分位尾延迟 EXT4 是 OPIMQ 的 2.1×/3.2×/1.5×。
- 组件与开销（§7.3–7.5）：Epoch Pinning 几乎无开销（99.99% 的 epoch 仅含 1 个请求，三负载下 epoch split 仅 6/0/0 次，命令在 40 个 SQ 上分布均匀）；OPFTL 吞吐比页映射 FTL 低 1.05%、地址转换延迟相近（Table 3）。
- 崩溃一致性（§6）：用 CrashMonkey 修改版（识别 cache barrier 定界 epoch）跑 rename_root_to_sub 与 create_delete，各 1000 个崩溃态，全部通过——保证"若崩溃发生在一 epoch 完全持久前，后续 epoch 不会持久"。
- 证据：§7.1–7.5/§6 (P11-13) 与 Figure 11/12/13/14/15、Table 2/3。

**局限**：OPFTL 实测仅 5 个并发流（因 Cosmos 主机只有 4 核）；假设"系统中只有一个线程的流可作为任意流间依赖的跟随流"（如 EXT4 的 JBD 线程、XFS 的 checkpoint 线程），且该跟随流进程 ID 不变；评测针对云容器化多租户场景。
- 证据：§4.6.3/§7.5 (P9/P13) "there exists only one thread in the system whose stream can be a following stream in any inter-stream storage order dependency. The examples include JBD thread in EXT4 and checkpoint thread in XFS… We cannot conduct experiments with more than five streams because the host PC compatible with the Cosmos board has only 4 cores."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P2) |
| Big Background | §1 (P2), §2.1 (P3), §2.2 (P4) |
| Small Background | §3.4 (P6), §2 (P2) |
| Problems | §1/Figure 1 (P2-3), §3.2/§3.3 (P5) |
| Root Cause | §2.2 (P4), §4.1/§5.1 (P6/P9) |
| Key Idea | Abstract/§4 (P2/P6), §5.1 (P9) |
| Design Points | §4.5/§4.4 (P8), §4.6 (P8-9), §5.1/§5.2 (P9-10), §5.3 (P10-11), §4.2/§4.3 (P7) |
| System & Experiment | §4.4/§4.2/§4.6.3 (P8/P7/P9), §7.1–7.5/§6 (P11-13), Figure 11/12/13/14/15, Table 2/3 |
