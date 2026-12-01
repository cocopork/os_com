# TLDR — PoWER Never Corrupts: Tool-Agnostic Verification of Crash Consistency and Corruption Detection

**Authors:** Hayley LeBlanc（UT Austin）；Jacob R. Lorch, Chris Hawblitzel（Microsoft Research）；Cheng Huang, Yiheng Tao（Microsoft）；Nickolai Zeldovich（MIT CSAIL & Microsoft Research）；Vijay Chidambaram（UT Austin）
**Venue:** OSDI 2025

## Overview
(1) 论文解决存储系统"崩溃一致性 + 损坏检测"验证难的问题：现有验证方法需要专用逻辑/框架、学习曲线陡、与特定工具绑定，且已验证系统性能未达先进水平。
(2) 核心方法：提出仅依赖标准验证构件（Hoare 逻辑、ghost 变量、量词）的两种工具无关技术——PoWER（把崩溃一致性要求编码进写操作前置条件）与新的介质损坏模型（不限制数据布局的可证明损坏检测）。
(3) 演示：用 Verus 构建验证 PM 键值存储 CAPYBARAKV、用 Dafny 构建验证公证服务 CAPYBARANS；两者均在 1 分钟内验证，且 CAPYBARAKV 性能与未验证的 PM KV 存储相当或更优。

## Big Background
(1) 持久内存（PM）具备字节可寻址与近 DRAM 延迟，但 8 字节细粒度原子写与显式 flush 带来传统块设备没有的崩溃一致与损坏检测新挑战。
(2) 程序验证是保证存储系统韧性的有前景路径，但此前已验证存储系统难以达到先进性能，主流采用率低。
(3) Rust 掀起新一波验证工具浪潮（Verus、Prusti、Creusot 等），为"只要标准 Hoare 逻辑能力"的工具无关验证提供了土壤。

## Small Background
(1) FSCQ / Crash Hoare Logic：为推理崩溃中间状态扩展 Hoare 逻辑，但只被 Rocq 支持、学习曲线陡，且程序需提取到 Haskell/OCaml 运行、性能受限。
(2) VeriBetrKV：用 TLA 风格状态机精化验证 KV 存储，但其损坏检测公理强制"校验和嵌入数据且原子更新"，与许多真实系统（尤其 PM）不兼容。
(3) Perennial / GoJournal：用崩溃不变量把崩溃当并发处理，依赖原子不变量这一高级特性，Dafny 等工具不支持；PoWER 的存储模型即源自 Perennial。

## Problems
(1) 验证崩溃一致性需专用工具或对验证器大改（如 Verus/Dafny 支持 Crash Hoare Logic 需核心语言改动），且学习曲线陡。
(2) 现有可证明损坏检测对数据布局有强假设（校验和必须与数据同存同更），与字节可寻址内存等真实系统不兼容。
(3) 已验证存储系统性能尚未达到先进水平，主流采用率低。

## Root Cause
(1) 崩溃可在函数执行中途任意时刻发生，产生中间状态，而主流 Hoare 逻辑只能描述调用前/完成后的状态。
(2) 为推理中间崩溃状态，先前系统引入新逻辑/框架（CHL、TLA 精化、崩溃不变量），带来工具绑定与成本。
(3) 若把"该写引入的所有可能崩溃状态都必须合法"写成前置条件，则可用标准 Hoare 逻辑推理——无需新逻辑。

## Key Idea
(1) 因为所有新崩溃状态在写调用前即可描述，只需在写方法上增加前置条件"所有结果崩溃状态必须合法"，即可用标准验证构件证明崩溃一致性。
(2) 这与"新增逻辑来描述崩溃"的既有路径根本不同，是"增加前提来约束崩溃结果"。
(3) 该前置条件只需基于标准 Hoare 逻辑、ghost 变量与量词，因此任何支持这些特性的验证器都能使用。

## Design Points
(1) PoWER：写 API 前置条件强制所有新崩溃状态合法，用 ghost 许可令牌表达合法状态集合，注解编译期擦除、零性能开销。
(2) 预言式存储模型（read_state + durable_state 两条字节序列）定义潜在崩溃状态集合，支持 blanket/single-use 许可与多 region 静态分区。
(3) 四类更新（tentative/committing/recovery/in-place）的证明策略与库 lemma，把证明简化为只推理写的位置而非内容。
(4) 新的介质损坏模型 + corruption-detecting Boolean（CDB）原语：不限制校验和与数据存放位置，支持 PM 上带损坏检测的原子更新。

## System & Experiment
(1) 实现两个 PM 验证存储系统：CAPYBARAKV（Verus，键值存储）与 CAPYBARANS（Dafny，公证服务），均基于 PoWER 与损坏模型。
(2) 两个系统均在不到一分钟内验证完成，且 CAPYBARAKV 性能与类似未验证系统竞争。
(3) CAPYBARAKV 已集成进一个使用电池供电 DRAM 的 Azure Storage 原型 Rust 系统。
