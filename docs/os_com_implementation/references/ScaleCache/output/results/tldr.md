# ScaleCache: A Scalable Page Cache for Multiple Solid-State Drives — TL;DR

**Venue:** EuroSys 2024
**Authors:** Kiet Tuan Pham, Seokjoo Cho, Sangjin Lee, Lan Anh Nguyen, Hyeongi Yeo, Ipoom Jeong, Sungjin Lee, Nam Sung Kim, Yongseok Son（Chung-Ang University / DGIST / University of Illinois Urbana-Champaign）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

用无锁并发 XArray（ccXArray，CAS 替代 xa_lock）消除页缓存访问的锁争用，用直接页回刷（dflush，应用线程多消费者并行回刷替代单 flusher + 阻塞）最大化 I/O 并行，让 buffered I/O 在多 SSD（RAID）上线性扩展（最高 6.81×/4.50× vs 现有/Falcon），性能逼近乃至超过 direct I/O。

---

## Abstract 分解

(1) 主张：本文提出一个可扩展页缓存 ScaleCache 以提升 SSD 可扩展性。
- 原文线索："This paper presents a scalable page cache called ScaleCache for improving SSD scalability."

(2) 技术一：首先提出基于 XArray 的页缓存并发数据结构（ccXArray），使并发访问与更新页缓存成为可能。
- 原文线索："we first propose a concurrent data structure of page cache based on XArray (ccXArray) to enable access and update the page cache concurrently."

(3) 技术二：其次引入直接页回刷（dflush），它以并行且机会式的方式直接把页回刷到存储设备。
- 原文线索："we introduce a direct page flush (dflush) which directly flushes pages to storage devices in a parallel and opportunistic manner."

(4) 实现与结果：用两项技术在 Linux 内核实现 ScaleCache，并在 64 核机器 + 八块 NVMe SSD 上评估；结果显示 ScaleCache 相对现有方案与可扩展方案（多 SSD）分别把 Linux 文件系统性能提升最高 6.81× 与 4.50×。
- 原文线索："We implement ScaleCache with two techniques in the Linux kernel and evaluate it on a 64-core machine with eight NVMe SSDs. Our evaluations show that ScaleCache improves the performance of Linux file systems by up to 6.81× and 4.50× compared with the existing scheme and scalable scheme for multiple SSDs, respectively."

---

## Introduction 分解（为何需要 ScaleCache）

(1) 背景：GB/s 级 I/O 带宽的 NVMe SSD 已被企业服务器广泛采用以满足持续增长的性能需求；为处理海量数据，用多 SSD 的 RAID 配置很具吸引力，因为它提升 I/O 性能、可靠性与容量。因此多 SSD 已越来越多地部署于超算、大数据分析、图分析、企业存储、机器学习和云服务等大型数据密集应用。
- 原文线索："High-performance storage devices such as NVMe-based solid-state drives (SSDs) with GB/s-level I/O bandwidth have been widely adopted in enterprise servers... it is attractive to use multiple SSDs in a RAID configuration, which increases I/O performance, reliability, and capacity... multiple SSDs have been increasingly deployed for large data-intensive applications in supercomputing, big data analytics, graph analytics, enterprise storage, machine learning, and cloud services."

(2) 问题（Figure 1）：尽管多 SSD 给存储系统带来诸多优势，当前 Linux 存储栈在配备更多 SSD 时表现出差的性能可扩展性——Figure 1 显示多数文件系统的 direct I/O 与 raw 设备性能随 SSD 数增加而上升（除 BTRFS/ZFS），但 buffered I/O 不随 SSD 数扩展甚至下降；这揭示 buffered I/O（给应用带来诸多好处）在使用多 SSD 时会阻碍 SSD 可扩展性。
- 原文线索："the current Linux storage stack exhibits poor performance scalability as it is equipped with more SSDs... the performance of buffered I/O with most file systems does not scale well or decreases. This result reveals that buffered I/O which provides many advantages to applications can hinder the SSD scalability when we use multiple SSDs."

(3) 两瓶颈：根据性能分析，观察到两个关键瓶颈——1) 对页缓存数据结构（即 XArray）的粗粒度锁；2) 延迟且串行化的回刷操作。例如多个应用线程在 I/O 操作与页回收下并发地在粗粒度锁下对页缓存插入/删除页面；此外，单一 flusher 线程把脏页回刷到存储设备。
- 原文线索："According to our performance analysis, we observe two key bottlenecks: 1) coarse-grained locking to the data structure (i.e., XArray) of page cache and 2) a delayed and serialized flush operation. For example, multiple application threads concurrently try to insert and delete pages to/from the page cache for I/O operation and page reclamation under a coarse-grained lock. In addition, a single flusher thread flushes dirty pages to the storage devices."

(4) 既有方案：为提升多 SSD 性能，先前研究已考察页缓存与块层——Zheng 等提供并行的用户态页缓存与每 SSD 专用 I/O 线程；Falcon 在块层提出 per-drive I/O 处理设计。本研究在"考察多 SSD 性能"上与这些方案一致；但聚焦于 Linux 页缓存中数据结构（即 XArray）的并发性与 I/O 并行。
- 原文线索："To improve the performance of multiple SSDs, previous studies have investigated the page cache and block layer. Zheng et al. provide a parallel user-space page cache and dedicated I/O threads for each SSD. Falcon proposes a design of per-drive I/O processing in the block layer. Our study is in line with these approaches in terms of investigating the performance of multiple SSDs. In contrast, we focus on the concurrency of data structure (i.e., XArray) and I/O parallelism in the Linux page cache."

(5) 提议（ccXArray）：本文提出可扩展页缓存 ScaleCache 以提升 SSD 可扩展性。首先提出基于 XArray 的并发页缓存数据结构 ccXArray——它使应用线程无需加锁即可并发执行 XArray 操作（如 insert、delete、expand）。在此用 Linux 5.4.147 实现 ScaleCache；用 EXT4 与 XFS 文件系统在 64 核机器 + 8 块 Intel Optane 900P SSD 上评估（微/宏基准与真实应用）；结果显示相对现有方案与可扩展方案（即 Falcon）分别提升最高 6.81× 与 4.50×。
- 原文线索："In this paper, we present a scalable page cache called ScaleCache to improve SSD scalability. We first propose a concurrent data structure of page cache based on XArray called (ccXArray). It enables application threads to concurrently perform XArray operations such as insert, delete, and expand operations without locking... We implement ScaleCache with two techniques in Linux kernel 5.4.147... the experimental results show that ScaleCache improves the performance by up to 6.81× and 4.50× compared with the existing scheme and a scalable scheme (i.e., Falcon) for multiple SSDs, respectively."

(6) 提议（dflush + 首个声明）：其次引入直接页回刷（dflush），使应用线程以并行且机会式的方式直接回刷脏页到存储设备——例如脏页率高时线程直接回刷页面而不牺牲一致性。据我们所知，这是首个提出并发 XArray 以并发访问/更新页缓存、从而在多核多 SSD 上获得更高 I/O 性能的研究；最后开源代码。
- 原文线索："Second, we introduce a direct page flush (dflush) which enables application threads to flush pages to storage devices directly in a parallel and opportunistic manner. For example, when the ratio of dirty pages is high, the threads directly flush the pages to the storage devices without compromising consistency... To the best of our knowledge, this is the first study that proposes concurrent XArray to access/update the page cache concurrently to achieve higher I/O performance of multiple SSDs on multi-cores. Finally, we open the source code."

---

## 结论性定位（与后文关系的预告，不展开）

核心是"多 SSD 下页缓存的可扩展性"：先讲清 buffered I/O 的优势与多 SSD 困境（§1-§2：背景、XArray/页缓存机制、两瓶颈、challenges），再给出设计（§3：总体架构 + 四性质、ccXArray 并发结构含页面插入/删除/节点创建扩展收缩/搜索 + 四策略与五算法、dflush 直接回刷），评估（§4：FIO/Filebench/FFSB/RocksDB、RAID-0/5/10、核心可扩展、vs Falcon、性能分解、内存开销），讨论（§5：多核原子指令开销）与相关工作/结论（§6-§7）。正文将按背景与动机（§2）→ 设计与实现（§3）→ 评估（§4）→ 讨论（§5）→ 相关工作（§6）→ 结论（§7）组织。
