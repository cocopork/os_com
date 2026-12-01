# HLS-L1 — ScaleCache Section Flow Chain Reconstruction

**Paper:** ScaleCache: A Scalable Page Cache for Multiple Solid-State Drives（EuroSys 2024）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Kiet Tuan Pham, Seokjoo Cho, Sangjin Lee, Lan Anh Nguyen, Hyeongi Yeo, Ipoom Jeong, Sungjin Lee, Nam Sung Kim, Yongseok Son（Chung-Ang Univ. / DGIST / UIUC）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P1–2）— 目的：用 Figure 1 实证建立多 SSD buffered I/O 不可扩展的问题

- **A** NVMe SSD（GB/s 级）广泛部署 + 多 SSD RAID 成企业标配；Figure 1：direct I/O 与 raw 设备吞吐随 SSD 数（1→8）上升（8 SSD 理想 16GB/s），但多数文件系统 buffered I/O 不扩展甚至下降。
- **B** 归因两瓶颈：XArray 粗粒度锁 `xa_lock`（并发 insert/delete 排队）+ 单一 flusher 线程（延迟串行化回刷）；既有方案（Zheng 用户态页缓存/Falcon 块层）并行化 I/O 但页缓存锁与单 flusher 仍在。
- **C** 提议 ScaleCache：ccXArray（无锁并发 XArray）+ dflush（应用线程直接并行回刷）；预告结果（6.81×/4.50× vs 现有/Falcon）、首个并发 XArray 声明、开源。
- **图表**：Figure 1（P1，buffered/direct I/O 在 1-8 SSD 的吞吐对比）。
- **依赖**：→ §2（背景与动机）。

## §2 Background and Motivation（P2–4）— 目的：解释页缓存机制与 XArray 结构，定位瓶颈

- **§2.1 Page Management in Page Cache（P2–3）**
  - **A** 页缓存保持文件数据于内存以最小化 I/O、提供低延迟；buffered I/O 默认、有益 SSD 寿命。缓存命中流程（Figure 2a）：xas_load RCU 查找→命中取页；快路径：miss 则从 buddy 分配器取新页 + xa_lock 下 xas_store 插入 XArray；慢路径：无自由页则 direct reclaim（LRU 取页→flush 清脏→移除页面，per-core 列表复用）。
  - **B** 平衡脏页（Figure 2b）：标记脏→RDP 超阈值→唤醒 kworker flusher→线程被 io_schedule_timeout 阻塞（throttling）→flusher 串行选择 inode 回刷。
  - **C** 引出瓶颈：xa_lock 保护所有写；单 flusher 串行阻塞。
- **§2.2 Data Structure of Page Cache（P3–4）**
  - **A** XArray 取代 radix tree 作页缓存 per-file 结构（RCU 查找、内存高效）；结构=head+xa_node（leaf 存页/inner 存子节点，576B，slots=64，含 shift/offset/count/parent）。
  - **B** Figure 3：插入 Page0-63 建 Node0（图 a）；插 Page64 需扩展深度建根 Node1 + Node2（图 b）；删 Page64 致 Node2 count=0 删除、Node1 收缩、Node0 回根（图 c）——均持 xa_lock。
  - **C** 锁机制是扩展障碍。
- **§2.3 Challenges（P4）**
  - **A** 两大根因：有限并发（xa_lock 自旋锁争用）+ 有限 I/O 并行（单 flusher 串行阻塞）。
  - **B** 性能分解预告（Table 2）：先 I/O 并行受限、并行上升后瓶颈移到 XArray 锁。
  - **C** 需同时解决两者。
- **图表**：Figure 2（P2，现有页回收与回刷流程：begin/end write）；Figure 3（P3，XArray 结构与插入/删除/扩展/收缩）。
- **依赖**：← §1；→ §3（设计）。

## §3 Overall Architecture & ccXArray Design（P4–6）— 目的：给出 ScaleCache 架构、四条性质与 ccXArray 核心策略

- **§3.1 Overall Architecture（P4）**
  - **A** 目标：降低锁争用 + 最大化 I/O 并行，让 buffered I/O 逼近 direct I/O 性能同时保留优势；Figure 4：ccXArray（并发数据结构）+ dflush（直接并行回刷）位于页缓存。
  - **B** 四条正确性性质：P1 节点唯一、P2 逻辑删除节点不可见可重用、P3 空节点仅当无插入/搜索才物理删除、P4 dflush 并行回刷不牺牲文件一致性。
  - **C** 设计原则确立。
- **§3.2 Concurrent XArray 主策略（P4–6）**
  - **A** 四策略：winner strategy（CAS 竞争选胜者，保证 P1）；lazy node deletion and reuse（逻辑删除分两步 + 物理延迟删除 + 复用，P2/P3）；per-thread node access tracking（无锁记录节点访问、管理 refcnt，避读写/写写冲突）；ccXArray node 结构（del/ldflag/refcnt 嵌入未用空间，节点仍 576B，Figure 5）。
  - **B** CAS 使并发插入/删除；refcnt 由 root→leaf 递增、delete 由 leaf→root。
  - **C** 无锁正确性基础。
- **图表**：Figure 4（P4，ScaleCache 总体架构：ccXArray + dflush）；Figure 5（P5，ccXArray 节点结构：del/ldflag/refcnt 嵌入、仍 576B）。
- **依赖**：← §2；→ §4（ccXArray 操作）。

## §4 ccXArray Operations（P5–9）— 目的：实现并发页面/节点操作（插入删除、扩展收缩、搜索）

- **§4.1 Page Insertion & Deletion（P5–6）**
  - **A** Algorithm 1 cc_xas_store：CAS 更新 slot（新页或 NULL 删除标记）；插入成功 atomic_add count；删除使 count=0 则触发逻辑删除。
  - **B** Figure 6 并发插入：T_A/T_B 各建 Node2_A/Node2_B、CAS 竞争、胜者 Node 入 slot 败者销毁、各自 CAS 插页。
  - **C** 并发页面操作正确。
- **§4.2 Node Creation & Expanding（P6–7）**
  - **A** Algorithm 2 cc_create_node：cc_xas_expand 检查深度→下降创建子节点→CAS 插入新节点（败者 free + 跟随胜者节点）；遇逻辑删除节点先等待再 CAS 复用（del ON→OFF）。
  - **B** Figure 7 并发扩展：T_2 扩展深度建 Node1 同时 T_1/T_3 在 Node0 删除页、T_2 插 Page65——CAS 保证并发下不阻塞 insert/delete。
  - **C** 并发结构演化安全。
- **§4.3 Node Deletion & Shrinking（P7–8）**
  - **A** Algorithm 4 逻辑删除：确认空节点→CAS 置 ldflag→若 parent refcnt>1 停止（潜在引用）；parent refcnt=1 则 CAS 置 del、减 parent count、沿 parent 向上直到 root。
  - **B** Figure 8 逻辑删除 + 复用：T_1 删 Page65 致 Node2 逻辑删除，同时 T_2 复用 Node4/Node5 插 Page4097。
  - **C** Figure 9 物理删除 + 收缩：close() 文件最后释放点（i_writecount=1、无共享）为 safe point——物理删除逻辑删除节点并收缩 XArray（Property 3）。
- **§4.4 Node & Page Search（P8–9）**
  - **A** Algorithm 5 cc_xas_load：从头下降，get_node 注册 + refcnt++；遇 ldflag 等待；遇 del 返回 NULL（逻辑删除节点不可见，P2）。
  - **B** 搜索线程与删除线程经 refcnt 同步。
  - **C** 并发搜索正确性。
- **图表**：Figure 6（P6，并发页面插入与节点创建）；Figure 7（P7，并发扩展 + 删除/插入并行）；Figure 8（P8，逻辑删除与复用）；Figure 9（P8，物理删除与 ccXArray 收缩）；Algorithm 1-5（P5-9）。
- **依赖**：← §3；→ §5（dflush）。

## §5 Direct Flush（P9–10）— 目的：实现 dflush 以并行机会式回刷

- **A** 现状：throttling + 单 flusher（kworker）对 HDD 有利（串行/顺序 I/O、降 I/O 量），但对多 SSD 有害——三负面效应：(1) 单 flusher 一次只用一条通道；(2) 阻塞失回刷时机；(3) 阻塞时长可超低延迟 SSD 的 I/O 时长。
- **B** dflush：脏页率高时应用线程作为多消费者直接回刷（每 inode 映射一个 consumer、完整回刷该 inode 脏页并置 clean、中途不停），flusher 仅启动 delayed work；无 io_schedule_timeout 阻塞（多消费者/多生产者替代单消费者 kworker/多生产者），保持 P4 一致性。
- **C** Figure 10 对比：现有（阻塞 + 单 flusher 串行）vs dflush（应用线程并行回刷、无阻塞）；消除阻塞时间与上下文切换。
- **图表**：Figure 10（P9-10，现有 flush vs dflush 的时序：并行 do writeback）。
- **依赖**：← §4；→ §6（评估）。

## §6 Evaluation（P10–13）— 目的：验证多 SSD 可扩展性、对比与开销

- **§6.1 微基准（P10–11）**
  - **A** 平台：64 核（4×Xeon Gold 6242）+ 8×Optane 900P（2GB/s each）+ Linux 5.4.147 + MD-RAID；FIO 64 线程 4KB。
  - **B** Figure 11：随机/顺序写 SC 扩展而现有不扩展——最高 3.87×/3.30×（8 SSD，SC-EXT4/XFS）；达 8221MB/s（随机）/10.7GB/s（顺序），逼近/超过 direct I/O（9488/9753MB/s）；各种请求尺寸（128KB 饱和、最多 2.08×/2.06×）；各种 stripe 尺寸（512KB 最优、3.87×/3.31×）。
  - **C** 平均延迟降 67.7%（SC-XFS 31.63µs）；尾延迟 99.7%/99.8% 降（Table 1）；CPU 利用率高（以 CPU 换 I/O 扩展，Figure 12）。
- **§6.2 读、宏基准、真实应用与 RAID/核扩展（P11–13）**
  - **A** 读（Figure 13）：1.12×/1.09×（改善小，读锁争用本就少）；宏基准（Figure 14）：fileserver 6.81×、varmail 1.92×、videoserver 2.85×、FFSB 2.04×/1.68×。
  - **B** RocksDB + YCSB（Figure 15）：A 2.17×、F 2.06×（RocksDB 自身限制扩展）；RAID-5 4.72×/1.61×、RAID-10 6.81×/5.45×（Figure 16）；核心扩展（Figure 17）：SC-EXT4 随机写线性扩展。
  - **C** vs Falcon（Figure 18）：2.59×（FIO）/4.5×（fileserver）——Falcon 块层并行但单 flusher + XArray 锁仍在。
- **§6.3 分解与内存（P13）**
  - **A** Table 2 性能分解：现有 io_schedule_timeout 90.24%→dflush 0%（但 xa_lock 升 9.25%）→+ccXArray xa_lock 0%（do_writepages 38-43% 成为主要余项、属 MD-RAID 驱动，留未来）。
  - **B** Table 3 内存：slab 增最高 4.5%/4.9%（lazy 删除延迟节点释放、可即时复用），<5%。
  - **C** 验证 dflush（2.57×/2.61×）+ ccXArray（再 1.50×/1.72×）各自贡献。
- **图表**：Figure 11-18（P10-13，吞吐/延迟/CPU/RAID/核心/vs Falcon）；Table 1-3（P11-13，尾延迟/分解/内存）。
- **依赖**：← §5；→ §7（讨论/相关工作/结论）。

## §7 Discussion & Related Work & Conclusions（P13–14）— 目的：讨论多核原子开销、定位并收束

- **§5 Discussion（P13–14）**
  - **A** 更多核下 CAS/atomic-read 频繁执行 → cache-line ping-pong + 内存总线锁序列化。
  - **B** 但节点创建 CAS 有限次不等待、atomic-read 等待成本低于争用值 CAS——开销被最小化。
  - **C** 未来：逐原子指令分析 + ILP 协作。
- **§6 Related Work（P14）**
  - **A** 文件/存储扩展（SpanFS/ScaleFS/Z-Journal/Max/SWAN/stRAID）；多 SSD I/O（Zheng/Falcon）；无锁数据结构（Valois/Sundell/Natarajan）。
  - **B** 对比：既有工作扩展文件系统/块层，ScaleCache 聚焦扩展页缓存本身（XArray 并发 + 脏页并行回刷）。
  - **C** 定位：页缓存层可扩展。
- **§7 Conclusion（P14）**
  - **A** 多 SSD RAID 成数据中心的吸引方案，但 Linux 存储栈的页缓存限制写密集下的 SSD 并行。
  - **B** ScaleCache 两项协同技术（ccXArray + dflush）达成高可扩展。
  - **C** 相对 Linux 页缓存与可扩展方案最高 6.81×/4.50×。
- **图表**：无。
- **依赖**：← §6；→ 结束。

---

## 依赖图（dot）

```dot
digraph ScaleCache_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(多SSD不可扩展)"];
  s2 [label="§2 Background\n(页缓存+XArray+瓶颈)"];
  s3 [label="§3 Architecture\n& ccXArray 设计"];
  s4 [label="§4 ccXArray 操作\n(插入/删除/扩展/搜索)"];
  s5 [label="§5 dflush\n(并行直接回刷)"];
  s6 [label="§6 Evaluation\n(微/宏/RocksDB/RAID)"];
  s7 [label="§7 Discussion\n& Related & 结论"];

  s1 -> s2 -> s3 -> s4 -> s5 -> s6 -> s7;
  s3 -> s4 [style="dotted", label="策略→操作"];
  s4 -> s5 [style="dotted"];
  s6 -> s7 [style="dotted"];
}
```

---

## 图表索引（E0 提取，20 图 + 5 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | buffered/direct I/O 在 1-8 SSD 吞吐 | P1 | `figures/fig-01.png` ✅ |
| Figure 2 | 现有页回收与回刷流程（begin/end write） | P2 | `figures/fig-02.png` ✅ |
| Figure 3 | XArray 结构与插入/删除/扩展/收缩 | P3 | `figures/fig-03.png` ✅ |
| Figure 4 | ScaleCache 总体架构（ccXArray + dflush） | P4 | `figures/fig-04.png` ✅ |
| Figure 5 | ccXArray 节点结构（del/ldflag/refcnt） | P5 | `figures/fig-05.png` ✅ |
| Figure 6 | 并发页面插入与节点创建 | P6 | `figures/fig-06.png` ✅ |
| Figure 7 | 并发扩展 + 删除/插入并行 | P7 | `figures/fig-07.png` ✅ |
| Figure 8 | 逻辑删除与节点复用 | P8 | `figures/fig-08.png` ✅ |
| Figure 9 | 物理删除与 ccXArray 收缩 | P8 | `figures/fig-09.png` ✅ |
| Figure 10 | 现有 flush vs dflush 时序 | P9-10 | `figures/fig-10.png` ✅ |
| Figure 11 | 随机/顺序写/请求尺寸/stripe 尺寸吞吐 | P10-11 | `figures/fig-11.png` ✅ |
| Figure 12 | 平均延迟与 CPU 利用率 | P11 | `figures/fig-12.png` ✅ |
| Figure 13 | 随机/顺序读吞吐 | P11 | `figures/fig-13.png` ✅ |
| Figure 14 | Filebench 负载 + FFSB | P12 | `figures/fig-14.png` ✅ |
| Figure 15 | YCSB A/F + RocksDB | P12 | `figures/fig-15.png` ✅ |
| Figure 16 | RAID-5/RAID-10 fileserver | P12 | `figures/fig-16.png` ✅ |
| Figure 17 | 核心可扩展性（8 SSD） | P13 | `figures/fig-17.png` ✅ |
| Figure 18 | 与 Falcon 对比 | P13 | `figures/fig-18.png` ✅ |
| Figure 19-20 | 其他（讨论/附录） | P13-14 | `figures/fig-19~20.png` ✅ |
| Table 1 | 尾延迟（99.9th） | P11 | 文本内联 |
| Table 2 | 性能分解（io_schedule_timeout/xa_lock/do_writepages） | P13 | 文本内联 |
| Table 3 | 内存消耗（slab） | P13 | 文本内联 |
| Table 4-5 | 其他（附录） | 文本 | 文本内联 |

> 注：E0 提取 20 图（fig-01~fig-20），表格在文本内联（figures.md 列为 Table 1–5）。Algorithm 1-5 为伪代码（文本内联在 full-text.md）。
