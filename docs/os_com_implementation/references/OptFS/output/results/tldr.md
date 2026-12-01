# Optimistic Crash Consistency (OptFS) — TL;DR

**Venue:** SOSP 2013
**Authors:** Vijay Chidambaram, Thanumalayan Sankaranarayana Pillai, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau（University of Wisconsin–Madison）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

OptFS 提出乐观崩溃一致性：让磁盘在常见情形下自由重排写入以优化性能（免 flush），同时用校验和+按序恢复/释放+延迟重用等"恢复时纠错"机制保证崩溃后一致，并把排序（osync）与持久化（dsync）解耦成两个新原语，从而同时获得高性能与确定性一致性。

---

## Abstract 分解

(1) 核心主张：引入乐观崩溃一致性——一种新的日志文件系统崩溃一致性方法；用一系列新颖技术展示如何构建一个乐观提交协议，既能正确从崩溃中恢复、又能提供高性能。文中把它实现为 Linux ext4 变体 OptFS，并引入两个新文件系统原语 osync() 与 dsync()，把"写入的排序"与"写入的持久化"解耦。
- 原文线索："We introduce optimistic crash consistency, a new approach to crash consistency in journaling file systems… We implement this optimistic approach within a Linux ext4 variant which we call OptFS. We introduce two new file-system primitives, osync() and dsync(), that decouple ordering of writes from their durability."

(2) 结果：实验显示 OptFS 在多数负载上提升性能、有时达一个数量级；通过一系列鲁棒性测试确认正确性——崩溃后能恢复到一致状态；最后展示 osync() 与 dsync() 在原子文件系统与数据库更新场景中有用，既提升性能又满足应用级一致性需求。
- 原文线索："we show through experiments that OptFS improves performance for many workloads, sometimes by an order of magnitude; we confirm its correctness through a series of robustness tests… Finally, we show that osync() and dsync() are useful in atomic file system and database update scenarios, both improving performance and meeting application-level consistency demands."

(3) 背景动机（Abstract 首段铺垫）：写缓冲使磁盘写可能乱序完成，且写完成通知只表示"磁盘已收到请求"而非"已持久到盘面"；乱序完成尤其使崩溃恢复技术复杂化——现代日志文件系统（ext3、XFS、NTFS）精心编排更新顺序，COW 文件系统（LFS、btrfs、ZFS）也需排序，而排序靠昂贵的 cache flush 实现（把全部缓冲脏数据立即写盘面）。
- 原文线索："Out-of-order write completion, in particular, greatly complicates known techniques for recovering from system crashes… Write ordering is achieved in modern drives via expensive cache flush operations."

---

## Introduction 分解（为何需要乐观崩溃一致性）

(1) 现代磁盘接口与写缓冲问题：存储设备看似简单（读/写块），但写缓冲使写可乱序完成、完成通知仅表示收到；乱序完成使崩溃恢复复杂化。为保一致性，应用用昂贵的 cache flush 实现写排序——flush 使 I/O 调度低效、强制所有先前写入落盘、大 flush 期间读延迟剧增，且把排序与持久化混为一谈。经典 flush 方法是"悲观"的：假设崩溃会发生，用 flush 保证盘上永不一致。
- 原文线索："the introduction of write buffering in modern disks greatly complicates this apparently simple process… flushing conflates ordering and durability… The classic approach of flushing is pessimistic; it assumes a crash will occur and goes to great lengths to ensure that the disk is never in an inconsistent state via flush commands."

(2) 概率崩溃一致性及其不足：悲观带来的性能差使一些系统禁用 flush（ext3 默认多年不 flush），这引入"概率崩溃一致性"——崩溃可能不一致，取决于负载、系统/磁盘参数与崩溃时机。论文的第一项贡献是仔细研究概率崩溃一致性，说明哪些因素影响崩溃后不一致的几率；对某些负载概率方案很少不一致，但对另一些（尤其需要确定性恢复的 DBMS 场景）不一致几率高，必须提供超越概率的保证。
- 原文线索："We refer to such an approach as probabilistic crash consistency… We show that for some workloads, the probabilistic approach rarely leaves the file system inconsistent… for some workloads, the chances of inconsistency are high; to realize higher-level application-level consistency… the file system must provide something more than probability and chance."

(3) 乐观崩溃一致性主张与三贡献：论文引入乐观崩溃一致性——利用"很多情形下排序可借其他方式达成、崩溃是罕见事件"（类似乐观并发控制）。挑战在于乐观地实现一致性，为此开发一系列新技术：事务校验和的扩展（检测数据/元数据不一致）、延迟块重用（避免错误悬垂指针）、选择性数据日志（正确处理块覆盖）。组合这些技术既得高性能又得确定性一致性——崩溃时要么设计上避免不一致，要么盘上有足够信息在恢复时检测并丢弃不当更新。通过 OptFS 设计/实现/分析展示其威力：乐观日志记录在 Linux ext4 上实现，需轻微改动磁盘接口以提供"异步持久化通知"；多数负载显著优于经典带 flush ext4、几乎等同禁用 flush 的 ext4 却保一致性。性能收益核心在排序/持久化解耦；osync 提供排序+最终持久、dsync 提供立即持久+排序，可用于文档编辑原子更新与 SQLite 有序事务。但乐观方法非万能：需要立即同步持久时仍要昂贵 flush（可用 dsync），它提供的是高性能与有意义崩溃一致性的中间地带。
- 原文线索："we introduce optimistic crash consistency, a new approach to building a crash-consistent journaling file system… optimistic crash consistency either avoids inconsistency by design or ensures that enough information is present on the disk to detect and discard improper updates during recovery… Central to the performance benefits of OptFS is the separation of ordering and durability… the optimistic approach, while useful in many scenarios, is not a panacea."

---

## 结论性定位（与后文关系的预告，不展开）

乐观崩溃一致性的核心是"恢复时校验式纠错"而非"派发时命令式强制"：允许磁盘自由调度（乐观），以校验和+按序恢复/释放+延迟重用+选择性数据日志在崩溃时保证一致，并用 osync()/dsync() 解耦排序与持久化。正文将先量化概率崩溃一致性的风险（§3），再给出乐观设计（§4）、实现（§5）、评估（§6）与两个应用案例（§7）。
