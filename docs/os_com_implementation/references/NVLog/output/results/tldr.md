# TLDR — Boosting File Systems Elegantly: A Transparent NVM Write-ahead Log for Disk File Systems (NVLog)

**Authors:** Guoyu Wang, Xilong Che, Haoyang Wei, Shuo Chen, Puyi He, Juncheng Hu（吉林大学）
**Venue:** FAST 2025

## Overview
(1) 论文解决磁盘文件系统同步写慢的问题：数据库等强一致负载的同步写因"立即持久 + 慢磁盘 I/O"成为主要瓶颈，而现有 NVM 方案要么兼容性差、要么有二次索引/拖慢异步写等副作用。
(2) 核心方法：提出 NVLog，一个透明的 NVM 写前日志，只吸收同步写进 NVM 日志结构，其余读写保留 DRAM page cache 快路径，且 NVM 空间仅临时占用。
(3) 主要结果：NVLog 最高可将磁盘文件系统加速 15.09×，并在多种场景下分别优于 NOVA 与 SPFS 最高达 3.72× 与 324.11×；比此前方案更轻、更稳、性能更高，且不要求应用或文件系统改动、无数据迁移开销。

## Big Background
(1) 非易失内存（NVM）作为新的存储层级（性能/容量/价格介于 DRAM 与 SSD 之间），与 DRAM、磁盘构成复杂异构系统，给软件设计带来机会与挑战。
(2) 利用 NVM 的三条主流路径：直接暴露用户空间（需程序迁移）、作为慢速第二层内存缓存冷数据（不利用持久性）、在内核集成 NVM 文件系统（与现有应用无缝衔接）。
(3) 磁盘文件系统对时间考验、应用广泛，但同步写路径慢——"用 NVM 加速现有磁盘文件系统"成为有前景且兼容的方向。

## Small Background
(1) NVM 专用文件系统（NOVA 等）：为 NVM 设计、性能高，但 NVM 容量远小于块存储限制了普及，且因 NVM 速度低于 DRAM，在不少场景反而不如带 DRAM page cache 的传统文件系统。
(2) 跨介质文件系统（Strata、Ziggurat）：在多层介质上做整体设计，但单体复杂、难以定制部署、与现有系统不兼容、迁移成本高。
(3) 磁盘文件系统加速器（SPFS、P2CACHE）：在传统文件系统上叠 NVM 层加速同步写，但 SPFS 引入二次索引、预测失败仍慢、吸收后读走 NVM；P2CACHE 连异步写也吸收导致拖慢，且缺少生产必需功能。

## Problems
(1) 磁盘文件系统同步写慢，是数据库等强一致负载的主要瓶颈。
(2) 现有 NVM 文件系统/跨介质系统与现有软件栈不兼容、迁移成本高，或未把 NVM 放在存储层级的正确位置。
(3) 既有加速器有副作用：二次索引开销、吸收数据后读降速、拖慢异步写、缺少页管理/锁/回收等必需功能。

## Root Cause
(1) 性能退化只在"更快的存储层（DRAM cache）缺失"时发生，而同步写与 cache-missing 正是这类路径。
(2) 现有方案要么让 NVM 承担读取/索引/全量持久职责，要么抛弃 DRAM page cache，导致 NVM 未放在最优位置。
(3) 若保留 DRAM 快路径、只把慢的同步写交给 NVM 吸收，并严格定义 NVM 与磁盘的写时序，即可在一致性前提下高效加速。

## Key Idea
(1) NVLog 只在 VFS page cache 旁挂一个 NVM 写前日志，仅吸收同步写，其余读写保留 DRAM 快路径。
(2) 这与"把 NVM 做成覆盖文件系统/缓存"的既有路径不同，是让 NVM 只承担"记录同步写"这一最小职责。
(3) 用"磁盘写回即过期 NVM 记录"的全局时钟机制在 NVM 与磁盘版本间建立时序，保证崩溃一致并最小化 NVM 写入量。

## Design Points
(1) 日志结构：superlog + 每 inode 日志，OOP/IP 双条目（整页对齐数据免拷贝、非对齐小段按实际长度记录）消除写放大并免去运行时索引。
(2) 同步写事务化记录 + Active Sync：把同步写视为事务（tid + committed_log_tail），并动态预测/切换 O_SYNC 标志把小写 fsync 的写放大降到字节级。
(3) NVM 与磁盘一致性：write-back 记录维持全局时钟，磁盘写回时把旧 NVM 记录标记过期，恢复只重放未过期数据。
(4) 崩溃恢复 + 垃圾回收：多遍扫描重建索引并 all-or-nothing 重放；后台无锁 GC 回收过期日志/数据页，NVM 占用受限。

## System & Experiment
(1) 在 Linux 内核 5.15 实现 NVLog，约 7.3K 行内核代码，改动集中在 VFS/内存管理/驱动，无需修改应用与底层文件系统。
(2) 在 Intel Optane PMEM + NVMe SSD 上对比 NOVA、SPFS，覆盖微基准（混合读写、纯同步、可扩展性、GC）与宏基准（Filebench、RocksDB、SQLite）。
(3) 结果显示 NVLog 在多数场景优于 NOVA 与 SPFS 且不拖慢基础磁盘文件系统，最高加速 15.09×。
