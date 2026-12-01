# HLS-L1 — WOFS Section Flow Chain Reconstruction

**Paper:** Fast and Synchronous Crash Consistency with Metadata Write-Once File System (WOFS)（OSDI 2025）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Yanqi Pan, Wen Xia, Yifeng Zhang, Xiangyu Zou, Hao Huang（HIT-SZ）; Zhenhua Li（Tsinghua）; Chentao Wu（SJTU）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P2–3）— 目的：建立问题、动机与三贡献

- **A** PM（3D-XPoint/CXL-SSD）可经内存总线 load/store 直接访问、免块层，实现快速同步 I/O（一个 PCOMMIT 即达持久缓冲）；这鼓励 PM 文件系统追求同步崩溃一致性（每操作返回即持久、免 fsync），可简化应用崩溃一致性负担。
- **B** 现有两类方法论（额外写的 JFS、免额外写的 LFS/SSU）都产生大量小随机有序元数据 I/O，动机实验显示其占总 I/O 时间 70% 以上、严重浪费 PM 带宽。
- **C** 洞察：重新设计元数据——把每文件操作的元数据聚合为带校验和的包、一次写出（m_op=J_M|J_C，单排序点）；提出 WOFS（三贡献：分析揭示瓶颈、提出 WOFS 模型、实现 WOLVES 验证）。
- **图表**：Table 1（P3，PM 文件系统崩溃一致性技术对比：JFS/CK/LFS/SSU/WOFS 的 I/O 顺序、MOrd、MIOs、GC）。
- **依赖**：→ §2（背景）；→ §3（观察与动机）。

## §2 Background（P3–4）— 目的：铺垫 PM I/O 栈与同步崩溃一致性方法论

- **§2.1 Fast and Synchronous PM I/O Stack（P3）**
  - **A** PM 特性：性能近 DRAM、持久如存储、字节可寻址（直接访问免块层）、持久缓冲（XPBuffer）保证到达即持久。
  - **B** 快速同步 I/O：每个 I/O 只需一个 PCOMMIT（clwb+sfence，50–300ns）等待到达持久缓冲；对比块设备跨多层传输（数十微秒）。
  - **C** 结论：PM 文件系统有条件追求同步崩溃一致性。
- **§2.2 Synchronous Crash Consistency（P3–4）**
  - **A** 同步崩溃一致性定义：每文件操作返回后即持久、免同步；对比慢盘乐观方法（允许操作丢失换吞吐）。
  - **B** 两类方法论：①额外写（JFS：D→J_M→J_C→M，3 排序点；CK/SplitFS：D→J_M|J_C→M，2 排序点）；②免额外写（LFS/NOVA：D→(GC)→m_e→m_t，复制式 GC；SSU/SquirrelFS：D→m_1→m_2···m_N，三条软更新规则）。
  - **C** Table 1 总结：这些技术都有多个元数据 I/O 与排序点在关键路径上。
- **图表**：Table 1（P3，重复引用）。
- **依赖**：← §1；→ §3（开销分析）。

## §3 Observations and Motivations（P4–6）— 目的：量化元数据开销、揭示根因与机会

- **§3.1 Analyzing I/O Path of PM File Systems（P4）**
  - **A** 分析 PMFS（JFS）、SplitFS（CK）、NOVA（LFS）的 I/O 路径（write/create 各步骤图 1a–1h）；省略 SSU（类似 LFS）。
  - **B** PMFS：事务 J_M→B-tree 分配→inode 更新→持久数据 D→写日志提交 J_C；NOVA：数据 D→inode 日志条目 m_e→日志尾 m_t→DRAM 节点，create 还含日志写+inode+dentry；SplitFS：mmap 加速数据写、EXT4 协助元数据。
  - **C** 三类系统都跨多个元数据对象编排 I/O。
- **§3.2 Analyzing Crash Consistency Overheads（P4–5）**
  - **A** 方法：在 I/O 路径插桩计时，跑六个负载（FIO-SW/RW、Fileserver、Varmail、Webserver、Webproxy，Table 2）。
  - **B** 观察（Figure 2）：PMFS/SplitFS/NOVA 分别在六负载上花 22.9%–76.5%、63.8%–97.4%、11.3%–75.5% 总 I/O 时间于元数据；三类根源：随机元数据 I/O 造成 I/O 放大（PMFS 2.8×）、有序元数据 I/O 限制并发（PMFS 事务写+提交 6.73%–49.2%）、元数据 I/O 数量增（NOVA GC ~38.0%）。
  - **C** 意义：SW 下现有 PM 文件系统仅达 PM 写带宽 <50%，元数据 I/O 成瓶颈。
- **§3.3 Motivation（P5–6）**
  - **A** 直觉解：最小化元数据 I/O 与排序点；但现有尝试都失败——CK 未消多随机无序更新、LFS 未消复制式 GC、SSU 仍受小随机有序 I/O 拖累（~30% 退化）。
  - **B** 洞察：现有技术"跨多个元数据对象编排 I/O"与目标错位 → 重新思考元数据本身：把每操作元数据聚合为 m_op=J_M|J_C，单排序点 D→J_M|J_C。
  - **C** 四个关键问题（如何实用设计 m_op、如何兼容 inode 抽象、如何组织于 PM、如何可靠恢复）引出 §4。
- **图表**：Figure 1（P4，PMFS/NOVA/SplitFS/WOLVES 的 write/create I/O 路径分析，8 子图）；Figure 2（P5，JFS/CK/LFS 每操作延迟分解 vs 六负载）；Table 2（P4，六负载特征）。
- **依赖**：← §2；→ §4（WOFS 模型）。

## §4 Metadata Write-Once File System Model（P5–8）— 目的：给出 WOFS 模型（包设计、PTL、非日志布局、粗粒度持久化）

- **§4.1 Overview and Design Principles（P5–6）**
  - **A** WOFS 概览（Figure 3）：每文件操作对应一个含必要元数据字段的包，可一次写入；包再被解析为文件/目录抽象。
  - **B** 设计原则：生成最小包、解析包提供兼容元数据对象、非日志方式组织包/数据块、粗粒度位图快速恢复。
  - **C** 崩溃一致性：元数据操作仅 J_M|J_C（校验和检测不完整包并丢弃）；数据操作 D→J_M|J_C（未引用数据块视为空闲）。
- **§4.2 WOFSPackage Design（P6–7）**
  - **A** 四类 CRUD 原子包：Create pkg（256B）、Write pkg（64B，extent 索引）、Attr pkg（64B）、Unlink pkg（64B）；包头含 magic/type/时间戳/CRC32；Listing 1：PCOMMIT 一次写。
  - **B** 复合包（rename=link+unlink、symlink=create+write）：包头前向指针链接子包、子包加复合类型；子包可无排序点并发写 P_1|P_2|...|P_N。
  - **C** 恢复验证：P_create 部分写→跟前向指针丢弃；P_unlink 部分写→检测 rename 类型无指向者丢弃。
- **§4.3 Package Translation Layer（P7）**
  - **A** PTL 解析包为 pkg-node（解析数据+包地址），组合成 inode 表（create+attr pkg）、低级文件抽象（W-node 列表/datalist）、低级目录抽象（C-node 列表/dentlist）。
  - **B** inode 管理器分配/释放 inode 号；W-node 含 extent、C-node 含 nameaddr/pkgaddr。
  - **C** 上层 file/dir 抽象（哈希表等）组织 pkg-node 提供兼容语义。
- **§4.4 Non-log Layout and Package Reclamation（P7–8）**
  - **A** 非日志布局（类 malloc 分配）：利用 PM 快速随机 I/O 与免擦除；重用式回收而非复制式 GC。
  - **B** 各类包失效规则：Create pkg 被 unlink 失效、Write pkg 被 truncate/覆盖失效、Attr pkg 被新 attr 失效、Unlink pkg 待其 create pkg 重分配覆盖前不可回收（ordermap 追踪）；复合包待全部原子包失效。
  - **C** 按关键路径因果顺序推理失效、重分配失效空间。
- **§4.5 Fast Recovery with Coarse Persistence（P8）**
  - **A** 恢复需快速定位分散的包；朴素 dump-restore（DR）在崩溃时位图未及时落盘导致全 PM 扫描，DR-OPT 也无法避免扫描已分配数据块。
  - **B** 粗粒度持久化（CP）：粗粒度 pkg-group（4KiB）容纳多包，组地址分配即持久到位图（一位一组）；恢复扫位图定位组、探测合法包、重建 PTL。
  - **C** 位图更新与包 I/O 无需排序（P|m_cp：m_cp 持久则 P 可发现校验、否则不可达丢弃）。
- **图表**：Figure 3（P5-6，WOFS 概览：生成包→一次持久→解析）；Listing 1（P6，包写一次 I/O 方案）；Figure 4（P7，包翻译层：inode 表/低级文件/目录抽象）。
- **依赖**：← §3；→ §5（实现）。

## §5 WOFS Implementation（P8–10）— 目的：给出 WOLVES 实现（架构、操作、恢复、优化）

- **§5.1 Architecture and WOFS Properties（P8–9）**
  - **A** 数据布局：4KiB 块、SB+冗余、位图（4 类原子包各一组，~0.012% 空间）、数据块+包；两二级分配器（tl-allocator）per-CPU 管理连续区、红黑树；pkg-group 用 64 位位图管理。
  - **B** PTL：inode 表全局哈希表+细粒度桶锁、datalist/dentlist per-CPU；高层结构 inode 锁保护，包效果在高层结构原子更新前不可见。
  - **C** 因果排序并发协议：独立包可并行持久、因果相关串行化。
- **§5.2 Handling File System Operations（P9）**
  - **A** 目录抽象：VFS dentry 树 + 128 槽哈希表组织 dentlist；mkdir/create 写 create pkg 一次。
  - **B** 文件抽象：动态数组组织 datalist；非重叠写（movnti 数据+写 write pkg+更新数组）；重叠写（COW：按区间 [c,d] 与 [a,b] 三种情形处理）；append 写（追加到已分配块、8 字节原子保留字段改 size 免重算 CRC）。
  - **C** Table 3：15 种典型操作的四包映射实现。
- **§5.3 Recovery（P9–10）**
  - **A** 原子包恢复：扫 create/unlink/write/attr 位图，按时间戳推理因果序重建 PTL、回收失效 inode/数据。
  - **B** 复合包恢复：前向指针验证（rename 两阶段：create 位图扫描验证 P_c|r 及其指向、unlink 位图扫描回收无指向 P_u|r）。
  - **C** 分配器恢复：标记全部空闲、恢复有效包/数据块的分配。
- **§5.4 Other Optimizations（P10）**
  - **A** 巨大分配（HA）：append 写用 2MiB 大块、小写追加到已有块，减少 PM 缓冲污染。
  - **B** 预读（RA）：按 256B XPLine 步长预取，拷贝与预取重叠。
  - **C** 进一步提升顺序 I/O 吞吐。
- **图表**：Figure 5（P8，WOLVES 架构：VFS 目录树/文件索引 + per-core PTL + SB/位图 + pkg-group）；Table 3（P9，15 种典型操作实现）；Listing/代码段无独立图。
- **依赖**：← §4；→ §6（评估）。

## §6 Evaluation（P10–14）— 目的：回答可靠性、性能、老化、恢复、软更新、一般性六问

- **§6.1 Experimental Setup（P10–11）**
  - **A** 平台：16 核 Xeon Gold 5218、128GiB DRAM、2×256GiB Optane PM、Linux 5.1.0。
  - **B** 对手：PMFS、NOVA、NOVA-RELAX、SplitFS、MadFS、EXT4-DAX、XFS-DAX + 软更新（SoupFS/HUNTER 异步、SquirrelFS 同步）。
  - **C** 方法：每测试至少 5 次取平均（SD<5%）。
- **§6.2 Crash Consistency（P11）**
  - **A** 形式逻辑模型证明 + 三负载（append、create_delete、rename_root_to_sub）指令级 trace（store+clwb+movnti+sfence）重排。
  - **B** 每负载 1000 随机崩溃点，WOLVES 始终恢复到崩溃前最新一致状态。
  - **C** 正确性确认。
- **§6.3 I/O Performance（P11–12）**
  - **A** I/O 模式（Figure 6）：SW/RW 在 <16KiB 时显著受益（包写一次），movnti 缺陷用 vmovntdq（WOLVES-AVX）修复；SW 达 2.20–2.24GiB/s（97.3%–99.1% PM 带宽）、RW 1.65–9.44×；SR/RR 读因 RA 超用户态 SplitFS。
  - **B** 尾延迟（Table 4）：WOLVES 最低（vs NOVA/PMFS）；SplitFS/MadFS 99%+ 后尾延迟暴增（偶发内核元数据访问）。
  - **C** 并发（Figure 7）：1–8 线程领先、≥9 线程受 PM 硬件竞争（>3000ns 延迟采样插值缓解）。
- **§6.4–6.6 Metadata/Macro/Breakdown（P12–13）**
  - **A** FxMark（Figure 8）多数元数据操作最高；Filebench 四负载全面领先（相对 MadFS 14.4×/61.4×/9.14×/35.8×，Table 5）；操作延迟分解（Figure 10）创建/删除最低。
  - **B** I/O 分解（Figure 11）：WOLVES 比 NOVA/SplitFS/PMFS 减延迟 5%–86%、CP 开销 <0.5%、SW 数据时间减 42.2%；元数据 I/O 减 70%–17.3×。
  - **C** 技术分解（Figure 12）：WO 提升 SW/RW 1.01–1.66× 与 72%–1.30×、HA 再提 SW 20.2%、RA 提 SR/RR 22%–27%。
- **§6.7–6.10 Applications/Aging/Recovery/Resource（P13–14）**
  - **A** LevelDB（Figure 13a）写密集负载提升显著；RocksDB（Figure 13b）达 1.20–6.73×。
  - **B** 老化（Figure 14，Agrawal 80%）：SW 1.85–1.95GiB/s、极端碎片仍 1.70–1.82GiB/s。
  - **C** 恢复（Table 6）：FIO-32G 2.61s vs NOVA 24.2s、最坏 ~21.6s（扫 ~10.9% PM）；资源：内存 3.8–5.12MiB PTL、空间 0.0015%–0.7%。
- **§6.11–6.12 Soft Update & MS-SSD（P14）**
  - **A** 软更新对比（Figure 15）：WOLVES 比 ASU 快 21%–52%（偶发 fsync 负载）、SSU 遭受重开销；HUNTER 在 fsync 仿真下降到 762MiB/s。
  - **B** 三星 MS-SSD（Figure 16，io_uring 仿真 PM 接口、DCP4610 后端）：WOLVES 写吞吐仍最高。
  - **C** 一般性确认。
- **图表**：Figure 6（P10，I/O 吞吐 vs I/O 大小/文件大小，8 子图）；Figure 7（P11，并发吞吐）；Figure 8（P11，FxMark）；Figure 9（P12，Filebench）；Figure 10（P12，操作延迟分解）；Figure 11（P13，WOLVES I/O 分解）；Figure 12（P13，技术分解）；Figure 13（P13-14，LevelDB/RocksDB）；Figure 14（P14，老化）；Figure 15（P14，软更新对比）；Figure 16（P14，MS-SSD）；Table 4（P11，尾延迟）；Table 5（P12，Filebench vs MadFS）；Table 6（P13，恢复时间）。
- **依赖**：← §5；→ §7（讨论）、§8（相关工作定位）。

## §7 Discussions and Future Work & §8 Related Work & §9 Conclusion（P14–15）— 目的：讨论边界、定位、收束

- **§7 Discussions and Future Work（P14–15）**
  - **A** 为何旧文件系统分开管理元数据（继承旧智慧、在快速同步 PM I/O 上受限）；WOFS 与 LFS 区别（聚合包 vs 分散元数据、非日志+即时回收 vs 复制式 GC）。
  - **B** 是否消除数据排序（数据校验和 CRC32/xxHash 逆加 40.1%/32.3% 开销、已达 PM 带宽上限故不用）；是否用 checkpoint 加速恢复（干扰前台、元数据占比小、PM 扫描快，<30s）；内存开销可否降（PM-DRAM 混合 PTL，RW 最多 12.5% 退化）；复合包性能（rename 仅两包、开销近单包）。
  - **C** 未来工作：数据校验和、空闲期 PTL checkpoint、碎片整理。
- **§8 Related Work（P15）**
  - **A** 优化排序点（NoFS 回指针、OptFS 数据校验和、BarrierFS 多层协作、HTMFS eADR）；元数据优化（BPFS 影子页 COW、TableFS/BetrFS 写优化索引、超级电容）；数据优化（OdinFS/ArckFS 跨节点条带化）。
  - **B** 对比：HTM 限 eADR、BPFS COW 级联更新可能比 JFS 更贵、ArckFS 仅 ~1400MiB/s。
  - **C** 定位：WOFS 重新设计元数据为包、最小化元数据 I/O 与排序点。
- **§9 Conclusion（P15）**
  - **A** WOFS 为每文件操作生成校验和保护的一次写包（单排序点）。
  - **B** WOLVES 在 Intel PM 与 MS-SSD 上都胜过现有 PM 文件系统、可达 PM 带宽上限。
  - **C** 元数据写一次实现快速同步崩溃一致性。
- **图表**：无独立图。
- **依赖**：← §6；→ 结束。

---

## 依赖图（dot）

```dot
digraph WOFS_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(问题+三贡献)"];
  s2 [label="§2 Background\n(PM I/O栈+方法论)"];
  s3 [label="§3 Observations\n(元数据开销+根因)"];
  s4 [label="§4 WOFS Model\n(包/PTL/非日志/CP)"];
  s5 [label="§5 Implementation\n(WOLVES)"];
  s6 [label="§6 Evaluation\n(可靠/性能/恢复/一般性)"];
  s7 [label="§7 Discussions\n(边界+未来)"];
  s8 [label="§8 Related Work"];
  s9 [label="§9 Conclusion"];

  s1 -> s2 -> s3 -> s4 -> s5 -> s6;
  s4 -> s5;
  s6 -> s7 -> s8 -> s9;
  s3 -> s4 [style="dotted", label="动机→模型"];
  s6 -> s8 [style="dotted"];  // 评估→对比定位
}
```

---

## 图表索引（E0 提取，18 图 + 12 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | 现有 PM 文件系统 write/create I/O 路径分析（PMFS/NOVA/SplitFS/WOLVES，8 子图） | P4 | `figures/fig-01.png` ✅ |
| Figure 2 | JFS/CK/LFS 每操作延迟分解 vs 六负载 | P5 | `figures/fig-02.png` ✅ |
| Figure 3 | WOFS 概览（生成包→一次持久→解析） | P5–6 | `figures/fig-03.png` ✅ |
| Figure 4 | 包翻译层（inode 表/低级文件/目录抽象） | P7 | `figures/fig-04.png` ✅ |
| Figure 5 | WOLVES 文件系统架构（VFS+per-core PTL+SB/位图+pkg-group） | P8 | `figures/fig-05.png` ✅ |
| Figure 6 | I/O 吞吐 vs I/O 大小/文件大小（SW/RW/SR/RR，8 子图） | P10 | `figures/fig-06.png` ✅ |
| Figure 7 | 并发吞吐 vs 线程数（SW/RW/SR/RR） | P11 | `figures/fig-07.png` ✅ |
| Figure 8 | FxMark 元数据操作评价 | P11 | `figures/fig-08.png` ✅ |
| Figure 9 | Filebench 评价（四负载 vs 线程数） | P12 | `figures/fig-09.png` ✅ |
| Figure 10 | Filebench 操作延迟分解 | P12 | `figures/fig-10.png` ✅ |
| Figure 11 | WOLVES I/O 分解（对比 Figure 2） | P13 | `figures/fig-11.png` ✅ |
| Figure 12 | WOLVES 技术分解（WO/HA/RA） | P13 | `figures/fig-12.png` ✅ |
| Figure 13 | LevelDB(YCSB)/RocksDB 真实应用 | P13–14 | `figures/fig-13.png` ✅ |
| Figure 14 | 老化/碎片性能（SW/RW） | P14 | `figures/fig-14.png` ✅ |
| Figure 15 | 与（同步）软更新对比 | P14 | `figures/fig-15.png` ✅ |
| Figure 16 | MS-SSD（内存语义 SSD）性能 | P14 | `figures/fig-16.png` ✅ |
| Table 1 | PM 文件系统崩溃一致性技术对比（P3，正文内） | P3 | 文本 |
| Table 2 | 六负载特征（P4，正文内） | P4 | 文本 |
| Table 3 | 15 种典型文件操作实现（P9，正文内） | P9 | 文本 |
| Table 4 | 尾延迟对比（P11） | P11 | 文本 |
| Table 5 | Filebench vs MadFS（P12） | P12 | 文本 |
| Table 6 | 故障恢复时间（P13） | P13 | 文本 |

> 注：E0 提取 18 图 + 12 表；其中 Table 1/2/3 在正文内联（figures.md 中列为 Table），其余表格（Table 4–6 及未编号表）亦在 `figures.md` 列出。References 未由 E0 提取（0 references），完整参考文献 [1]–[77] 在 `full-text.md` P16–18。
