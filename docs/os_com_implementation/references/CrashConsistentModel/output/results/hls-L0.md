# HLS-L0 — CrashConsistency Models 7+1 Core Points（反向 HLS 分解）

**Paper:** Specifying and Checking File System Crash-Consistency Models（ASPLOS 2016）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** James Bornholt, Antoine Kaufmann, Jialin Li, Arvind Krishnamurthy, Emina Torlak, Xi Wang（University of Washington）

> 本文件为描述性（非评价性）分解。每条要点：claim → evidence（引文/章节）→ `[MISSING]`。

---

## 1. Overview（一段话，≤5 句）

本文提出**崩溃一致性模型（crash-consistency models）**，类比内存一致性模型，用于精确描述文件系统在崩溃（掉电）时的行为承诺——因为 POSIX 接口未定义崩溃的可能结果，应用难以正确理解文件操作顺序与依赖，导致数据损坏甚至灾难性数据丢失。模型采取两种互补形式：**litmus tests**（小程序展示允许/禁止的崩溃行为）与**形式规范**（axiomatic 声明式 + operational 非确定状态机）。作者构建了工具包 **FERRITE**：显式枚举器在 QEMU 上对真实文件系统执行 litmus tests 穷举所有崩溃行为，符号模型检查器（Rosette/SMT）对形式规范执行测试；并用它为 ext4 建立模型、发现反直觉崩溃行为。最后用模型构建验证器（Dafny 操作模型）、合成器（插入最小 fsync 集）与新库接口三个 proof-of-concept 工具，帮助应用开发者编写崩溃安全应用。

---

## 2. Big Background（广义研究浪潮/趋势）

- **趋势 1：应用依赖文件系统在崩溃后恢复状态，但崩溃安全难写。** 应用用文件系统作持久存储，须正确使用接口达成完整性属性，否则崩溃后状态损坏/数据丢失。证据：§1（P1）"Applications depend on persistent storage to recover state after system crashes... Failure to do so can lead to corrupted application state and catastrophic data loss [83]"。
- **趋势 2：内存一致性模型（memory consistency models）作为成熟范式。** 用 litmus tests、axiomatic/operational 规范描述宽松内存重排序，是并行编程正确性的基础。证据：§1（P2）"analogous to the memory consistency models [1, 75] used to describe relaxed memory orderings"；§7（P12）"A memory model determines the semantics of reads in a multi-threaded shared-memory system"。
- **趋势 3：I/O 栈多层缓存/重排序导致崩溃行为不可预测。** 现代 OS I/O 栈（VFS→文件系统→块层→驱动→磁盘缓存）各层自由缓存与重排，正常时对应用隐藏（表现如顺序执行），崩溃时暴露中间态。证据：§2.2（P3）"the I/O stack generally persists data to disk out of program order... if the system crashes, the intermediate states can be exposed"。

---

## 3. Small Background（直接延伸的具体前作）

- **崩溃安全 bug 实证研究（直接动机）：** Pillai 等 [62] 与 Zheng 等 [92] 显示即使成熟应用也有严重 persistence bugs，对文件系统接口做错误假设。证据：§1（P1）"Recent studies by Pillai et al. [62] and Zheng et al. [92] show that even mature applications contain serious persistence bugs"。
- **文件系统崩溃一致性机制（背景）：** 早期 fsck 修复、现代 WAL/journaling（[27,28,54]）、日志结构（[69]）、CoW/shadowing（[11,17,29,44,68]）、soft updates（[25,50]）。证据：§2.2（P3）。
- **既有文件系统形式化/验证：** Synergy（Z/ACL2）、Alloy flash 模型、Isabelle/HOL Unix 抽象、Commuter（POSIX 可交换性）、SibylFS（POSIX 形式化+实现一致性）、FSCQ/BilbyFs（已验证文件系统）。证据：§7（P12）"several projects have explored formally specifying and verifying file systems... To our knowledge, we propose the first formal framework for describing crash-consistency behaviors of POSIX file systems"。
- **模型检查找文件系统 bug：** FiSC [88]、eXplode [89] 用模型检查发现文件系统 bug，但 FERRITE 不同——聚焦提炼接口提供的崩溃保证而非找实现 bug。证据：§1（P2）"Unlike FiSC [88] and eXplode [89], which use model checking to discover file system bugs, FERRITE focuses on distilling the crash guarantees provided by a file system interface"。

---

## 4. Problems（论文解决的具体问题）

1. **POSIX 对崩溃行为欠规范：** POSIX 标准对除 fsync 外的调用几乎不定义崩溃保证（如 rename 的原子性在无崩溃时保证，崩溃时未规定）。证据：§2.1（P3）"POSIX is largely silent on crash guarantees of calls other than fsync... POSIX does not specify what should happen when a crash occurs"。
2. **应用对崩溃保证做乐观/悲观错误假设：** 太乐观导致严重数据丢失（2009 ext4 数据丢失事件等 [10,46,62,92]）；太保守导致昂贵且不必要同步，消耗能量、性能与硬件寿命 [55]。证据：§1（P1-2）"Being too optimistic about crash guarantees has led to serious data losses... being too conservative leads to expensive and unnecessary synchronization"。
3. **文件系统文档含糊、意图易被误读：** 如 ext4 data=ordered 文档被广泛解读为"元数据总在数据之后落盘"（prefix-append），实际不成立。证据：§3.5（P5-6）"documentation for file systems is often ambiguous, and so the intent of file system developers can be easily misinterpreted by application writers"。
4. **既有形式化文件系统不覆盖崩溃一致性：** 之前的形式化（Synergy/Commuter/SibylFS 等）不建模崩溃一致性，无法支撑自动化推理崩溃保证。证据：§7（P12）"To our knowledge, we propose the first formal framework for describing crash-consistency behaviors of POSIX file systems"。

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

**根因：** 应用与文件系统之间缺少对"崩溃时文件系统状态"的精确、无歧义、可自动化推理的契约描述——POSIX 接口的欠规范 + I/O 栈各层自由缓存/重排使崩溃中间态不可预测，而文档又是非形式的、可被不同解读，导致应用只能猜测崩溃保证（依赖 `fsync` 等），无法系统验证。证据：§1（P2）"The key challenge for application writers is to understand the precise behavior of file systems across system crashes. The POSIX standard is largely silent on the guarantees file system interfaces should provide in the event of crashes... It is thus critical to describe crash guarantees of file systems in an unambiguous and accessible manner"；§4（P6）"A crash-consistency model defines the permissible states of a file system after a crash"。

---

## 6. Key Idea（1 句话）

**把内存一致性模型的思想搬到文件系统——用 litmus tests（可读的示例性契约）与 axiomatic/operational 形式规范（可自动化推理的完整契约）精确描述"崩溃时文件系统可能处于的状态集合"，从而让应用开发者能验证/合成崩溃安全程序。**

---

## 7. Design Points（2–5 个技术贡献）

1. **Crash-consistency 模型框架（axiomatic + operational）：** 定义文件系统 σ、事件（update/synchronization）、trace、crash trace；axiomatic 模型用排序公理（如 Definition 7 的 ext4 模型四条规则：同文件元数据、同文件同块写、同目录更新、写-扩展依赖）声明式描述允许的崩溃行为；operational 模型用非确定状态机（in-core/on-disk 双态 + CRASH/NONDET/PARTIALFLUSH 规则）模拟崩溃。证据：§4（P6-8）、Definition 1-7、Figure 4-5。
2. **SCC 与弱模型定义：** Sequential Crash-Consistency（SCC）只允许规范 trace（无重排，类比顺序一致性）；定义模型间的强弱偏序（M1 弱于 M2 当 M1 允许超集）。证据：§4.1（P7-8）Definition 5-6。
3. **FERRITE 工具包（枚举器 + 模型检查器）：** 显式枚举器在 QEMU 上对真实文件系统执行 litmus tests，用磁盘模型（write/flush/trim/mark + 重排规则）穷举崩溃状态并挂载恢复；符号模型检查器用 Rosette 对 axiomatic 规范执行 litmus tests（图 7 给出 SCC/ext4 的 Rosette 规范）。证据：§5（P8-10）、Figure 6-7。
4. **litmus tests 方法论：** 三部分（initial setup / main body / final checking），mark 标记外部可见事件、content/marked 谓词；覆盖文件操作（prefix-append、ordered-same-file-overwrites、ordered-two-file-overwrites）、目录操作、文件-目录交互（implied-directory-fsync、ARVR、ACVR）。证据：§3（P3-5）。
5. **应用工具（验证/合成/接口）：** Dafny 操作模型验证器（无界证明、ARVR 只需 6 个注解）；Rosette CEGIS 合成器（插入最小 fsync 集，ARVR 30 秒内）；OS 支持（暴露文件系统特性如 `FC_ATOMIC_REPLACE_VIA_RENAME` 标志 + 端到端持久日志原型，LevelDB 14.4s→4s）。证据：§6（P10-11）。

---

## +1 System & Experiment（如何实现与评估）

- **实现：** FERRITE 枚举器基于 QEMU（拦截系统调用转发给 guest OS，虚拟磁盘记录 disk commands，产生重排+前缀崩溃状态，loopback 挂载恢复）；模型检查器用 Rosette（Racket + SAT/SMT）。证据：§5.1/5.2（P9-10）。
- **被测文件系统：** Linux（ext4、xfs、f2fs、nilfs2、btrfs）与 FreeBSD（ufs2 默认、soft-updates SU+J），全默认配置模式。证据：§3.5（P5）"applied FERRITE to check the litmus tests... against commonly used file systems on Linux and FreeBSD"。
- **关键发现（实证结果）：** PA 不被 ext4/f2fs/ufs2 保证（观测到 4096 字节文件含 2500 'a'+1596 nulls）；ARVR 不被多数文件系统保证（含 ext4，rename 不等 flush 完成、可能只留部分新内容），btrfs 是唯一保证 ARVR 的；ACVR 与 ARVR 保证不同（btrfs 保证 ARVR 不保证 ACVR）。证据：§3.5（P5-6）、Figure 3。
- **应用验证：** 验证器在 Dafny 上验证 ARVR 无界版本等小程序崩溃安全；合成器为 ARVR 自动插入单个 fsync(f) 即保证原子性（<30s）；OS 支持原型（statfs 保留位暴露特性 + Arrakis 持久日志移植到 Linux，LevelDB append 14.4s→4s，Dafny 25 注解证明日志属性）。证据：§6.1-6.3（P10-11）。
- **评估规模：** 模型检查所有 litmus tests 数秒内完成；合成器对 §3 全部 litmus tests <30s。证据：§5.2/6.1（P10）。

---

## 证据台账速查（本文件引用定位）

| 要点 | 主要证据位置 |
|---|---|
| Overview | Abstract（P1）+ §1（P1-2） |
| Big Background | §1（P1-2）+ §7（P12） |
| Small Background | §1（P1-2）+ §7（P12） |
| Problems | §1（P1-2）+ §2.1（P3） |
| Root Cause | §1（P2）+ §4（P6） |
| Key Idea | Abstract（P1）+ §4（P6） |
| Design Points | §4（P6-8）+ §5（P8-10）+ §6（P10-11） |
| System & Experiment | §3.5（P5-6）+ §5（P8-10）+ §6（P10-11） |
