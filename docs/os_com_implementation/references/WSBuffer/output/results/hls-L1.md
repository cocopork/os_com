# HLS-L1 — WSBuffer Section Flow Chain Reconstruction

**Paper:** Rearchitecting Buffered I/O in the Era of High-Bandwidth SSDs（WSBuffer）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Yekang Zhan, Tianze Wang, Zheng Peng, Haichuan Hu, Jiahao Wu, Xiangrui Yang, Qiang Cao, Hong Jiang, Jie Yao（华中科技大学 HUST / University of Texas at Arlington）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P1–2）— 目的：建立 buffered I/O 的三挑战与 WSBuffer 四技术

- **A** buffered I/O 数十年为主流（用户友好 + 透明 + 读性能）；但 SSD 时代内存-存储带宽差收窄，direct I/O 受关注（如 DeepSeek 3FS 用 direct I/O 达 6.6TB/s），不过 direct I/O 有严格对齐约束、SSD 延迟仍远高于内存，故 buffered I/O 仍强势。
- **B** 本文揭示 buffered I/O 写（尤其密型写）远未达 SSD 性能潜力，三原因：C1 页缓存在写关键路径被过度用于缓冲所有写；C2 页管理并发受限致内存低效；C3 部分页写 read-before-write 代价高。既有方案（优化页缓存 / 绕过页缓存）各有短板——前者未解决全缓冲架构，后者牺牲适用性/可移植性。
- **C** 提出 WSBuffer 四技术：scrap buffer（接管写缓冲 + 高效部分页写）、buffer-minimized data access（小/未对齐走缓冲、大/对齐直发 SSD + 保一致性）、OTflush（机会式两阶段回刷）、并发页管理；预告结果（3.91×/82.80×）与三贡献。
- **图表**：Figure 1（P2，8×PCIe4.0 SSD RAID0 上 buffered vs direct I/O 最大性能）。
- **依赖**：→ §2（背景）。

## §2 Background（P2）— 目的：铺垫高带宽 SSD 与两种 I/O 模式

- **§2.1 High-Bandwidth SSDs（P2）**
  - **A** NVMe SSD 带宽因多通道/芯片/Die 并行而指数扩展：PCIe3.0 <3GB/s → PCIe5.0 >10GB/s（读写同步增长），PCIe6.0 预计再翻倍。
  - **B** 如何改进软件栈适配更高带宽 SSD 成为关键研究课题（尤其通用 OS 内核）。
  - **C** 存储侧带宽已不再是绝对瓶颈。
- **§2.2 Buffered I/O and Direct I/O（P2）**
  - **A** buffered I/O 用内核页缓存吸收读写、合并数据、处理对齐、预取页，并支持任意 offset/size 而无需关心设备 I/O 大小与对齐约束；direct I/O 绕过页缓存直接传数据（部分定制系统采用）。
  - **B** 内存-SSD 带宽差已收窄至一个数量级内（对比 SATA SSD/HDD 时代 2-3 个数量级）；direct I/O 有严格对齐约束（offset/size/用户缓冲地址）；内存访问延迟仍远低于 SSD；Linux folio 模块（批量页分配）对读友好。
  - **C** buffered I/O 在用户友好与性能上仍有优势、仍是主流——但前提是其写路径被改进。
- **图表**：无。
- **依赖**：← §1；→ §3（性能分析）。

## §3 Write Performance Analysis & Design Goals（P2–4）— 目的：实证三挑战并导出设计目标

- **§3.1 三挑战实证（§2.3.1-2.3.3，P2–3）**
  - **A** C1（Figure 1）：理想条件（无限内存、关闭后台回刷）下 direct I/O 带宽仍为 buffered I/O 的 1.10×-4.46×——内存相对 SSD 的带宽优势不足以抵消页缓存管理成本（页分配/查找/状态维护/LRU）；全缓冲设计把页缓存放在写关键路径。
  - **B** C2（Figure 2）：buffered I/O 写吞吐高度依赖内存供给（70% vs 100% 供给低最多 54.0%）；根因是 XArray 不可扩展自旋锁（`xa_lock`）——每次页状态更新（dirty→writeback→clean）都需获取锁，且树节点 tag 字段维护加剧争用；简单增加 flusher 无效（根因是锁机制阻碍页级并发）。
  - **C** C3（Figure 3）：部分页写延迟是 full-page 的 1.51×-84.37×，额外代价几乎全归于慢速 SSD 读（read-before-write），即使大写也如此——SSD 小访问延迟高、无法受益于内部并行。
- **§3.2 Motivation & Goals（§2.4，P4）**
  - **A** 既有方案两类：优化页缓存（ScaleCache/StreamCache/Uncached buffered I/O——潜力有限，因带宽差收窄，且未解决 C1）；绕过页缓存（BeeGFS 固定阈值/AutoIO 动态切换/OrchFS 用 NVM/SPDK 用户态——需改程序与维护、牺牲适用性与可移植性）。
  - **B** 三设计目标：G1 最小化缓冲用户写（策略性部分缓冲、尽量直发 SSD，根治 C1 并间接缓解 C2）；G2 流畅脏数据回刷（克服 C2、消除写阻塞、快速回收写用内存）；G3 高效部分页写（克服 read-before-write 代价同时保持高效页数据管理，解决 C3）。
  - **C** 定位：不同于"优化或绕过页缓存"，WSBuffer **重新架构 buffered I/O 数据路径**——把大部分缓冲移出写关键路径，且与既有页缓存优化正交可集成。
- **图表**：Figure 1（P2，buffered vs direct I/O）；Figure 2（P3，不同内存供给下写吞吐）；Figure 3（P3，full-page vs partial-page 写）。
- **依赖**：← §2；→ §4（设计）。

## §4 WSBuffer Overview & Scrap Buffer（P4–6）— 目的：给出架构总览与写缓冲结构

- **§4.1 Overview（§3.1，P5）**
  - **A** Figure 4：scrap buffer 接管写缓冲处理、页面缓存专注读；buffer-minimized data access 组合 scrap buffer/页缓存/SSD 并保一致；OTflush 两阶段异步处理 read-before-write（Stage-1 填页、Stage-2 大粒度回刷）；并发页管理分离 scrap-pages 与只读 memory-pages、最小化锁争用。
  - **B** 结果：减少内存中脏页数量与管理开销（G1）、缓解脏页回刷压力（G2）、异步隐藏部分页写代价（C3）。
  - **C** 架构确立。
- **§4.2 Scrap Buffer（§3.2，P5–6）**
  - **A** scrap-page 结构：128B header（4B counter 有效字节、1B number 段数、2B SSD-id、1B tag 回刷状态、158B index entries 各记 offset+size）+ data-zone（默认 256KB=2×128KB，为通道数×SSD 页大小整数倍以最大化内部并行；越大越利于 OTflush/page indexing，越小越灵活）；实际使用中 >95% 情况 index entries <15。
  - **B** 分配策略：每次分配 32 个 scrap-page，header 与 data-zone 分离布局（4KB header area + 8MB data-zone area）——避免 128B header 造成的碎片与跨 scrap-page 访问被拆散。
  - **C** 写入 merge-friendly：按 offset 切分为若干 scrap-page，先直接做部分页写（无 read-before-write），再与地址重叠 data-segment 合并、更新 header，页状态变更（如未满→满）时更新 tag 并通知 OTflush（例：offset=131KB/size=276KB 跨两页并合并）。
- **图表**：Figure 4（P5，WSBuffer 总览：scrap buffer + data access + OTflush 两阶段 + 并发页管理）；Figure 5（P6，scrap buffer 写示例：header/data-zone/data-segment 合并）。
- **依赖**：← §3；→ §5（数据访问）。

## §5 Buffer-Minimized Data Access（P6–7）— 目的：给出跨三层的读写机制与一致性保证

- **A** Algorithm 1：写机制——若请求小于阈值（默认 1MB，因该平台 ≥1MB 写用 SSD 更快）则整写由 scrap buffer 吸收；否则切分为 partial-scrap-page 部分（走 scrap buffer）与 scrap-page 对齐的大块（直接写 SSD）；对齐粒度为 scrap-page data-zone（256KB）而非内存页（4KB），以达成 (1) 抗文件碎片（SSD 最小存储单元为 data-zone 大小，不会再被碎片化）与 (2) OTflush 友好（每个 scrap-page 对应 SSD 上一段连续地址）；随后回收 obsolete 的 memory-pages/scrap-pages（后台执行、不干扰前台写）。
- **B** 读机制——先查 scrap buffer（数据总是最新），剩余部分经页缓存与可能的 SSD 访问（受益于成熟页缓存读优化）；一致性——scrap-pages 持脏数据、memory-pages 始终干净只作读缓存，通过"脏/干净分离"简化并保证一致性。
- **C** Figure 6 数据流：写 = ①scrap-page 部分缓冲 + ②大对齐子写直发 SSD；读 = ①scrap buffer → ②页缓存 → ③SSD（page fault 触发）；关键例证——1MB/2MB/4MB 写分别有 32.4%/82.3%/91.1% 数据直写 SSD。
- **图表**：Figure 6（P7，buffer-minimized data access 数据流：write/read 两图）；Algorithm 1（P6）。
- **依赖**：← §4；→ §6（回刷与并发）。

## §6 OTflush & Concurrent Page Management（P7–9）— 目的：实现流畅回刷与低争用页管理

- **§6.1 OTflush（§3.4，P7–8）**
  - **A** SSD 忙闲感知：每 SSD 维护 Bcount（submit_bio 增、bi_end_io 减，默认 4MB 阈值判忙）——避免把页回刷发给忙 SSD 而阻塞空闲 SSD 的回刷。
  - **B** Stage-1（Queue-1）：取出未满页→若已满则丢弃（前台可能已填满）→若对应 SSD 不忙则执行 SSD 读填页并置入 Queue-2、更新 tag，否则回队尾延后。Stage-2（Queue-2）：取满页→无效则弃→SSD-id=0 时延迟分配并选"最不忙 SSD"→否则若 SSD 不忙则写回并立即回收页，忙则回队尾。
  - **C** 因 scrap-pages 之间无依赖，可通过拆分 Queue-1/2 为多子队列 + 每子队列一线程实现并发回刷（默认仅各一对队列/线程以保证公平对比）；高 SSD 带宽使 scrap-page 存活窗口短、不占过多内存。
- **§6.2 并发页管理（§3.5，P8）**
  - **A** 读用原 XArray（memory-pages 全为干净、只服务读，故无需维护页状态、只需管理页替换；page fault 引起的树更新只阻碍本线程）；写用 SXArray（管理 scrap-pages 的插入/删除，不管理状态以避免多次取锁；删除只把索引项改 NULL 并引入索引项级轻量锁而非 xa_lock，树结构更新延迟到负载轻或文件关闭时机会式执行）。
  - **B** per-scrap-page 细粒度锁：scrap-page 更新与 Stage-1 只需 per-page 锁（不改树结构）；Stage-2 写回需 per-page 锁 + 对应索引项锁（刷后改索引项）——插入仍需 xa_lock 但大粒度 scrap-page 的争用远小于内存页，且与页回刷零争用。
  - **C** 且可受益于既有 XArray 优化（如 ScaleCache 的 ccXArray）进一步提升并发。
- **§6.3 Implementation（§3.6，P9）**
  - **A** Linux 6.8 + XFS，~4500 LoC，作内核文件系统模块编译；scrap buffer 与文件系统交互逻辑类似 page cache，故不破坏文件系统完整性。
  - **B** fsync()：只查相关 scrap-pages（不含 memory-pages）并唤醒专用 fsync 线程回刷——因 OTflush 高效 + SSD 带宽高，多数 scrap-page 已填满甚至刷完，剩余可快速写回，故 fsync 快（同样适用于其他 sync 类操作）。
  - **C** 持久性与崩溃一致性**委托给底层文件系统**（如 journaling）；架构独立于 XFS 特性、可移植到其他文件系统（scrap buffer 与并发页管理可直接应用，data access/OTflush 需按各文件系统数据结构做工程适配）。
- **图表**：Figure 7（P8，并发页管理机制：SXArray + per-page lock + 只读页 XArray）；Algorithm 2（P7，OTflush 两阶段流程）。
- **依赖**：← §5；→ §7（评估）。

## §7 Evaluation, Related Work & Conclusion（P9–13）— 目的：验证、定位与收束

- **§7.1 Evaluation（§4，P9–13）**
  - **A** 平台：2×Xeon Gold 6348（56 CPU）+ 256GB DDR4 + 8×PCIe4.0 Samsung 990 PRO（7GB/s 读、6.9GB/s 写）RAID0；基线 EXT4/F2FS/BTRFS/XFS + ScaleCache-XFS + XFS-AutoIO（hybrid）。
  - **B** 微基准：full-page 写延迟高 1.03×-3.29×（<1MB 走 scrap buffer、≥1MB 全走 SSD）；partial-page 写高 1.70×-82.80×（<1MB 时 2.11×-82.80×，消除 read-before-write）；vs direct I/O/hybrid 高 1.59×-231.28×；多线程 1.21×-3.91×（峰值受 SSD 总带宽 ~55GB/s 与内存拷贝限制）；读与 XFS 几乎相同（保留原读路径）。
  - **C** 宏基准与应用：充足内存 Fileserver 1.23×-2.51×、Webproxy 1.08×-1.65×（读密集时略逊 XFS，因禁用 OTflush 致二次索引）；受限内存 Fileserver 1.23×-4.48×、Webproxy 1.07×-4.37×；Varmail 1.06×-2.84×（>60% 时间在 fsync）；LevelDB+YCSB 1.32×-2.02×；图处理（GridGraph/Pagerank）1.09×-4.37×；Nek5000 1.74×-3.09×。开销：CPU 低 3.2%-28.4%（>80% 数据直发 SSD 受益 DMA）；内存极低（图 0.34%-1.67%、Nek5000 1.67%）；优势独立于 stripe size、随 SSD 数提升。
- **§7.2 Related Work（§5，P13）**
  - **A** 存储 I/O 栈优化（Falcon/AIOS/λ-IO/OPIMQ/Barrier-Enabled IO）；主动利用 SSD 性能（NHC/OrchFS/SPDK/GPU-centric）；SSD 缓存系统（AFCM/P2Cache/分层 FS/CSAL）。
  - **B** 对比：WSBuffer 焦点是"重新架构 buffered I/O 数据路径"，让主流 buffered I/O 直接受益于高 SSD 带宽并保留其全部优势；其洞察也可应用到分层架构系统。
  - **C** 定位清晰。
- **§7.3 Conclusion（§6，P13）**
  - **A** 本文识别并分析现有 buffered I/O 架构无法有效利用高带宽 SSD 的根因。
  - **B** 提出 WSBuffer 重新架构 buffered I/O 数据路径，主动利用 SSD 性能并保留其全部优势。
  - **C** 达成更高性能、更低内存消耗、更低 CPU 利用率。
- **图表**：Figure 8-16（P9-13，延迟/对比/多线程/宏基准/应用/CPU/内存/敏感性）；Table 1-5（P11-13，Filebench 负载特征/图处理特征/CPU 利用率/内存消耗）。
- **依赖**：← §6；→ 结束。

---

## 依赖图（dot）

```dot
digraph WSBuffer_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(三挑战+四技术)"];
  s2 [label="§2 Background\n(高带宽SSD+两种I/O)"];
  s3 [label="§3 实证分析\n(C1/C2/C3 + G1-G3)"];
  s4 [label="§4 Overview\n& Scrap Buffer"];
  s5 [label="§5 Buffer-Minimized\nData Access"];
  s6 [label="§6 OTflush\n& 并发页管理"];
  s7 [label="§7 Evaluation\n& Related & 结论"];

  s1 -> s2 -> s3 -> s4 -> s5 -> s6 -> s7;
  s3 -> s4 [style="dotted", label="挑战→设计目标"];
  s4 -> s5 [style="dotted", label="结构→访问"];
  s6 -> s7 [style="dotted"];
}
```

---

## 图表索引（E0 提取，20 图 + 7 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | 8×PCIe4.0 SSD RAID0 上 buffered vs direct I/O 最大性能 | P2 | `figures/fig-01.png` ✅ |
| Figure 2 | 不同内存供给下文件系统 buffered I/O 写吞吐 | P3 | `figures/fig-02.png` ✅ |
| Figure 3 | full-page vs partial-page 写延迟 | P3 | `figures/fig-03.png` ✅ |
| Figure 4 | WSBuffer 总览（scrap buffer + data access + OTflush + 并发页管理） | P5 | `figures/fig-04.png` ✅ |
| Figure 5 | scrap buffer 写示例（header/data-zone/data-segment 合并） | P6 | `figures/fig-05.png` ✅ |
| Figure 6 | buffer-minimized data access 数据流（write/read） | P7 | `figures/fig-06.png` ✅ |
| Figure 7 | 并发页管理机制（SXArray + per-page lock） | P8 | `figures/fig-07.png` ✅ |
| Figure 8 | 不同写 offset/size 下的平均写延迟（full/partial-page） | P9 | `figures/fig-08.png` ✅ |
| Figure 9 | 与 direct I/O 及 hybrid I/O 对比 | P10 | `figures/fig-09.png` ✅ |
| Figure 10 | 多线程性能（FIO bsrange 4k-4m；Fileserver r/w=1/2） | P10 | `figures/fig-10.png` ✅ |
| Figure 11 | 无限内存下 Filebench 吞吐 | P11 | `figures/fig-11.png` ✅ |
| Figure 12 | 受限内存下 Filebench 吞吐（Fileserver/Webproxy） | P11 | `figures/fig-12.png` ✅ |
| Figure 13 | YCSB + LevelDB 吞吐（RunA/RunF） | P11 | `figures/fig-13.png` ✅ |
| Figure 14 | 图处理每秒文件操作数 | P12 | `figures/fig-14.png` ✅ |
| Figure 15 | Nek5000 负载特征与吞吐 | P12 | `figures/fig-15.png` ✅ |
| Figure 16 | 敏感性研究（stripe size / SSD 数） | P13 | `figures/fig-16.png` ✅ |
| Figure 17-20 | 其他（Page 布局/补充） | P13 | `figures/fig-17~20.png` ✅ |
| Table 1 | Filebench 负载特征（Fileserver/Webproxy/Varmail） | P11 | 文本内联 |
| Table 2 | 图处理负载特征（LiveJournal/Twitter/Friendster） | P12 | 文本内联 |
| Table 3 | 平均 CPU 利用率 | P12 | 文本内联 |
| Table 4 | Figure 8 负载下的内存消耗（各阈值） | P12 | 文本内联 |
| Table 5 | 真实应用下 WSBuffer 写内存消耗 | P13 | 文本内联 |
| Table 6-7 | 其他（附录/补充） | 文本 | 文本内联 |

> 注：E0 提取 20 图（fig-01~fig-20），表格在文本内联（figures.md 列为 Table 1–7）。Algorithm 1-2 为伪代码（文本内联在 full-text.md）。
