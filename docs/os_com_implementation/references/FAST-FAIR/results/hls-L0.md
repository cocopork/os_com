---
type: Research
title: "Endurable Transient Inconsistency in Byte-Addressable Persistent B+-Tree"
description: "FAST/FAIR 的问题、根因、机制与实验拆解"
tags: [paper-extract, persistent-memory, B-tree, crash-consistency]
status: draft
level: L0
generated: { by: paper-extract, at: "2026-10-20" }
sources:
  - id: src-1
    resource: "E:/GGBoy/HSSL/Project/Ant/AchillesFS/relate_works/FAST&FAIR.pdf"
    title: "Endurable Transient Inconsistency in Byte-Addressable Persistent B+-Tree"
    retrieved: "2026-10-20"
---

# 1. Overview

本文为字节可寻址持久内存上的 B+ 树设计 FAST（Failure-Atomic ShifT）和 FAIR（Failure-Atomic In-place Rebalance），通过有序原地修改与能够容忍中间状态的读取协议，实现无需更新日志的移位和结构调整，并支持无锁读取与惰性恢复。**Evidence:** Abstract、§1，PDF pp.2–3 / 论文 pp.187–188。

# 2. Big Background

持久内存将访问单位从块设备页面转向 CPU load/store 与 cache line，但论文采用的 x86 平台只保证 8-byte 写原子性，cache line 则为 64 bytes。较大的树节点更新无法自然获得整体原子性；CPU 可见顺序和真正落入 PM 的持久化顺序也必须区分。**Evidence:** §1、§2.2，PDF pp.2–4。

# 3. Small Background

既有 wB+-tree 通过追加写、slot-array 和 bitmap 避免有序数组大规模移位，代价是元数据和间接访问；NV-Tree、FP-tree 将部分索引置于易失内存以减少持久化维护，重启时需要重建；B-link tree 的 sibling pointer 为延迟父节点更新提供结构基础。本文保留有序数组，借用 sibling-link 思路，将问题转化为中间状态如何被读者解释。**Evidence:** §1、§4.1、§6 的基线说明，PDF pp.3、6、8–9；论文参考文献 [5][25][34][49]。这些比较是本文自身的定位，非独立复现结论。

# 4. Problems

1. **节点内移位昂贵。** 插入或删除需要移动多个 key-pointer 项，直接逐项持久化会带来大量 flush/fence。**Evidence:** §2.1、§3.1，PDF pp.3–4。
2. **跨节点重平衡难以原子完成。** 分裂涉及新节点、原节点及父节点，日志/COW 引入额外写入与同步。**Evidence:** §4.1，PDF pp.6–7。
3. **读者如何访问尚未完成的更新。** 避免日志后，中间状态可能在并发执行或崩溃后可见；直接使用普通遍历会漏读或错误解释条目。**Evidence:** §3.2、§5，PDF pp.4、7–8。

# 5. Root Cause

B+ 树的逻辑修改横跨多个原子写和缓存行，而传统方案要求整个修改表现为一致状态；这个要求将多字更新与日志、复制和读锁绑定。论文将不变量从“物理布局始终完整”改为“每个可见中间状态都有可识别、可正确读取的逻辑解释”。该方法仍依赖受控持久化顺序，不能容忍任意写重排或任意损坏。**Evidence:** §1 的贡献陈述、§3.2–3.3、§4.1、§7，PDF pp.3–7、13。

# 6. Key Idea

通过安排原子写顺序，让每个中间状态都能由读取协议识别并正确解释，从而在无需更新日志的情况下执行持久 B+ 树的原地修改。**Evidence:** Abstract、§1、§3.2，PDF pp.2–4。

# 7. Design Points

## 7.1 FAST：用重复指针标识暂时无效的键

插入时从右往左移动条目，保留相邻重复指针，使两个相同指针之间的键被读者忽略；写入新的目标指针成为该插入的逻辑提交点。删除时先用相邻指针覆盖目标指针，使键失效，再反方向压缩数组。跨缓存行时有序 flush，并执行必要 fence；这不是“完全不刷缓存”。**Evidence:** §3.1–3.5、Algorithm 1、[Figure 1](../analysis/figures/fig-01.png)，PDF pp.4–6。

## 7.2 FAIR：先保证 sibling 可达，再修改节点边界和父指针

分裂先分配并填充新节点、持久化其内容，再发布并持久化原节点的 sibling pointer，随后将 median pointer 置 NULL 截断原节点，最后向父节点插入分隔键。父节点尚未更新时可以沿 sibling link 查找，重叠数据按范围规则解释。合并/重新分配沿相反思路执行。**Evidence:** §4.1–4.2、Algorithm 2、[Figure 2](../analysis/figures/fig-02.png)，PDF pp.6–7。这里避免的是额外恢复日志，并非分裂时完全不复制条目或不分配节点。

## 7.3 无锁读取：扫描方向、重复指针检查和版本复查

插入阶段读者从左向右扫描，删除阶段从右向左扫描；switch counter 的奇偶指示方向，扫描前后检查计数器是否改变，改变则重试。检查 key 与 pointer 的一致性，并利用 sibling pointer 跨越未完成的结构更新。写线程仍需要写锁。**Evidence:** §5、Algorithm 3、§6.7，PDF pp.7–8、12。

## 7.4 惰性恢复与隔离级别分离

读者跳过可容忍的不一致，不负责修复；后续写者清理重复条目或补全父节点指针。论文的无锁读取模式属于 read uncommitted，可能出现脏读与幻读；为提高隔离，作者另给出叶节点加读锁的版本。**Evidence:** §5.1–5.2，PDF p.8；§6.7，PDF p.12。因此“崩溃后可读”不等于完整数据库事务语义或所有查询均串行化。

# 8. System & Experiment

## 实现与平台

- x86：双 Intel Xeon Haswell-EX E7-4809 v3、64 GB DDR3；使用 Quartz 在 DRAM 上模拟 PM 延迟，假设带宽同 DRAM。§6.1 报告 g++ 4.8.2 与 -O3；§6.7 多线程实验另说明禁用 -O3，理由是编译器重排会影响无锁实现正确性。**Evidence:** PDF pp.9、12。
- non-TSO：Nexus 5 / Snapdragon 800 / 2 GB DDR，使用 dmb 和额外指令模拟 PM 延迟；该平台原子写粒度为 4 bytes，不能把所有实验都描述成 8-byte 写。**Evidence:** §6.5，PDF p.11。
- 基线：wB+-tree、FP-tree、WORT、SkipList；并发实验加入 B-link tree，没有实现 WORT/wB+-tree 的多线程版。**Evidence:** §6、§6.7，PDF pp.8–9、12。

## 实验与主要结果

| 实验 | 论文报告的结果 | 证据及边界 |
|---|---|---|
| 节点大小、查找方式 | 小节点上线性搜索可优于二分；后续默认 512 B，部分实验另有设置 | §6.2 / Fig.3；范围查询使用 1 KB |
| 范围查询 | 相对 SkipList 最高约 20×；比 FP-tree 快 6–27%，比 wB+-tree 快 25–33% | §6.3 / Fig.4；10M keys、PM read 300 ns、1 KB nodes |
| FAIR 的增量效果 | FAST+Logging 比 FAST+FAIR 慢 7–18% | §6.4 / Fig.5；不要误写成所有工作负载的整体收益 |
| PM 延迟变化 | FAST+FAIR 多数配置较强，但 WORT 在高写延迟插入中更快，FP-tree 在较高读延迟下点查询略快 | §6.4 / Fig.6 |
| non-TSO | 相对 wB+-tree 最高 1.61×；低延迟时可能逊于 FP-tree，原因是更多 barrier | §6.5 / Fig.6(c) |
| TPC-C | 在所测 W1–W4 配比中优于比较的索引，作者归因于插入与有序范围访问 | §6.6 / Fig.7；不能推导为完整数据库系统吞吐优势 |
| 多线程 | 16 threads 相对自身单线程：search 约 11.7×、insert 约 12.5×；mixed 最高约 11.44× | §6.7 / Fig.8；不是相对其他树的倍率 |
| 恢复证据 | 通过并发访问中间状态论证即时可用性 | §6.7；未提供系统化掉电注入与重启恢复时间曲线 |

**阅读定位：** 全文见 [full-text.md](../analysis/full-text.md)，图表见 [figures.md](../analysis/figures.md)，评价与未解决问题见 [critical-assessment.md](../analysis/critical-assessment.md)。
