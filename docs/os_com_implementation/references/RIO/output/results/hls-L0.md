# HLS-L0 — The Rio File Cache: Surviving Operating System Crashes

**Venue:** 7th International Conference on Architectural Support for Programming Languages and Operating Systems (ASPLOS VII, 1996), pp. 74–83
**Authors:** Peter M. Chen, Wee Teck Ng, Subhachandra Chandra, Christopher Aycock, Gurushankar Rajamani, David Lowell（University of Michigan）
**Source:** `research1/related_work/RIO.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-18

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

Rio（RAM I/O）文件缓存的目标是**让普通主内存对系统崩溃安全**——通过"保护崩溃期间的内存 + 在重启（warm reboot）时恢复"使文件缓存中的文件能跨越操作系统崩溃而存活，从而获得两全其美：**与写直达（write-through）文件缓存同等的可靠性 + 与纯写回（write-back）缓存同等的性能**（消除所有可靠性驱动的磁盘写）。实现上，Rio 修改 Digital Unix：用虚拟内存保护（强制所有地址经 TLB）+ 代码补丁防止内核过程意外覆写文件缓存（防直接破坏），用"寄存器（registry）+ 崩溃转储到 swap + 重启后用户态恢复"实现 warm reboot，并关闭可靠性驱动的磁盘写、把元数据写入按磁盘般有序。广泛崩溃注入测试（13 类故障、1950 次崩溃）表明：即便无保护，warm reboot 也使内存可靠性接近写直达文件系统；加保护后比写直达更安全且开销近乎为零。性能上，Rio 比写直达文件系统快 4–22 倍、比标准 Unix 文件系统快 2–14 倍、比"冒 30 秒数据丢失风险"的优化系统快 1–3 倍。

- 证据：Abstract (P1) "The goal of the Rio (RAM I/O) file cache is to make ordinary main memory safe for persistent storage by enabling memory to survive operating system crashes. Reliable memory enables a system to achieve the best of both worlds: reliability equivalent to a write-through file cache… and performance equivalent to a pure write-back cache, with no reliability-induced writes to disk."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **存储层级与"内存不可靠"的共识**：现代存储层级组合内存、磁盘、光/磁带以追赶处理器速度；磁盘被视为长期数据（文件）的可靠存放处，而随机访问内存被视为不可靠（易受断电与 OS 崩溃影响）。内存对断电的脆弱易修（UPS 或不挥发内存），但对 OS 崩溃的脆弱更具挑战。
- 证据：§1 (P1) "I/O devices such as disks and tapes are considered reliable places to store long-term data… However, random-access memory is viewed as an unreliable place to store permanent data (files) because it is vulnerable to power outages and operating system crashes."

(2) **内存"不可靠"迫使性能/可靠性权衡**：应用要求高可靠性（如事务处理）会同步写盘，吞吐受限于磁盘；多数 Unix 文件系统用异步写缓解，但不保证落盘时机；有的进一步延迟写（30 秒），冒丢失 30 秒数据风险（1/3–2/3 新写数据存活超过 30 秒，故大量写最终仍须穿透到盘）；纯写回只适用于可靠性不重要的应用。
- 证据：§1 (P1) "Memory's perceived unreliability forces a tradeoff between performance and reliability… the delay period before data is safe lowers reliability… Some file systems improve performance further by delaying some writes to disk… This delay is often set to 30 seconds, which risks the loss of data written within 30 seconds of a crash."

(3) **硬件/内存保护与可靠内存的研究趋势**：许多商用 I/O 设备（固态盘、非易失盘缓存、Prestoserve 写缓冲）因 I/O 接口而内存可靠，但受 I/O 总线低带宽高开销限制；用普通主内存存文件会更优（已有大量内存、随机访问、快速）。Phoenix（双版本内存文件系统+COW+周期 checkpoint）、Harp（复制日志于电池后备内存）、Recovery Box、eNVy（flash RAM）、Durable Memory RS/6000 等代表"让内存/后备存储可靠"的方向。
- 证据：§5/§6 (P7) "Many commercial I/O devices contain memory. This memory is assumed to be reliable because of the I/O interface used to access it… Being able to use ordinary main memory to store files reliably would be much better… Phoenix is the only file system we are aware of that attempts to make all permanent files reliable while in main memory… Harp protects a log of recent modifications by replicating it in volatile, battery-backed memory…"

---

## 3. Small Background（直接延伸的具体前作）

(1) **内存保护机制**：虚拟内存保护（Sullivan 的 "expose page" 方案，写权限位）看似理想——关闭文件缓存页的写权限位会使未授权 store 触发保护违规；代码补丁（Wahbe 的沙箱）通过在内核每条 store 前插入检查。但许多系统允许某些内核访问绕过虚拟内存保护（如 DEC Alpha 的 KSEG 物理地址绕过 TLB），需专门处理。
- 证据：§2.1 (P2) "At first glance, the virtual memory protection of a system seems ideally suited to protect the file cache from unauthorized stores… File cache procedures must enable the write-permission bit in the page table before writing a page and disable writes afterwards… For example, addresses in the DEC Alpha processor with the two most significant bits equal to 1 0 bypass the TLB; these are called KSEG addresses."

(2) **故障注入与崩溃研究**：故障注入模型源于商用 OS 崩溃研究（Sullivan/Lee）与先前故障注入工作（Barton/Kao/Kanawati）；工作负载如 Andrew 基准；内存可靠性研究如 Baker 的 "checking recoverable memory"（校验和检测）与 Recovery Box（恢复状态存于内存区域、跨崩溃保留、以校验和验证）。
- 证据：§3.1/§6 (P3/P7) "Our models are derived from studies of commercial operating systems Sullivan91b, Lee93 and from prior models used in fault-injection studies… The Recovery Box stores system state used in recovery in a region of memory… Baker and Sullivan expect few crashes to corrupt the contents of the Recovery Box and so rely primarily on checksums to verify that data is intact."

(3) **减少可靠性写/延迟写的文件系统优化**：BSD 4.4 只延迟部分写块且仅到文件关闭；"no-order"系统（延迟全部数据与元数据至 update 运行）是 Ganger 的性能上界；AdvFS 日志化元数据更新减少元数据同步代价。Rio 以"可靠性写为零 + 内存存活崩溃"超越这些。
- 证据：§4 (P6) "UFS's poor performance is due in large part to its synchronous metadata updates. To eliminate this bottleneck, we enhanced UFS to delay all data and metadata until the next time update runs; this is the optimal 'no-order' system in Ganger94… AdvFS is a journalling file system that reduces the penalty of metadata updates by writing metadata sequentially to a log."

---

## 4. Problems（论文解决的具体问题）

(1) **内存崩溃脆弱性导致的可靠性-性能权衡**：因为内存被视为崩溃时不可靠，系统定期写盘，额外磁盘流量降低性能、落盘前的延迟期降低可靠性；事务处理应用只有数据写盘才视为提交，吞吐受限磁盘。
- 证据：§1 (P1) "Because memory is viewed as unsafe, systems periodically write data back to disk. The extra disk traffic lowers performance, and the delay period before data is safe lowers reliability."

(2) **保护文件缓存不被内核崩溃破坏的困难**：内存接口简单（任何内核过程的任何 store 指令都可能改任意内存），简单软件错误（解引用未初始化指针）容易意外破坏内存；且许多系统允许内核访问绕过虚拟内存保护（KSEG 物理地址），使写保护失效。
- 证据：§2.1 (P2) "The interface used to access memory is simple--any store instruction by any kernel procedure can easily change any data in memory simply by using the wrong address… many systems allow certain kernel accesses to bypass the virtual memory protection mechanism and directly access physical memory… addresses in the DEC Alpha… with the two most significant bits equal to 1 0 bypass the TLB."

(3) **内存直接破坏 vs 磁盘**：磁盘难以被非 I/O 过程直接覆写，而内存易被直接破坏（这是随机存取内存的弱点）；间接破坏（一系列事件导致过程用错误参数调用 I/O 过程）对内存与磁盘都成立。Rio 的保护机制只防直接破坏。
- 证据：§3.2 (P4) "Memory is more vulnerable than disks to direct corruption, because it is nearly impossible for a non-disk procedure to directly overwrite the disk drive… We are interested primarily in protecting memory from direct corruption, because this is the weak point of random-access memories."

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

根本症结在于**内存的访问接口与磁盘完全不同**：磁盘接口显式而复杂（设备驱动形成 I/O 控制块、写 I/O 寄存器、错误检查），非设备驱动过程几乎不可能偶然模仿；而内存接口简单——任何 store 指令都能改任何数据，任何内核过程都可能在崩溃时用错误地址破坏文件缓存。因此人们把内存视为"崩溃时不可靠"，从而被迫用周期性磁盘写换取可靠性，牺牲性能。Rio 的洞察是：**如果能让内存"存活"系统崩溃（崩溃时保护 + 重启时恢复），就无需为可靠性写盘**——从而把"内存不可靠"这一预设变为"内存可靠"，同时获得写回性能与写直达可靠性。而这要求两件事：①保护内存免于崩溃时的意外覆写（防直接破坏）；②warm reboot 恢复（防数据丢失）。
- 证据：§2.1/Abstract (P2/P1) "The reason most people view battery-backed memory as vulnerable during a crash yet view disk as protected is the interface used to access the two storage media. The interface used to access disks is explicit and complex… In contrast, the interface used to access memory is simple--any store instruction by any kernel procedure can easily change any data in memory simply by using the wrong address… The goal of the Rio (RAM I/O) file cache is to make ordinary main memory safe for persistent storage by enabling memory to survive operating system crashes."

---

## 6. Key Idea（1 句话）

Rio 的核心洞察是：**因为内存"崩溃时不可靠"纯粹源于其简单易破坏的访问接口而非物理本质，所以通过"崩溃时保护内存（防直接破坏）+ warm reboot 恢复内存（防丢失）"即可让普通主内存像磁盘一样可靠，从而把"可靠性驱动的磁盘写"降为零，兼得写回性能与写直达可靠性**。

- 证据：Abstract/§2.3 (P1/P3) "The goal of the Rio (RAM I/O) file cache is to make ordinary main memory safe for persistent storage by enabling memory to survive operating system crashes… First, reliability-induced writes to disk are no longer needed, because files in memory are as permanent and safe as files on disk."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — 内存保护（防直接破坏）**：用虚拟内存保护使文件缓存成为内核内受保护模块——关闭文件缓存页写权限位、由文件缓存过程在写前开启/写后关闭；并解决 KSEG 物理地址绕过 TLB 的问题：①当前方法——在支持处理器（Alpha 21064、x86、Sparc、PowerPC）上强制所有地址经 TLB（映射 KSEG 地址到物理地址，使写保护生效，几乎零开销）；②代码补丁——对无法禁止物理地址绕过 TLB 的处理器，在每条内核 store 前插入检查（20–50% 慢，仅作后备）。用户 mmap 文件不需内核修改。
- 证据：§2.1 (P2-3) "By turning off the write-permission bits in the page table for file cache pages, the system will cause most unauthorized stores to encounter a protection violation… Our current method disables the ability of the processor to bypass the TLB… A second method called code patching… inserts a check before every kernel store… the performance of code patching is 20-50% slower than with our current protection method."

(2) **DP2 — Warm Reboot（防丢失/防间接破坏恢复）**：重启时读取崩溃前物理内存中的文件缓存内容并更新文件系统。为简化实现，维护独立的"寄存器（registry）"内存区记录恢复所需信息（每文件缓存缓冲的物理地址、文件 id（设备+inode 号）、偏移、大小；每 8KB 页仅 40 字节，变化低频、开销低）。warm reboot 分两步：VM/文件系统初始化前把物理内存全部转储到 swap 分区（保存文件缓存与寄存器，类似崩溃转储但系统健康必成功）+ 用寄存器恢复元数据到盘（fsck 前文件系统完整）；系统完全启动后，用户态进程分析转储并用正常 open/write 调用恢复 UBC。
- 证据：§2.2 (P3) "we keep and protect a separate area of memory, which we call the registry, that contains all information needed to find, identify, and restore files in memory… Before the VM and file system are initialized, we dump all of physical memory to the swap partition… After the system is completely booted, a user-level process analyzes the memory dump and restores the UBC using normal system calls such as open and write."

(3) **DP3 — 消除可靠性写 + 元数据有序性 + 元数据原子性（文件系统影响）**：关闭可靠性写（把多数 bwrite/bawrite 改为 bdwrite、sync/fsync 立即返回、避免崩溃前写回脏数据）；元数据写入需像对磁盘那样仔细排序（因缓冲缓存数据现在"永久"）；利用内存高吞吐保证关键元数据更新的原子性——写前复制到影子页、改注册表指向影子、写完原子指回原缓冲。
- 证据：§2.3 (P3) "First, reliability-induced writes to disk are no longer needed… We disable buffer cache writes… by turning most bwrite and bawrite calls to bdwrite… Second, metadata updates in the buffer cache must be as carefully ordered as those to disk, because buffer cache data is now permanent… Third, memory's high throughput makes it feasible to guarantee atomicity when updating critical metadata information… it first copies the contents to a shadow page and changes the registry entry to point to the shadow… atomically points the registry entry back to the original buffer."

(4) **DP4 — 可靠性评估方法论（故障注入 + 双重检测）**：13 类故障注入（位翻转、内核指令修改、特定编程错误注入：初始化、指针、分配、复制越界、off-by-one、同步错误），1950 次崩溃、74 种错误信息；用校验和检测直接破坏、memTest 合成负载（可复现、记录进度、崩溃后重建比对）检测直接与间接破坏；另对未修改文件保留双副本比对。
- 证据：§3.1/§3.2 (P3-4) "The wide variety of faults we inject (13 types)… the sheer number of crashes we performed (1950) give us confidence… we maintain a checksum of each memory block in the file cache… we create a special workload called memTest whose actions and data are repeatable and can be checked after a system crash."

---

## +1 System & Experiment（如何实现与评估）

**实现**：Rio 修改 DEC Alpha 工作站（DEC 3000/600）上的 Digital Unix V3.0（OSF/1，基于 Mach 2.5 的单体内核）。Digital Unix 用两个缓冲存文件数据：目录/符号链接/inode/superblock 存传统 Unix 缓冲缓存；普通文件存 Unified Buffer Cache（UBC）。UBC 用物理地址访问（不映射进内核虚拟地址空间以省 TLB 槽），VM 系统与 UBC 按负载动态交换页（I/O 密集负载下 UBC 用 128MB 中的 80MB）。
- 证据：§2 (P2) "We use DEC Alpha workstations (DEC 3000/600) running Digital Unix V3.0 (OSF/1), a monolithic kernel based on Mach 2.5… regular files are stored in the Unified Buffer Cache (UBC)… the UBC is not mapped into the kernel's virtual address space; instead it is accessed using physical addresses… the UBC uses 80 MB of the 128 MB on each computer."

**评估两轴**：
- 可靠性（§3.3，Table 1）：三系统（写直达磁盘缓存 / Rio 无保护 / Rio 有保护）× 13 类故障 × 每类 50 次 = 每系统 650 次崩溃（共 6 机器-月）。磁盘 7/650 (1.1%)、Rio 无保护 10/650 (1.5%)、Rio 有保护 4/650 (0.6%)。结论：无保护时 warm reboot 已使内存可靠性接近写直达（每两月一次崩溃的系统，Rio 无保护 MTTF 约 11 年 vs 磁盘 15 年——约十年丢几个文件块）；有保护比写直达更可靠（保护机制 8 次拦截非法写，写直达可能继续运行并把损坏内存传播到盘）。间接破坏（checksum/memTest）处理。
- 性能（§4，Table 2）：三负载（cp+rm 40MB 源树、Sdet、Andrew）× 七系统（Memory FS、UFS 延迟数据+元数据、AdvFS、UFS、UFS 写直达-on-close、UFS 写直达-on-write、Rio 无保护/有保护）。Rio 接近内存文件系统性能；比 UFS 写直达-on-write 快 4–22 倍、比标准 UFS 快 2–14 倍、比延迟 30 秒优化系统快 1–3 倍（cp+rm 上仍 3 倍）；保护机制几乎零开销（cp+rm 24→25 秒）。
- 证据：§3.3/§4 (P5-6) "Table 1 shows the reliability measurements… 650 crashes… Rio with protection provides reliability even higher than a write-through file cache while issuing no reliability-induced writes to disk!… Rio performs 4-22 times as fast as UFS write-through-on-write and write-through-on-close… Rio's protection mechanism adds almost no performance penalty."

**架构含义（§5）**：①内存管理硬件应继续提供"强制所有访问经 TLB"能力（否则需代码补丁）；②系统应把内存当"可移除外设"（板级失败可移板、复位/重启不清内存——DEC Alpha 支持、PC 不支持）；③软件崩溃是当今失败主因，故硬件冗余增加可延后。相关工作对比：Phoenix（周期 checkpoint 非每写可靠、多副本）、Harp（复制日志、warm reboot 受限）、Recovery Box（视为 hint 非唯一副本）、Sullivan "expose page"（7% 开销 vs Rio 近乎零）、Banatre 稳定事务内存（专用硬件/复制）。
- 证据：§5/§6 (P7-8) "designers of memory-management hardware should continue to provide the ability to force all accesses through the TLB… the system should treat memory like a peripheral that can be removed from the rest of the system… Because software crashes are the dominant cause of failure today, we do not consider the increased vulnerability to hardware failures a serious limitation of Rio."

**局限**：保护机制只防直接破坏（间接破坏会绕过）；warm reboot 的转储（先 dump 到 swap）依赖 swap 容量与系统健康；依赖处理器"强制 TLB"能力（无则代码补丁 20–50% 开销）；用户程序仍可破坏其有写权限的文件；评估在单一 OS（Digital Unix）与 1996 硬件平台。
- 证据：§3.2/§2.1 (P4/P2) "the mechanisms described in Section 2.1 protect only against direct corruption; indirect corruption will circumvent our protection mechanism… code patching should be used only when the processor cannot be configured to map all addresses through the TLB."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P1) |
| Big Background | §1 (P1), §1 (P1), §5/§6 (P7) |
| Small Background | §2.1 (P2), §3.1/§6 (P3/P7), §4 (P6) |
| Problems | §1 (P1), §2.1 (P2), §3.2 (P4) |
| Root Cause | §2.1/Abstract (P2/P1) |
| Key Idea | Abstract/§2.3 (P1/P3) |
| Design Points | §2.1 (P2-3), §2.2 (P3), §2.3 (P3), §3.1/§3.2 (P3-4) |
| System & Experiment | §2 (P2), §3.3/§4 (P5-6), Table 1/2, §5/§6 (P7-8), §3.2/§2.1 (P4/P2) |
