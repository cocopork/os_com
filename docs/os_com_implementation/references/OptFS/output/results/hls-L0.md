# HLS-L0 — Optimistic Crash Consistency (OptFS)

**Venue:** 24th ACM Symposium on Operating Systems Principles (SOSP 2013), pp. 228–243
**Authors:** Vijay Chidambaram, Thanumalayan Sankaranarayana Pillai, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau（University of Wisconsin–Madison）
**Source:** `research1/related_work/OptFS.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-18

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

OptFS 提出**乐观崩溃一致性（optimistic crash consistency）**——一种新的日志文件系统崩溃一致性方法，用一系列新颖技术构建一个"乐观提交协议"，既能正确地从崩溃中恢复、又能提供高性能。其关键思想是**把"排序"与"持久化"解耦**：引入两个新文件系统原语 `osync()`（只保证写入间排序、仅最终持久）与 `dsync()`（保证立即持久+排序），使应用可在不付出磁盘 flush 代价的情况下保证顺序。乐观日志记录（optimistic journaling）通过在提交块中加数据/元数据校验和、延迟块重用、选择性数据日志等技术，允许磁盘任意重排写入，而在崩溃恢复时用校验和检测并丢弃不当更新。实验显示 OptFS 在多数负载上显著优于带 flush 的经典 ext4（某些负载提升近一个数量级），性能几乎等同禁用 flush 的 ext4 却仍保证崩溃一致性；其正确性通过一系列鲁棒性测试（400 个崩溃场景）验证。

- 证据：Abstract (P1) "We introduce optimistic crash consistency, a new approach to crash consistency in journaling file systems. Using an array of novel techniques, we demonstrate how to build an optimistic commit protocol that correctly recovers from crashes and delivers high performance… we show through experiments that OptFS improves performance for many workloads, sometimes by an order of magnitude; we confirm its correctness through a series of robustness tests."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **现代磁盘的写缓冲（write buffering）导致乱序完成**：现代磁盘引入写缓冲，磁盘调度器为性能可重排请求，写请求完成通知仅表示"磁盘已收到请求"而非"已持久到盘面"——乱序完成使崩溃恢复技术大大复杂化。
- 证据：§1/Abstract (P1) "the introduction of write buffering in modern disks greatly complicates this apparently simple process… disk writes may complete out of order… the notification received after a write issue implies only that the disk has received the request, not that the data has been written to the disk surface persistently."

(2) **崩溃一致性（crash consistency）是文件系统核心需求**：现代日志文件系统（ext3、XFS、NTFS）都精心编排写序以保证主结构写入与日志写入按特定顺序到盘；COW 文件系统（LFS、btrfs、ZFS）更新某些结构时也需要排序；没有排序，多数文件系统无法保证崩溃后可恢复。
- 证据：§1 (P1) "modern journaling file systems such as Linux ext3, XFS, and NTFS all carefully orchestrate a sequence of updates… copy-on-write file systems such as LFS, btrfs, and ZFS also require ordering when updating certain structures. Without ordering, most file systems cannot ensure that state can be recovered after a crash."

(3) **cache flush 昂贵且"悲观"**：写排序靠昂贵的 cache flush 实现（把设备中所有缓冲脏数据立即写盘面）；flush 使 I/O 调度效率降低、强制所有先前写入落盘、大 flush 期间读延迟剧增，且**把排序与持久化混为一谈**。其根本是"悲观"——假设崩溃会发生，为极偶尔的事件付出沉重代价；这导致一些系统干脆禁用 flush（ext3 默认配置多年不 flush），走向"概率崩溃一致性"。
- 证据：§1/§2.3/§3.3 (P1/P3/P6) "the classic approach of flushing is pessimistic; it assumes a crash will occur and goes to great lengths to ensure that the disk is never in an inconsistent state… Flushes make I/O scheduling less efficient… flushing conflates ordering and durability… the Linux ext3 default configuration did not flush caches for many years."

---

## 3. Small Background（直接延伸的具体前作）

(1) **悲观日志记录（ordered-mode ext3/ext4 等）**：经典日志记录需满足写序 D→J_M→J_C→M（数据→日志元数据→提交块→原地 checkpoint），每个 `→` 处发一次 cache flush；即便有"数据-日志顺序可省略"与"事务校验和"两个优化，二者不能组合，仍无法免 flush。这是 OptFS 的直接对比基线。
- 证据：§2.2 (P3) "We thus have the following set of ordered writes that must take place: D before J_M before J_C before M… the filesystem issues a cache flush wherever order is required… Interestingly, these two optimizations do not combine."

(2) **概率崩溃一致性（probabilistic crash consistency）与 Ts'o 假说**：禁用 flush 的 ext4 多数时候仍一致，Theodore Ts'o 假说解释为：日志通常盘上连续、commit block 先于前一 block 写出的可能性极低；脏块不会立刻刷出。论文将其正式化为概率模型（P_inc = 脆弱窗口时间/总运行时间）。
- 证据：§3 (P4) "I suspect the real reason why we get away with it so much with ext3 is that the journal is usually contiguous on disk… the blocks which are dirty don't get flushed out to disk right away!"

(3) **事务校验和（transactional checksumming, IRON）**：对 J_M 计算校验和放入 J_C，使 J_M 与 J_C 可同时发出、崩溃恢复可避免重放不当提交事务——OptFS 将其推广到数据块（数据事务校验和）。
- 证据：§4.3.3 (P8) "This technique for ensuring metadata is durably written to the journal in its entirety has been referred to as transactional checksumming… A similar, but more involved, version of data transactional checksumming can be used to ensure that data blocks D are written in their entirety as part of the transaction."

(4) **相关工作谱系**：Soft Updates（精排盘上更新但发 flush）、Featherstitch（通用排序框架，pg_depend≈osync、pg_sync≈dsync，但要求开发者显式封装 patchgroup）、"Rethink the Sync"（延迟持久到外部可观察时）、NoFS（完全免排序，但无法实现原子 rename 等操作）。
- 证据：§8 (P14) "Featherstitch provides similar primitives for ordering and durability: pg_depend() is similar to osync(), while pg_sync() is similar to dsync()… NoFS… removes the need for any ordering to disk at all… a lack of ordered writes means certain kinds of crashes can lead to a recovered file system that is consistent, but that contains data from partially completed operations. As a result, NoFS cannot implement atomic actions, such as rename()."

---

## 4. Problems（论文解决的具体问题）

(1) **cache flush 开销巨大（性能问题）**：flush 使 I/O 调度低效、强制所有先前写入落盘、大 flush 期间读延迟剧增；Varmail 实验显示禁用 flush 性能提升近 5 倍——说明"仅需排序却被迫持久化"的代价高昂。悲观日志记录在大量排序点处发 flush，为极偶尔的崩溃付出沉重代价。
- 证据：§2.3/Figure 1 (P3-4) "there is a vast performance improvement when cache flushing is turned off, in this case nearly a factor of five… Whenever ordering is required, an expensive cache flush is issued, thus forcing all pending writes to disk, when perhaps only a subset of them needed to be flushed."

(2) **概率崩溃一致性不可靠（正确性问题）**：禁用 flush 引入不一致风险；论文量化显示 P_inc 与负载强相关——读多负载几乎无风险，但随机写/强制落盘（fsync）负载的不一致概率很高；队列深度越大、数据与日志距离越近，P_inc 越高。早期提交（J_C 先于 D）是最大贡献者（占不一致的 90%+）。对需要确定性恢复的 DBMS 等应用，概率方案不够。
- 证据：§3.2/§3.3 (P5-6) "for some workloads, the chances of inconsistency are high… early commit before data (J_C→D) is the largest contributor to P_inc, accounting for over 90% of inconsistency across all workloads… to realize higher-level application-level consistency (i.e., something a DBMS might desire), the file system must provide something more than probability and chance."

(3) **现有原语无法把排序与持久化解耦**：fsync/fdatasync 都隐含持久化；应用中"只想要排序、不想要持久化"时，只能用昂贵的 flush（或 fdatasync），无法廉价地表达排序意图；这使得需要排序语义的高层一致性（原子文件更新、数据库有序事务）要么性能差、要么不可靠。
- 证据：§4.4/§7 (P10) "some applications may wish to force writes to stable storage for the sake of durability, not ordering. In this case, something more than optimistic ordering is needed…"; §7 (P13) 案例显示 ext4 无 flush 下大量崩溃点不一致。

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

根本症结在于**磁盘接口与文件系统把"排序"和"持久化"绑死，且采用"命令式 flush"这一悲观同步机制**：当前磁盘接口（flush/FUA）本质是"上层命令、下层必须立即执行"，迫使磁盘放弃调度自由；而排序实际上只在崩溃时才有意义——没有崩溃时，写入顺序与持久化时间点并不影响正确性。因此，只要（a）让磁盘在常见情形下自由调度读写以优化性能（乐观），且（b）在崩溃时具备足够的盘上信息（校验和、按序恢复/释放、延迟重用）来检测并丢弃不当更新，就能既免 flush 又保一致性。这正是乐观崩溃一致性的洞察：**把"保证顺序"从"派发时命令式强制"转变为"恢复时校验式纠错"，把同步持久化与排序解耦**。
- 证据：§4.1/§3.3 (P6/P6) "Rather than requiring the disk to obey ordering and durability commands from the layer above, we propose that the disk be freed to perform reads and writes in the order that optimizes its scheduling and performance… the actual ordering and durability of writes to the platter does not matter, unless there is a crash. Therefore, the current interface is overly constraining and limits I/O performance."

---

## 6. Key Idea（1 句话）

乐观崩溃一致性的核心洞察是：**因为排序只在崩溃时才重要、而崩溃是罕见事件，所以让磁盘在常见情形下自由重排写入以优化性能，同时用校验和+按序恢复/释放+延迟重用等"恢复时纠错"机制保证崩溃后的一致性，并把排序（osync）与持久化（dsync）解耦成两个原语**。

- 证据：Abstract/§4 (P1/P6) "we introduce optimistic crash consistency… decouple ordering of writes from their durability"; "optimistic journaling… is to commit transactions to persistent storage in a manner that maintains consistency to the same extent as pessimistic journaling, but with nearly the same performance as with probabilistic consistency."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — 异步持久化通知（asynchronous durability notification）**：提议磁盘接口的最小扩展——在"收到写"之外，额外通知"写已持久"。与 FUA（同步单一通知，且暗示紧迫性、常迫使立即落盘）不同，该接口把"请求确认"与"持久化"解耦，支持更高并发，是构建 OptFS 的更好基础。实现时用**持久化超时 T_D**（磁盘可延迟提交写请求的最大时间间隔，OptFS 设为 30 秒）近似。
- 证据：§4.1/§5.1 (P7/P10) "we propose a minimal extension to the disk interface. With an asynchronous durability notification the disk informs the upper-level client that a specific write request has completed and is now guaranteed to be durable… OptFS uses an approximation: durability timeouts… OptFS errs towards safety and sets T_D to be 30 seconds."

(2) **DP2 — 乐观日志记录技术集（optimistic journaling techniques）**：五类技术保证乐观提交协议正确性：①**按序日志恢复**（恢复按事务顺序扫描、停在第一个不完整事务）；②**按序日志释放**（事务须等对应 checkpoint 写已确认持久才可释放）；③**校验和**（元数据事务校验和 + 数据事务校验和，恢复时按校验和丢弃不当事务）；④**通知后后台写**（checkpoint M 推迟到所有前序事务已持久确认后才写，但作为后台写不影响应用）；⑤**通知后重用**（数据块须等磁盘确认 J_M:i 已持久、成为"持久空闲"后才能重用，防止持久元数据指向被改写的数据）。
- 证据：§4.3 (P8-9) "Optimistic journaling… can be ensured with a set of optimistic techniques: in-order journal recovery and release, checksums, background writes after notification, reuse after notification, and selective data journaling… The most basic technique… during the journal recovery process itself… Optimistic journaling guarantees that J_M:i occurs before D_B:i+1 by ensuring that data block D_A′ is not reused until the file system has been notified by the disk that J_M:i has been durably written."

(3) **DP3 — 选择性数据日志（selective data journaling）**：允许乐观日志记录提供数据日志（data journaling）语义而非仅有序日志语义。对覆盖写（overwrite）场景，把被覆盖的数据块也记入日志，checkpoint 时 D 与 M 都等日志写（J_D、J_M、J_C）的持久通知——在常见情形用有序日志、仅在数据块被反复覆盖需保持盘上布局时用数据日志，兼顾性能与覆盖写正确性。
- 证据：§4.3.6 (P9) "Selective data journaling allows ordered journaling to be used for the common case and data journaling only when data blocks are repeatedly overwritten within the same file and the file needs to maintain its original layout on disk… the checkpoint of both D and M simply waits for durable notification of all the journal writes (J_D, J_M, and J_C)."

(4) **DP4 — osync() 与 dsync() 原语（排序/持久化解耦）**：两个新文件系统原语——`osync()` 保证写入间排序但仅"最终持久"（提供前缀语义：崩溃后恢复为一致但可能过期的前缀版本）；`dsync()` 保证立即持久+排序。它们为构建高层应用一致性提供基础（gedit 原子更新、SQLite 有序事务），使应用可只请求排序而不付出持久化代价。
- 证据：§4.4 (P10) "an 'ordering' sync, osync(), guarantees ordering between writes, while a 'durability' sync, dsync(), ensures when it returns that pending writes have been persisted… osync() provides prefix semantics, ensuring that users always see a consistent version of the filesystem, though the data may be stale."

(5) **DP5 — 崩溃鲁棒性验证框架（实现层面贡献）**：构建崩溃模拟框架——对工作负载 trace 重排请求（延迟单数据块/日志提交/元数据块或多块）、生成包含崩溃前写入子集的盘镜像、挂载恢复并检查一致性；在 append 与 overwrite 两个负载下共 400 个崩溃场景全部恢复到一致状态。
- 证据：§6.1 (P12) "Crash simulation is performed by taking a workload trace, reordering some requests… creating a file-system image that contains a subset of those writes up until a particular crash point, and then recovering the file system from that image. Table 1 shows the results of 400 different crash scenarios. OptFS recovers correctly in each case."

---

## +1 System & Experiment（如何实现与评估）

**实现**：OptFS 基于 Linux 3.2、以 ext4 变体实现，改动 JBD2 日志层与虚拟内存子系统；当前磁盘未实现异步持久化通知，用 T_D=30s 的持久化超时近似；新分配数据块只校验和（内容不入日志），覆盖写块经选择性数据日志处理；校验和用 CRC32；通过 VM 子系统做后台写（块到期才写）；重用列表与到期超时后台线程管理；日志空间不足或内存压力时发"安全 flush"回退到传统机制。
- 证据：§5/§5.1/§5.2/§5.3 (P10-11) "We have implemented the Optimistic File System (OptFS) inside Linux 3.2… as a variant of the ext4 filesystem, with additional changes to the JBD2 journaling layer and virtual memory subsystem."

**评估平台**：Intel Core i3-2100 + 16GB 内存 + Hitachi DeskStar 7K1000.B 1TB 盘 + Linux 3.2；数字为 10 次运行平均。
- 证据：§6 (P11) "Experiments were performed on an Intel Core i3-2100 CPU with 16 GB of memory, a Hitachi DeskStar 7K1000.B 1 TB drive, and running Linux 3.2."

**评估两轴**：
- 可靠性（§6.1）：400 个崩溃场景（append/overwrite 两负载、含 osync 频繁调用）全部一致恢复（Table 1）。
- 性能（§6.2，Figure 8）：微基准——随机写比 ext4 有序模式快 3×（随机覆盖转成顺序日志写）、Createfiles 快 2×、顺序覆盖因每块写两次而降为一半带宽；宏基准——Fileserver/Webserver 与无 flush 的 ext4 相当，Varmail 因频繁 fsync 而比 ext4 好 7×；MySQL OLTP 比带 flush 有序模式快 10×、比无 flush 慢 40%（因大量原地覆盖触发选择性数据日志）。小结：多数负载显著优于带 flush 有序模式、与无 flush 相当但保一致性；不适合以顺序覆盖为主的负载。
- 资源（§6.3）：OptFS 比无 flush ext4 多耗 10% CPU、更多内存（延迟 checkpoint 持有元数据更久、延迟数据写至提交）。
- 日志大小（§6.4，Figure 9）：日志 ≥512MB 时性能良好；小日志触发安全 flush，但仍比带 flush ext4 好 5×。
- 案例（§7，Table 3）：gedit 原子更新——OptFS 使文件名总指向完整旧/新版本（原子达成）、每操作比带 flush ext4 快约 40×；SQLite 有序事务——OptFS 始终一致、比带 flush ext4 快 10×。
- 证据：§6.1–6.4/§7 (P12-14) 与 Figure 8/9、Table 1/2/3/4。

**定位（§8/Table 4）**：乐观崩溃一致性是唯一同时支持"事务、按需立即持久（dsync）、高性能、常见情形免 flush"的方法；对比软更新（发 flush、非免 flush）、文件系统检查与回指针一致性（完全免 flush 但仅最终持久）、日志与 COW（发 flush 提供事务与持久）。局限：需要立即同步持久时仍需昂贵 flush（用 dsync）；T_D 超时是近似，可能高估（性能/内存压力）或低估（一致性）持久间隔。
- 证据：§4.4/§5.1/§8/Table 4 (P10/P11/P15) "If an application requires immediate, synchronous durability… an expensive cache flush is still required. In this case, applications can use dsync()… T_D might overestimate the durability interval, leading to performance problems and memory pressure; T_D might underestimate the durability interval, comprising consistency."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P1) |
| Big Background | §1/Abstract (P1), §1 (P1), §1/§2.3/§3.3 (P1/P3/P6) |
| Small Background | §2.2 (P3), §3 (P4), §4.3.3 (P8), §8 (P14) |
| Problems | §2.3/Figure 1 (P3-4), §3.2/§3.3 (P5-6), §4.4/§7 (P10/P13) |
| Root Cause | §4.1/§3.3 (P6/P6) |
| Key Idea | Abstract/§4 (P1/P6) |
| Design Points | §4.1/§5.1 (P7/P10), §4.3 (P8-9), §4.3.6 (P9), §4.4 (P10), §6.1 (P12) |
| System & Experiment | §5/§5.1-5.3 (P10-11), §6 (P11), §6.1–6.4/§7 (P12-14), Figure 8/9, Table 1/2/3/4 |
