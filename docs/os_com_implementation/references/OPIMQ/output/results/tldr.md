# OPIMQ: Order Preserving IO stack for Multi-Queue Block Device — TL;DR

**Venue:** 23rd USENIX Conference on File and Storage Technologies (FAST 2025)
**Authors:** Jieun Kim, Joontaek Oh, Juwon Kim, Seung Won Yoo, Youjip Won（KAIST / UW–Madison）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

OPIMQ 是一个面向多队列块设备的顺序保持 IO 栈，用 cache barrier + stream/epoch 抽象把存储顺序保证从昂贵的 Transfer-and-Flush 中解放出来，让多队列与设备内部并行性得以充分释放，Linux IO 栈在其加持下于 varmail/dbench/sysbench 上比原生快 2.9×/2.8×/2.9×。

---

## Abstract 分解

(1) 问题与方案：本文处理"在多队列 IO 栈中保证存储顺序"的问题，提出 OPIMQ——面向多队列块设备的顺序保持 IO 栈；它由四个关键组件构成：Epoch Pinning、Dual-Stream Write、Order-Preserving Mapping Table Update 与 Sibling-Aware Delayed Mapping。
- 原文线索："we address the issue of ensuring the storage order in the multi-queue IO stack and propose OPIMQ… OPIMQ consists of four key components: Epoch Pinning, Dual-Stream Write, Order-Preserving Mapping Table Update and Sibling-aware Delayed Mapping."

(2) 四组件分工：Epoch Pinning 跨不同队列保持流内（intra-stream）顺序依赖；Dual-Stream Write 跨不同线程保持流间（inter-stream）顺序依赖；Order-Preserving Mapping Table Update 让 FTL 按存储顺序更新映射表；Sibling-Aware Delayed Mapping 让 FTL 仅在双流写满足两流存储顺序时才更新映射表。
- 原文线索："With Epoch Pinning, we can preserve intra-stream order dependency across different queues. With Dual-Stream Write, we can preserve the inter-stream order dependency across different threads. With Order-Preserving Mapping Table Update, FTL can update the mapping table with respect to the storage order. With Sibling-Aware Delayed Mapping, FTL can update the mapping table only when the dual-stream writes satisfies the storage order in both streams."

(3) 性能结论：Linux IO 栈接入 OPIMQ 后在 Filebench varmail、dbench、sysbench 上分别比原生 Linux IO 栈快 2.9×、2.8×、2.9×；顺序保持 FTL 相比传统 FTL 的地址转换开销仅 1.1%。
- 原文线索："Linux IO stack with OPIMQ outperforms the vanilla Linux IO stack by 2.9×, 2.8×, and 2.9× under Filebench varmail, dbench, and sysbench… The order-preserving FTL accompanies a 1.1% performance penalty in address translation compared to legacy FTL."

---

## Introduction 分解（为何需要 OPIMQ）

(1) 存储设备性能飞跃与多队列背景：存储性能数十年提升约 1800×（HDD 300 IOPS → Intel Optane 900P 550K IOPS），靠的是设备多命令队列与更宽的通道/路并行；许多应用（文件系统 journaling、log-structured FS、soft-update、数据库事务）必须保证"一组块按序变持久"（存储顺序），但应用目前靠非常昂贵的办法实现——在写请求间插入 Transfer-and-Flush，只有前一请求的数据块已传输并持久才派发下一请求，这抵消了现代设备的深队列、大写回缓存、多通道/路并行。
- 原文线索："the storage performance has increased by 1800×… In many applications, ensuring the order in which a set of blocks becomes durable, storage order, is an essential requirement… The application ensures the storage order through a very costly approach: interleaving the write requests with Transfer-and-Flush."

(2) 单队列方案与多队列挑战：BarrierFS 用 cache barrier 命令保证存储顺序、消除 Transfer-and-Flush，但只适用于单队列 IO 栈（eMMC、SATA）；现代 IO 栈采用多队列组织（主机定义多个请求队列、设备定义多个命令队列），单队列顺序保持机制无法利用多队列的固有并行与可扩展性。论文对比三种机制（Transfer-and-Flush、单命令队列 Wait-on-Dispatch、OPIMQ Wait-on-Dispatch），在 1 到 40 线程/命令队列范围内考察多核可扩展性：Transfer-and-Flush 时随机写吞吐仅理想值的 3.4%，单队列 Wait-on-Dispatch 也只有 47%。
- 原文线索："BarrierFS works only in a single-queue IO stack… Single-queue-based order-preserving mechanisms leave substantial room for improvement… random write throughput renders only 3.4% of the ideal throughput. The performance of Wait-On-Dispatch with a single queue reaches only 47% of that of the ideal throughput."

(3) 多队列顺序保持的两大难题与 OPIMQ 主张：多队列设备必须在单个队列内、也要跨多个队列保证存储顺序，跨队列顺序尤其困难（各队列独立、无协调调度）。HORAE 与 MQFS 尝试解决但分别"对无关请求强加顺序"或"导致请求队列/CPU 核严重负载失衡"。OPIMQ 基于 cache barrier 命令，核心是保证放置在不同队列的写请求之间的存储顺序（分为流内与流间两类），为此开发 Epoch Pinning 与 Dual-Stream Write，配合顺序保持 FTL（OPFTL）的 Order-Preserving Mapping Table Update 与 Sibling-Aware Delayed Mapping。贡献三点：为多队列 SSD 开辟 cache barrier 命令的新用途（服务端/数据中心产品）、充分利用 SSD 内部并行、缓解存储顺序保证的开销；Linux 5.18.18 实现，EXT4 移植版在 dbench/sysbench 上比 EXT4 快最多 2.8×/2.9×。
- 原文线索："Ensuring storage order in multi-queue block devices presents significant challenges: the IO stack must guarantee storage order not only within individual queues but also across multiple queues… HORAE and MQFS address the problem… Their approaches either unnecessarily impose storage order on irrelevant requests or may lead to severe load imbalances… In this work, we develop an order-preserving IO stack for the multi-queue block device, OPIMQ."

---

## 结论性定位（与后文关系的预告，不展开）

OPIMQ 的核心主张是"把顺序保证从派发端串行等待转移到设备端按序映射更新"——宿主用 cache barrier + stream/epoch 标记并行派发，设备端 OPFTL 只在映射表更新处保持顺序。论文正文将先给出问题建模（stream/epoch、流内/流间两类顺序），再详述四组件与 OPFTL，最后用吞吐、延迟、组件开销与崩溃一致性四类实验支撑结论。
