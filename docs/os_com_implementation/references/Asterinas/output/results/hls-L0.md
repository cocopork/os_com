# HLS-L0 — ASTERINAS: A Linux ABI-Compatible, Rust-Based Framekernel OS with a Small and Sound TCB

**Venue:** 2025 USENIX Annual Technical Conference (ATC 2025), pp. 307–322
**Authors:** Yuke Peng（南科大）、Hongliang Tian（蚂蚁集团，co-first）、Junyang Zhang、Ruihan Li、Xiaolin Wang、Chenren Xu、Diyu Zhou、Yingwei Luo（北大/中关村实验室）；Chengjun Chen、Jianfeng Jiang、Shoumeng Yan（蚂蚁集团）；Jinyi Xian、Yinqian Zhang（南科大）
**Source:** `research1/related_work/Asterinas.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-19

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

ASTERINAS 是一个 Linux ABI 兼容、基于 Rust 的**框架内核（framekernel）**操作系统，目标是以**最小且健全（sound）的 TCB** 实现内存安全。核心贡献是提出**框架内核架构**：整个 OS 在单一地址空间（如单体内核）用 Rust 实现，逻辑上分为特权 OS 框架（类似微内核，唯一允许 unsafe）与去特权 OS 服务（必须纯 safe Rust，含设备驱动）。配套 OSTD 是特权框架，提供安全 OS 开发抽象（安全用户-内核交互、安全内核逻辑、安全内核-外设交互），包括 untyped memory 抽象、安全策略注入（scheduler/allocator 可注入）与 10 条安全不变量。基于 OSTD 的 ASTERINAS 支持 210+ Linux 系统调用、多文件系统/套接字/外设，全部用 safe Rust 实现。评估显示：性能与 Linux 相当（LMbench 归一化 1.08、Nginx 1.17、Redis 1.31、SQLite 0.85），内存安全 TCB 仅占代码库约 14.0%（对比 Tock 43.8%、Theseus 62.4%、RedLeaf 66.1%）。

- 证据：Abstract (P2) "we propose a novel OS architecture called framekernel that realizes Rust's full potential to achieve intra-kernel privilege separation, ensuring TCB minimality and soundness… ASTERINAS… Supporting over 210 Linux system calls, ASTERINAS delivers performance on par with Linux, while maintaining a minimized, memory-safety TCB of only about 14.0% of the codebase."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **C 语言内存安全问题的长期困境与 CrowdStrike 事件**：三十年防御 C 内存安全 bug 的研究仍未达真正内存安全；CrowdStrike 事故中数百万 Windows PC 因故障驱动的越界内存访问崩溃；估计 C 编写的系统软件中 60–70% 安全漏洞源于内存安全问题。
- 证据：§1 (P2) "This was starkly demonstrated by the recent CrowdStrike outage, where millions of Windows PCs crashed due to an out-of-bounds memory access in a faulty driver. It is estimated that 60-70% of security vulnerabilities in system software written in C stem from memory safety issues."

(2) **Rust 的兴起与内存安全 OS 运动**：Rust 通过所有权/借用/生命周期提供内存安全（免 GC），被广泛视为 C/C++ 潜在继任者；Linus 背书使 Linux 官方采用 Rust 为第二语言（Rust for Linux/RFL 项目）；Tock、RedLeaf、Theseus 等全新 Rust 内核从零构建，展示 Rust 在该领域的潜力。
- 证据：§1 (P2) "Rust offers memory safety guarantees through innovative language features such as ownership, borrowing, and lifetimes… the Linux kernel has officially adopted Rust as its second programming language and integrated the Rust for Linux (RFL) project… new OS kernels like Tock, RedLeaf, and Theseus are built from the ground up using Rust."

(3) **"unsafe 少用 + 封装"最佳实践 vs 现实**：两个公认最佳实践是"少用 unsafe"与"把 unsafe 封装进安全抽象"；但既有 Rust 内核远未达标——统计显示 unsafe-utilizing crates 占 Linux/Tock/RedLeaf/Theseus 全部 crates 的 55%/93%/62%/32%（Table 1），unsafe 广泛渗透。
- 证据：§1/Table 1 (P2) "two widely accepted best practices have emerged: (1) use unsafe sparingly and (2) encapsulate unsafe code within safe abstractions. However, we have found that existing Rust-based OS kernels often fall short of these standards… unsafe-utilizing crates make up 55%, 93%, 62%, and 32% of all crates in Linux, Tock, RedLeaf, and Theseus, respectively."

---

## 3. Small Background（直接延伸的具体前作）

(1) **Rust for Linux（RFL）与"Rustify 主流 OS"**：RFL 让开发者写"叶"内核模块，2022 官方合并、2024 打下基础（三个基本 Rust 驱动入树）；但 RFL 必须为 Linux 巨量遗留 C API 提供安全抽象，导致大量 unsafe——上游已有 19K 行、另有 112K 行待合入，预计随覆盖子系统增长至数十万行，TCB 庞大。教训：在遗留单体内核上构建安全抽象不可避免地大量使用 unsafe。
- 证据：§2.2 (P4) "RFL has to offer safe Rust abstractions over Linux's extensive legacy C APIs, resulting in substantial use of unsafe Rust… RFL already has 19K lines of Rust code upstream, with an additional 112K lines staged… As RFL expands… we expect its codebase to grow to hundreds of thousands of lines… Lesson Learned: Constructing safe Rust abstractions on a legacy monolithic kernel inevitably requires a substantial use of unsafe Rust."

(2) **RFL 的健全性问题**：遗留代码库的现状与哲学约束 Rust 的有效性与 RFL 的健全性——如"忘记 RFL 的 mutex guard 会触发 use-after-free"（C 与 Rust 对 mutex 解锁义务的 API 契约冲突）、sleep-in-atomic-context bug 可能破坏 Rust API 安全保证。教训：实现健全内存安全需要"安全优先于一切"的净室（clean-slate）OS。
- 证据：§2.2 (P4) "forgetting RFL's mutex guards can trigger use-after-free vulnerabilities… sleep-in-atomic-context bugs may cause data races in RCU-protected memory accesses… Lesson Learned: Achieving sound memory safety requires a clean-slate OS that prioritizes safety above all else."

(3) **净室 Rust OS（Tock/RedLeaf/Theseus）与安全驱动开发不足**：这些系统未充分支持安全驱动开发——驱动常依赖 unsafe 管理低层资源（原始数据缓冲、MMIO、I/O 端口、DMA 区，Table 2）；Theseus 的 MappedPages 抽象忽略敏感/外部可修改内存（如 LocalAPIC）、驱动对 MMIO 设备内存建 Rust 引用 &T 是不健全做法。教训：Rust OS 须为"受外部修改的内存"（硬件、用户程序、DMA）开发安全抽象。
- 证据：§2.3 (P5) "device drivers in these systems frequently rely on unsafe code to manage low-level resources… Theseus… overlooked sensitive or externally-modifiable memory… Theseus drivers create Rust references (&T) to MMIO device memory, an unsound practice… Lesson Learned: Rust OSes must develop safe abstractions for memory that is subject to external modifications."

(4) **非语言层 UB 未解**：语言层 UB 被 Rust 安全保证解决，但环境层（代码/栈/堆被破坏）与架构层（CPU/硬件使用不当、DMA 破坏内存、伪造中断）UB 在既有 Rust OS 中仍未解决。教训：Rust OS 应在语言层之外也防护架构与环境层 UB。
- 证据：§2.3 (P5) "a malicious device could corrupt kernel memory via DMA or spoof interrupts to manipulate CPU trap handlers… a stack overflow could compromise the execution environment—an issue beyond the detection capabilities of safe Rust… Lesson Learned: Rust OSes should safeguard against UBs not only at the language level but also at the architectural and environmental levels."

---

## 4. Problems（论文解决的具体问题）

(1) **既有 Rust OS 的 unsafe 渗透与 TCB 膨胀**：现有 Rust 内核未达"unsafe 少用+封装"标准，unsafe crates 占 55%/93%/62%/32%（Table 1）；TCB 占代码库 43.8%（Tock）、62.4%（Theseus）、66.1%（RedLeaf）——内存安全 TCB 不最小。
- 证据：§1/Table 1/§6.2 (P2/P3/P13) "unsafe-utilizing crates make up 55%, 93%, 62%, and 32% of all crates… ASTERINAS's TCB accounts for just 14.0% of its codebase, versus 43.8% in Tock, 62.4% in Theseus, and 66.1% in RedLeaf."

(2) **安全驱动开发是核心障碍**：驱动占成熟 OS 代码库多数（Linux 70%），但既有 Rust OS 的驱动依赖 unsafe 管理低层资源（Table 2），且对"受外部修改内存"（MMIO/DMA）缺安全抽象（Theseus MappedPages 的 &T 不健全）——安全驱动开发要求为获取/访问低层系统资源提供安全抽象。
- 证据：§2.3 (P5) "Safedriver development requires safe abstractions for acquiring and accessing low-level system resources… Rust OSes must develop safe abstractions for memory that is subject to external modifications."

(3) **TCB 随时间膨胀（策略 vs 机制）**：Linux 的任务调度器/帧分配器/slab 分配器随版本大幅增长（Table 3：调度器 1.6K→27.2K LoC 17×、slab 6×、帧分配器 6×）——若把这些复杂策略放进 TCB，TCB 会持续膨胀。
- 证据：§4.4/Table 3 (P8) "their counterparts in Linux have grown in size and sophistication over the years… Intuitively, a TCB should contain only mechanisms rather than policies for minimality."

(4) **Rust OS 中 UB 检测工具缺失**：Miri 无法应用于 Rust OS（其设计未考虑低层系统编程的内存管理与硬件交互需求）——需要系统性地识别与防止 Rust OS 上下文中的 UB。
- 证据：§2.1 (P4) "Miri is not applicable to Rust-based OSes as its design does not take into account the needs of low-level system programming, particularly in areas of memory management and hardware interaction. This work aims at systematic identification and prevention of UBs in the context of Rust OSes."

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

根本症结在于**内核开发天然需要低层硬件控制（内存管理、页表、MMIO、DMA、中断），而这类操作无法被 Rust 编译器静态验证，只能在 unsafe 块中进行——若 unsafe 广泛散布于整个内核（尤其设备驱动），TCB（内存安全所依赖的可信代码）就会膨胀且难以保证健全**。既有 Rust OS 要么把 unsafe 用在不该用的地方（驱动等，占代码库多数），要么缺少对"受外部修改内存"的安全抽象，导致要么 TCB 大、要么不健全。要突破，必须**用语言层面的特权分离（intra-kernel privilege separation）从架构上限制 unsafe 的分布**：把低层敏感操作集中封装进一个最小特权框架（TCB），其余（含驱动）用纯 safe Rust 编写——框架封装全部低层 unsafe 为安全 API，外部可修改内存用 untyped memory 等安全抽象处理。这要求系统化识别"哪些资源敏感（必须留在框架）vs 不敏感（可移出）"。
- 证据：§3/§4.3 (P5-6/P7) "The safety of the kinds of low-level controls required by kernel programming cannot be statically verified by the Rust compiler and thus is only allowed by Rust within special code blocks marked by the unsafe keyword… Only the privileged framework is allowed to use unsafe, while the de-privileged services must be written in safe Rust completely… we must keep sensitive resources inside the framework (for soundness) and should move insensitive ones outside (for minimality)."

---

## 6. Key Idea（1 句话）

ASTERINAS 的核心洞察是：**既然内核低层控制必须用 unsafe 而 unsafe 散布越广 TCB 越大越不健全，就用"框架内核"架构做语言级特权分离——把所有低层敏感 unsafe 操作集中封装进一个最小特权框架（OSTD，TCB），其余 OS 功能（含设备驱动）全部用纯 safe Rust 编写，从而以 14% 的 TCB 实现内存安全的健全性与最小性**。

- 证据：Abstract/§3 (P2/P5) "we propose a novel OS architecture called framekernel that realizes Rust's full potential to achieve intra-kernel privilege separation, ensuring TCB minimality and soundness… In the framekernel architecture, the entire OS resides in a single address space… Only the privileged framework is allowed to use unsafe, while the de-privileged services must be written in safe Rust completely."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — 框架内核架构（intra-kernel privilege separation）**：整个 OS 在单一地址空间（单体内核的速度）、用 Rust 实现；逻辑分特权 OS 框架（类似微内核，唯一允许 unsafe、封装全部低层硬件操作）与去特权 OS 服务（必须纯 safe Rust，含驱动）。框架为 TCB，最小化到"把组件移出会阻止功能实现或损害健全性"为止（minimality）；健全性要求框架在所有情形（与服务/用户/外设交互）下无 UB。资源中心视角（Figure 2）：CPU/内存/设备资源分敏感（内核态寄存器、内核代码/栈/堆/页表、核心设备如 APIC/IOMMU——留框架）与不敏感（用户态寄存器/陷阱、用户虚拟内存、外设——移出）。
- 证据：§3 (P5-6) "The kernel is logically divided into two parts: the privileged OS framework (akin to a microkernel) and the de-privileged OS services. Only the privileged framework is allowed to use unsafe… a framekernel combines the benefits of both a monolithic kernel and a microkernel… we view framekernel construction from a resource-centric perspective."

(2) **DP2 — OSTD 的安全抽象与 untyped memory**：OSTD 是特权框架，提供三类安全抽象：安全用户-内核交互（UserMode/UserContext/VmSpace）、安全内核逻辑（SpinLock/Rcu/Mutex/WaitQueue/CpuLocal/LinkedList/RbTree）、安全内核-外设交互（IrqLine/IoMem/IoPort/DmaCoherent/DmaStream）。**Untyped memory（UFrame/USegment）** 解决"安全处理外部可修改内存（MMIO/DMA）"这一长期障碍——只允许 POD 类型的读写风格接口（非 Rust 引用 &T），因外部可修改内存不能保证 Rust 引用/类型安全。
- 证据：§4.1/§4.2 (P6-7) "OSTD provides a small yet expressive set of safe OS development abstractions… Of particular note is the untyped memory abstraction, which addresses the challenge of safely handling externally-modifiable memory (e.g., MMIO or DMA-capable memory)… we design UFrame (or USegment) to have a read-write style interface that only permits copying plain old data (POD)."

(3) **DP3 — 十条安全不变量（特权分离的健全性保证）**：OSTD 通过十条不变量防止敏感资源被非 TCB 实体篡改：Inv.1 新分配 Frame/Segment 来自未用内存；Inv.2/3 内核态 CPU 状态不可被 OSTD 客户端/外设篡改；Inv.4 敏感内存不可被 OSTD 客户端篡改（含栈保护页+编译期栈分析）；Inv.5 敏感内存不可被用户程序篡改（VmSpace 只接受 UFrame/USegment）；Inv.6 敏感内存（含 I/O 内存）不可被外设篡改（IOMMU）；Inv.7 敏感 I/O 内存/端口不可被客户端篡改（IoMem/IoPort 只能实例化于不敏感区）；Inv.8 一 Task 同一时刻至多在一 CPU 运行（is_running 标志）；Inv.9/10 HeapSlot 不超其 Slab 存活、对象创建满足大小/对齐。
- 证据：§4.3/§4.4 (P7-9) "OSTD achieves this by enforcing the following key invariants… Inv.1: Any newly-allocated Frame or Segment originates from currently unused memory… Inv.8: A Task runs on at most one CPU at any given time… Inv.9: A HeapSlot or any object derived from it must not outlive its parent Slab… Inv.10: An object is created from a HeapSlot only if the slot meets the object's size and alignment requirements."

(4) **DP4 — 安全策略注入（safe policy injection）**：把复杂"策略"（任务调度器、帧分配器、slab 分配器）从 OSTD 核心"机制"中分离注入，控制 TCB 复杂度增长。定义 Scheduler/RunQueue、FrameAlloc、Slab/HeapSlot traits；客户端实现策略、注册注入；OSTD 通过安全构造方法（如 Frame::from_unused 强制 Inv.1）与运行标志（is_running 防双 CPU 调度）保证注入策略不破坏健全性。调度器用 Arc<Task>（可克隆入红黑树/负载均衡）、Task 携带 Box<dyn Any> 自定义属性。
- 证据：§4.4 (P8-9) "we propose safe policy injection, a technique that removes complex policies from a Rust TCB without compromising functionality, efficiency, or soundness… We introduce to OSTD two new traits: Scheduler and RunQueue… OSTD gives each Task a private flag, is_running, which is checked and set prior to a context switch."

(5) **DP5 — KERNMIRI（Rust OS 的 UB 检测工具）**：扩展官方 Miri 支持物理内存/页表等核心 OS 概念（+1200 LoC），模拟物理内存+实现基础分页系统+增加 shims 同步 OS 状态；以 25× 解释执行开销（一次性健全性评估成本可接受）覆盖 OSTD mm 模块 134 个单元测试中 100% unsafe 块、>90% 行，检测出数据竞争 UB（Frame ref_count 并发修改）与可变性 UB（HEAP_SPACE 引用错误转成不可变指针）等真实 UB 并修复。
- 证据：§6.3 (P13-14) "KERNMIRI… extends the official Rust UB detection tool, Miri, to support core OS concepts such as physical memory, page tables… KERNMIRI covers all instances of unsafe code and over 90% on average of lines in all submodules… the few detected instances of UB have been addressed."

---

## +1 System & Experiment（如何实现与评估）

**实现**：OSTD 是特权框架（TCB，允许 unsafe），ASTERINAS 是构建于 OSTD 之上的框架内核（非 TCB，禁 unsafe）。ASTERINAS 实现 Linux 功能子集：虚拟内存、用户进程、抢占式调度、IPC、页缓存、虚拟文件系统、套接字，提供 210+ 系统调用；支持多文件系统（Ext2、exFAT32、OverlayFS、RamFS、ProcFS、SysFS）、套接字类型（TCP/UDP/Unix/Netlink）、设备（VirtioBlock/VirtioNetwork/VirtioVsock/USB 控制器/USB HID）；支持 x86-64（tier-1）与 RISC-V（tier-2）。开发三年，开源仓库 100K+ 行 Rust、50+ 贡献者。优化：DMA 内存池化（类似 persistent mapping，省 IOTLB 条目、提升 IOMMU 命中率）；ASTERINAS 实现 softirq/tasklet/workqueue（经 OSTD 中断钩子）、OSTD 强制"atomic mode"防回调在中断上下文睡眠；Linux 风格多调度类调度器（RT + 雏形 CFS）、buddy 帧分配器（per-CPU 缓存）、slab 分配器。
- 证据：§5/§6.1.4 (P9-10/P12) "ASTERINAS implements a substantial subset of Linux features… providing over 210 system calls… ASTERINAS has been under development for three years… over 100K lines of Rust code contributed by more than 50 individuals… A pooling mechanism for DMA-able memory regions."

**评估平台**：Intel i7-10700、32GB 内存、Intel SSD PEEKNW512GB、Ubuntu 22.04（Linux 6.8.0）、QEMU 9.1.0；Linux 5.15 为基线（关闭 CPU mitigations 与 hugepages 保公平）；SMP=1、q35/KVM/x2APIC、virtio-blk（单队列 64）+ virtio-net（tap+vhost）。
- 证据：§6.1 (P10) "The experiments are performed on a machine with an Intel i7-10700 processor, 32GB of memory… we use Linux kernel version 5.15 as the baseline… tested within QEMU virtual machines."

**评估三轴**：
- 性能（§6.1）：LMbench 微基准五类（Proc/Mem/IPC/FS/Net）归一化几何均值 1.08（Table 7：lat_syscall null 0.76、bw_unix 1.80、lat_tcp 1.95 等，部分因 smoltcp 无拥塞控制/无 RCU-walk）；I/O 应用（Figure 5）：Nginx 1.17（4KB 文件 22,912 rps vs 19,227，19% 高；64KB 因 sendfile 需中间缓冲拷贝而接近）、Redis 1.31（GET 218,670 rps vs 155,994，40.2% 高）、SQLite 0.85（Vacuum 最差仅 72%，因 pwrite64 4 字节小写）；安全机制开销（Table 8）：除 FrameAlloc 注入 6.7% 外均 <3%；IOMMU 优化（Figure 6）：池化静态映射 vs 动态映射性能显著更优，SQLite 8.3% 开销因块设备驱动池化不完整。
- TCB（§6.2）：crate 级分类（Rust 工具链可信、含 unsafe 的 crate、TCB crate 的依赖都算 TCB）+ 提出 Linked Code Size（LCS）度量（LLVM IR 后 LTO 的可执行代码行）；Table 9：ASTERINAS 相对 TCB 14.0% vs RedLeaf 66.1%、Theseus 62.4%、Tock 43.8%；Figure 7：三年代码库增长中非 TCB 快于 TCB（拟合显示 TCB 受控增长）。
- 健全性（§6.3）：KERNMIRI 覆盖 mm 模块 134 测试 100% unsafe、>90% 行（Table 10），解释执行约 25× 慢；检测并修复数据竞争 UB 与可变性 UB 两案例（Figure 9）。
- 证据：§6.1–6.3 (P10-14) 与 Table 7/8/9/10、Figure 5/6/7/9。

**局限**：评估在单核（SMP=1），SMP 扩展性为未来工作（计划 RCU/MCS 锁与细粒度锁）；部分性能优势源于缺特性（smoltcp 无拥塞控制、无 RCU-walk）；IOMMU 池化在块设备驱动不完整（SQLite 8.3%）；KERNMIRI 覆盖依赖 OSTD 单元测试用例质量。
- 证据：§6.1/§6.3 (P10/P13) "our evaluation compares ASTERINAS directly with Linux in a single-core environment, with a comprehensive multi-core analysis planned for future work… the coverage of KERNMIRI depends on the unit test cases that have been developed for OSTD."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P2) |
| Big Background | §1 (P2), §1 (P2), §1/Table 1 (P2) |
| Small Background | §2.2 (P4), §2.2 (P4), §2.3 (P5), §2.3 (P5) |
| Problems | §1/Table 1/§6.2 (P2/P3/P13), §2.3 (P5), §4.4/Table 3 (P8), §2.1 (P4) |
| Root Cause | §3/§4.3 (P5-6/P7) |
| Key Idea | Abstract/§3 (P2/P5) |
| Design Points | §3 (P5-6), §4.1/§4.2 (P6-7), §4.3/§4.4 (P7-9), §4.4 (P8-9), §6.3 (P13-14) |
| System & Experiment | §5/§6.1.4 (P9-10/P12), §6.1 (P10), §6.1–6.3 (P10-14), Table 7/8/9/10, Figure 5/6/7/9, §6.1/§6.3 (P10/P13) |
