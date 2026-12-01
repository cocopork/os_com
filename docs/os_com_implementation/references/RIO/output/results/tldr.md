# The Rio File Cache: Surviving Operating System Crashes — TL;DR

**Venue:** ASPLOS VII, 1996
**Authors:** Peter M. Chen, Wee Teck Ng, Subhachandra Chandra, Christopher Aycock, Gurushankar Rajamani, David Lowell（University of Michigan）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

Rio 文件缓存让普通主内存能跨越操作系统崩溃而存活（崩溃时保护 + warm reboot 恢复），从而消除可靠性驱动的磁盘写——获得与写直达文件系统同等可靠性、与纯写回缓存同等性能，性能比写直达快 4–22 倍、比标准 Unix 文件系统快 2–14 倍。

---

## Abstract 分解

(1) 问题：高性能高可靠文件系统的一个根本限制是内存对系统崩溃的脆弱性。因为内存被视为不安全，系统定期把数据写回磁盘——额外磁盘流量降低性能、落盘前延迟期降低可靠性。Rio（RAM I/O）文件缓存的目标是让普通主内存安全地持久存储，即让内存能跨越操作系统崩溃而存活。
- 原文线索："One of the fundamental limits to high-performance, high-reliability file systems is memory's vulnerability to system crashes… The goal of the Rio (RAM I/O) file cache is to make ordinary main memory safe for persistent storage by enabling memory to survive operating system crashes."

(2) 方案与结果：可靠内存使系统两全其美——与写直达文件缓存同等可靠性（每次写即刻安全）、与纯写回缓存同等性能（无可靠性驱动的磁盘写）。为达可靠，崩溃时保护内存、重启（warm reboot）时恢复；广泛崩溃测试表明即便无保护，warm reboot 也使内存可靠性接近写直达文件系统；加保护后内存比写直达更安全且几乎零开销。消除可靠性驱动写后，Rio 比写直达快 4–22 倍、比标准 Unix 文件系统快 2–14 倍、比冒 30 秒数据+元数据丢失风险的优化系统快 1–3 倍。
- 原文线索："Reliable memory enables a system to achieve the best of both worlds: reliability equivalent to a write-through file cache… and performance equivalent to a pure write-back cache, with no reliability-induced writes to disk… Rio performs 4-22 times as fast as a write-through file system, 2-14 times as fast as a standard Unix file system, and 1-3 times as fast as an optimized system that risks losing 30 seconds of data and metadata."

(3) 背景铺垫（Abstract 首段）：磁盘被视为可靠长期存储，随机访问内存被视为不可靠（易受断电与 OS 崩溃影响）。断电问题易修（UPS 或非易失内存，论文不深入）；内存对 OS 崩溃的脆弱更富挑战——多数人若系统崩溃而重要数据唯一副本在内存中会不安。因此文件系统定期写盘、事务应用以写盘为提交标志。
- 原文线索："Most people would feel nervous if their system crashed while the sole copy of important data was in memory… Consequently, file systems periodically write data to disk, and transaction processing applications view transactions as committed only when data is written to disk."

---

## Introduction 分解（为何需要 Rio）

(1) 内存"不可靠"迫使其在性能与可靠性间权衡：要求高可靠性的应用（如事务处理）同步穿透写盘，吞吐受限于磁盘（即便有日志/组提交优化，磁盘仍远慢于内存）；多数 Unix 文件系统用异步写缓解（重叠 CPU 与 I/O），但异步写不保证落盘时机（取决于磁盘队列长度与速度）；用户已习惯"写/关闭完成时数据未必在盘上"，需要更高安全的应用（如编辑器）显式 fsync。
- 原文线索："Applications requiring high reliability, such as transaction processing, write data synchronously through to disk, but this limits throughput to that of disk… Most Unix file systems mitigate the performance lost… by asynchronously writing data to disk… Users have learned to live with the fact that their data may not be safe on disk when a write or close finishes."

(2) 延迟写与写回方案的取舍：有些文件系统进一步延迟写盘，盼数据被删/被覆写——延迟常设为 30 秒，冒丢失 30 秒内写入数据的风险；1/3 到 2/3 的新写数据存活超过 30 秒，故该策略下大量写最终仍须穿透到盘。文件系统延迟的数据类型与时长不同（BSD 4.4 只延迟部分写块、且仅到文件关闭）；延迟越多、时长越长越能减磁盘流量但冒更多丢失风险。要最大性能用纯写回（内存满才写盘），但只适用于可靠性无关紧要的应用（如写临时文件的编译器）。
- 原文线索："Some file systems improve performance further by delaying some writes to disk… This delay is often set to 30 seconds, which risks the loss of data written within 30 seconds of a crash. Unfortunately, 1/3 to 2/3 of newly written data lives longer than 30 seconds… Applications that desire maximum performance use a pure write-back scheme where data is written to disk only when the memory is full."

(3) Rio 主张：Rio 的目标是达成"主内存的性能 + 磁盘的可靠性"——写回性能 + 写直达可靠性。通过消除所有可靠性驱动写实现内存性能；通过"崩溃时保护内存 + warm reboot 恢复"实现写直达可靠性。可靠性结果（即便无保护，warm reboot 已使内存可靠性接近写直达；加保护更安全、近零开销）与性能结果（4–22×/2–14×/1–3×）支撑其价值。
- 原文线索："The goal of the Rio (RAM I/O) file cache is to achieve the performance of main memory with the reliability of disk: write-back performance with write-through reliability. We achieve memory performance by eliminating all reliability-induced writes to disk. We achieve write-through reliability by protecting memory during a crash and restoring it during a reboot (a 'warm' reboot)."

---

## 结论性定位（与后文关系的预告，不展开）

Rio 的核心是"内存可靠化"而非"减少写"：通过保护（防直接破坏）+ warm reboot（防丢失）把内存从"崩溃易失"变为"像磁盘一样可靠"。正文将详述保护（虚拟内存 + 代码补丁，§2.1）、warm reboot（寄存器 + 崩溃转储 + 用户态恢复，§2.2）、对文件系统设计的影响（关可靠性写、元数据有序/原子，§2.3），并用广泛故障注入验证可靠性（§3）与性能对比（§4），最后讨论架构含义（§5）与相关工作（§6）。
