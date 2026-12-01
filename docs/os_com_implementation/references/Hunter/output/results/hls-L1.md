---
type: Research
title: "HUNTER: section-flow architecture"
description: "Argument flow, section dependencies, and figure placement for HUNTER."
tags: [paper-extract, file-systems, persistent-memory, crash-consistency, flush-on-fail]
status: draft
level: L1
generated: { by: paper-extract, at: 2026-11-27 }
sources:
  - id: hunter-tcad24
    resource: /mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild/docs/os_com_implementation/references/Hunter.pdf
    title: "Delaying Crash Consistency for Building a High-Performance Persistent Memory File System"
    retrieved: 2026-11-27
---

## Section Dependency Graph

```mermaid
graph TD
    A["§I Introduction: delayed consistency thesis"] --> B["§II-A-C: PM behavior and strong-consistency cost"]
    B --> C["§II-D-E: FoF opportunity and two dilemmas"]
    C --> D["§III-A-D: architecture, separation, operations"]
    D --> E["§III-E-F: checkpoint, atomicity, recovery"]
    E --> F["§III-G-H: collaborated synchronization and implementation"]
    F --> G["§IV Evaluation"]
    G --> H["§V Generality"]
    B --> I["§VI Related Work"]
    H --> J["§VII Conclusion"]
    I --> J
```

## Section-by-Section Flow

### §I Introduction

- **Purpose:** 将 PM 文件系统的主要瓶颈从“数据访问慢”重新定义为“严格一致性产生的小随机元数据 I/O”，并提出延迟一致性加 FoF 的总体方向。
- **A→B→C Chain:**
  - **A:** PM 具有字节寻址、低延迟和非易失性，但文件系统仍难以利用其全部带宽。
  - **B:** logging、空间管理和属性更新形成随机 PM 写；已有 I/O reduction/relaxation 方案仍把 consistent view 的更新留在前台。
  - **C:** HUNTER 解耦 latest/consistent view，在后台推进一致性，并借助 FoF 在故障时排空状态。
- **Figure refs:** [Figure 1](../analysis/figures/fig-01.png)，各 PM 文件系统相对原始带宽；[Figure 2](../analysis/figures/fig-02.png)，写路径阶段分解。
- **Dependencies:** 全文的问题陈述、机制概览和结果摘要。

### §II-A-§II-C Persistent Memory and Strong-Consistency Cost

- **Purpose:** 解释为何 PM 的小随机写特性使“可承受的一致性成本”成为实际带宽瓶颈。
- **A→B→C Chain:**
  - **A:** PM 在内存接口之后具有缓冲和较粗粒度介质，小随机写容易造成缓冲污染与 I/O 放大。
  - **B:** PMFS、NOVA、SplitFS 等虽减少软件层或双写，仍假定当前状态与持久状态同步。
  - **C:** FIO 与分解实验显示元数据持久化而非 VFS 或 DRAM 索引是主要损耗来源。
- **Figure refs:** [Figure 1](../analysis/figures/fig-01.png)，带宽利用率；[Figure 2](../analysis/figures/fig-02.png)，PMFS/NOVA/HUNTER-naive 分解。
- **Dependencies:** 细化 §I 中的性能诊断。

### §II-D-§II-E Opportunity and Challenges

- **Purpose:** 说明延迟一致性为何可行，并把设计任务压缩为 view 解耦与高效同步两个挑战。
- **A→B→C Chain:**
  - **A:** POSIX 允许 nonstrict 请求延迟持久化，`fsync()` 提供显式严格语义；FoF 可在掉电时提供约 20 秒的理论剩余供电时间。
  - **B:** soft updates 可延迟元数据，但共享资源造成 spatial dependency，未完成释放造成 temporal dependency。
  - **C:** HUNTER 需要资源分离解除依赖，并以协同同步减少 `fsync()` 和 FoF 排空时的小随机写。
- **Figure refs:** Figures 1-2 继续作为动机证据。
- **Dependencies:** 从 §II-A-C 的测量结果过渡到 §III 的设计需求。

### §III-A-§III-D Architecture, Layout, Separation, and Operations

- **Purpose:** 定义 latest/consistent view、持久布局、资源所有权以及 POSIX 操作如何进入异步引擎。
- **A→B→C Chain:**
  - **A:** PM 中保存 SB、FT、FALA、FDSA、OTX 和 per-core data log；DRAM 中保存每核分配器、动态文件索引和 per-file queue。
  - **B:** 分配由 latest view 执行，释放由 consistent view 提交；两种视图不共享关键分配和索引资源。
  - **C:** create/write/delete 立即更新 DRAM 可见状态并生成 operation node，read 直接查 DRAM 索引，`fsync()` 排空目标队列。
- **Figure refs:** [Figure 3](../analysis/figures/fig-03.png)，总体架构与布局；[Figure 4](../analysis/figures/fig-04.png)，FDS 链维护方案。
- **Dependencies:** 实现 §II-E 提出的 spatial/temporal dependency 解耦。

### §III-E-§III-F Checkpoint, Atomicity, and Recovery

- **Purpose:** 给出延迟一致性在正常后台处理、显式同步、掉电通知和异常恢复下的收敛协议。
- **A→B→C Chain:**
  - **A:** 根据 FoF 窗口和 operation-node 刷写速率推导 checkpoint 周期与批量上限。
  - **B:** op-worker 用 checksum ordering 提交单 inode 状态、用 OTX undo transaction 提交多 inode 状态；故障通知触发多个 flush worker。
  - **C:** 正常挂载恢复已保存分配器；异常挂载撤销事务、扫描 FDSA、校验 inode 映射并重建 latest view。
- **Figure refs:** [Figure 5](../analysis/figures/fig-05.png)，数据持久化、checkpoint 与崩溃点。
- **Dependencies:** 为异步操作引擎补上持久化与恢复语义。

### §III-G-§III-H Collaborated Synchronization and Implementation

- **Purpose:** 优化强制同步路径，使延迟一致性在 mixed strict/nonstrict 工作负载和 FoF 排空时仍可持续。
- **A→B→C Chain:**
  - **A:** HUNTER-naive 的持久双链表需要更新 FDS、链表头和前驱节点，形成多次随机 PM I/O。
  - **B:** HUNTER 将链表路由上下文从 latest view 写入 operation node，PM 仅保留按文件索引顺序组织的单链表。
  - **C:** per-file queue、per-core queue ownership 和及时维护的 gap tree 共同降低队列扫描、锁竞争和恢复扫描成本。
- **Figure refs:** [Figure 4](../analysis/figures/fig-04.png)，naive、vheader、collaborated 三种同步路径。
- **Dependencies:** 优化 §III-E-F 中一致状态推进的服务速率。

### §IV Evaluation

- **Purpose:** 验证前台异步化、同步优化、FoF 排空和恢复开销，并观察并发与 PM 拓扑限制。
- **A→B→C Chain:**
  - **A:** 在真实 Optane DCPMM 上对比七类 PM/DAX 文件系统，覆盖 FIO、Filebench 和 FIU traces。
  - **B:** 分别测量 nonstrict/strict 吞吐、线程扩展、协同同步收益、failure flush 时间和恢复时间。
  - **C:** HUNTER 接近原始 PM 写带宽并提高严格工作负载性能，但高线程数受到 PMM 争用，异常恢复需要全量扫描 FDSA。
- **Figure refs:** [Figure 6](../analysis/figures/fig-06.png)，FIO；[Figure 7](../analysis/figures/fig-07.png)，并发；[Figure 8](../analysis/figures/fig-08.png)，Filebench；[Figure 9](../analysis/figures/fig-09.png)，FIU trace；[Figure 10](../analysis/figures/fig-10.png)，同步性能；[Figure 11](../analysis/figures/fig-11.png)，同步分解；[Figure 12](../analysis/figures/fig-12.png)，故障 flush。
- **Dependencies:** 逐项回答 §III 的机制是否解决 §II 的两个 dilemma。

### §V Discussions and Generality

- **Purpose:** 讨论更多 PMM、不同 FoF 设备及未来 memory-semantic SSD/CXL 设备上的适用性。
- **A→B→C Chain:**
  - **A:** 多 PMM interleaving 可缓解硬件争用，但论文测试机数量有限。
  - **B:** UPS 和 ultracapacitor 都可提供故障通知与剩余供电窗口。
  - **C:** 只要字节寻址接口与粗粒度后端介质仍不匹配，聚合元数据写和延迟一致性的动机仍存在。
- **Figure refs:** 无新增图。
- **Dependencies:** 从 §IV 的 Optane 实验外推设计范围。

### §VI Related Works

- **Purpose:** 将 HUNTER 放在 LFS 回收、异步 I/O、soft updates、PM 文件系统、single-level store 和 FoF 研究谱系中。
- **A→B→C Chain:**
  - **A:** 借鉴 F2FS threaded logging 避免 log cleaning，并继承 soft updates/SoupFS 的异步元数据思想。
  - **B:** 区别于 SoupFS 的共享索引和 HUNTER-naive 的低效同步，HUNTER 强调 view 资源解耦与 FoF 适配。
  - **C:** 与 WSP、Neverlast、Zhuque 等 whole-system persistence 工作相比，本文聚焦文件系统元数据路径和 PM I/O 利用率。
- **Figure refs:** 无。
- **Dependencies:** 依据 §III 机制和 §IV 结果建立研究定位。

### §VII Conclusion

- **Purpose:** 汇总 delayed crash consistency、view decoupling、collaborated synchronization 与 FoF 的整体论点。
- **A→B→C Chain:**
  - **A:** 立即一致的 PM 元数据路径浪费设备带宽。
  - **B:** HUNTER 用解耦的异步视图和 PM-friendly synchronization 推迟一致性。
  - **C:** 实验表明其可提高吞吐，并在所测负载中于 FoF 窗口内排空状态。
- **Figure refs:** 无。
- **Dependencies:** 综合 §§II-VI。
