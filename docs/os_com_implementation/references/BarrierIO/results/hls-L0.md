---
type: Research
title: "Barrier-Enabled IO Stack for Flash Storage - HLS L0"
description: "对 BarrierIO 的背景、问题、根因、核心思想、设计与实验进行证据化分解"
tags: [paper-extract, file-systems, flash-storage, crash-consistency]
status: stable
level: L0
generated: { by: paper-extract, at: "2026-09-25T19:08:48+08:00" }
sources:
  - id: barrierio-fast18
    resource: "/home/zn/Ant/Rust_EXT4/research1/related_work/BarrierIO.pdf"
    title: "Barrier-Enabled IO Stack for Flash Storage"
    retrieved: "2026-09-25T19:08:48+08:00"
---

# 1. Overview

本文针对现代 Linux IO 栈用 Transfer-and-Flush 保证写入持久化顺序所造成的高开销，提出一套面向闪存的 Barrier-Enabled IO Stack。系统利用闪存设备的 cache barrier 能力，协同改造 IO 调度器、命令分发层和 EXT4 日志文件系统，在不等待前序 DMA 传输和 cache flush 的情况下仍保持应用指定的偏序关系。核心组件是 Epoch-based IO Scheduling、Order-Preserving Dispatch 和 Dual-Mode Journaling，并对上提供 fbarrier()、fdatabarrier() 两个只保证顺序而不立即保证持久性的接口。原型覆盖服务器与 Galaxy S6/UFS 移动平台，并通过微基准、文件系统日志、服务器/移动数据库负载及 CrashMonkey 故障注入评估性能与正确性。

**证据：** Abstract（PDF p.2）；§1 Motivation（PDF pp.2-3）；§6 Experiment（PDF pp.11-14）。

# 2. Big Background

闪存设备依靠多通道、多 way、深命令队列和大容量写回缓存持续提高吞吐量；论文指出当时 NVMe SSD 的随机读能力可达 750 KIOPS，约为 HDD 的 4,000 倍。然而，NAND 单元编程时延并未同步改善，甚至会随更密集的制造工艺和多比特单元而恶化，因此能否让主机充分暴露并行度成为性能关键。传统 IO 栈继承自旋转介质时代“主机无法控制持久化顺序”的假设，恰好与闪存的高并行架构冲突。

**证据：** §1 Motivation 对闪存并行性、容量和编程时延趋势的讨论（PDF p.2）；§2.2 将 X != P 追溯到 HDD 机械特性（PDF p.4）；Fig. 1 展示闪存并行度越高，有序写相对无序写的吞吐损失越大（PDF pp.2-3）。

# 3. Small Background

最接近的研究包括：OptFS 将顺序保证与持久性保证分离，但在日志提交与 checkpoint 之间仍依赖 Transfer-and-Flush；Featherstitch 用 patchgroup 表达写入依赖，但实现依赖时仍使用 Transfer-and-Flush；xsyncfs 通过延迟持久化降低 fsync() 开销，却需维护复杂的因果依赖；NoFS 用 backpointer 消除文件系统中的基于顺序的一致性约束，但不支持事务。已有 IceFS、SpanFS、CCFS 等工作提高日志并发度，但每次 journaling session 仍以 Transfer-and-Flush 收尾。BarrierIO 直接扩展设备、块层与文件系统的跨层接口，目标是同时消除 flush 等待和 DMA transfer 等待。

**证据：** §1 Motivation（PDF p.3）；§4.6 Comparison with OptFS（PDF pp.10-11）；§7 Related Work（PDF p.14）。

# 4. Problems

1. **顺序保证破坏设备并行性。** 现有块层在相邻写之间等待 DMA 完成并执行 flush，使命令队列停顿、闪存内部并行度失效，并暴露原始单元编程时延。**证据：** §2.2 Transfer-and-Flush（PDF p.4）。
2. **fsync() 路径包含多轮传输、flush 与上下文切换。** EXT4 的 ordered journaling 需要先传输数据 D，再按序写 JD 和 JC，并在关键边界等待，使应用线程和 JBD 线程反复阻塞/唤醒。**证据：** §2.3 与 Fig. 3（PDF pp.4-5）。
3. **排序语义与持久性语义被耦合。** 应用即使只需建立写入顺序，也只能调用 fsync()/fdatasync() 并等待数据真正持久化。**证据：** §1 Motivation（PDF p.3）；§4.1 Programming Model（PDF p.8）。
4. **传统日志提交是串行活动。** 下一事务通常必须等待前一事务持久化后才能提交，限制多核扩展性。**证据：** §4.2 Dual-Mode Journaling（PDF p.9）；§6.2（PDF pp.12-13）。

# 5. Root Cause

根因是现代 IO 栈仍受 HDD 时代“主机不能控制 persist order”的设计约束：文件系统发出顺序 I、块层分发顺序 D、设备传输完成顺序 X 和最终持久化顺序 P 彼此可能不同，而传统系统只能通过等待传输与强制 flush 间接令 I = P。在闪存已经能够通过 cache barrier 控制 X = P 的条件下，主机栈却没有把该能力贯通到调度、分发和文件系统语义中，因此仍付出不必要的 Transfer-and-Flush 成本。

**证据：** §2.1 定义 I/D/X/P（PDF pp.3-4）；§2.2 给出 (I=P) iff (I=D) and (D=X) and (X=P) 并说明 HDD 假设（PDF p.4）；§3.1 将三项等式分别映射到三个机制（PDF p.5）。

# 6. Key Idea

把闪存 cache barrier 提升为贯穿设备、块层和文件系统的偏序原语，分别以 epoch 调度、ordered dispatch 和 barrier write 保证 I=D、D=X、X=P，从而用 Wait-on-Dispatch 取代 Transfer-and-Flush。

**证据：** §3.1 Design（PDF p.5）；§3.2-§3.4（PDF pp.6-8）；§8 Conclusion（PDF p.14）。

# 7. Design Points

1. **Barrier write 与 cache barrier。** 通过 REQ_ORDERED/REQ_BARRIER 标记请求，并把 barrier 编码为 SCSI 写命令的标志；设备保证 barrier 前传输的数据先于 barrier 后数据持久化，以实现 X=P。无 PLP 的 UFS 原型通过 log-structured in-order recovery 支持该语义。**证据：** §3.1-§3.2（PDF pp.5-6）。
2. **Order-Preserving Dispatch。** 利用 SCSI ordered priority，让后续命令可在前序命令尚未完成 DMA 时立即分发，但设备仍按 barrier 边界服务命令，实现 D=X 并消除 Wait-on-Transfer。**证据：** §3.3 与 Fig. 5（PDF pp.6-7）。
3. **Epoch-Based IO Scheduling。** barrier 将 order-preserving 请求划分成 epoch；调度器允许 epoch 内重排/合并、保持 epoch 间偏序，并允许无关的 orderless 请求跨 epoch 调度，实现 I=D。**证据：** §3.4 与 Fig. 6（PDF pp.7-8）。
4. **Dual-Mode Journaling。** BarrierFS 将日志提交拆为负责发出 JD/JC 的 commit thread 与负责持久化、重试和回收的 flush thread，使 ordering mode 与 durability mode 共用机制，并允许多个事务并发处于 committing 状态。**证据：** §4.2、§4.5 与 Fig. 8（PDF pp.8-10）。
5. **新的同步接口。** fbarrier()/fdatabarrier() 与 fsync()/fdatasync() 覆盖相同数据范围，但建立顺序后即可返回；fdatabarrier() 可作为通用存储屏障。**证据：** §4.1、§4.3（PDF pp.8-9）。

# 8. System & Experiment

1. **实现范围：** 原型修改 Linux 3.10.61/3.10 的块层、IO 调度器和 EXT4/JBD，共约 3 KLOC，并在商用 Galaxy S6 的 UFS 固件中加入 barrier write；测试平台包括 12 核企业服务器、4 核 PC 服务器和 Galaxy S6。**证据：** §3.2（PDF p.6）；§4.4 Implementation（PDF p.10）；§6 Experiment（PDF p.11）。
2. **设备层：** barrier write 的 4-KB 随机有序写达到无序写的约 90%（plain/supercap SSD）和 80%（UFS），而 Transfer-and-Flush 仅为约 0.5%（plain SSD）和 10%（UFS）；barrier write 能让队列深度接近上限。**证据：** §6.1、Fig. 9-10（PDF p.11）。
3. **文件系统层：** BarrierFS 将平均 fsync() 延迟降低约 40%（两类 SSD）和 60%（UFS），并将 99.99th percentile 延迟分别降低约 20%-70%；fxmark 中相对 EXT4 获得约 2x（plain SSD）和 1.3x（supercap SSD）日志吞吐。**证据：** §6.2、Table 1、Fig. 13（PDF pp.12-13）。
4. **应用层：** durability 模式下，varmail 在 plain SSD 上提升 60%，移动 UFS 上 SQLite PERSIST 提升 75%；只要求 ordering 时，相对 EXT4-DR，plain SSD 上 MySQL 达 43x、SQLite 达 73x，UFS 上 SQLite 达 2.8x。**证据：** §6.3-§6.4、Fig. 14-15（PDF pp.13-14）。
5. **正确性：** 修改后的 CrashMonkey 在两个 workload、durability/ordering 模式下各运行 1,000 个用例；BarrierFS 全部保持 clean，而 EXT4 no-barrier 在 ordering 场景出现 453 个失败或 891 个需修复状态。**证据：** §6.5 与 Table 2（PDF p.14）。
