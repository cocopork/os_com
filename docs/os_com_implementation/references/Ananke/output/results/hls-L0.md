# HLS-L0 — Fast, Transparent Filesystem Microkernel Recovery with Ananke

**Venue:** 23rd USENIX Conference on File and Storage Technologies (FAST 2025), pp. 1–18
**Authors:** Jing Liu（Microsoft Research / UW–Madison）; Yifan Dai, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau（University of Wisconsin–Madison）
**Source:** `research1/related_work/Ananke.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-18

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

Ananke 是一个高性能的文件系统微内核服务，提供对意外文件系统故障的**透明恢复**——利用微内核的独特机会（服务器进程崩溃 p-crash 时整个机器仍存活），由宿主 OS 在进程崩溃时刻协调执行一小段恢复代码。Ananke 记录通常在全系统崩溃（s-crash）恢复中不可用的关键信息（内存内 p-crash 日志 p-log），从而为应用实现快速透明恢复。其核心是 p-log 与 AIM（Act-Ignore-Modify）算法恢复状态缺口、内核协调的推测性重启（干净新进程、免设备连接建立开销）、轻量校验和快速检测内存损坏。评估显示：30,000+ 故障注入实验达到无损恢复、恢复通常几百毫秒（≤400ms）、常见路径性能开销极小（多数 <2%、全保护 <7%）、内存开销 8MB/核（复制 p-log）+ 0.01% 工作量（CRC）。

- 证据：Abstract (P2) "We introduce Ananke, a high-performance filesystem microkernel service that provides transparent recovery from unexpected filesystem failures… Through over 30,000 fault-injection experiments, we demonstrate that Ananke achieves lossless recovery; we also show that Ananke recovers quickly, usually in a few hundred milliseconds… Ananke delivers high performance in the common case; the extra work needed to detect faults and prepare for recovery incurs minimal overheads."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **微内核的广泛部署与"部分微内核"趋势**：微内核已存在数十年、部署于数百万设备（实时、移动、安全、桌面）；近期研究倡导为高性能数据中心环境采用部分微内核架构（网络栈如 Snap/TAS、存储栈如 uFS）——传统内核（Linux）作基础 OS、把目标子系统放独立用户进程、完全控制相关硬件。这类方法高性能、随核数扩展。
- 证据：§1/§2 (P2/P2) "Recent research has also advocated partial microkernel-style architectures for high-performance datacenter environments, including networking and storage stacks… a traditional kernel (i.e., Linux) serves as the base OS, but the subsystem of choice is placed within a separate user process, with total control over the relevant hardware components… These approaches deliver high performance and scale effectively with more cores."

(2) **硬件与软件故障现实**：服务器软件与底层硬件不完美。DRAM/SRAM 故障研究表明 ECC 无法完美检测修复、产生不可预测未检测错误；阿里巴巴/Google/Meta 报告 CPU 核故障可致静默数据损坏。软件 bug 普遍：Linux 内核 FS 补丁研究中约 20% bug 导致机器崩溃、数据损坏占 bug 后果最大比例（40%）；Linux 内存管理子系统 bug 也导致大量崩溃。
- 证据：§6 (P14) "The study of DRAM and SRAM faults revealed that hardware-based resilience techniques (e.g., ECC) cannot perfectly detect and repair the hardware faults… Lu et al. found that around 20% of bugs lead to machine crashes in their study of Linux kernel filesystem patches. Data corruption accounts for the largest percentage (40%) of bug consequences."

(3) **s-crash vs p-crash 的区分**：传统单体内核 FS 崩溃=全系统崩溃（s-crash，与断电/硬件复位同模型），恢复只保证盘上状态一致（s-log/journaling）、不保证不丢数据，且可能很慢（fsck 全盘扫描、现代 journaling 与日志大小成正比）；微内核 FS 崩溃=进程崩溃（p-crash，系统其余部分继续运行）——p-crash 提供更好故障隔离与恢复机会，但应用能否继续面临"状态缺口"挑战。
- 证据：§2.1/§2.2 (P3) "The crash model for a monolithic kernel filesystem failure is that when the filesystem crashes, the entire system… also crashes (i.e., a full-system crash or s-crash)… A microkernel filesystem exhibits a different crash model: the process crash (or p-crash for short). In this case, the filesystem server goes down after a failure, but the rest of the system remains up and running."

---

## 3. Small Background（直接延伸的具体前作）

(1) **uFS（文件系统半微内核）**：Ananke 基于高性能开源文件系统微内核 uFS——完全功能、POSIX 兼容、多线程用户态文件系统，经 SPDK 驱动直接与高性能存储交互、需最小内核参与；线程每核架构（worker）实现扩展性。uFS 有典型内存数据结构（页缓存、dentry 缓存、inode 表、位图），用 journaling（s-log）做 s-crash 恢复。Ananke 在 uFS 上加约 4K LoC 实现 p-crash 检测与恢复。
- 证据：§3.2/§4 (P5/P9) "Ananke derives from a high-performance open-source filesystem microkernel called uFS… uFS employs a thread-per-core architecture for scalability… We add approximately 4K LoC."

(2) **重启式内核文件系统（Membrane、Rio、Otherworld）与微内核恢复（TxIPC）**：Membrane 用精巧展开/卸载/重放，但常见路径需额外 flush、不完全利用干净地址空间、对内存损坏脆弱；Rio 保留内核文件缓存、warm reboot，但缓存语义状态崩溃前被损坏时无法恢复；Otherworld 微重启单体内核并复用应用地址空间，有复用损坏内存风险；TxIPC 指令级撤销日志回滚在飞请求，但无法处理早于在飞请求的坏状态。Table 1 对比这些系统在恢复状态缺口、低性能影响、内存损坏处理、稳健重启、及时检测上的表现。
- 证据：§2.5/§6 (P5/P14) "Membrane… requires additional flushing in the common path; it also does not fully leverage a clean address-space and is vulnerable to memory corruption… Rio… cannot recover when semantic states in the cache are corrupted before the crash… Otherworld… risks reusing corrupted memory."

(3) **状态缺口（state gap）概念**：s-crash 恢复只保证盘上状态一致，不解决"应用感知状态（缓冲于崩溃服务器内存）与盘上状态之差"——该缺口涵盖文件系统语义状态（盘上数据结构与文件描述符）。p-crash 恢复的核心是精确恢复此缺口。
- 证据：§2.2/Abstract (P3/P2) "The main challenge is the state gap between the application's perceived states (i.e., buffered in the crashed server's memory) and the on-disk states… We refer to the difference between applications' expectation for filesystem state and the state recovered by s-crash recovery (i.e., persisted) as the state gap."

---

## 4. Problems（论文解决的具体问题）

(1) **微内核 FS 的 p-crash 后应用无法透明继续**：即便 uFS 扩展了自动重启与重连，p-crash 后应用（如 LevelDB）仍终止、需人工干预修复——因为状态缺口存在（应用期望的 FS 状态与重启恢复的状态不同）。消除状态缺口的一种方式是强制每次更新落盘（uFS-Sync），但常见路径性能不可接受（写负载 LevelDB 慢 5×/3×）。
- 证据：§2.3/§2.4 (P3-4) "current applications are not able to continue operating transparently after microkernel filesystem p-crashes… a state gap exists between the file system state that LevelDB expects and what is provided… forcing updates to disk results in unacceptably poor common-case performance… YCSB-Load… and YCSB-A… are approximately 5x and 3x slower."

(2) **状态缺口难以精确恢复**：状态缺口可复杂——已完成操作的更新可能部分已持久、且非顺序持久；文件描述符等状态可能被后续操作（write/close）影响。朴素重放有问题：不更新状态的操作不需重放、后续操作可能改变先前操作的前提。
- 证据：§3.4 (P6) "the updates produced by some (but not all) of the completed operations may have been made durable, and in a non-sequential order… other important state, such as file descriptors, may be affected by later operations such as write and close, complicating replay."

(3) **内存损坏（memory corruption）处理**：既有恢复系统（Membrane/Otherworld/TxIPC 复用内核或进程地址空间、Rio/Otherworld 用文件系统元数据）在检测到错误前内存可能已被损坏，导致恢复期间/之后进一步错误；真实故障（硬件/软件）可致内存损坏，需处理更现实故障模型。
- 证据：§2.5/§3.1 (P5) "These systems are not robust to faults that cause memory corruption, since they reuse either the entire kernel or process address space… This reuse overlooks the risk that memory may have been corrupted before the error was detected, potentially causing further errors during and after recovery… Ananke handles a wider range of realistic faults including transient faults that may cause memory corruption."

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

根本症结在于**微内核 FS 崩溃（p-crash）时，"应用感知的文件系统语义状态"与"s-crash 恢复提供的盘上持久状态"之间存在缺口，而服务器内存中的这些状态（缓冲未持久更新 + 文件描述符等临时状态）在进程崩溃后丢失**。传统 s-crash 恢复只保证盘上一致、不重建内存语义状态，故应用重启后看到的是"丢更新/丢 fd"的残缺状态。要透明恢复，必须**在崩溃前记录"状态缺口的来源"（即系统调用序列与参数），崩溃后据此精确重建**——这正是 p-log 的用途。而难点在于：①如何低开销地持续记录（不强制刷盘、不拖慢常见路径）；②如何判断哪些操作需重放/可忽略/需修改（AIM）；③如何保证记录自身在内存损坏下可信（复制+校验和）。Ananke 的答案是"只信任 p-log + 干净新进程 + OS 协调恢复"。
- 证据：§3.3/§3.4 (P5-6) "Ananke avoids forcing buffered updates to disk… Ananke uses a P-Crash Log (p-log) to accurately capture the source of state gap… Ananke limits the memory regions used after a failure to only the p-log… the p-log is protected with mechanisms such as checksums and replication… Ananke launches a new process with a clean address space."

---

## 6. Key Idea（1 句话）

Ananke 的核心洞察是：**利用微内核 p-crash 时整机存活的独特机会，由宿主 OS 协调，在崩溃前低开销记录"状态缺口来源"（p-log），崩溃后用干净新进程 + AIM 算法精确重放重建应用感知的文件系统状态——从而在无强制刷盘的前提下实现无损、透明、快速的 p-crash 恢复**。

- 证据：Abstract/§1 (P2/P2) "Ananke does so by leveraging the unique opportunity of the microkernels, running a small amount of recovery code coordinated by the host OS at the moment of a process crash… Central to recovery is an in-memory p-crash log (p-log)… with OS coordination, a new process is started, and the p-log and client connections are properly transferred between the two processes."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — P-Crash 日志（p-log）与状态缺口跟踪**：p-log 记录"状态缺口来源"——系统调用及其参数/返回值。每条目含操作（syscall、参数、返回值）与描述符（pid、指向数据页的逻辑指针 pages[]、操作校验和 op_crc、时间戳、ipc_idx、自身校验和 self_crc）；描述符含 targets 数组（fd + 最多 4 个 inode：自身/父/目标/目标父）与 targets_status 位图（每位表示该目标的变化是否属于状态缺口）。操作完成时记日志；fsync/关闭/后台刷使相应位清除。p-log 为每核私有、复制、无指针（抗损坏）。
- 证据：§3.5 (P7) "The p-log is organized as a circular buffer. Each core has its private p-log… To be more robust to memory corruption, the p-log is replicated and pointer-less… the descriptor contains… the targets array… and the bitmap targets_status where each bit corresponds to a particular target, indicating whether a target's change induced by the operation is part of the state gap."

(2) **DP2 — AIM（Act-Ignore-Modify）算法（状态缺口重建）**：输入为 p-log 记录的系统调用集合，输出为可重建应用感知状态的新系统调用集。Ignore：若操作关联的所有 fd 关闭且所有 inode 更新已持久（targets_status 全清）则忽略；Act：若三条件满足（fd 仍开或对应 inode 未同步、引用的 inode 均未同步、路径操作依赖的 path↔inode 未被后续操作持久化）则原样重放；Modify：否则以修改形式重放（如 creat→open、write→lseek 保留剩余效果）。AIM 同时用于常见路径的 p-log 垃圾回收与恢复期的重放。
- 证据：§3.6 (P8-9) "Ignore: an operation can be safely ignored if and only if all associated file descriptors are closed, and all inode-related state updates have been made durable… Act: the operation is replayed in its original form if and only if… three conditions are true… Modify: if neither Act nor Ignore applies, then a modified form of the operation must be replayed."

(3) **DP3 — 内核协调的推测性重启（speculative restart）**：主 FS 进程启动时即创建第二个被动进程，其阻塞等待 OS 通知主进程失败；被动进程与主进程并行完成昂贵初始化（设备访问，数秒），从而隐藏新进程启动延迟。OS 检测到主进程退出（任何原因）即协调两进程交接 p-log 与共享内存消息环；用 ROBUST mutex 同步。恢复后主进程被丢弃、干净地址空间执行恢复逻辑。
- 证据：§3.4/§4 (P6/P10) "Ananke hides the latency of starting a fresh filesystem process by creating and initializing this process speculatively, before it is needed… the passive process performs costly initialization of device access (i.e., several seconds) in parallel with the main process… any exit of a failed Ananke filesystem process is promptly detected by the host OS."

(4) **DP4 — 轻量内存损坏检测（校验和）**：对所有内存内语义结构（堆上文件描述符、DMA 可寻址内存中的元数据与数据）加校验和（CRC，1 字节/32 字节块、inode 嵌入现有结构），每次读验证、每次写更新——成本仅 0.2% 内存 + 2.85% 性能。校验和只用于"检测"（内存已损坏即触发故障），不用于"判断哪些内存可信"（恢复只信任复制 p-log）。
- 证据：§3.4/§4 (P6/P10) "Ananke integrates a lightweight mechanism to enhance fault detection by adding checksums to all in-memory semantic structures… The checksums are verified on each read or write access and updated on each write… this protection is lightweight, adding only a 0.2% memory overhead and 2.85% performance overhead… the checksums are used only to detect that memory has been corrupted."

(5) **DP5 — 恰好一次语义（exactly-once semantics）**：为保证恢复正确，每个请求须恰好更新状态一次——p-log 先于回复更新（防丢操作）、用四步更新协议防双重执行（写 p-log→更新条目含 ipc_idx→设消息环状态位→清 ipc_idx 并原子更新 self_crc）；编译器屏障防重排。p-log 复制：先主后次、更新状态时先 CRC 校验主、失败用副本。
- 证据：§4 (P9-10) "To avoid double execution, Ananke follows a careful update protocol… the system call information is written to the p-log; in step 2… including a reference to the message ring entry… Ananke sets the status bit… and finally clears the p-log entry's ipc_idx… Two copies of the p-log are maintained."

---

## +1 System & Experiment（如何实现与评估）

**实现**：Ananke 基于 uFS 开源仓库，加约 4K LoC（p-crash 检测与恢复机制）。p-log 为每核私有（worker 独写），操作完成即记日志；不更新内存状态的操作（如 stat）不记；每核元数据结构加 CRC。内核协调的推测性重启：内核调用主进程信号处理器保存 p-log 相关数据页（sigaltstack）；通知新进程用 PTHREAD_MUTEX_ROBUST。假设：日志代码正确、恢复时栈完好、数据页可保存到已知位置（当前 tmpfs）、数据页损坏由应用处理；不专门处理共享消息环的损坏（属应用-文件系统共享态）。
- 证据：§4 (P9-10) "Ananke is based on the open-source repository of uFS, to which we add p-crash detection and recovery mechanisms; we add approximately 4K LoC… We assume the logging code is correct and the stack is intact during a recovery… data page corruption is handled by applications."

**评估平台**：128GB RAM、AMD 2.80GHz CPU、NVMe SSD（Samsung PM173X，raw 设备延迟约 70us）；p-log 垃圾回收阈值 4MB。
- 证据：§5.1 (P10-11) "Our evaluations are performed on a machine with 128GB RAM, AMD 2.80GHz CPU, and an NVMe SSD (Samsung PM173X) with raw device latency around 70us."

**评估四轴**：
- 透明恢复 vs 性能（§5.2，Figure 1）：LevelDB 三负载（Load/YCSB-A/YCSB-C），uFS 崩溃后 LevelDB 终止需人工、uFS-Sync 透明但写负载 5×/3× 慢、Ananke 透明且吞吐与崩溃前一致（恢复时间 114/171/102ms vs uFS-Sync 285/310/108ms）。
- 恢复状态缺口（§5.3）：30,000+ 故障注入——真实应用（gnu-sort/cp/unzip/SQLite/LevelDB）在每系统调用后/中注入 p-crash，uFS 下大量 F OK/F BAD/S BAD（应用被杀/错误码/坏数据），Ananke 下五应用全部 S OK、数据与无故障一致；多进程（LevelDB+Sort+CpDir 并发）300 随机点全部正确。
- 内存损坏恢复（§5.4，Table 2）：向进程地址空间四区（栈/堆/FS 元数据 DMA 内存/p-log）注入损坏，18,100 实验；3,373 例显性错误全部成功重启、元数据正确；栈/堆各 4/5 例数据未正确恢复（信号处理器依赖栈/堆，计划移到只读内核空间如 eBPF）。
- 常见路径开销（§5.5，Figure 8/9）：uFS-Sync 高达 6× 慢、Membrane 式重放 copy 慢 3.4×；Ananke 无内存保护 <4%（写密集）或 <2%（其余）、全保护 <7%；p-log 内存 4MB 阈值 GC（Figure 9）、CRC 内存开销 ≤0.02%。
- 恢复性能（§5.6，Figure 10）：CpDir/LevelDB-Load 每 500 系统调用注入 p-crash，所有方法 <400ms（内核协调推测性重启重叠 2.9 秒设备连接重建）；Ananke 恢复时间与 p-log 中操作数成正比、受 p-log 最大尺寸约束。
- 证据：§5.2–5.6 (P11-13) 与 Figure 1/6/7/8/9/10、Table 1/2。

**局限与假设（§4/§6）**：不处理共享消息环损坏（应用-FS 共享态，安全契约）；栈/堆损坏时数据救援受限（计划 eBPF）；确定性错误（同输入触发同 bug）不处理（返回错误防复发）；数据页损坏由应用处理（端到端论证）；假设日志代码正确。
- 证据：§4/§6 (P10/P14) "Ananke has not been specifically designed to handle memory corruption of the shared messaging ring… we assume that faults are transient and that the same fault does not recur during replay; handling deterministic errors requires additional techniques."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P2) |
| Big Background | §1/§2 (P2/P2), §6 (P14), §2.1/§2.2 (P3) |
| Small Background | §3.2/§4 (P5/P9), §2.5/§6 (P5/P14), §2.2/Abstract (P3/P2) |
| Problems | §2.3/§2.4 (P3-4), §3.4 (P6), §2.5/§3.1 (P5) |
| Root Cause | §3.3/§3.4 (P5-6) |
| Key Idea | Abstract/§1 (P2/P2) |
| Design Points | §3.5 (P7), §3.6 (P8-9), §3.4/§4 (P6/P10), §3.4/§4 (P6/P10), §4 (P9-10) |
| System & Experiment | §4 (P9-10), §5.1 (P10-11), §5.2–5.6 (P11-13), Figure 1/6/7/8/9/10, Table 1/2, §4/§6 (P10/P14) |
