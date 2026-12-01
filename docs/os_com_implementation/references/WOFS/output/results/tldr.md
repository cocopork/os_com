# Fast and Synchronous Crash Consistency with Metadata Write-Once File System (WOFS) — TL;DR

**Venue:** OSDI 2025
**Authors:** Yanqi Pan, Wen Xia, Yifeng Zhang, Xiangyu Zou, Hao Huang（哈工大深圳）; Zhenhua Li（清华）; Chentao Wu（上海交大）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

WOFS 提出元数据写一次文件系统模型：把每个文件操作的元数据生成一个带校验和保护的包、用单一排序点（一次 PCOMMIT）写一次，经包翻译层提供文件/目录抽象，从而以最小元数据 I/O 与排序点实现快速同步崩溃一致性——原型 WOLVES 达到 PM 带宽 97.3%–99.1%、RocksDB 上比现有 PM 文件系统快 1.20–6.73×。

---

## Abstract 分解

(1) 问题与模型：低延迟持久内存（PM）鼓励文件系统追求同步崩溃一致性；但现有方法（日志、日志结构）产生大量小、随机、有序的元数据 I/O，无法发挥 PM I/O 潜力。论文提出新模型"元数据写一次文件系统（WOFS）"以实现快速同步崩溃一致性。核心思想：为每个文件操作生成特定元数据为一个带校验和保护的包（package），用单一排序点（即一次同步 I/O）写一次；包再经包翻译层管理、提供文件抽象，无需额外写。
- 原文线索："We propose a new file system model called metadata write-once file system (WOFS) to achieve fast and synchronous crash consistency. The key idea is to generate specific metadata for each file operation as a checksum-protected package and write it once with a single ordering point… The package is then managed to provide file abstractions through a package translation layer without extra writes."

(2) 实现与结果：用一组技术生成、组织、恢复包，WOFS 能提供实用、高效、可靠的文件系统服务；在 Linux 内核实现 WOLVES 作为 WOFS 原型。实验与基准表明 WOLVES 能从崩溃中恢复、提高操作吞吐、并可能达到 PM I/O 带宽上限。
- 原文线索："Using an array of techniques to generate, organize, and recover from packages, WOFS can provide practical, efficient, and reliable file system services. We implement WOLVES as a WOFS prototype in Linux kernel. Experiments using benchmarks and applications suggest that WOLVES can recover from crashes, improve operation throughput, and potentially reach PM I/O bandwidth limits."

(3) 背景铺垫（Abstract 首段）：低延迟 PM 鼓励文件系统追求同步崩溃一致性；但现有崩溃一致性方法（journaling、log-structured）产生许多小、随机、有序的元数据 I/O，无法发挥 PM I/O 潜力——动机实验显示三个代表性 PM 文件系统在崩溃一致性上的元数据 I/O 占总 I/O 时间 70% 以上，造成严重 PM 带宽浪费。
- 原文线索："existing crash consistency approaches, such as journaling and log structure file system, incur many small, random, and ordered metadata I/Os, failing to exploit PM I/O potential… Our motivational experiments… show that these metadata I/Os (for crash consistency) dominate more than 70% of the total I/O time, causing a severe PM bandwidth waste."

---

## Introduction 分解（为何需要 WOFS）

(1) PM 的潜力与同步 I/O：3D-XPoint、CXL-SSD 等 PM 可经内存总线、以 CPU load/store 直接访问、不经块层；PM 文件系统只需等待 I/O 到达 PM 接口（PCOMMIT，clwb+sfence，50–300ns）即可实现快速同步 I/O，这鼓励 PM 文件系统追求同步崩溃一致性——每个文件操作返回后立即持久、无需显式 fsync，可大大简化应用崩溃一致性负担（如受 fsync 错误影响的数据库、每操作都 fsync 的严格 NFS）。
- 原文线索："PM can be attached to the memory bus through specific protocols and accessed via CPU loads/stores without the block layer… PM file systems enable fast synchronous I/Os by waiting for I/Os to reaching PM interfaces without intermediate layers… This encourages PM file systems to pursue synchronous crash consistency, which ensures file operations are immediately durable without explicit synchronization (e.g., fsync)."

(2) 现有两类方法论及其缺陷：第一类主张额外写（journaling，如 JFS，按 D→J_M→J_C→M 有序写日志再原地更新）；第二类精心排序 I/O 序列免额外写（LFS 日志结构、同步软更新 SSU）。但动机实验（三个代表性 PM 文件系统）显示：这些元数据 I/O 占总 I/O 时间 70% 以上、造成严重 PM 带宽浪费；即便有事务校验和等优化也大幅降低 PM 吞吐（对多数负载，随机小元数据 I/O 是主要开销）。由此提出 WOFS 以最小化元数据 I/O 与排序点。
- 原文线索："The first kind advocates additional writes for simplicity. Journaling file system (JFS) is a representative approach… The second kind carefully orders I/O sequences without additional writes. Approaches such as log-structured file system and synchronous soft update enforce update ordering on different file system metadata… these metadata I/Os (for crash consistency) dominate more than 70% of the total I/O time."

(3) WOFS 主张与三贡献：为各文件操作生成带校验和保护的一次性元数据包（单排序点），确保每次元数据 I/O（包）原子且持久、可经重放可靠恢复。设计非平凡，论文给出系列技术：①为 Linux 中各类文件操作生成包（抽象基本操作、组合成复杂操作）；②解析包提供元数据对象（包翻译层聚合字段）；③非日志布局 + 重用回收失效空间组织包/数据块；④粗粒度持久化快速定位一组包以快速恢复。三贡献：深入分析现有 PM 崩溃一致性设计原则、揭示小随机有序元数据 I/O 浪费 PM 带宽并成瓶颈；提出 WOFS 模型（包+单排序点+系列技术）；实现 WOLVES 验证（可靠恢复、跨负载胜出、可达 PM 带宽上限）。
- 原文线索："Consequently, WOFS ensures that every metadata I/O (or package) is atomic and durable, and that WOFS can rely on replaying them for reliable recovery… we present a range of techniques: (1) to generate packages for various file system operations… (2) to parse packages to provide metadata objects… we propose a package translation layer… (3) to organize packages/data blocks in PM, we deploy a non-log layout and use reallocation to reclaim invalidated space; (4) to recover from packages after crashes, we propose coarse persistence… The contributions of this paper are three-fold…"

---

## 结论性定位（与后文关系的预告，不展开）

WOFS 的核心是"元数据写一次 + 单排序点"：把传统跨多元数据对象的编排变为单个包一次写出，从根源上消除多余元数据 I/O 与排序点。正文将先分析现有 PM 文件系统崩溃一致性开销（§3），再给出 WOFS 模型（§4：包设计、PTL、非日志布局、粗粒度持久化）、实现（§5：WOLVES）、评估（§6：可靠性、性能、老化、恢复、软更新对比、MS-SSD 一般性）与讨论/相关工作（§7/§8）。
