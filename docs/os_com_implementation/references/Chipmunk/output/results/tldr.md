# Chipmunk: Investigating Crash-Consistency in Persistent-Memory File Systems — TL;DR

**Venue:** EuroSys 2023
**Authors:** Hayley LeBlanc, Shankara Pailoor, Om Saran K R E, Isil Dillig, James Bornholt, Vijay Chidambaram（UT Austin / VMware Research）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

一个记录-重放框架，用函数级灰盒拦截（Kprobes/Uprobes 拦截集中式持久化函数）高效记录 PM 写、在系统调用中间与每次 store fence 后注入崩溃构造崩溃状态、用 oracle 检查器验证原子性/同步性，在 5 个 PM 文件系统中发现 23 个新崩溃一致性 bug（多为逻辑 bug），并提炼设计与测试教训。

---

## Abstract 分解

(1) 主张：提出 Chipmunk，一个测试 PM 文件系统崩溃一致性 bug 的新框架。
- 原文线索："We present Chipmunk, a new framework to test persistent-memory (PM) file systems for crash-consistency bugs."

(2) 结果：使用 Chipmunk 在五个 PM 文件系统中发现 23 个新 bug；大部分 bug 已被开发者确认并修复。
- 原文线索："Using Chipmunk, we discovered 23 new bugs across five PM file systems; most bugs have been confirmed and fixed by developers."

(3) 影响：发现的 bug 有严重后果，包括使文件系统无法挂载或破坏 rename 原子性。
- 原文线索："The discovered bugs have serious consequences, including making the file system un-mountable or breaking rename atomicity."

(4) 附加价值：详细研究用 Chipmunk 发现的 bug，并讨论设计和测试 PM 文件系统的重要经验教训。
- 原文线索："We present a detailed study of the bugs found using Chipmunk and discuss important lessons learned for designing and testing PM file systems."

---

## Introduction 分解（为何需要 Chipmunk）

(1) 背景：PM 是一种新的存储级内存技术，提供极低延迟持久存储和通过内存总线对存储的细粒度访问；PM 一直是近二十年研究焦点，最近被 Intel 商用化；这催生了大量 PM 应用、库和工具，以及利用 PM 独特性质的多个文件系统。
- 原文线索："Persistent memory (PM) is a new storage-class memory technology that offers extremely low-latency persistent storage and fine-grained access to storage over the memory bus. PM has been a focus of research over the past two decades, and more recently has been commercialized by Intel. This work has led to the development of variety of userspace applications, libraries, and tools for PM. A number of file systems have also been developed that exploit PM's unique properties."

(2) 文件系统职责：文件系统的一项主要职责是在掉电或内核 bug 导致的崩溃中保护用户数据；为此文件系统应崩溃一致——在故障后恢复到一致状态，不丢失用户期望持久的数据。
- 原文线索："One of the main responsibilities of a file system is to keep the user's data safe in the event of a crash due to power loss or a kernel bug. To do so, the file system should be crash consistent: it should recover after a failure to a consistent state without losing data the user expected to be persistent."

(3) 磁盘 FS 范式与局限：磁盘文件系统的崩溃一致性规范基于使用 sync 和相关系统调用把易失页缓存刷到持久存储；如果文件未被显式刷写，其崩溃后预期状态未定义；多个工具为测试磁盘文件系统崩溃一致性而设计，但都依赖 fsync 或相关调用来建立保证。
- 原文线索："The crash-consistency specifications of disk-based file systems are based on the use of sync and related system calls that flush the volatile page cache to persistent storage. If a file has not been explicitly flushed, its expected state after a crash is not defined. Several tools are designed to test disk-based file systems for crash-consistency bugs, but all rely on the inclusion of fsync or related calls to establish crash-consistency guarantees."

(4) PM FS 的不同范式与困境：PM 文件系统产生多样化的新崩溃一致性规范与架构（in-kernel、kernel-bypass、混合系统）；关键特征是大多数对持久数据的更新绕过页缓存并直接写底层存储媒体，且不像磁盘 Linux 文件系统使用公共内核块层，这些系统用内存 load/store 直接访问 PM；大多数 PM 文件系统利用媒体低延迟保证原子、同步操作而无需 fsync；修改的存储栈与增强的崩溃一致性保证使现有文件系统测试工具与 PM 文件系统不兼容。
- 原文线索："Work on PM file systems has produced a diverse set of systems with new crash-consistency specifications and architectures, including in-kernel, kernel-bypass, and hybrid systems. A key defining trait of these systems is that most updates to persistent data bypass the page cache and write directly to underlying storage media. Also, unlike disk-based Linux file systems, which use a common kernel block layer to issue writes, these systems access PM directly using memory loads and stores. Most PM file systems take advantage of the media's low latency to guarantee atomic, synchronous operations without requiring fsync. The modified storage stack and strengthened crash-consistency guarantees makes existing file-system testing tools incompatible with PM file systems."

(5) 贡献一（框架）：提出 Chipmunk，一个测试实现 POSIX 接口的任意 PM 文件系统崩溃一致性的框架——给定工作负载与目标文件系统，Chipmunk 在数据预期持久的工作负载点模拟崩溃，然后挂载文件系统于产生的崩溃状态并检查是否正确恢复；各种 PM 文件系统提供的具体崩溃一致性保证被编码进一致性检查器，使其既能检测低层 PM 编程错误，也能检测影响崩溃一致性的高层逻辑 bug。
- 原文线索："This paper makes two contributions. First, it presents Chipmunk, a framework for testing the crash consistency of any PM file system that implements the POSIX interface. Given a workload and a target file system, Chipmunk simulates crashes at points in the workload where some data is expected to be persistent. It then mounts the file system on resulting crash states and checks if it recovers correctly. The specific crash-consistency guarantees provided by various PM file systems are encoded into Chipmunk's consistency checker, enabling it to detect both low-level PM programming errors and high-level logic bugs that impact crash consistency."

(6) 负载生成：把 Chipmunk 与 ACE（系统性生成小工作负载的工具）和 Syzkaller（灰盒模糊器）结合；这些工具生成的测试程序使 Chipmunk 既可用于开发期间的轻量检查，也可用于更彻底、长时间运行的测试。
- 原文线索："We couple Chipmunk with ACE, a tool that systematically generates small workloads, and Syzkaller, a gray-box fuzzer. The test programs generated by these tools enable Chipmunk to be used for lightweight checks during development as well as for more thorough, long-running testing."

(7) 贡献二（bug 分析）：分析 Chipmunk 在五个 PM 文件系统中发现的 23 个 bug；所有 bug 已上报上游，除 PMFS（未积极维护）外均被确认，16 个已修复；这些 bug 有严重后果，如破坏 rename 系统调用的原子性（许多应用依赖它做原子更新）；据我们所知这是已发表的最大 PM 文件系统崩溃一致性 bug 语料库。
- 原文线索："Second, this paper presents an analysis of 23 bugs found by Chipmunk across five PM file systems. We have reported all bugs upstream; all except those found in PMFS (which is not actively maintained) have been acknowledged, and 16 have been fixed. The bugs have severe consequences such as breaking the atomicity of the rename system call... To the best of our knowledge, this is the largest published corpus of file-system crash-consistency bugs."

(8) 洞察预告：分析这些 bug 提炼对 PM 文件系统设计与高效崩溃一致性测试的洞察——例如，许多 bug 是性能优化中的逻辑或设计问题，而非现有 PM bug 查找工具所针对的缺失 flush/fence 错误。
- 原文线索："We analyze these bugs to distill useful insights for both PM file-system design and efficient crash-consistency testing of PM file systems. For example, many bugs are logic or design issues in performance optimizations rather than the missing flush/fence bugs that PM bug-finding tools target."

---

## 结论性定位（与后文关系的预告，不展开）

核心是"PM 文件系统崩溃一致性的实证测试"：先讲清 PM 语义与既有工具不足（§2），再给出 Chipmunk 设计（§3：函数级拦截、新崩溃点策略、崩溃状态构造、oracle 检查、ACE+Syzkaller 双负载生成、实现与局限），评估（§4：7 个文件系统、23 个 bug、ACE vs Syzkaller），bug 分析（§5：7 条观察 + 3 条教训），相关工作（§6）与结论（§7）。正文将按背景（§2）→ Chipmunk（§3）→ 评估（§4）→ bug 分析（§5）→ 相关工作（§6）→ 结论（§7）组织。
