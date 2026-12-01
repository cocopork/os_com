# HLS-L0 — SquirrelFS: using the Rust compiler to check file-system crash consistency

**Venue:** 18th USENIX Symposium on Operating Systems Design and Implementation (OSDI 2024), pp. 387–402
**Authors:** Hayley LeBlanc, Nathan Taylor, James Bornholt, Vijay Chidambaram (University of Texas at Austin)
**Source:** `research1/related_work/SquirrelFS.pdf` → `output/analysis/full-text.md` (page markers preserved)
**Date of extraction:** 2026-08-13

> 说明：本文件为 descriptive 分解（仅描述论文说了什么，不做评价；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

SquirrelFS 是一个面向持久内存（PM）的文件系统，其核心贡献是用 **Rust 类型系统的 typestate 模式在编译期静态检查崩溃一致性**，而非依赖运行时测试或形式化证明。它提出了一种新的崩溃一致性机制 **Synchronous Soft Updates (SSU, 同步软更新)**，把崩溃安全归结为"对文件系统元数据更新的顺序约束"。借助 PM 的低延迟，SSU 将所有操作同步化，消除了经典软更新中依赖跟踪与循环依赖的复杂度，并补齐了传统软更新缺失的**原子 rename**。论文实现约 7.5K LOC Rust（不改动 Rust 编译器），与 NOVA、WineFS 对比评估，在广泛基准与应用上达到相当或更优的性能；**编译成功即表示崩溃一致，编译报错则指出乱序更新的位置**。

- 证据：Abstract (Page 2) "We introduce a novel crash-consistency mechanism, Synchronous Soft Updates, that boils down crash safety to enforcing ordering among updates to file-system metadata… Compiling SquirrelFS only takes tens of seconds; successful compilation indicates crash consistency, while an error provides a starting point for fixing the bug."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **持久内存（PM）文件系统的兴起**：NVDIMM 及后续 CXL.mem 等字节可寻址、低延迟存储技术，使文件系统可以直接同步写持久介质（许多现有 PM 文件系统如 NOVA、WineFS 的系统调用已是同步的），这为新的崩溃一致性设计提供了硬件前提。
- 证据：§2.2 (Page 4) "persistent memory (PM) file systems support synchronous operations thanks to the low latency of the storage media [56,58]"; §3.6 (Page 9) "SQUIRRELFS would be relevant for any storage technology with byte-addressability and low latency… CXL-attached PM devices".

(2) **构建崩溃一致文件系统的两大既有路径分居两端**：一端是运行时测试（xfstests、CrashMonkey、eXplode、Chipmunk 等），只能发现 bug、无法证明其不存在；另一端是全形式化验证（FSCQ、VeriBetrKV、BilbyFS 等），可证强性质但代价极高（7–13 行证明/行代码、需专门技能、拖慢维护）。
- 证据：§1 (Page 2) "testing can only reveal bugs, not prove their absence… writing and maintaining proofs is time-consuming and requires specialized expertise"; (Page 4) "the developer has to write 7–13 lines of proof for every line of code".

(3) **Rust 类型系统与 typestate 模式**是相对近期的发展：对象运行状态可编码进类型，类型检查在编译期静态强制"操作只能发生在特定状态上"，且零运行时开销——这为"顺序类不变量"提供了廉价静态检查手段。
- 证据：§2.2 (Page 4) "the typestate pattern enables an object's runtime state to be encoded in its type… checked at compile time via typechecking… Typestate information is stored in zero-sized types that incur no runtime overhead."

---

## 3. Small Background（直接延伸的具体前作）

(1) **Corundum**：一个用 Rust 类型系统检查 PM 底层安全属性的库（强制所有 PM 更新在日志事务中、阻止把指向易失内存的指针存进持久结构），是 SquirrelFS 的直接灵感；但只检查底层属性，且强制所有更新进事务，对高层文件系统过于受限。
- 证据：§2.1/§6 (Page 4, Page 15) "Corundum is a Rust crate for PM systems that… uses the Rust type system to enforce certain low-level PM safety properties… It focuses on lower-level persistent memory programming errors and cannot prevent higher-level logical bugs. Corundum also requires all updates to PM to be in transactions, which is overly restrictive for many systems."

(2) **经典软更新（soft updates, Ganger & Patt）**：纯靠"更新顺序"达成崩溃一致性；但因需在异步操作间跟踪依赖并解析循环依赖，复杂度高，除 FreeBSD 外未被广泛采用。
- 证据：§2.1 (Page 4) "soft updates must track updates across asynchronous operations and resolve cyclic dependencies… it has not been widely adopted due to its high complexity."

(3) **SoupFS / ArckFS（PM 上的软更新文件系统）**：SoupFS 异步、用字节寻址更新消除循环依赖但仍需异步依赖跟踪；ArckFS 用户态、简单操作用同步软更新式更新、复杂操作用 undo 日志。两者均用 C 编写，未用 Rust 类型系统检查崩溃一致性。
- 证据：§6 (Page 15) "SoupFS is asynchronous and uses background threads to flush updates… ArckFS is a user-space PM file system… Both SoupFS and ArckFS are written in C, and do not use Rust's type system to check their crash consistency."

---

## 4. Problems（论文解决的具体问题）

(1) **崩溃一致性的检查/确保极难**：崩溃一致性要求恢复后元数据一致（文件不可误共享同一数据块、崩溃前存在的文件必须仍在、数据必须有效）；但底层硬件/缓存层可能以不可预期的方式重排更新，暴露 bug 需要专门的测试工具复现底层乱序。
- 证据：§1 (Page 2) "building crash-consistent file systems is challenging; checking or ensuring crash consistency is even more so… exposing crash-consistency bugs thus requires one to find and reproduce these low-level orderings, which requires specialized testing software."

(2) **运行时测试不完备**：只能发现 bug，不能证明其不存在。
- 证据：§1 (Page 2) "this approach is necessarily incomplete; testing can only reveal bugs, not prove their absence."

(3) **全验证的证明负担过重**：每行实现代码需 7–13 行证明，需要证明技能、代码与证明须同步编写、改动需同步改证明 → 拖慢开发与维护，限制可参与的开发者范围。
- 证据：§2.1 (Page 4) "the developer has to write 7–13 lines of proof for every line of code… proofs must be written in tandem with the code… making changes to the system requires corresponding changes to the proofs."

(4) **经典软更新过于复杂且缺原子语义**：异步依赖跟踪 + 循环依赖处理使其难以实现；且不提供原子 rename（崩溃期间 rename 可能使 src 与 dst 同时存在）。
- 证据：§3.1 (Page 5) "soft updates had significant complexity arising from needing to track dependencies between asynchronous file-system operations; the presence of cyclic dependencies also requires complex roll-back and roll-forward logic… soft updates does not provide atomic operations, particularly rename."

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

崩溃一致性的本质是"**对存储更新的正确顺序约束**"（例如数据块必须先初始化、目录项才能指向它）。现有三类做法的共同症结都在于如何"保证顺序"：运行时测试在事后才检查（不完备）、形式化验证用昂贵的证明换取顺序保证（难维护）、而软更新等机制靠复杂的依赖跟踪（难实现）。本文的根本洞察是：既然崩溃一致性可归结为顺序约束，而 Rust typestate 能在编译期静态强制顺序，那么**把顺序不变量编码进类型系统**，就能让编译器在编译期（秒级）完成原本要么"证明不了"要么"证明太贵"的检查——PM 的低延迟又使操作可同步化，从而消除软更新复杂性的根源（异步依赖跟踪）。
- 证据：§2.2 (Page 4) "The root of crash consistency is correctly ordering writes to storage… soft updates achieves crash consistency by carefully ordering in-place updates"; (Page 4) "the invariants we want to maintain are translated into something the type system and compiler can enforce"; §3.1 (Page 5) "all updates would be made durable by the end of each system call, which would eliminate the need to track cross-operation dependencies."

---

## 6. Key Idea（1 句话）

因为崩溃一致性归结为"更新顺序"，而 Rust 的 typestate 模式能在编译期静态强制操作顺序，SquirrelFS 把崩溃一致性顺序规则编码进类型系统，使**编译成功本身就是崩溃一致性检查**——并借助 PM 低延迟把所有操作同步化（Synchronous Soft Updates），使这一静态检查廉价可行。

- 证据：Abstract (Page 2) "We exploit the fact that Rust's typestate pattern allows compile-time enforcement of a specific order of operations… successful compilation indicates crash consistency"; §3 (Page 5) "If the compilation is successful, it indicates that the ordering-based invariants hold throughout the file system… the checking is complete."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — Synchronous Soft Updates (SSU)**：纯靠顺序达成崩溃一致性的新机制。基于经典软更新但做两点关键改变：①全部操作同步化（每个系统调用结束时更新即持久，fsync 为 no-op），②原子 rename（通过 rename 指针 + 崩溃恢复）。同步化消除了异步依赖跟踪与循环依赖这两大复杂度来源。
- 证据：§3.1 (Page 5) "all operations are synchronous in SSU… renames are atomic, and a crash during rename will result in either src or dst after recovery"; (Page 5) "Synchronous implementation of soft updates neatly avoids these complexities."

(2) **DP2 — Rust typestate 编码顺序不变量（不改 Rust 编译器）**：用两个类型参数表示对象状态——持久状态（Dirty/InFlight/Clean）+ 操作状态（Free/Init/Committed 等）；合法操作顺序编码在函数签名里，由类型检查器强制。违反顺序（如把未初始化的 inode 传给 commit_dentry）即编译错误。
- 证据：§3.2 (Page 6-7) "We encode two states (as different type parameters)… Persistence typestate… Operational typestate… The legal order of operations is encoded in function signatures and enforced by Rust's type checker"; Listing 1 (Page 5) 展示编译器捕获"用 Free inode 传给期望 Init 的函数"。

(3) **DP3 — 原子 rename（rename 指针 + 恢复）**：在目标目录项中增加"rename 指针"字段指向源目录项物理位置，持久保存足够信息；崩溃恢复时扫描该字段完成或回滚 rename。每步要么修改用户不可见的元数据，要么原子修改单个 8 字节值，且必须持久后才进入下一步。
- 证据：§3.1 (Page 6) "SSU adds an extra field, called the rename pointer, to directory entries in order to persistently save enough information to complete the rename operation after a crash… the file system will always complete the rename operation [after the atomic point]."

(4) **DP4 — 反向指针的页管理（backpointer-based page management）**：页面描述符（page descriptor）持有指向其所有者 inode 的反向指针（类似 NoFS），使页分配/释放的更新依赖规则变为常量次数、无需额外持久结构——简化依赖规则与 typestate 管理。
- 证据：§3.4 (Page 8) "each page descriptor contains a backpointer to its owner (similar to NoFS)… This approach simplifies dependency rules for updates involving page allocation and deallocation"; §4.1 (Page 10) "With backpointers, these operations involve a constant number of persistent updates and no additional durable structures."

(5) **DP5 — Alloy 模型检验 SSU 设计**：构建 SquirrelFS 的 Alloy 模型（类型状态转换 ↔ next-state 谓词一一对应），模型检查崩溃与恢复场景，在设计层面发现并修正多个崩溃一致性问题（如 rename 后目录项复活、. / .. 依赖规则错误）。
- 证据：§3.5 (Page 9) "we built a model of SquirrelFS in the Alloy model checking language… check SquirrelFS's design for crash-consistency bugs"; §4.2 (Page 10) "Alloy found an instance of the model where a crash during rename followed by deallocation of the destination directory entry could cause an invalid directory entry to reappear."

---

## +1 System & Experiment（如何实现与评估）

**实现规模与形态**：SquirrelFS 用 Rust 实现约 7.5K LOC，通过 Rust for Linux 的绑定连接 Linux VFS 层，作为内核文件系统（loadable kernel module），未修改 Rust 语言。持久布局简单：superblock / inode table / page descriptor table / data pages 四段；使用易失分配器（per-CPU 页分配器 + 共享 inode 分配器）与 DRAM 索引，挂载时扫描重建。所有系统调用同步，fsync 为 no-op，元数据操作崩溃原子、数据操作当前不原子（与 NOVA 默认一致）。
- 证据：§3.4 (Page 7-8) "We implemented SQUIRRELFS in Rust with 7500 LOC… uses bindings from the Rust for Linux project… All system calls in SQUIRRELFS are synchronous… fsync is a no-op… Data-related operations are not atomic in the current SQUIRRELFS prototype, which matches the default behavior of other PM file systems like NOVA."

**评估设置**：双 socket 32 核、128GB DRAM、一块 128GB Intel Optane DC PM，Debian Bookworm + Linux 6.3；对比 Ext4-DAX、NOVA、WineFS（三者均配置为只保证元数据一致性，与 SquirrelFS 对齐）。基准：系统调用延迟（1K/16K append/read、creat、mkdir、rename、unlink）、Filebench（fileserver/varmail/webserver/webproxy）、YCSB on RocksDB、LMDB、git checkout、挂载/恢复时间、编译/内存/CPU 开销、正确性（Chipmunk + Alloy + xfstests）。
- 证据：§5.1 (Page 12) "We evaluate SQUIRRELFS on a two-socket, 32-core machine with 128GB of memory and one 128GB Intel Optane DC Persistent Memory Module… We compare SQUIRRELFS against ext4-DAX, NOVA, and WineFS."

**关键结果**：
- 系统调用延迟：最低延迟的 FS 通常是 WineFS 或 SquirrelFS（Figure 5a）。
- Filebench：fileserver +8%、varmail +13%（优于次快系统）；webserver/webproxy 在最快系统 10% 以内（Figure 5b）。
- YCSB/RocksDB：在 100% 小插入的 Load A/E 上最优，Run A/F（50% 更新/读改写）最优；其余在 Ext4-DAX 10% 以内——得益于无日志/日志（Figure 5c）。
- LMDB：各系统吞吐彼此相差 12% 以内（Figure 5d）；git checkout 各系统 8% 以内。
- 挂载/恢复：空盘 ~5.5s、满盘 30.5s；恢复挂载空 5.76s、满 55.5s（Table 2）——高于其他 PM FS（需重建易失索引）。
- 编译：SquirrelFS ~10s（含类型检查），对比 FSCQ 验证约 11 小时、VeriBetrKV 1.8 小时（Table 3）。
- 正确性：Chipmunk 24 小时崩溃测试**未发现 SSU 检查代码中的顺序类崩溃一致性 bug**（在未检查部分发现 4 个，与顺序无关）；xfstests 通过全部支持的 67 项；Alloy 模型绑定 2 操作、10 持久对象、30 步轨迹验证一致性不变量。
- 证据：§5.3 (Page 12) "SQUIRRELFS achieves slightly better throughput than the next fastest system on fileserver and varmail (8% and 13% better, respectively) and within 10% of the fastest system on both webserver and webproxy"; §5.5 (Page 13-14) Table 2; §5.6 (Page 14) Table 3; §5.7 (Page 14-15) "Chipmunk did not find any ordering-related crash-consistency bugs in SQUIRRELFS."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P2) |
| Big Background | §2.2 (P4), §3.6 (P9) |
| Small Background | §2.1 (P4), §6 (P15) |
| Problems | §1 (P2), §2.1 (P4), §3.1 (P5) |
| Root Cause | §2.2 (P4), §3.1 (P5) |
| Key Idea | Abstract (P2), §3 (P5) |
| Design Points | §3.1 (P5-6), §3.2 (P6-7), §3.4 (P8), §4.1 (P10), §3.5/§4.2 (P9-10) |
| System & Experiment | §3.4 (P7-8), §5.1–5.7 (P12-15), Table 2/3 (P14) |
