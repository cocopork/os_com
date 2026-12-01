# HLS-L0 — PoWER Never Corrupts: Tool-Agnostic Verification of Crash Consistency and Corruption Detection

**Venue:** 19th USENIX Symposium on Operating Systems Design and Implementation (OSDI 2025), pp. 839–852
**Authors:** Hayley LeBlanc (UT Austin); Jacob R. Lorch, Chris Hawblitzel (Microsoft Research); Cheng Huang, Yiheng Tao (Microsoft); Nickolai Zeldovich (MIT CSAIL & Microsoft Research); Vijay Chidambaram (UT Austin)
**Source:** `research1/related_work/PoWER.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-14

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

PoWER 提出两种仅依赖**标准验证构件**（Hoare 逻辑、ghost 变量、量词）即可证明存储系统"崩溃一致 + 可检测损坏"的**工具无关**验证技术，从而摆脱对专用验证框架（如 Crash Hoare Logic、TLA 风格推理）的依赖。其一是 **PoWER（Preconditions on Writes Enforcing Recoverability）**，把崩溃一致性要求编码进存储 API write 方法的前置条件：开发者需证明每次写引入的所有可能崩溃状态都是合法的。其二是**新的介质损坏模型**，允许在任意数据布局下形式化证明损坏检测（不要求校验和与数据同存）。为演示，作者用 **Verus** 构建并验证了 PM 键值存储 **CAPYBARAKV**，用 **Dafny** 构建并验证了公证服务 **CAPYBARANS**；两者均在 1 分钟内验证完毕，且 CAPYBARAKV 性能与未验证的 PM KV 存储相当或更优。论文还提出 **corruption-detecting Boolean (CDB)**，一种在 PM 上原子更新 CRC 的新原语。

- 证据：Abstract (P2) "We present two new verification techniques that rely only on standard constructs provided by most verification tools such as Hoare logic, ghost variables, and quantifiers… we introduce PoWER… a novel approach to verifying crash consistency… a new model of media corruption for provable corruption detection… we build two verified storage systems, a key-value store and a notary service, using two different verification frameworks."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **持久内存（PM）存储系统的兴起**：PM 提供字节可寻址、近 DRAM 延迟的持久存储，但其 8 字节细粒度原子写与显式 flush 语义带来了传统块设备没有的崩溃一致与损坏检测挑战；Azure Storage 等云服务已在生产中使用 PM。
- 证据：§2.1 (P4) "Persistent memory devices provide byte-addressable durable storage at near-DRAM latencies… PM uses fine-grained atomic writes (8 aligned bytes)… cloud services like Azure Storage already use PM in production."

(2) **存储系统正确性的形式化验证运动**：继测试工具（只能发现 bug）之后，程序验证用机器检查的证明保证韧性，代表有 FSCQ、VeriBetrKV、IronFleet、Perennial/GoJournal 等；但此前验证存储系统难以达到先进性能，主流采用率低。
- 证据：§1 (P2) "Program verification offers a promising alternative… verified storage systems have not been able to achieve state-of-the-art performance thus far… mainstream adoption of verification for storage systems has been low."

(3) **Rust 语言与类型化/验证工具生态的汇聚**：Rust 掀起新型验证工具浪潮（Verus、Prusti、Creusot 等），PoWER 面向这些"只要标准 Hoare 逻辑能力"的工具设计，预期未来验证工具革新将以新语言/验证器形式出现。
- 证据：§2.2 (P5) "based on the recent influx of Rust-based verification tools, we expect that future improvements in verification tooling may come in the form of new languages and verifiers."

---

## 3. Small Background（直接延伸的具体前作）

(1) **FSCQ / Crash Hoare Logic (CHL)**：CHL 扩展 Hoare 逻辑加入"崩溃条件"（基于分离逻辑）以描述中间磁盘状态；但只被 Rocq 工具支持、学习曲线陡，且 Rocq 程序需提取到 Haskell/OCaml 才能运行，性能受限。
- 证据：§2.2 (P4) "Crash Hoare logic (CHL) is used by FSCQ… CHL extends traditional Hoare reasoning with crash conditions… currently only supported by Rocq-based verification tools… Rocq programs can only be run by first extracting them to Haskell or OCaml, which limits their run-time performance."

(2) **VeriBetrKV / 状态机精化（TLA 风格）**：VeriBetrKV 给 Dafny 添加 TLA 风格推理，把存储系统建模为状态机做精化证明；其损坏检测公理强制"校验和嵌入数据且原子更新"，与许多真实系统（尤其 PM 字节可寻址内存）不兼容。
- 证据：§1 (P3) "The only verified storage system supporting corruption detection, VeriBetrKV, assumes that the checksum is embedded with the data, and that both are updated atomically… this is not true of many real-world storage systems"; §2.2 (P4) "VeriBetrKV applies the technique [state machine refinement]… developers need to reason about low-level sequences of steps and write refinement proofs."

(3) **Perennial / GoJournal（崩溃不变量）**：把崩溃安全当作并发问题（崩溃=线程停止+恢复线程启动），用崩溃不变量建立在原子不变量之上；原子不变量是高级特性，Dafny/Prusti/Creusot 等不支持。PoWER 的预言式存储模型即源自 Perennial 的 prophecy-based asynchronous disk model。
- 证据：§2.2 (P4) "GoJournal and other systems built on top of Perennial reason about crash safety as a form of concurrency… Perennial formalizes crash reasoning using crash invariants"; §3.1 (P5) "The storage model we use is based on the prophecy-based asynchronous disk model used in Perennial."

---

## 4. Problems（论文解决的具体问题）

(1) **验证崩溃一致性需专用工具/专用逻辑**：现有方法（CHL、TLA 风格、崩溃不变量）要么要求修改/扩展验证器（Rocq、Dafny 大改），要么学习曲线陡、与特定工具绑定——通用验证工具（Dafny、Verus、Prusti、Creusot）不能直接用。
- 证据：§1 (P2) "verifying crash consistency requires specialized tools that exacerbate the learning curve for verification"; §2.2 (P4) "Languages like Verus and Dafny would require a substantial overhaul, including changes to the core language, to support CHL."

(2) **可证明的损坏检测受数据布局强假设限制**：VeriBetrKV 要求校验和与数据同放、跨块不可校验、分离存放不被允许——与许多真实系统（尤其 PM）不兼容。
- 证据：§1 (P3) "prior work on provably detecting corruption makes strong assumptions about data layouts that are not compatible with all systems"; §2.3 (P5) "VeriBetrKV does not allow checksumming data across blocks, and precludes storing the checksum separately from the data."

(3) **PM 的细粒度原子写使"数据+CRC 原子更新"不可能**：传统块设备把 CRC 存在块内，PM 8 字节原子写无法保证 CRC 与任意数量数据原子写入。
- 证据：§4.2 (P9) "PM's finer write granularity (8 aligned bytes) makes this technique crash-unsafe, as the hardware does not guarantee that the CRC will be written atomically with any non-trivial amount of data."

(4) **已验证存储系统性能尚未达先进水平**，主流采用率低。
- 证据：§1 (P2) "verified storage systems have not been able to achieve state-of-the-art performance thus far… mainstream adoption of verification for storage systems has been low."

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

崩溃一致性与损坏检测的验证之所以难，根源在于**崩溃可在函数执行中途任意时刻发生**，而主流验证工具基于的 Hoare 逻辑只能描述"调用前（前置条件）与完成后（后置条件）"的状态，无法直接描述函数体内部的中间状态——而崩溃恰产生这些中间状态。为推理这些中间状态，先前的验证系统纷纷引入超越标准验证器能力的新框架/逻辑（CHL、TLA 状态机、崩溃不变量），从而带来学习曲线、工具绑定与性能损失。PoWER 的根本洞察是：**不需要新的逻辑来"描述"崩溃状态，只需要在写操作上增加一个前置条件，要求开发者"证明"该写引入的所有可能崩溃状态都合法**——这可用标准 Hoare 逻辑 + ghost 变量 + 量词表达，且写入的"位置"而非"内容"往往足以完成证明（如写到不可达地址即为 tentative 写）。
- 证据：§3 (P5) "The idea behind PoWER is to give a method that performs durable updates a storage handle with a special API that ensures storage is always in a consistent, recoverable state. To do this, we add a single precondition to the API's write method, which requires all new crash states introduced by the write to be crash consistent… This is possible because one can describe all new crash states introduced by a write before it is invoked."

---

## 6. Key Idea（1 句话）

因为所有新崩溃状态在写操作被调用前即可描述，PoWER 仅用标准 Hoare 逻辑在前置条件中要求"该写引入的所有潜在崩溃状态均合法"，从而以工具无关的方式验证崩溃一致性；并配以一个不限制数据布局的介质损坏模型，实现可证明的损坏检测。

- 证据：§1 (P2) "The key insight behind PoWER is that new forms of logic or TLA-style reasoning are not required to reason about crashes; we can instead add a precondition to methods that perform durable updates stating that all resulting crash states must be legal. This can be done with Hoare logic and quantifiers, which are supported by most verification tools."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — PoWER：前置条件编码可恢复性**。在存储 API 的 write 方法上增加前置条件：所有由该写可能引入的崩溃状态都必须被许可（合法）。在 Verus 中用不可伪造的 ghost 许可令牌 `perm` 表达"许可状态集合"；调用 write 时开发者须提供满足前置条件的证明。注解在编译期擦除，无性能开销。
- 证据：§3.1 (P5) "The new precondition introduced by PoWER is on lines 5–8; it requires that all newly introduced potential crash states are permitted… In Verus, we express the set of permitted states with an unforgeable ghost… permission token perm."; (P6) "all annotations involved in ensuring preconditions on writes are erased at compile time."

(2) **DP2 — 预言式异步存储模型 + 许可策略**。状态仅含两条字节序列：read_state（含可能丢失的未完成写）与 durable_state（最终会持久化的子写）；写把整写应用到 read_state、并把"非确定选择的块粒度子写"应用到 durable_state。崩溃状态集合由该存储模型定义（原子写粒度、对齐）。支持 blanket 许可（可复用，如恢复等价状态转移）与 single-use 许可（一次性状态变更），并可静态分区为多个 PoWER region 模块化推理。
- 证据：§3.1 (P5-7) "The state consists of only two byte sequences: the read state and the durable state… A write operation applies the entire write to the read state and a nondeterministically chosen subset of chunk-granularity subwrites to the durable state"; Listing 2; §3.2 关于 blanket/single-use 许可 (P7)。

(3) **DP3 — 四类更新与证明策略库**。把持久更新分为 tentative / committing / recovery / in-place 四类，为每类提供库 lemma（Verus + Dafny），把"证明每次写都满足 PoWER 前置条件"简化为"只推理写的位置而非内容"。例：tentative 写只需证明其修改地址在恢复期不可达；committing 写只需考虑"被丢弃或被应用"两个崩溃状态。
- 证据：§3.3 (P7-8) "We classify durable updates into four categories—tentative, committing, recovery, and in-place—and provide strategies to prove the crash consistency of each category"; Listing 5 (Dafny lemma)。

(4) **DP4 — 不限制数据布局的介质损坏模型 + 损坏检测布尔 (CDB)**。设备含每存储位一位的损坏位掩码（1 表示读到任意位），人口计数有界为不透明常数 c；可信 CRC 库公理保证"Hamming 距离在 [1,c] 的任意两字节序列 CRC 不同"，从而 CRC 检查可决定性证明损坏与否。该模型比 VeriBetrKV 更底层、更灵活（允许校验和与数据不连续、不同块）。**CDB** 是 8 字节整数、只能取两个精心选取的值（CRC(0)/CRC(1)），可相对崩溃原子写入 PM、无需单独 CRC 即可自检损坏；配合双副本+CRC 算法实现 PM 上带损坏检测的原子更新（第一个被证明正确的此类算法）。
- 证据：§4.1 (P9) "The device has a corruption bitmask with one bit per storage bit… the population count of the bitmask is bounded by a constant c… an axiom stating that any two byte sequences with Hamming distance in [1,c] have different CRCs"; §4.2 (P9-10) "The corruption-detecting Boolean (CDB) is an 8-byte integer that can only take on two specific values… we use CRC(0) and CRC(1)… To our knowledge, ours is the first proven-correct algorithm for atomic updates on PM with corruption detection."

(5) **DP5 — Atomic PoWER：扩展到粗粒度并发**。在支持并发推理的工具（如 Verus）中，引入基于 Perennial "durable resources" 的 ghost 状态与完成对象（completion object），使 PoWER 接口成为逻辑原子崩溃规格；支持并发读（读写锁）与跨静态分区的并发写（分片）。不支持同一区域上任意细粒度读写并发。
- 证据：§3.4 (P8-9) "we extend PoWER to support Perennial-style reasoning about crash safety using atomic invariants… together we call atomic PoWER… we introduce ghost state representing the durable state of persistent storage… the notion of a completion object"; 限制见 (P9)。

---

## +1 System & Experiment（如何实现与评估）

**系统（验证规模与形态）**：两个 PM 验证存储系统，均基于 PoWER 与损坏模型。
- **CAPYBARAKV**（Verus）：嵌入式 PM KV 存储，键→(item + list of elements)，四个持久组件（main table / item table / list-element table / journal），抽象状态为 on-abort 与 on-commit 两张映射；用物理 redo journal、copy-on-write 更新、CDB 标记有效行、易失 HashMap 索引与自由表。配套 **pmcopy** 可信 Rust crate：用 Rust 编译器检查 Verus 无法检查的编译器生成类型/布局属性（#[repr(C)] + #[derive(PmCopy)]），并在编译器布局变化时通过静态断言立即暴露不一致。另有读写锁并发版与分片并发版（atomic PoWER）。
- **CAPYBARANS**（Dafny）：公证服务，为哈希安全分配逻辑时间戳，抽象状态为当前时间戳+last hash，用 CDB 原子更新。
- 规模：CAPYBARAKV 共 5244 行 trusted、14255 行 spec+proof、5531 行可执行代码；CAPYBARANS 414/673/278；proof-to-code 比 2.6（KV）/2.4（NS）。
- 证据：§5 (P10-12), Table 2 (P13)。

**评估设置**：双 socket 32 物理核、128GB 内存、128GB Intel Optane DC PMM，Debian Trixie + Linux 6.12.10；对比 pmem-Redis、pmem-RocksDB、Viper（均未验证 PM KV 存储）；另在 Azure Storage 20GiB 电池供电 DRAM（Windows）上评估 CAPYBARAKV。
- 证据：§6.2 (P13) 实验设置。

**关键结果**：
- 验证时间：CAPYBARAKV 54s（1 线程）/ 23s（8 线程）；CAPYBARANS 12s；开发成本：CAPYBARAKV 约 1.5 人年。
- 微基准：CAPYBARAKV 对 pmem-RocksDB 所有操作达到相当或更优延迟（得益于 <64B 日志项与快速哈希索引）；pmem-Redis 因客户端-服务器通信延迟最高。
- YCSB：单线程显著优于 pmem-Redis 与 pmem-RocksDB、与 Viper 相当；16 线程分片版优于所有对比系统（包括 Viper）。
- 电池供电 DRAM：操作最多快 2×，且性能模式相似。
- 启动时间：CAPYBARAKV 空 7s / 满 53s（慢于 pmem-Redis/RocksDB，因需重建内存索引）；内存占用 2.8GiB。
- 证据：§6.1 (P13) "it takes 54 seconds to verify CAPYBARAKV with 1 thread and 23 seconds with 8 threads… 12 seconds to verify CAPYBARANS"; §6.2 (P13-15) 微基准/YCSB/Table 3。

**局限**：依赖"大多数而非所有"验证器的量词支持（Yggdrasil、TPot 不支持）；不支持同一区域任意细粒度并发；CAPYBARAKV 需静态分配存储、不支持动态扩容、易失索引全量驻留内存；正确性依赖规格、验证器与编译器本身正确。
- 证据：§1 (P3) "Highly-automated tools like Yggdrasil and TPot have limited support for quantifiers… it does not support arbitrary fine-grained concurrency involving concurrent writes to the same storage region."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P2) |
| Big Background | §1/§2.1 (P2, P4), §2.2 (P5) |
| Small Background | §2.2 (P4), §1 (P3), §3.1 (P5) |
| Problems | §1 (P2-3), §2.2 (P4), §2.3 (P5), §4.2 (P9) |
| Root Cause | §3 (P5) |
| Key Idea | §1 (P2) |
| Design Points | §3.1 (P5-7), §3.3 (P7-8), §4.1/4.2 (P9-10), §3.4 (P8-9) |
| System & Experiment | §5 (P10-12), Table 2 (P13), §6.1–6.2 (P13-15), Table 3 (P15) |
