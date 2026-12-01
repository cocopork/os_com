# HLS-L1 — OPIMQ Section Flow Chain Reconstruction

**Paper:** OPIMQ: Order Preserving IO stack for Multi-Queue Block Device（FAST 2025）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Jieun Kim, Joontaek Oh, Juwon Kim, Seung Won Yoo, Youjip Won（KAIST / UW–Madison）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P2–3）— 目的：建立问题、量化挑战与核心洞察

- **A** 存储性能提升约 1800×，源于多命令队列与通道/路并行；但应用为保存储顺序（journaling/log-structured FS/soft-update/事务）只能插入昂贵的 Transfer-and-Flush，抵消并行性（Transfer-and-Flush 时随机写吞吐仅理想值 3.4%，单队列 Wait-on-Dispatch 仅 47%）。
- **B** BarrierFS 用 cache barrier 消除 Transfer-and-Flush 但仅限单队列；多队列 IO 栈需在队列内与跨队列都保证顺序，跨队列因各队列独立调度而极具挑战（HORAE 强加无关顺序、MQFS 负载失衡）。
- **C** 洞察：把顺序保证从派发端转移到设备端——提出 OPIMQ（cache barrier 基础，四组件：Epoch Pinning / Dual-Stream Write / Order-Preserving Mapping Table Update / Sibling-Aware Delayed Mapping），三点贡献（cache barrier 用于多队列 SSD、利用内部并行、缓解顺序开销）。
- **图表**：Figure 1（P2，三机制随机写吞吐 vs 核数）。
- **依赖**：→ §2（背景与相关工作）；→ §3（问题建模）。

## §2 Background and Related Works（P3–6）— 目的：铺垫多队列 IO 栈、存储顺序、既有方案

- **§2.1 Multi-Queue IO Stack（P3–4）**
  - **A** Linux 4.16+ 块设备层每核一个请求队列并静态绑定；NVMe/UFS 导出多命令队列（NVMe 达 64K SQ/CQ 对）。
  - **B** IO 栈四层（文件系统→块设备层→设备侧写回缓存→介质），每层分别完成 Issue/Dispatch/Transfer/Durable/Persist。
  - **C** 结论：多队列是缓解锁竞争、利用并行性的标配结构，但为顺序保证带来新挑战。
- **§2.2 Storage Order Revisited（P4）**
  - **A** 存储顺序是端到端需求，需各层合取式满足部分序；但严格分层使跨层传序/强序几乎不可能。
  - **B** 应用只能用 Transfer-and-Flush 强制顺序（图 3a），抵消深队列/大写回/多通道并行。
  - **C** 结论：若 IO 栈能跨层保持部分序，应用即可免 Transfer-and-Flush。
- **§3.4 Limitations of Existing Work（P6，相关工作对比归入此节呈现）**
  - **A** 既有方案：BarrierFS（cache barrier，单队列）、OPTR（全局单流，无法并行）、HORAE/RIO（PMR 记序，HORAE 全局流强加无关顺序、RIO 同局限）、ccNVMe/MQFS（每线程一流，无流间顺序、fsync 过多事务+flush 洪水）。
  - **B** Table 1 对比：仅 OPIMQ 支持多队列设备+多流+流内/流间依赖+无 PMR。
  - **C** 定位：OPIMQ 补全"多队列+流间顺序"空白。
- **图表**：Figure 2（P3，多队列 IO 栈概念，SQ 提交队列）；Figure 3（P4，Transfer-and-Flush vs Wait-for-Dispatch）；Table 1（P6，各顺序保持技术对比）。
- **依赖**：← §1；→ §3（问题建模）、§4/§5（设计）。

## §3 Problem Formulation（P4–6）— 目的：定义 stream/epoch、两类顺序问题与动机实验

- **§3.1 Model（P4–5）**
  - **A** 定义 stream（同一线程的 IO 请求集）、ordered/unordered write、epoch（可相互重排/合并的有序写集合，cache barrier 定界）、`→` 表示 epoch 顺序。
  - **B** 写盘四来源：pdflush/JBD/sync()/fsync()，其中 fsync 与周期 journal 提交产生 ordered write。
  - **C** 形式化基础：epoch 间顺序约束即存储顺序问题核心。
- **§3.2 Intra-Stream Storage Order Guarantee（P5）**
  - **A** work-stealing 使同一流散落到多队列（streambounce），epoch 可被拆（epoch split）。
  - **B** barrier-EXT4 示例：JBD 线程迁移后 JC 与 JL 请求分处两队列，round-robin 服务可能使 JC 先于部分 JL 持久，顺序被破坏。
  - **C** 动机实验：varmail 20 线程下 JBD 线程约每 120ms 迁移一次（60s 内 532 次）——streambounce 是常态。
- **§3.3 Inter-Stream Storage Order Guarantee（P5–6）**
  - **A** 不同线程的写请求间可存在顺序依赖（流间），如 fsync 调用者线程 vs JBD 线程：`{D1,D2,D3}→{JC}`。
  - **B** 多对一依赖：一个跟随流可有多个前导流（EXT4 复合事务中多个 fsync 调用者 vs 单一 JC）。
  - **C** 动机实验：varmail 40 线程，事务提交平均依赖 17 个线程——流间依赖普遍且多变。
- **图表**：Figure 4（P5，streambounce 与流内顺序）；Figure 5（P5，JBD 线程 CPU 迁移实际）；Figure 6（P5，fsync 调用者与 JBD 的流间依赖）；Figure 7（P6，流间依赖度分布）。
- **依赖**：← §2；→ §4（设计）、§5（FTL）。

## §4 OPIMQ: Design and Implementation（P6–9）— 目的：给出宿主侧设计（目标、概览、OP-EXT4、块层、流内/流间）

- **§4.1 Design Goals（P6–7）**
  - **A** 三目标：免 Transfer-and-Flush 保顺序、充分利用块层多请求队列、充分利用设备多命令队列。
  - **B** 用 cache barrier 保证块间顺序（EXT4 journaling、F2FS node/data 块）；文件系统无关，可移植任意 FS。
  - **C** 与既有方案对比：不把依赖请求放单队列、不 pin 线程，只在相关请求间施加部分序。
- **§4.2 Design Overview（P7）**
  - **A** OPIMQ 四层（FS/块层/驱动/FTL）；FS 标注 ordered/barrier 两标志；块层分配 `<stream id, epoch id>`；驱动用 NVMe 命令 8 字节未用空间存两对 id。
  - **B** 用 barrier write 命令（NVMe 命令未用位作 barrier 标志）替代独立 cache barrier，省命令队列空间与派发延迟。
  - **C** 设备端 OPFTL 依 `<stream id, epoch id>` 与 barrier 标志按序持久。
- **§4.3 OP-EXT4 Filesystem（P7–8）**
  - **A** EXT4 移植为 OP-EXT4；fsync() 三 epoch（脏页/JL/JC），应用线程建第一 epoch、JBD 建后两 epoch；最后一请求设 barrier。
  - **B** 应用线程派发脏页后不等待完成即唤醒 JBD；JBD 派发 JL 后不等待即派发 JC；flush 命令单独成 epoch。
  - **C** 提供 `fbarrier()`/`fdatabarrier()`（fsync/fdatasync 的顺序保持对应物，只保派发不保持久）。
- **§4.4 Block Device Layer（P8）**
  - **A** 块层为每写请求在 struct bio 上定义 stream id/epoch id；有序写用进程 ID 作 stream id，无序写为 0；每流维护 epoch 计数器（放 task_struct）。
  - **B** barrier write 到达时分配当前 epoch 计数并自增。
  - **C** 宿主侧顺序标记基础设施完成。
- **§4.5 Guaranteeing Intra-Stream Storage Order（P8）**
  - **A** 宿主把同 epoch 写请求聚类到同请求队列，设备负责队列间 epoch 顺序；work-stealing 造成 epoch split。
  - **B** **Epoch Pinning**：请求队列从绑 CPU 改为绑线程（CRQ）；有活跃 epoch 时线程迁移不更新 CRQ，epoch 定界后再更新；spinlock 保护。
  - **C** 同 epoch 请求稳定在单一请求队列，避免提前定界破坏顺序。
- **§4.6 Guaranteeing Inter-Stream Storage Order（P8–9）**
  - **A** 前导流/跟随流概念；**Dual-Stream Write**（两对 `<stream id,epoch id>`，同属两流）表达流间依赖；多对一分解为一对一合取。
  - **B** 前导 epoch 创建时增强上跟随流的 `<stream id,epoch id>`（跟随流 ID 由文件系统提供，如 JBD 线程进程 ID）；dual-stream write 放前导流请求队列。
  - **C** 宿主侧流间依赖表达完成，交由 OPFTL 保证持久顺序（图 8）。
- **图表**：Figure 8（P9，dual-stream write 概念与 OPFTL 处理）；Listing/代码段无独立图。
- **依赖**：← §2/§3；→ §5（OPFTL）、§6（崩溃一致性）。

## §5 Order Preserving FTL（P9–11）— 目的：给出设备端 OPFTL 设计（映射表按序更新 + 双流协调）

- **§5.1 Design Overview（P9–10）**
  - **A** OPFTL 以任意顺序冲刷写回缓存（利用内部并行），但控制映射表更新顺序使数据块按序持久。
  - **B** epoch 四状态：active/closed/durable/mapped；有序写仅当前导 epoch 映射全更新才更新；dual-stream 写需两流前导 epoch 都映射后才更新。
  - **C** 设备端顺序持久机制确立。
- **§5.2 Order Preserving Mapping Table Update（P10）**
  - **A** 冲刷时查 mappable 标志：无序写直接更新；有序写需前导 epoch mapped；dual-stream 写需两流前导 epoch 都 mapped。
  - **B** 未 mappable 的条目入 delayed mapping list（`<LPN,PPN,epoch id,sibling>`）；每流维护 stream object（epoch 集、RPE、delayed mappings）。
  - **C** 流内顺序由"后一 epoch 映射更新仅在前一 epoch mapped 之后"保证。
- **§5.3 Sibling-Aware Delayed Mapping（P10–11）**
  - **A** dual-stream 写在两流 delayed mapping 列表各插互为 sibling 的条目（同一 `<LPN,PPN>`）。
  - **B** 周期性扫描：前导 epoch mapped 且单流（sibling=NULL）→ 更新映射并删除；dual-stream（sibling≠NULL）→ 置对方 sibling 为 NULL 并删除，等另一条也满足后才真正更新。
  - **C** 映射表只在双流写满足两流顺序时才更新，流间顺序得以保证（图 10）。
- **图表**：Figure 9（P10，epoch 状态转移图）；Figure 10（P11，sibling-aware delayed mapping 示例）。
- **依赖**：← §4；→ §6（崩溃一致性验证）、§7（评估）。

## §6 Crash Consistency（P11）— 目的：验证顺序保证不破坏崩溃一致性

- **A** 用修改版 CrashMonkey（识别 cache barrier 定界 epoch）跑 rename_root_to_sub、create_delete。
- **B** 每负载 1000 崩溃态，OP-EXT4 全部通过。
- **C** 保证：崩溃发生在一 epoch 完全持久前 → 后续 epoch 不会持久。
- **图表**：无独立图。
- **依赖**：← §4/§5；→ §7（评估支撑）。

## §7 Evaluation & §8 Conclusion（P11–13）— 目的：量化性能、收束

- **§7 Evaluation（P11–13）**
  - **A** 平台：40 核 DELL R740XD、Samsung 980 Pro（+1.05% 模拟 OPFTL）、Cosmos+OpenSSD 实测 OPFTL；Docker 多容器云场景，容器数递增至饱和。
  - **B** 结果：varmail/dbench/sysbench 40 容器时 OPIMQ 较 EXT4 快 1.1×/2.8×/2.9×、较 MQFS 5.2×/6.1×/约 1×（饱和吞吐 1.8×）；fsync 延迟 OPIMQ 2.2ms vs EXT4 6.7ms、尾延迟 99.99 分位 EXT4 是 OPIMQ 的 2.1×/3.2×/1.5×；Epoch Pinning 近零开销（99.99% epoch 单请求、split 6/0/0 次）；OPFTL 吞吐 -1.05%、延迟相近；CPU 负载平衡优于 ccNVMe。
  - **C** 结论：OPIMQ 充分用满所有 CPU 与请求队列，三负载全面最优。
- **§8 Conclusion（P13）**
  - **A** OPIMQ 用 stream/epoch 概念在多队列环境保持写顺序。
  - **B** 容器场景 varmail/dbench/sysbench 提升 2.9×/2.8×/2.9×。
  - **C** 存储中心化方法为宿主省去等待数据块传输与 flush 的开销。
- **图表**：Figure 11（P12，三负载吞吐 vs 容器数，a/b/c）；Figure 12（P12-13，fsync 延迟分解）；Figure 13（P12，Epoch Pinning 吞吐）；Figure 14（P13，命令分布 vs SQ）；Figure 15（P13，CPU 负载平衡）；Table 2（P12，尾延迟）；Table 3（P13，OPFTL 开销）。
- **依赖**：← §4/§5/§6；→ 结束。

---

## 依赖图（dot）

```dot
digraph OPIMQ_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(问题+量化+洞察)"];
  s2 [label="§2 Background\n(多队列/存储顺序/相关工作)"];
  s3 [label="§3 Problem Formulation\n(stream/epoch+两类顺序+动机)"];
  s4 [label="§4 OPIMQ Design\n(宿主侧: Epoch Pinning/Dual-Stream)"];
  s5 [label="§5 OPFTL\n(设备侧: 映射序+双流协调)"];
  s6 [label="§6 Crash Consistency"];
  s7 [label="§7 Evaluation\n(吞吐/延迟/开销)"];
  s8 [label="§8 Conclusion"];

  s1 -> s2 -> s3 -> s4 -> s5;
  s4 -> s6;
  s5 -> s6;
  s6 -> s7;
  s7 -> s8;
  s2 -> s3 [style="dotted"];   // 相关工作表 Table1 对比
  s3 -> s5 [style="dotted", label="流间依赖→OPFTL"];  // 设计闭环
}
```

---

## 图表索引（E0 提取，18 图 + 7 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | 三机制随机写吞吐 vs 核数（动机） | P2 | `figures/fig-01.png` ✅ |
| Figure 2 | 多队列 IO 栈概念（SQ 提交队列） | P3 | `figures/fig-02.png` ✅ |
| Figure 3 | Transfer-and-Flush vs Wait-for-Dispatch | P4 | `figures/fig-03.png` ✅ |
| Figure 4 | Streambounce 与流内顺序（barrier-EXT4） | P5 | `figures/fig-04.png` ✅ |
| Figure 5 | JBD 线程 CPU 迁移实际（varmail 20 线程） | P5 | `figures/fig-05.png` ✅ |
| Figure 6 | fsync 调用者与 JBD 的流间依赖 | P5 | `figures/fig-06.png` ✅ |
| Figure 7 | 流间依赖度分布（varmail 40 线程） | P6 | `figures/fig-07.png` ✅ |
| Figure 8 | Dual-Stream Write 概念与 OPFTL 处理 | P9 | `figures/fig-08.png` ✅ |
| Figure 9 | Epoch 状态转移图（active/closed/durable/mapped） | P10 | `figures/fig-09.png` ✅ |
| Figure 10 | Sibling-Aware Delayed Mapping 示例 | P11 | `figures/fig-10.png` ✅ |
| Figure 11 | varmail/dbench/sysbench 吞吐 vs 容器数 | P12 | `figures/fig-11.png` ✅ |
| Figure 12 | fsync 延迟分解（T_HOST/T_DMA/T_Flush/T_FUA） | P12–13 | `figures/fig-12.png` ✅ |
| Figure 13 | Epoch Pinning 吞吐（有无对比） | P12 | `figures/fig-13.png` ✅ |
| Figure 14 | 命令分布 vs 40 提交队列（Epoch Pinning 负载平衡） | P13 | `figures/fig-14.png` ✅ |
| Figure 15 | CPU 负载平衡：OPIMQ vs ccNVMe | P13 | `figures/fig-15.png` ✅ |
| Table 1 | 不同顺序保持技术对比（PMR 等） | P6 | 文本 |
| Table 2 | fsync 尾延迟（EXT4 vs OPIMQ） | P12 | 文本 |
| Table 3 | OPFTL 开销（OpenSSD，5 流） | P13 | 文本 |

> 注：E0 提取 18 图，其中部分图为截断/混合图表（如 fig-03 含 3a/3b 子图）；其余 3 张表（未列入的 4 张表）来自附录或内联数据，已在 `figures.md` 中列出。
