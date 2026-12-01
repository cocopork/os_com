# Fast, Transparent Filesystem Microkernel Recovery with Ananke — TL;DR

**Venue:** FAST 2025
**Authors:** Jing Liu（Microsoft Research / UW–Madison）; Yifan Dai, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau（UW–Madison）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

Ananke 是高性能文件系统微内核服务，利用 p-crash 时整机存活的独特机会、由宿主 OS 协调，用 p-log 记录状态缺口来源 + AIM 算法重建，实现无损、透明、快速的 p-crash 恢复（30,000+ 故障注入无损、≤400ms、常见路径开销 <2%）。

---

## Abstract 分解

(1) 主张：Ananke 是一个高性能文件系统微内核服务，提供对意外文件系统故障的透明恢复。它利用微内核的独特机会——在进程崩溃（p-crash）时刻由宿主 OS 协调运行一小段恢复代码。Ananke 能记录通常在全系统崩溃（s-crash）恢复中不可用的关键信息，从而为应用实现快速透明恢复。
- 原文线索："Ananke does so by leveraging the unique opportunity of the microkernels, running a small amount of recovery code coordinated by the host OS at the moment of a process crash. Ananke can record key pieces of information not usually available during full-system crash recovery, enabling fast and transparent recovery for applications."

(2) 结果：通过 30,000+ 故障注入实验证明 Ananke 达到无损恢复；恢复快速、通常几百毫秒。通过真实应用负载证明 Ananke 常见路径高性能——检测故障与准备恢复的额外工作开销极小。
- 原文线索："Through over 30,000 fault-injection experiments, we demonstrate that Ananke achieves lossless recovery; we also show that Ananke recovers quickly, usually in a few hundred milliseconds… Ananke delivers high performance in the common case; the extra work needed to detect faults and prepare for recovery incurs minimal overheads."

(3) 背景铺垫（Abstract 首段）：虽有微内核恢复与文件系统恢复文献，如何完全实现 p-crash 对微内核文件系统的潜力仍未满意解答。本文倡导有原则的 p-crash 恢复方法，补充 s-crash 恢复，在现实故障模型下提供更优的透明恢复保证——通过审视 p-crash 恢复的挑战并利用整机存活的优势（OS 是理想协调者、服务器内存信息可助恢复）。
- 原文线索："how to fully realize the potential of a p-crash for microkernel filesystems remains unsatisfactorily answered. In this paper, we advocate a principled approach to p-crash recovery, which is complementary to s-crash recovery and provides a better guarantee of transparent recovery with a realistic fault model."

---

## Introduction 分解（为何需要 Ananke）

(1) 微内核与部分微内核趋势：微内核存在数十年、部署于数百万设备（实时/移动/安全/桌面）；近期研究倡导高性能数据中心的部分微内核架构（网络栈 Snap/TAS、存储栈 uFS）——传统内核作基础 OS、目标子系统放独立用户进程、完全控制相关硬件，高性能且随核数扩展。然而服务器软件与硬件不完美、会失败：单体内核 FS 崩溃=全系统崩溃（s-crash，拖垮整个系统）；微内核服务器失败可（大致）限于进程本身、客户端应用可继续运行。
- 原文线索："Recent research has also advocated partial microkernel-style architectures for high-performance datacenter environments… a traditional kernel (i.e., Linux) serves as the base OS, but the subsystem of choice is placed within a separate user process… Unlike a typical OS crash (a full system crash, or s-crash for short)… a microkernel server failure can (likely) be contained to the process itself."

(2) 理想 vs 挑战：理想情况下服务器进程崩溃（p-crash）后快速重启并继续服务。但文件系统服务这么做很有挑战——文件系统状态（缓冲未持久更新 + 打开文件描述符等临时状态）必须精确恢复。"状态缺口"即应用对文件系统状态的期望与 s-crash 恢复（已持久）状态之差。Ananke 恢复状态缺口：p-log 始终反映状态缺口来源（即使系统调用非顺序持久）；p-crash 后新进程启动、p-log 与客户端连接正确移交，应用无感继续，只有短暂性能下降。
- 原文线索："the state of the filesystem, including buffered updates not yet persisted and ephemeral states such as open file descriptors must be exactly recovered… the p-log always reflects the source of the state gap, even if the system calls can be persisted in a non-sequential order. After a p-crash, with OS coordination, a new process is started, and the p-log and client connections are properly transferred… Applications continue running undisturbed, incurring only a momentary drop in performance."

(3) 新颖机制与结果预告：Ananke 含一系列新颖机制——p-log + AIM（Act-Ignore-Modify）算法恢复状态缺口而不影响常见路径性能；内核协调的推测性重启稳健重启新进程、免设备连接建立开销、大幅降恢复时间；轻量校验和及时检测关键内存数据结构损坏。全面评估（故障处理与性能）：对应用（sort/cp/zip 工具、SQLite/LevelDB 持久感知库）无缝恢复；30,000+ 受控与随机故障注入（fail-stop p-crash 与内存损坏）透明恢复；常见路径性能开销可忽略（多数 <2%）、内存开销 8MB/核（复制 p-log）+ <0.01% 工作量（CRC）；恢复 ≤400ms。
- 原文线索："Ananke includes a range of novel mechanisms. The p-log with the AIM (Act-Ignore-Modify) algorithm recovers state gaps without impacting common-path performance. A kernel-coordinated speculative restart robustly restarts a new process with clean state and avoids the overhead of device connection establishment… lightweight checksums are used to promptly detect corruptions in the essential in-memory data structures… Ananke incurs negligible performance overhead (less than 2% in most cases) and memory overhead (8MB per core for a replicated p-log and less than 0.01% of workload memory for CRCs)… recovers in an acceptable amount of time (≤400ms)."

---

## 结论性定位（与后文关系的预告，不展开）

Ananke 的核心是"用 p-log 记录状态缺口来源 + AIM 重建 + 干净新进程 + OS 协调"实现 p-crash 无损透明恢复。正文将先给出崩溃模型与动机（§2：s-crash/p-crash、状态缺口、替代方案、挑战），再讲设计（§3：目标、架构、p-log、AIM）、实现（§4：uFS 基础上的控制流/恰好一次/复制/校验和/推测重启）、评估（§5：透明性/性能/内存/恢复时间）与相关工作（§6）。
