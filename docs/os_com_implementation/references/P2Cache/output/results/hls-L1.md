# HLS-L1 — P2CACHE Section Flow Chain Reconstruction

**Paper:** P2CACHE: Exploring Tiered Memory for In-Kernel File Systems Caching（USENIX ATC 2023）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Zhen Lin, Lingfeng Xiang, Jia Rao, Hui Lu（Binghamton University / UT Arlington）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P2–4）— 目的：建立问题、洞察与贡献

- **A** 存储技术快速演进（HDD→SSD→NVMe→SCM/CXL）；内核文件系统通过 I/O 调度、多核并发、DAX 持续演进——但面对快速字节可寻址存储（Optane PM 读 ~170ns、软件占低延迟 SSD 读延迟 50%）出现瓶颈（Figure 1 实证：Ext4 在 PM/DRAM 上仅边际提升）。
- **B** 两条路线代价高：PM 专用文件系统（BPFS/PMFS/NOVA）离生产远；用户态方案（Aerie/Strata/SplitFS）绕过内核栈但需新系统；DAX 仍块级无法字节寻址。
- **C** 洞察：从 PM/SSD 方案提炼三点（关键路径最小化、轻量日志低成本强一致性、字节可寻址小写无写放大）→ 问题：能否让生产就绪内核文件系统不修改即获得 PM 专用特性 → 提出 P2CACHE（读写可区分层次 + 持久缓存 + 页缓存 + 设备级并行）。
- **图表**：Figure 1（P4，Ext4 在 SSD/PM/DAX/DRAM/tmpfs/NOVA 上的写性能对比）。
- **依赖**：→ §2（动机）。

## §2 Motivation（P3–5）— 目的：用观察支撑设计决策

- **§2.1 Fast Storage and Interconnect（P3）**
  - **A** NVMe（3µs、8GB/s）、Optane PM（读 170ns/写 80ns、8x 容量）、CXL（memory-like 字节可寻址）——存储更快、字节可寻址化。
  - **B** 但分层存储栈软件开销随设备变快而凸显（软件占 50% 读延迟）；Figure 1 显示 Ext4 对 PM/DRAM 提升甚微（图 a/b/d）。
  - **C** Observation 1：内核存储栈成为主导瓶颈。
- **§2.2 Kernel File Systems（P4–5）**
  - **A** VFS 只占 <10% 开销；tmpfs（薄文件系统于 VFS 下）性能最高（图 e）——薄缓存层可获利；VFS 提供 inode/dcache 等通用抽象。
  - **B** 页缓存把更新先落地再冲刷（崩溃不一致风险）；JBD2 journaling 三模式；Obs 3：journaling 造成写两次/块级写放大/单线程瓶颈、无即时持久化（需 fsync/fdatasync）——图 a/b 有序模式掉 ~20%、数据模式仅 ~10-30%。
  - **C** Observation 2+3：VFS 下薄存储层可复用 VFS 功能而保持精简；journaling 是性能与即时持久化的严重阻碍。
- **§2.3 Related Work（P5）**
  - **A** PM 专用文件系统（BPFS/PMFS/NOVA）强一致性但绕 DRAM、写放大（图 f NOVA CoW 伤小写）；用户态（Aerie/Strata/SplitFS）；DAX（Ext4/XFS-DAX 仍块级、图 c 不足 NOVA 50%）。
  - **B** 缓存层方案（[30]/[38]）合一 journaling+caching 或 storage+caching，但消除 DRAM、只缓存数据不缓存元数据（元数据 >50% 操作）、仍块级。
  - **C** Observation 4+5：PM 方案生产化早；需要同时识别数据与元数据、且区分 PM 与 DRAM 特性的 OS 缓存方法。
- **图表**：Figure 1（P4）。
- **依赖**：← §1；→ §3（设计）。

## §3 P2CACHE Design Overview（P5–6）— 目的：给出核心设计与两条关键策略

- **A** 目标：让遗留内核文件系统获得 PM 专用文件系统的特性（即时持久化、强一致性、高性能、高并发）且不修改应用/库/文件系统；Figure 2 给出结构——VFS 下 PM 持久缓存 + DRAM 页缓存。
- **B** 洞察：存储层次非层级（同 [41]）→ 读写可区分：写全走 PM（即时持久化+强一致性），读主要走 DRAM（读性能显著高于 PM）。
- **C** 两条关键策略：(1) 轻量级 operation log（VFS 下方持久缓存，WAL 最小化关键路径）；(2) 读主导页缓存 + 设备级并行（inclusive cache model，DRAM 双写被并行 PM 写隐藏）。
- **图表**：Figure 2（P5，P2CACHE 总览：持久缓存 + 页缓存 + 异步回刷）。
- **依赖**：← §2；→ §4（写路径）。

## §4 Write-centric Persistent Cache（P6–8）— 目的：实现写路径的即时持久化与强一致性

- **§4.1 Layout（P6–7）**
  - **A** 操作日志 WAL：固定大小（64B）条目、循环缓冲；两类 WAL：目录 dWAL + 文件 fWAL；每 CPU 核独立 WAL（并发）+ 时间戳保证顺序。
  - **B** PM 空间按 CPU 核数分 n 组（元数据日志区 + 文件数据日志区）；多 DIMM 交错模式；VFS 接口捕获更新（Table 1）。
  - **C** 高并发：独立核处理 + 多 DIMM 并行服务顺序读写；同文件写经 VFS per-inode 锁串行、时间戳定序。
- **§4.2 Durability & Crash Consistency（P7–8）**
  - **A** 任何更新同步持久化到 WAL（Algorithm 1）；fsync 对 P2CACHE 立即返回/可省略——即时持久化。
  - **B** 强一致性：每次文件操作原子（all-or-none）——创建 64B 日志条目 + 两次 sfence（数据后、log tail 更新后）原子推进 tail（8B 原子性保证）。
  - **C** 对比 JBD2：64B 轻量条目 vs 多 4KB 块事务；日志持久于大容量 PM 可长期驻留、尽可能延迟写底层；支持 coalescing 等优化。
- **§4.3 Fine-grained Data Logging（decoupled CoW，P8）**
  - **A** 数据持久化开销高；传统 CoW（[19,23,43]）写放大 + 长延迟；真实 trace 中 partial update 占 30-90%。
  - **B** 解耦"拷贝"与"写"：小 partial write（<2KB）追加到 fWAL 条目后；大 partial write（≥2KB）分配到 file data log area 新块（红黑树管理）；对齐整块写零拷贝。
  - **C** 写路径/读路径均不拷贝旧数据；最坏仅需拷半块（2KB/4KB）；后续回收时异步拷贝补全（§6）。
- **图表**：Figure 3（P6，单核 PM 空间布局：dWAL/fWAL/file data log area + 日志条目结构）；Table 1（P7，VFS 接口）。
- **依赖**：← §3；→ §5（读路径）。

## §5 Read-centric Page Cache（P8–9）— 目的：实现读路径的高性能与快速拼装

- **§5.1 Inclusive Cache Model（P8）**
  - **A** 写走持久缓存的同时拷贝到页缓存（提交前）——顶层 DRAM 始终含最新版本；读按页缓存→持久缓存→底层文件系统顺序查找。
  - **B** 利用设备级并行：DRAM+PM 双写延迟 ≈ 只写 PM（Figure 4）——以 DRAM 带宽换简单同步。
  - **C** 简单有效：LRU 淘汰的脏页直接丢弃（改动已记录于持久缓存）；DRAM 内存压力时可回收（数据与 PM 同步）。
- **§5.2 Fast Reads via In-DRAM Indexes（P9）**
  - **A** 读挑战：日志利于更新不利于搜索；decoupled CoW 在页缓存数据块留"holes"（未写/未取区域）。
  - **B** 4 个 per-inode in-DRAM 索引（XArray 无锁查找）：①页缓存数据块、②页缓存 partial-write slots、③fWAL 日志条目、④PM file data log area 数据块；读时用 {offset,length} 查询并跨层拼装。
  - **C** 快速拼装：页缓存命中直返（case1）；partial slots + fWAL 小写 + PM 数据块 + 底层文件系统补洞（case2-5）；索引仅存 DRAM 且可从持久缓存重建。
- **图表**：Figure 4（P8，设备级并行：双写 vs 单写延迟）；Figure 5（P9，in-DRAM 索引与 5 种读拼装 case）。
- **依赖**：← §4；→ §6（恢复与回刷）。

## §6 System Recovery & Digest（P9–10）— 目的：完成崩溃恢复与异步回刷闭环

- **A** 恢复：log tail 前记录有效、崩溃丢弃未提交记录；重建 in-DRAM 索引（③④）与 dCache 哈希表——日志小且存于快 PM，扫描重建快速（Table 2：10K 文件/1M 条目下 33ms 建③、17ms 建 dCache；8 核并行降至 14ms）。
- **B** digest：把 PM 缓存操作经现有 I/O 接口异步应用到底层文件系统（合并相邻写、创建大顺序 I/O 写 SSD、coalescing 同文件/目录更新）；在空闲、PM 使用 >80% 或条目 >10M 时触发；依赖 sync 返回保证已持久化；崩溃时重放未提交操作。
- **C** 容量闭环：PM 比底层存储快→持久缓存可达满容量（Figure 6：fill-up 由 PM 速度决定、digestion 由 SSD 速度决定）；满时节流前台直到回收 ~20%；生产环境 PM 大、I/O 速率中等，少见满容量。
- **图表**：Figure 6（P10，fill-up 时间 vs digestion 时间）；Table 2（P10，重建 dCache/索引时间）。
- **依赖**：← §4/§5；→ §7（评估）。

## §7 Evaluation & Conclusions（P10–14）— 目的：验证性能/一致性/可扩展性并收束

- **§7.1 Evaluation（P10–13）**
  - **A** 平台：双 12 核 Xeon Gold 5317、512GB Optane PM、2TB SSD、Linux 5.4 单 NUMA；对比 Ext4/XFS/Ext4-DJ、Ext4-DAX/XFS-DAX、NOVA；P2CACHE 置于 Ext4 上；实现 ~2000 行、过 ~7000 POSIX 测试。
  - **B** 微基准：元数据 6 操作（图 7a/7b：无/有 fsync——P2CACHE ~200x vs Ext4、~4x vs NOVA rename、fsync 场景远超 200x）；数据 append/overwrite（图 8a/8b：1KB append 7.8x/3.7x/3.9x vs NOVA/Ext4-DAX/XFS-DAX；fdatasync 场景 1000x vs Ext4、10x vs DAX）；读（图 9：case1 与页缓存方案相当、1.5x vs NOVA；case5 受慢设备限制）；可扩展性（图 10：P2CACHE/NOVA 随线程扩展至 PM 峰值、P2CACHE 更快达峰）；稳态（Table 3：性能变化 <15%）；一致性检查（crashpoint 三位置、无违例）。
  - **C** 应用：Filebench（图 11a：webproxy 60%/varmail 20% vs NOVA，fileserver 低于 Ext4 因其强一致写 PM）；RocksDB（图 11b：insert 72% vs NOVA、33x vs Ext4-DAX、200x vs Ext4；读因页缓存持平）；MinIO（图 11c：与 NOVA 持平、软件路径主导）。
- **§7.2 Conclusions（P13）**
  - **A** P2CACHE 以内核缓存机制利用快速字节可寻址 PM 为遗留文件系统赋能。
  - **B** 读写可区分层次（PM 写 + DRAM 读）为内核文件系统配备 PM 专用特性。
  - **C** 微基准与应用显示性能显著提升、甚至高于 PM 专用文件系统。
- **图表**：Figure 7（P11，元数据操作无/有 fsync）；Figure 8（P11，数据操作无/有 fdatasync）；Figure 9（P11，读性能）；Figure 10（P11，可扩展性）；Figure 11（P12，Filebench/RocksDB/MinIO）；Table 3（P12，稳态性能）。
- **依赖**：← §6；→ 结束。

---

## 依赖图（dot）

```dot
digraph P2Cache_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(问题+洞察+贡献)"];
  s2 [label="§2 Motivation\n(存储趋势+文件系统+相关)"];
  s3 [label="§3 Design Overview\n(读写可区分+双缓存)"];
  s4 [label="§4 Persistent Cache\n(WAL+强一致+decoupled CoW)"];
  s5 [label="§5 Page Cache\n(inclusive+in-DRAM索引)"];
  s6 [label="§6 Recovery & Digest\n(重建+异步回刷)"];
  s7 [label="§7 Evaluation & Conclusions\n(微基准+应用)"];
  s8 [label="End"];

  s1 -> s2 -> s3 -> s4 -> s5 -> s6 -> s7 -> s8;
  s4 -> s5 [style="dotted", label="写→读互补"];
  s6 -> s4 [style="dotted", label="回收/回刷闭环"];
}
```

---

## 图表索引（E0 提取，11 图 + 5 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | 写性能对比（Ext4 于 SSD/PM/DAX/DRAM/tmpfs/NOVA） | P4 | `figures/fig-01.png` ✅ |
| Figure 2 | P2CACHE 总览（持久缓存+页缓存+异步回刷） | P5 | `figures/fig-02.png` ✅ |
| Figure 3 | 单核 PM 空间布局（dWAL/fWAL/日志条目） | P6 | `figures/fig-03.png` ✅ |
| Figure 4 | 设备级并行：双写 vs 单写延迟 | P8 | `figures/fig-04.png` ✅ |
| Figure 5 | in-DRAM 索引与 5 种读拼装 case | P9 | `figures/fig-05.png` ✅ |
| Figure 6 | fill-up 时间 vs digestion 时间 | P10 | `figures/fig-06.png` ✅ |
| Figure 7 | 元数据操作（无/有 fsync） | P11 | `figures/fig-07.png` ✅ |
| Figure 8 | 数据操作（无/有 fdatasync） | P11 | `figures/fig-08.png` ✅ |
| Figure 9 | 读性能对比 | P11 | `figures/fig-09.png` ✅ |
| Figure 10 | 可扩展性（4KB append） | P11 | `figures/fig-10.png` ✅ |
| Figure 11 | 应用性能（Filebench/RocksDB/MinIO） | P12 | `figures/fig-11.png` ✅ |
| Table 1 | VFS 暴露的元数据/数据更新接口 | P7 | 文本 |
| Table 2 | 重建 dCache 与 in-DRAM 索引时间 | P10 | 文本 |
| Table 3 | 初始态 vs 稳态性能 | P12 | 文本 |
| Table 4-5 | 其他评估表（如附录） | P15-16 | 文本 |

> 注：E0 提取 11 图（fig-01~fig-11），表格在文本内联（figures.md 列为 Table 1–5）。
