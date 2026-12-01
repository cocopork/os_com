# HLS-L0 — Membrane: Operating System Support for Restartable File Systems

**Venue:** ACM Transactions on Storage, Vol. 6, No. 3, Article 11 (2010)；早前版本发表于 FAST（8th USENIX FAST）
**Authors:** Swaminathan Sundararaman, Sriram Subramanian, Abhishek Rajimwale, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau, Michael M. Swift（University of Wisconsin–Madison）
**Source:** `research1/related_work/Membrane.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-18

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

Membrane 是一组操作系统修改，用于支持**可重启文件系统（restartable file systems）**：让 OS 能容忍一大类文件系统故障，且对运行中的应用保持透明——故障时文件系统重启、状态恢复、挂起的应用请求像没发生故障一样被服务。Membrane 通过轻量级日志与检查点基础设施提供透明恢复，并含新颖技术提升故障预期与恢复机制的性能与正确性。设计上，Membrane 用硬件异常 + 软件检查（复用文件系统已有的 assert/BUG/panic）检测故障，用检查点划分 epoch + 五种日志/栈（op-log、s-log、m-table、l-stack、u-stack）跟踪状态，恢复时"暂停并停靠线程→展开在飞线程→提交上一 epoch 脏页→卸载→重挂载→前滚→重启执行"。用 ext2、ext3、VFAT 测试，显示低开销（基准 <2%）且能容忍约 50 个故障注入实验的广泛崩溃；每个文件系统只需加约 5 行代码即可重启。

- 证据：Abstract (P1) "We introduce Membrane, a set of changes to the operating system to support restartable file systems. Membrane allows an operating system to tolerate a broad class of file system failures… upon failure, the file system restarts, its state is restored, and pending application requests are serviced as if no failure had occurred… We tested Membrane with ext2, ext3, and VFAT… Membrane induces little performance overhead and can tolerate a wide range of file system crashes."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **操作系统与子系统故障是常态**：无论软件 bug（Engler 等）还是硬件位翻转（Milojicic 等），大型代码库脆弱，最小实现/环境问题都可能使整个单体内核失败。设备驱动故障容忍研究已有大量进展（地址空间隔离 + 微重启，如 Nooks/Shadow Drivers、微内核架构、虚拟机），但**文件系统同样含大量 bug 且不是驱动**——ZFS/XFS/UFS 近 10 万行代码、仍在活跃开发（ext4/btrfs），是"大、复杂、开发中"的 bug 温床。
- 证据：§1 (P2) "Operating systems crash… large code bases are brittle… Recent research has made great headway in operating-system crash tolerance, particularly in surviving device driver failures… Many recent studies have shown that file systems contain a large number of bugs… file systems are large, complex, and under development, the perfect storm for numerous bugs to arise."

(2) **驱动恢复技术不能直接用于文件系统**：文件系统与驱动不同——高度有状态（管理大量内存内与持久数据）、状态散布于内核各处（页缓存、动态内存）、盘上状态重启时须一致。崩溃时需更多小心以在保持 OS 其余部分完好时恢复。
- 证据：§1 (P2) "File systems, unlike device drivers, are extremely stateful… file systems spread such state across many parts of the kernel, including the page cache, dynamically-allocated memory, and so forth… On-disk state of the file system also needs to be consistent upon restart… a great deal more care is required to recover while keeping the rest of the OS intact."

(3) **两类既有方法（heavyweight/stateless）都不适配文件系统**：故障隔离技术按"开销"（lightweight/heavyweight）与"可恢复状态量"（stateless/stateful）两轴分类；重机制（地址空间边界、全系统 checkpoint/restart）对追求高性能的文件系统不可行（Nooks 内核耗时近 6×）；轻机制（SafeDrive 断言、语言方法）多为 stateless、无法处理文件系统所需的 stateful 恢复。
- 证据：§2/Table I (P4-5) "placing address-space boundaries between the OS and the file system greatly increases the amount of data copying (or page remapping) that must occur and thus is untenable… we know of none that work for stateful subsystems such as file systems. Thus, there is a need for a lightweight, transparent, and stateful approach to fault recovery."

---

## 3. Small Background（直接延伸的具体前作）

(1) **Nooks 与 Shadow Drivers**：用内存管理硬件构建设备驱动隔离边界，恢复靠重启失败驱动 + 把客户端错误码/技巧转移；但内核开销高（近 6×），且恢复简单（仅重新初始化），无法用于有状态的文件系统。
- 证据：§2.1 (P4) "The kernel cost of Nooks (and related approaches) is high, in this one case spending nearly 6× more time in the kernel… such recovery is relatively straightforward: only a simple reinitialization must occur before reintegrating the restarted driver into the OS."

(2) **SafeDrive**：用 C→C 转换自动给驱动加断言（空指针/越界索引触发恢复重启驱动）；轻量、低开销，但恢复后驱动处于初始状态——不处理有状态子系统，不能直接用于文件系统。
- 证据：§2.2 (P5) "SafeDrive is lightweight and induces relatively low overheads… the SafeDrive recovery machinery does not handle stateful subsystems; as a result, the driver will be in an initial state after recovery… cannot be applied directly to file systems."

(3) **CuriOS / EROS 等有状态恢复尝试**：CuriOS 用微内核地址空间边界 + 把会话状态放独立保护域（服务 buggy 时仍安全），但保护昂贵、数据密集场景的频繁内核穿越主导性能；EROS 等重 checkpoint/restart 也共享此性质。它们对文件系统这种共享状态（页缓存页）的处理有限。
- 证据：§2.3 (P5) "CuriOS… places such state in an additional protection domain where it can remain safe from a buggy service. However, the added protection is expensive… It also seems that there is little shared state as is common in modern systems (e.g., pages in a page cache)."

(4) **文件系统故障检测基础**：文件系统代码已有大量显式错误检查（assert/BUG/panic，Table II 统计各 FS 调用次数），触发时使系统崩溃（panic）后 FS 不可用或只读。Membrane 复用这些检查，把"崩溃系统"转为"触发恢复"。
- 证据：§3.4/Table II (P9/P13) "file systems contain assertions as well as calls to panic() and similar functions. We take advantage of such internal integrity checking and transform calls that would crash the system into calls into our recovery engine."

---

## 4. Problems（论文解决的具体问题）

(1) **文件系统崩溃通常让整个 OS 不可用/应用被杀**：标准 Linux 下，注入故障多触发内核 oops、执行操作的应用总被杀、1/3 情形文件系统不可用需重启+fsck——即便硬化内核/FS 边界（+boundary）加参数检查，多数错误码仍未被文件系统正确处理/传播，应用总被杀、FS 不一致/不可用。
- 证据：§6.1 (P23) "Linux does a poor job in recovering from the injected faults; most faults (around 91%) triggered a kernel 'oops' and the application… was always killed. Moreover, in one-third of the cases, the file system was left unusable, thus requiring a reboot and repair (fsck)… the returned error code was not handled properly (or propagated) by the file system. The application was always killed and the file system was left inconsistent, unusable, or both."

(2) **文件系统是有状态子系统，恢复极难**：文件系统管理海量内存内+持久状态、散布内核各处（文件描述符、内核锁、内存 inode/dir、页缓存页）；崩溃后需正确管理这些状态才能透明重启，而非驱动式简单重新初始化。
- 证据：§3 (P6) "A primary challenge in restarting file systems is to correctly manage the state associated with the file system (e.g., file descriptors, locks in the kernel, and in-memory inodes and directories)."

(3) **轻量（无地址空间边界）下非 fail-stop 故障难处理**：若文件系统与内核间无重边界，恶意写（wild writes）可静默破坏内核其余部分，直到出现可检测故障——此时恢复可能失败；Membrane 的软边界是固有弱点。
- 证据：§3.2/§1 (P7/P3) "The major drawback of our approach is that the boundary we use is soft: some file system bugs can still corrupt kernel state outside the file system and recovery will not succeed… it is possible that some types of crashes (e.g., wild writes) will corrupt kernel data structures and thus prohibit complete recovery, an inherent weakness of Membrane's architecture."

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

根本症结在于**文件系统是有状态的、且与内核紧密交织（intertwined）**：文件系统调用内核（分配内存、拿锁、页缓存交互）、内核又回调文件系统，形成交织执行路径。崩溃后若要透明重启，必须：(a) 正确重建文件系统的内存状态（文件描述符、锁、inode/dir、页缓存页），(b) 清理内核中被文件系统改动的状态（内存分配、全局锁），(c) 防止文件系统进一步损害内核。而"轻量（无地址空间边界）"这一前提又使"检测→隔离→回滚"更困难——因为无法即时把非 fail-stop 故障变为 fail-stop。Membrane 的解决方案：**用检查点划分 epoch + 五类日志/栈跟踪状态（补偿性：m-table/l-stack/u-stack 撤销已发生动作；恢复性：op-log/s-log 恢复内存状态）+ skip/trust 展开协议**——"跳过文件系统代码、信任内核代码处理错误返回"，从而在无硬件边界下实现有状态的轻量透明恢复。
- 证据：§3.3/§4.4.2 (P8/P18-19) "Once a fault has been detected in the file system, Membrane rolls back the state of the file system to a point in the past that it trusts… this checkpoint serves to divide file-system operations into distinct epochs… The protocol skips over file system code but trusts the kernel code to behave reasonably in response to a failure and thus manage kernel state correctly."

---

## 6. Key Idea（1 句话）

Membrane 的核心洞察是：**用"检查点划分 epoch + 五类日志/栈跟踪状态 + skip/trust 展开协议"在无地址空间边界的轻量前提下实现有状态文件系统的透明重启**——故障时回滚到受信检查点、重放操作日志恢复状态、展开在飞线程并信任内核清理自身状态，使应用几乎无感。

- 证据：§3.3/Abstract (P8/P1) "Once a fault has been detected in the file system, Membrane rolls back the state of the file system to a point in the past that it trusts… Membrane achieves its performance and robustness through the application of a number of novel mechanisms."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — 故障检测（复用现有检查 + 轻量边界）**：硬件异常（空指针、除零等由处理器捕获、经指令指针判断是否在 FS 模块）作为第一线；软件技术复用文件系统已有断言/panic/BUG（Table II 统计），把"崩溃系统"转为触发恢复；另加约 100 个文件系统/内核边界的参数检查包装（防坏参数破坏内核对象）。检测到故障后"文件系统任何方面都不再被信任"。
- 证据：§3.4/§4.2 (P9/P13) "The hardware support is simple: null pointers, divide-by-zero, and many other exceptions are caught by the hardware and routed to the Membrane recovery subsystem… We take advantage of such internal integrity checking and transform calls that would crash the system into calls into our recovery engine… we have added a set of checks across the file-system/kernel boundary."

(2) **DP2 — 故障预期（检查点 + 五类日志/栈）**：检查点划分 epoch（checkpoint = 无操作跨越多 epoch 的一致边界）；对无事务机制的 FS（ext2/VFAT）在 VFS 层提供通用检查点（把若干操作组成事务原子提交 + COW 标记页，允许上一 epoch 检查点与当前 epoch 操作并发）。状态跟踪五类：op-log（记录 epoch 内状态修改操作）、s-log（记录 epoch 开始打开的会话与文件位置）、m-table（malloc 跟踪，GFP_RESTARTABLE 标志）、l-stack（全局锁获取序，LIFO 释放）、u-stack（跨代码边界的寄存器状态以展开线程）。
- 证据：§3.5/§4.3 (P9-11/P14-17) "Membrane must track changes to various aspects of file system state… accomplished with five different types of logs or stacks… a checkpoint as a consistent boundary between epochs… the CPM implements a copy-on-write-based checkpoint to partition pages into different epochs."

(3) **DP3 — 页偷取（page stealing，低成本操作日志）**：朴素 op-log 需记录每次写的数据（时间+空间昂贵）。页偷取利用"脏页在检查点前留在内存（页缓存）"这一事实——重放写时从缓存偷页（在恢复移除前）写盘，只记录对页缓存的引用；同块多次写只需重放最后一次（前次只更新文件位置）。使 op-log 大小与开销大减。
- 证据：§4.3.1 (P14-15) "Membrane avoids the need to log this data through a novel page-stealing mechanism… it steals the page from the cache… and writes the stolen page to disk… When two writes to the same block have taken place, note that only the last write needs to be replayed."

(4) **DP4 — skip/trust 展开协议（处理交织执行）**：文件系统与内核交织执行使朴素展开困难（内核改动状态不会被恢复清理）。skip/trust 协议"跳过文件系统代码、信任内核代码对错误返回做合理响应"——把错误码放到栈上合适位置、模拟失败的文件系统例程返回给内核，让内核代码运行并清理资源；控制流捕获（把 FS 代码页标为不可执行，下一次执行即陷入）用于停住其他在飞线程并逐层展开（Linux 内核有 12 处未检查返回值处需补代码）。
- 证据：§4.4.1/§4.4.2 (P18-19) "Membrane… immediately marking all code pages of the file system as non-executable… control-flow capture… The protocol skips over file system code but trusts the kernel code to behave reasonably in response to a failure… mimicking an error return from the failed file-system routine to the kernel."

(5) **DP5 — COW 检查点（低成本 epoch 划分）**：对无事务机制的 FS，用页表保护特性实现基于 COW 的检查点——检查点管理器（CPM）把脏页标 COW，后续写触发 COW 故障写新页；按检查点号关联页，上一 epoch 的脏页由 pdflush 在下一 epoch 期间闲时写出，新脏页在上一 epoch 完全刷完前留在内存。为内核页显式添加 COW 支持（此前无）。检查点策略：时间（5 秒）+ 脏块阈值（40MB）+ 应用强制落盘时触发。
- 证据：§4.3.3 (P16-17) "using the protection features provided by the page table, the CPM implements a copy-on-write-based checkpoint… We explicitly added support for copy-on-write machinery for kernel pages in Membrane… Our current policy… just uses time (5 secs) and a dirty-block threshold (40MB)."

---

## +1 System & Experiment（如何实现与评估）

**实现**：Membrane 在 Linux 2.6.15（x86-64）实现；功能封装于两个后台线程——检查点管理器（CPM）与恢复管理器（RM），并大量使用插桩（VFS 层）跟踪状态；文件系统以可加载内核模块插入（保证代码页独立 4KB 页便于控制流捕获）。与三个文件系统（ext2、VFAT、ext3）配合，文件系统特定改动仅 4–5 行（ext3 另加 4 行 JBD 通知事务起止）；内核改动：无检查点版 3468 行新增/41 行修改，带检查点版 5369/89（多为"原内核未检查 FS 返回错误"处补处理）。
- 证据：§4/§6.3/Table IX (P12/P26-27) "Much of the functionality of Membrane is encapsulated within two components: the checkpoint manager (CPM) and the recovery manager (RM)… For ext3, we also added four lines of code to JBD… Most of the modified lines indicate places where the vanilla kernel did not check/handle errors propagated by the file system."

**评估平台**：2.2GHz Opteron、两个 80GB WD 盘、2GB 内存、Linux 2.6.15；ext3 以 data journaling 模式挂载。
- 证据：§6 (P21) "All experiments were performed on a machine with a 2.2GHz Opteron processor, two 80GB WDC disks, and 2GB of memory running Linux 2.6.15."

**评估三轴**：
- 透明性（§6.1，Table III/IV/V）：对 ext2/VFAT/ext3 各注入 47 个故障（虚拟内存/磁盘/内核正确性三类暂态错误），比较 vanilla、+boundary、+Membrane 三种配置。vanilla 下约 91% 触发 oops、应用总被杀、1/3 情形 FS 不可用需 fsck；+boundary 应用仍总被杀、FS 不一致；+Membrane 下故障被处理、应用无感、FS 保持一致可用。
- 性能（§6.2，Table VI/VII/Figure 5）：微基准（seq/rand read/write、create/delete）与宏基准（Sort、OpenSSH、PostMark）开销均 0%–2%；恢复时间随状态量次线性增长、各情形仅几毫秒（Table VIII：脏页 10→40MB 12.9→16.1ms、会话 200→800 12→22ms、日志 1K→100K 15.3→25.2ms；全空 8.6ms）；崩溃后约 10ms 内重启 FS（Figure 5），后续读稍慢因间接块被丢弃需重读。
- 一般性（§6.3，Table IX）：ext2/VFAT（无崩溃一致性机制、盘布局完全不同）与 ext3（有 journaling）都只需最小改动（4–5 行 FS + 4 行 JBD）；无删改现有代码。
- 证据：§6.1–6.3 (P21-27) 与 Table III/IV/V/VI/VII/VIII/IX、Figure 5。

**局限与讨论（§5）**：软边界——FS 若破坏内核其他数据/代码/盘上数据，Membrane 无法恢复（需最小化故障到检测的延迟）；假设内核代码即使 FS 失败返回错误也能正确工作（约 20 处需补检查）；重启可能对应用可见（如 inode 号在重放时可能不同，应用需 sync 才能保证 inode 号有效）。副作用：鼓励开发者快速打补丁把损坏转成 fail-stop 崩溃、放更多完整性检查。
- 证据：§5 (P20-21) "without address-space-based protection, file system faults may corrupt other components of the system… an important factor in Membrane's success will be minimizing the latency between when a fault occurs and when it is detected… in some scenarios, a file system restart can be visible to applications."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P1) |
| Big Background | §1 (P2), §1 (P2), §2/Table I (P4-5) |
| Small Background | §2.1 (P4), §2.2 (P5), §2.3 (P5), §3.4/Table II (P9/P13) |
| Problems | §6.1 (P23), §3 (P6), §3.2/§1 (P7/P3) |
| Root Cause | §3.3/§4.4.2 (P8/P18-19) |
| Key Idea | §3.3/Abstract (P8/P1) |
| Design Points | §3.4/§4.2 (P9/P13), §3.5/§4.3 (P9-11/P14-17), §4.3.1 (P14-15), §4.4.1/§4.4.2 (P18-19), §4.3.3 (P16-17) |
| System & Experiment | §4/§6.3/Table IX (P12/P26-27), §6 (P21), §6.1–6.3 (P21-27), Table III-IX, Figure 5, §5 (P20-21) |
