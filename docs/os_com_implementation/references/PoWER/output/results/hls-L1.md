# HLS-L1 — PoWER Section Flow Chain Reconstruction

**Paper:** PoWER Never Corrupts: Tool-Agnostic Verification of Crash Consistency and Corruption Detection (OSDI 2025)
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P2–3）— 目的：建立问题、核心洞察与贡献

- **A** 存储系统须在掉电/介质错误等罕见条件下保持完整；测试无法保证无 bug，验证是有前景路径，但现存验证有三大挑战（专用工具、损坏检测布局假设、性能未达先进）→ 采用率低（P2）。
- **B** 洞察：推理崩溃无需新逻辑，只需在 durable 写方法上增加"所有结果崩溃状态必须合法"的前置条件（可用 Hoare 逻辑+量词表达）；并提出不限制数据布局的损坏模型（P2-3）。
- **C** 用 Verus/Dafny 构建 CAPYBARAKV 与 CAPYBARANS 演示；给出 5 点贡献清单（P3）。
- **图表**：无独立图（贡献列表）。
- **依赖**：→ §2（背景与相关工作）；→ §3（PoWER）；→ §4（损坏模型）。

## §2 Background and Related Work（P3–5）— 目的：对比既有方法，凸显缺口

- **§2.1 Identification of bugs / PM（P4）**
  - **A** 崩溃一致与损坏检测 bug 影响最成熟系统；PM 用 8 字节原子写、显式 flush，且已用于生产（Azure）。
  - **B** 现有测试工具能发现大量 bug 但无法证明其不存在。
  - **C** 需要更强的、形式化的保证方法。
- **§2.2 Formal verification of crash consistency（P4–5）**
  - **A** 崩溃一致性不适合纯 Hoare 逻辑（无法描述函数体中间状态）。
  - **B** 既有路径：CHL（FSCQ，Rocq）、崩溃不变量（Perennial/GoJournal，需原子不变量）、状态机精化（VeriBetrKV/Anvil，TLA 风格）、push-button 验证（Crash refinement）——各需额外能力或基础设施。
  - **C** 对比结论：PoWER 只依赖标准构件，可用任意支持 Hoare 逻辑+ghost+量词的验证器。
- **§2.3 Formal verification of corruption detection（P5）**
  - **A** VeriBetrKV 的损坏检测公理强制"校验和嵌入数据且原子更新"。
  - **B** 该假设对跨块校验、分离存放、PM 均过严。
  - **C** 需要更底层、更灵活的损坏模型。
- **图表**：无。
- **依赖**：← §1；→ §3/§4（本工作方法）。

## §3 Verifying Crash Consistency Using PoWER（P5–9）— 目的：给出 PoWER 技术

- **§3.1 PoWER（P5–7）**
  - **A** 挑战：Hoare 逻辑不能描述函数体中任意时刻的崩溃中间状态。
  - **B** 思路：给 durable 写方法加前置条件，要求所有新崩溃状态合法；用预言式异步存储模型（read_state + durable_state）定义崩溃状态集合；用 ghost 许可令牌表达合法状态。
  - **C** 提供崩溃一致状态的两种规格方式（recovery 函数等价类 / 合法转移对）；blanket 与 single-use 许可；多 region 静态分区。
- **§3.2 Correspondence to other approaches（P7）**
  - **A** 需要证明 PoWER 不牺牲可靠性。
  - **B** 两个机器检查证明：对应 CHL（Rocq，金属逻辑）、对应崩溃不变量（Verus，全机器检查）。
  - **C** 确认 PoWER 与两种既有形式化方法等价/蕴含。
- **§3.3 Strategies for satisfying preconditions（P7–8）**
  - **A** 难点：每次写前证明所有新崩溃状态合法。
  - **B** 四类更新（tentative/committing/recovery/in-place）+ 库 lemma 简化证明（只推理位置非内容）。
  - **C** 降低证明负担，多数崩溃一致性证明可被"写位置"论证吸收。
- **§3.4 Extending PoWER to concurrent contexts（P8–9）**
  - **A** 需要支持并发。
  - **B** Atomic PoWER：引入 durable-resource ghost 状态与完成对象，基于原子不变量；支持并发读（读写锁）与跨区域并发写（分片）。
  - **C** 形成逻辑原子崩溃规格；局限：不支持同区域任意细粒度读写并发。
- **图表**：Listing 1（P5）Verus write 签名；Listing 2（P6）预言存储模型；Listing 3/4（P7）log-append 与 single-use 许可；Listing 5（P9）Dafny tentative-write lemma。
- **依赖**：← §1/§2；→ §5（系统构建）。

## §4 Provably Detecting Corruption（P9–10）— 目的：给出损坏模型与 CDB 原语

- **§4.1 Modeling media corruption（P9）**
  - **A** 需要可证明的损坏检测，但不能像 VeriBetrKV 那样限制数据布局。
  - **B** 设备损坏位掩码模型（人口计数 ≤ 不透明常数 c）+ 可信 CRC 库公理（Hamming 距离 [1,c] ⇒ CRC 不同）。
  - **C** 该模型更底层、更灵活（允许校验和与数据非连续、不同块）。
- **§4.2 Checking for PM corruption（P9–10）**
  - **A** PM 8 字节原子写使"块内 CRC+数据"方案崩溃不安全；NOVA-Fortis 的 Tick-Tock 算法在两种模型下都不正确（CRC 碰撞可掩盖损坏）。
  - **B** 提出 corruption-detecting Boolean（CDB）：8 字节、只能取 CRC(0)/CRC(1)、可原子写入 PM、自检损坏；配合双副本算法实现原子更新。
  - **C** 首个被证明正确的"PM 上带损坏检测的原子更新"算法。
- **图表**：Figure 1（P10）用 CDB 原子更新数据+CRC；Listing 6（P9-10）read 方法损坏说明。
- **依赖**：← §2.3；→ §5（CAPYBARAKV/CAPYBARANS 使用 CDB）。

## §5 Verified Systems（P10–12）— 目的：用两个系统演示方法与多工具支持

- **§5.1 CAPYBARAKV（P10–12）**
  - **A** 目标：首个验证的 PM KV 存储（Verus），支持事务与列表操作。
  - **B** 实现：四持久组件 + 物理 redo journal + CDB 有效行 + COW 更新 + 易失索引；抽象状态 on-abort/on-commit；pmcopy crate 用 Rust 编译器检查布局属性。
  - **C** 两并发变体（读写锁/分片）复用同一 UntrustedKvStoreImpl；展示 atomic PoWER 的开发优势。
- **§5.2 CAPYBARANS（P12）**
  - **A** 目标：公证服务（Dafny）为哈希安全分配逻辑时间戳。
  - **B** 抽象状态（时间戳 + last hash）+ 两个操作（Advance/Sign）；用 CDB 原子更新。
  - **C** 展示 PoWER 跨工具（Dafny）可用。
- **§5.3 Persistent memory model（P12）**
  - **A** 需要可推理崩溃状态的 PM 模型。
  - **B** Verus+Dafny 的预言式 PM 模型（read/durable 两序列），与 PMDK 接口一致（write 用 mov/clflushopt，flush 用 sfence）。
  - **C** 说明模型可能过近似（同一 cache line 8 字节重排）但保守、可移植；PoWER 不绑定特定存储模型。
- **图表**：Table 1（P11）pmcopy trait；Figure 1（P10）CDB 用法。
- **依赖**：← §3/§4；→ §6（评估）。

## §6 Evaluation（P13–15）— 目的：回答验证成本与性能问题

- **A** 两个问题：构建/验证成本（§6.1）、与未验证 PM KV 存储对比（§6.2）。
- **B** 设置：Optane DC PMM、对比 pmem-Redis/pmem-RocksDB/Viper、YCSB、电池供电 DRAM。
- **C** 结果：低 proof-to-code（2.6/2.4）、验证 <1min；CAPYBARAKV 性能相当或更优（微基准、YCSB 单线程优于 Redis/RocksDB、16 线程分片优于全部）；启动较慢（表 3）。
- **图表**：Figure 2（P13-14，a 项操作延迟 / b 列表操作延迟）；Figure 3（P14，a 单线程 / b 16 线程 YCSB）；Figure 4（P15，分片可扩展性）；Table 2（P13，LOC）；Table 3（P15，启动/资源）。
- **依赖**：← §5；→ §7（结论）。

## §7 Conclusion（P15）— 目的：收束

- **A** 提出 PoWER + 新损坏模型 + CDB 三种技术。
- **B** 两个验证系统证明方法工具无关、性能竞争。
- **C** 提供新点：用标准验证构件即可验证崩溃一致与损坏检测。
- **图表**：无。
- **依赖**：← 全部。

---

## 章节依赖图

```dot
digraph power_deps {
    rankdir=TB;
    "Introduction\n(problem + insight)" -> "Background\n(3 challenges + prior work)";
    "Background\n(3 challenges + prior work)" -> "PoWER\n(crash consistency via preconditions)";
    "Background\n(3 challenges + prior work)" -> "Corruption model\n(bitmask + CRC axiom)";
    "PoWER\n(crash consistency via preconditions)" -> "Correspondence\n(CHL + crash invariants)";
    "PoWER\n(crash consistency via preconditions)" -> "Proof strategies\n(tentative/committing/recovery/in-place)";
    "PoWER\n(crash consistency via preconditions)" -> "Atomic PoWER\n(concurrency)";
    "Corruption model\n(bitmask + CRC axiom)" -> "CDB\n(atomic CRC updates on PM)";
    "PoWER\n(crash consistency via preconditions)" -> "CAPYBARAKV\n(Verus KV store)";
    "Atomic PoWER\n(concurrency)" -> "CAPYBARAKV\n(Verus KV store)";
    "Corruption model\n(bitmask + CRC axiom)" -> "CAPYBARAKV\n(Verus KV store)";
    "CDB\n(atomic CRC updates on PM)" -> "CAPYBARAKV\n(Verus KV store)";
    "CDB\n(atomic CRC updates on PM)" -> "CAPYBARANS\n(Dafny notary)";
    "CAPYBARAKV\n(Verus KV store)" -> "Evaluation\n(verification cost + performance)";
    "CAPYBARANS\n(Dafny notary)" -> "Evaluation\n(verification cost + performance)";
    "Evaluation\n(verification cost + performance)" -> "Conclusion\n(takeaway)";
}
```

## 图表引用索引

| 图表 | 内容 | 文件 | 引用位置 |
|---|---|---|---|
| Figure 1 | 用 CDB 原子更新数据+CRC | `fig-01.png` | §4.2, §5.2 |
| Figure 2 | 微基准：a 项操作延迟 / b 列表操作延迟 | `fig-02.png` | §6.2 |
| Figure 3 | YCSB 相对吞吐：a 1 线程 / b 16 线程 | `fig-03.png` | §6.2 |
| Figure 4 | 分片 CAPYBARAKV 线程扩展性 | `fig-04.png` | §6.2 |
| Table 1 | pmcopy crate 的 trait | — | §5.1.1 |
| Table 2 | 各系统 LOC（trusted/spec+proof/exec） | — | §6.1 |
| Table 3 | 启动时间与内存/存储占用 | — | §6.2 |
| Listing 1–6 | Verus/Dafny 规格伪代码 | — | §3, §4 |
