# Specifying and Checking File System Crash-Consistency Models — TL;DR

**Venue:** ASPLOS 2016
**Authors:** James Bornholt, Antoine Kaufmann, Jialin Li, Arvind Krishnamurthy, Emina Torlak, Xi Wang（University of Washington）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

把内存一致性模型的思想搬到文件系统——用 litmus tests（可读的示例性契约）与 axiomatic/operational 形式规范（可自动化推理的完整契约）精确描述"崩溃时文件系统可能处于的状态集合"，并配 FERRITE 工具包实证验证，从而让应用开发者能验证/合成崩溃安全程序。

---

## Abstract 分解

(1) 主张：应用依赖持久存储在系统崩溃后恢复状态，但 POSIX 文件系统接口没有定义崩溃的可能结果；因此应用编写者难以正确理解文件系统操作之间的顺序与依赖，这可能导致应用状态损坏，最坏情况下造成灾难性数据丢失。
- 原文线索："Applications depend on persistent storage to recover state after system crashes. But the POSIX file system interfaces do not define the possible outcomes of a crash. As a result, it is difficult for application writers to correctly understand the ordering of and dependencies between file system operations, which can lead to corrupt application state and, in the worst case, catastrophic data loss."

(2) 主张：本文提出崩溃一致性模型，类比内存一致性模型，用来描述文件系统在崩溃时的行为；模型既包括 litmus tests（展示允许和禁止的行为），也包括 axiomatic 与 operational 形式规范。
- 原文线索："This paper presents crash-consistency models, analogous to memory consistency models, which describe the behavior of a file system across crashes. Crash-consistency models include both litmus tests, which demonstrate allowed and forbidden behaviors, and axiomatic and operational specifications."

(3) 主张：提出开发崩溃一致性模型的形式框架，以及一个叫 FERRITE 的工具包，用来针对真实文件系统实现验证这些模型。
- 原文线索："We present a formal framework for developing crash-consistency models, and a toolkit, called FERRITE, for validating those models against real file system implementations."

(4) 主张：为 ext4 开发崩溃一致性模型，并用 FERRITE 展示 ext4 实现反直觉的崩溃行为。
- 原文线索："We develop a crash-consistency model for ext4, and use FERRITE to demonstrate unintuitive crash behaviors of the ext4 implementation."

(5) 主张：为了展示崩溃一致性模型对应用编写者的用处，用这些模型原型实现了 proof-of-concept 的验证与合成工具，以及崩溃安全应用的新库接口。
- 原文线索："To demonstrate the utility of crash-consistency models to application writers, we use our models to prototype proof-of-concept verification and synthesis tools, as well as new library interfaces for crash-safe applications."

---

## Introduction 分解（为何需要崩溃一致性模型）

(1) 现状与问题：许多应用与文件系统交互，把文件系统当作在硬件或软件崩溃面前被保留的持久存储；为达成期望的完整性属性，这些应用必须正确使用文件系统接口，否则会导致应用状态损坏和灾难性数据丢失；最近的实证研究显示即使成熟应用也包含严重的持久化 bug。
- 原文线索："Many applications interact with file systems and use them as persistent storage that will be preserved in the face of hardware or software crashes... Failure to do so can lead to corrupted application state and catastrophic data loss. Recent studies by Pillai et al. and Zheng et al. show that even mature applications contain serious persistence bugs."

(2) 动机案例（2009 ext4 数据丢失）：多个用户报告"任何应用写过的任何文件"在系统崩溃后变空；根因是用临时文件原子更新"file"的 replace-via-rename 模式——由于现代文件系统优化，程序效果不按执行顺序到达磁盘，只有部分顺序被强制；这些顺序放宽平时不可见并提供性能收益，但机器在乱序执行中崩溃时放宽就会显现，rename 可能先于 write 落盘，用户看到空/部分文件并完全丢失旧文件。
- 原文线索："consider the 2009 'ext4 data loss' incident, where multiple users reported that 'pretty much any file written to by any application' became empty after a system crash. The root cause was the pattern... intended to atomically update 'file' using a temporary file. Due to modern file system optimizations, the effects of the program do not necessarily reach disk in the order they are executed—only the orderings... are enforced... But if the machine crashes during out-of-order execution, the relaxations can become visible."

(3) 修复与归责争论：一个可能修复是在 close 前加 fsync(fd) 保证原子性；但这引发归责争论——应用方认为文件系统"broken"、太激进地缓冲/重排，文件系统方认为行为符合 POSIX 且为性能所需；一致性与性能的权衡是文件系统设计长期争论点。
- 原文线索："One possible fix is to add an fsync(fd) before close to ensure atomicity... Who is to blame for such a bug? On one hand, application writers argue that file systems are 'broken'... On the other hand, file system developers argue that this behavior is allowed by POSIX and, as with relaxed memory orderings, is necessary for performance."

(4) 关键挑战：应用编写者的关键挑战是理解文件系统在系统崩溃时的精确行为；POSIX 标准对崩溃时接口应提供的保证几乎沉默，应用只能做假设——太乐观导致严重数据丢失，太保守导致昂贵且不必要的同步，因此用无歧义、可访问的方式描述文件系统崩溃保证至关重要。
- 原文线索："The key challenge for application writers is to understand the precise behavior of file systems across system crashes. The POSIX standard is largely silent on the guarantees file system interfaces should provide in the event of crashes... Being too optimistic about crash guarantees has led to serious data losses... But being too conservative leads to expensive and unnecessary synchronization... It is thus critical to describe crash guarantees of file systems in an unambiguous and accessible manner."

(5) 核心提议：把文件系统的崩溃行为描述为崩溃一致性模型，类比描述宽松内存重排序的内存一致性模型；例如 replace-via-rename 应用假设顺序崩溃一致性，但 ext4 实现更弱的模型，允许 rename 跨越 write 被重排。
- 原文线索："We propose to describe the behavior of file systems across crashes as crash-consistency models, analogous to the memory consistency models used to describe relaxed memory orderings... The ext4 file system, however, implements a weaker model, which allows rename to be reordered across a write."

(6) 两种形式：崩溃一致性模型与内存一致性模型一样有两种形式——litmus tests（小程序，展示文件系统崩溃时允许/禁止的行为）与形式规范（用逻辑与非确定状态机描述崩溃一致性行为的 axiomatic 与 operational 描述）；两种形式服务不同目的且不可互相替代：形式规范提供完整描述、是自动化推理基础，litmus tests 提供精确直观描述、适合与开发者沟通及验证形式模型。
- 原文线索："Crash consistency models, as with memory consistency models, take two forms: Litmus tests: small programs that demonstrate allowed or forbidden behaviors... and Formal specifications: axiomatic and operational descriptions... These forms of specification serve different purposes, and neither can supplant the other."

(7) FERRITE 工具包：开发 FERRITE 执行 litmus tests，既针对形式规范（确保规范与测试一致）也针对真实文件系统（验证模型）；FERRITE 显式枚举所有可能崩溃行为 + 基于 SMT 的模型检查，枚举器在 QEMU 上对真实实现执行测试，符号模型检查器在 Rosette 中构建；与 FiSC/eXplode 找文件系统 bug 不同，FERRITE 聚焦提炼接口提供的崩溃保证。
- 原文线索："We have developed FERRITE, a toolkit for executing litmus tests against formal specifications of crash-consistency models (to ensure that the specifications agree with the tests) and against real file systems (to validate our models)... The enumerator (built on QEMU) executes tests against actual file system implementations, while the symbolic model checker (built in Rosette) executes tests against formal specifications... Unlike FiSC and eXplode... FERRITE focuses on distilling the crash guarantees provided by a file system interface."

(8) 应用与贡献：用两个 proof-of-concept 工具展示模型效用——验证器（证明程序相对操作模型提供预期崩溃保证）与合成器（插入最小 fsync 集使程序满足保证）；崩溃一致性模型还提示支持崩溃安全应用的新 OS 扩展；三贡献为（1）litmus tests 与形式规范（2）FERRITE 工具包（3）示例应用。
- 原文线索："We show the utility of crash-consistency models with two proof-of-concept tools for application writers: A verifier that proves that a program provides intended crash guarantees... A synthesizer that inserts a minimal set of sync invocations into a program... Crash-consistency models also suggest new OS extensions to better support writing crash-safe applications. In summary, the main contributions... are: (1) litmus tests and formal specifications... (2) a toolkit called FERRITE... and (3) example applications of crash-consistency models."

---

## 结论性定位（与后文关系的预告，不展开）

核心是"崩溃一致性的形式化契约"：先以 litmus tests（§3）精确刻画崩溃行为并实证文件系统（PA/ARVR/ACVR），再用 axiomatic/operational 形式规范（§4，SCC、弱模型偏序、ext4 四条规则）给出可自动化推理的完整契约，FERRITE（§5，枚举器 + 模型检查器）交叉验证模型与实现，最后落到应用工具（§6：合成/验证/OS 支持）。正文将按背景（§2，POSIX 欠规范 + 乱序写）→ litmus tests（§3）→ 形式规范（§4）→ FERRITE（§5）→ 应用（§6）→ 相关工作（§7）→ 结论（§8）组织。
