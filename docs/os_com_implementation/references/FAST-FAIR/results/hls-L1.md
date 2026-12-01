---
type: Research
title: "Endurable Transient Inconsistency in Byte-Addressable Persistent B+-Tree"
description: "章节论证链、配图与依赖关系草稿"
tags: [paper-extract, persistent-memory, B-tree, crash-consistency]
status: draft
level: L1
generated: { by: paper-extract, at: "2026-10-20" }
sources:
  - id: src-1
    resource: "E:/GGBoy/HSSL/Project/Ant/AchillesFS/relate_works/FAST&FAIR.pdf"
    title: "Endurable Transient Inconsistency in Byte-Addressable Persistent B+-Tree"
    retrieved: "2026-10-20"
---

# Section Dependency Graph

以下为从原文重建的论证结构草稿，不表示作者提供了此图。

```mermaid
graph TD
 A["§1 问题与洞见"] --> B["§2 原子性与顺序约束"]
 B --> C["§3 FAST 节点内更新"]
 C --> D["§4 FAIR 跨节点更新"]
 C --> E["§5 无锁读取与惰性恢复"]
 D --> E
 C --> F["§6 性能与并发评估"]
 D --> F
 E --> F
 B --> G["§7 相关工作与模型边界"]
 F --> H["§8 结论"]
 G --> H
```

# Section-by-Section Flow

| 章节 / PDF 页 | 目的与 A→B→C 论证链 | 图片及依赖 |
|---|---|---|
| Abstract / p.2 | PM 粒度不匹配 → 中间状态可容忍 → 无日志更新与非阻塞读 | 无；总览 |
| §1 Introduction / pp.2–3 | PM 改变存储接口 → 现有优化牺牲局部性或恢复速度 → 提出 FAST/FAIR | 无；引出 §2 |
| §2 B+-tree for Persistent Memory / pp.3–4 | 移位与 COW 成本 → volatile/persist order 不同 → 明确设计必须控制的写顺序 | 无；为 §3 提供硬件前提 |
| §3 Failure-Atomic ShifT / pp.4–6 | 有序移位 → 重复指针标识无效键 → 插入/删除可恢复，并讨论 non-TSO | [Fig.1](../analysis/figures/fig-01.png)，Algorithm 1；依赖 §2 |
| §4 Failure-Atomic In-place Rebalancing / pp.6–7 | 分裂涉及多节点 → sibling 先可达、再截断与更新父节点 → 分裂/合并无需额外更新日志 | [Fig.2](../analysis/figures/fig-02.png)，Algorithm 2；依赖 FAST 和 B-link 思路 |
| §5 Lock-Free Search / pp.7–8 | 并发扫描可能漏过移动条目 → 方向控制与 counter 复查 → 无锁读、隔离级别讨论及写者惰性修复 | Algorithm 3；依赖 §3–4 |
| §6 Experiments / pp.8–12 | 建立基线与 PM 模拟配置 → 分项解释查找/持久化开销 → 混合应用及并发扩展性 | Fig.3–8；检验 §3–5 |
| §7 Related Work / pp.12–13 | 与其他无锁树、persistency 模型、HTM 对比 → 明确写锁和持久化顺序仍必要 → 给出适用边界与未来工作 | 无；补充 §2、§5 的限定 |
| §8 Conclusion / p.13 | 汇总 FAST/FAIR → 强调中间态可读 → 总结无日志、原地更新与无锁搜索 | 无；依赖 §3–7 |

# Evaluation Figure Placement

- [Fig.3](../analysis/figures/fig-03.png) / §6.2：先确定节点大小与扫描方式，解释为什么采用小节点线性扫描。
- [Fig.4](../analysis/figures/fig-04.png) / §6.3：验证保留有序叶节点的范围查询收益。
- [Fig.5](../analysis/figures/fig-05.png) / §6.4：分解插入成本，通过 FAST+Logging 体现 FAIR 的增量。
- [Fig.6](../analysis/figures/fig-06.png) / §6.4–6.5：改变 PM 延迟和 CPU ordering 条件，展示性能边界。
- [Fig.7](../analysis/figures/fig-07.png) / §6.6：在 TPC-C 不同事务配比中观察综合效果。
- [Fig.8](../analysis/figures/fig-08.png) / §6.7：比较线程扩展性，区分无锁读版本与 LeafLocks 版本。

# 论证衔接中应保留的限定

1. §3 的可恢复中间态依赖 §2/§7 的顺序假设，不能把它推广为任意乱序下自动安全。
2. §5 的读取正确性不直接等价于完整事务隔离，§5.1 明确承认 read-uncommitted 的限制。
3. §6.7 对并发中间态的实验支撑并不能替代所有持久化故障模式的检验；该判断属于分析，详见 E3。
