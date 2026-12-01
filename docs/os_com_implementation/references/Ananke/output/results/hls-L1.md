# HLS-L1 — Ananke Section Flow Chain Reconstruction

**Paper:** Fast, Transparent Filesystem Microkernel Recovery with Ananke（FAST 2025）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Jing Liu（MSR/UW–Madison）; Yifan Dai, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau（UW–Madison）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P2–3）— 目的：建立问题、动机与机制

- **A** 微内核广泛部署、部分微内核（网络/存储栈）数据中心趋势；但服务器软件/硬件会失败——单体内核 FS 崩溃=s-crash（拖垮全系统）、微内核服务器失败=p-crash（可限于进程）。
- **B** 理想是 p-crash 后快速重启继续服务；但 FS 状态（缓冲未持久更新+打开 fd）须精确恢复，"状态缺口"是核心挑战。
- **C** 洞察：p-log 记录状态缺口来源 + OS 协调恢复；机制（AIM、推测性重启、轻量校验和）；预告结果（无损、≤400ms、<2% 开销）。
- **图表**：无。
- **依赖**：→ §2（背景与扩展动机）。

## §2 Background and Extended Motivation（P3–5）— 目的：给出崩溃模型、状态缺口、替代方案与挑战

- **§2.1 Monolithic FS Failure ⇒ Full-system Crash（P3）**
  - **A** 单体内核 FS 崩溃=s-crash（与断电/硬件复位同模型），恢复只保证盘上一致（s-log/journaling），不保证不丢数据，且可能慢（fsck 全盘扫描、现代方法与日志大小成正比）。
  - **B** FS 缓冲更新于内存，崩溃时丢失近期更新；应用全部崩溃。
  - **C** s-crash 恢复对"内存语义状态"无能为力。
- **§2.2 Microkernel FS Failure ⇒ Process Crash（P3）**
  - **A** 微内核 FS 崩溃=p-crash（系统其余部分继续）；更好故障隔离。
  - **B** 状态缺口：应用感知状态（缓冲于崩溃服务器内存）与盘上状态之差，涵盖盘上数据结构与 fd。
  - **C** s-crash 恢复不足——只保证盘上一致、不解决状态缺口。
- **§2.3 Separate P-crash Recovery from S-crash Recovery（P3–4）**
  - **A** 主张独立 p-crash 恢复：应用继续运行、正确性更优；FS 故障频繁而断电罕见。
  - **B** 三好处：应用不丢进度（无需重启/人工恢复）、避免把 p-crash 升级为全局故障（failover 复杂有风险）、微内核重启便宜快（fork/tmpfs 等 OS 服务）。
  - **C** 现状：uFS 自动重启重连后应用（LevelDB）仍终止需人工（Figure 1 第一列）。
- **§2.4 Alternatives for P-Crash Recovery（P4）**
  - **A** 三种替代：①转成 s-crash（拖垮系统/相关应用）；②客户端侧恢复（需应用跟踪状态缺口+分布式协调难）；③消除状态缺口（强制每次更新落盘=uFS-Sync，写负载慢 5×/3×）。
  - **B** uFS-Sync 透明但常见路径性能不可接受（Figure 1 第二列）。
  - **C** Ananke 达全部潜力（Figure 1 第三列：透明+高性能）。
- **§2.5 Challenges in Principled P-Crash Recovery（P5）**
  - **A** 五个挑战：C1 恢复状态缺口、C2 低常见路径影响、C3 处理内存损坏、C4 稳健重启、C5 及时检测。
  - **B** 对比既有系统（Membrane/Rio/Otherworld/TxIPC，Table 1）：多数 C1/C2 行但 C3/C4/C5 弱（复用地址空间、内存损坏脆弱）。
  - **C** 需新方法（Ananke）。
- **图表**：Figure 1（P4，uFS/uFS-Sync/Ananke 下 LevelDB 三负载恢复与吞吐）；Table 1（P5，与相关系统定性对比）。
- **依赖**：← §1；→ §3（设计）。

## §3 Ananke Design（P5–9）— 目的：给出目标、原则与核心机制（p-log、AIM）

- **§3.1 Goals for P-Crash Recovery（P5）**
  - **A** 五目标：透明 p-crash 恢复（无损）、快速常见路径、现实故障模型（含内存损坏）、快速恢复、少 FS 代码修改。
  - **B** 优先：不强制刷盘、限制内存信任、干净重启、快速失败。
  - **C** 设计原则确立。
- **§3.2 Base Architecture（P5）**
  - **A** Ananke 基于 uFS（POSIX 兼容、多线程用户态 FS、SPDK 直连存储、线程每核 worker）。
  - **B** 应用经共享内存消息环（App-Worker MsgRing）连接；uFS 有页缓存/dentry 缓存/inode 表/位图、用 s-log journaling。
  - **C** 基础架构。
- **§3.3 Design Principles and Overview（P5–6）**
  - **A** 五原则：No force flush（C1/C2）、Limited trust in memory（C3）、Clean restart（C4）、Fail fast（C5）。
  - **B** 运行流程：正常时主进程服务+每请求记 p-log（复制+校验和）；错误时 OS 接管→救援 p-log 引用的数据页→新进程共享 p-log 与消息环→丢弃失败进程；新进程 s-log 恢复+AIM 变换 p-log→重连→恢复完成。
  - **C** 恢复架构成型。
- **§3.4 P-Crash Recovery Mechanisms（P6–7）**
  - **A** 核心 p-log（记录状态缺口来源）+ AIM；挑战：更新部分/非顺序持久、fd 受后续操作影响、朴素重放问题。
  - **B** 内核协调推测性重启（预先创建被动进程并行初始化设备访问）；轻量检测（内存语义结构校验和）。
  - **C** 机制概述。
- **§3.5 P-Crash Log（p-log）（P7）**
  - **A** p-log 是循环缓冲、每核私有、复制、无指针（抗损坏）；条目=操作+描述符（pid、pages[] 逻辑指针、op_crc、时间戳、ipc_idx、self_crc）。
  - **B** 描述符含 targets（fd+最多 4 个 inode）与 targets_status 位图（每位表示该目标变化是否属状态缺口）；操作完成记日志、fsync/close/后台刷清位。
  - **C** 状态缺口精确跟踪。
- **§3.6 AIM（Act-Ignore-Modify）Algorithm（P7–9）**
  - **A** 直觉：API 按改变 fd/inode/path↔inode 抽象分类；操作可退化（creat→open、write→lseek）以保留剩余效果。
  - **B** 算法：Ignore（所有 fd 关+所有 inode 已持久）、Act（三条件：fd 仍开/对应 inode 未同步、引用的 inode 均未同步、依赖的 path↔inode 未持久化）、Modify（否则修改形式重放）。
  - **C** p-log 变换成可重放集；物理依赖（耦合 imap）自动处理；并发（每核日志+时间戳线性化）；重放用新内部 API（create/mkdir 可指定 inode 号、open 可指定 fd、CreatReuseDInode）；GC 基于 Ignore。
- **图表**：Figure 2（P6，Ananke p-crash 恢复示意：语义状态 vs 盘上状态=状态缺口）；Figure 3（P7，p-log 设计：条目结构与 open/write/fsync/close 序列）；Figure 4（P8，P-Log 与 AIM 直觉：API 抽象分类）；Figure 5（P8-9，示例系统调用序列与 AIM 输出）。
- **依赖**：← §2；→ §4（实现）。

## §4 Implementation（P9–10）— 目的：给出 uFS 上的实现（控制流、恰好一次、复制、校验和、推测重启）

- **A** Ananke 基于 uFS 开源仓库加约 4K LoC；每操作经共享消息环（IPC）进入，命令留环直到完成、客户端轮询完成位。
- **B** p-log 每核私有；操作完成记日志、stat 等不记；恰好一次语义（先写 p-log→更新条目含 ipc_idx→设状态位→清 ipc_idx 并更新 self_crc，编译器屏障防重排）；p-log 复制（先主后次、更新时先校验主 CRC 失败用副本）；每核元数据结构加 CRC（inode 嵌入、bitmap/dentry 1 字节/32 字节）。
- **C** 内核协调推测性重启（信号处理器救援 p-log 数据页、sigaltstack、ROBUST mutex）；假设（日志代码正确、栈完好、数据页可存 tmpfs、数据页损坏由应用处理、不处理共享消息环损坏）。
- **图表**：无独立图（引用 Figure 2/3）。
- **依赖**：← §3；→ §5（评估）。

## §5 Evaluation：Transparency & Corruption（P10–12）— 目的：验证透明恢复与内存损坏处理

- **§5.1 Methodology and Comparison Systems（P10–11）**
  - **A** 平台：128GB RAM、AMD 2.80GHz、NVMe SSD（PM173X，~70us）；GC 阈值 4MB。
  - **B** 对比 uFS、uFS-Sync、Membrane 式重放；fail-stop p-crash（null 指针 SIGSEGV）+ 内存损坏注入。
  - **C** 方法论。
- **§5.2 Transparent Recovery vs. Performance（P11）**
  - **A** LevelDB 三负载（Load/YCSB-A/YCSB-C）单 p-crash：uFS 崩溃后 LevelDB 终止需人工、uFS-Sync 透明但写负载 5×/3× 慢、Ananke 透明且吞吐与崩溃前一致。
  - **B** 观察：Load 周期性吞吐下降因 LevelDB compaction；写密集负载恢复后吞吐不降（复用脏页）、读密集 YCSB-C 短暂降（清页重取回温）。
  - **C** 透明+高性能达成。
- **§5.3 Transparent Recovery: Recovering the State Gap（P11–12）**
  - **A** 30,000+ 故障注入（真实应用 sort/cp/unzip/SQLite/LevelDB 每系统调用后/中 + 随机 p-crash 多应用并发）。
  - **B** uFS 下大量 F OK/F BAD/S BAD（应用被杀/错误码/坏数据），SQLite/LevelDB 虽不返回"成功但数据坏"但常提前退出报错；Ananke 下五应用全 S OK、数据与无故障一致（Figure 7）。
  - **C** 无损透明恢复确认。
- **§5.4 Transparent Recovery: Memory Corruption（P12）**
  - **A** 注入四内存区（栈/堆/FS 元数据 DMA/p-log）损坏，18,100 实验；3,373 例显性错误。
  - **B** 全部成功重启、元数据正确（Table 2）；栈/堆各 4/5 例数据未恢复（信号处理器依赖栈/堆，计划 eBPF）。
  - **C** 内存损坏处理优于复用地址空间方案。
- **图表**：Figure 6（P11，五应用使用的系统调用）；Figure 7（P11，应用透明恢复：uFS vs Ananke）；Table 2（P12，内存损坏恢复）。
- **依赖**：← §4；→ §5.5/5.6（开销与恢复时间）。

## §5 Evaluation：Overheads & Recovery（P12–13）— 目的：验证常见路径开销与恢复时间

- **§5.5 Common-Case Overheads（P12–13）**
  - **A** 性能：uFS-Sync 高达 6×、Membrane 式重放 copy 慢 3.4×；Ananke 无保护 <4%（写密集）/<2%（其余）、全保护 <7%（Figure 8）。
  - **B** 内存：p-log 4MB 阈值 GC（Figure 9a）、GC 阈值权衡（9b，GC-NoSync vs GC-Sync）、CRC ≤0.02%（9c）。
  - **C** 低开销确认。
- **§5.6 Recovery Performance（P13）**
  - **A** CpDir/LevelDB-Load 每 500 系统调用注入 p-crash；所有方法 <400ms（推测性重启重叠 2.9s 设备连接）。
  - **B** uFS 恢复时间相对恒定；uFS-Sync 随运行增长（全持久到 s-log）；Ananke 与 p-log 中操作数成正比、受 p-log 最大尺寸约束。
  - **C** 快速恢复确认。
- **图表**：Figure 8（P12，性能开销：uFS-Sync/Membrane/Ananke 变体）；Figure 9（P13，p-log 内存使用/阈值权衡/CRC 内存开销）；Figure 10（P13，uFS/uFS-Sync/Ananke 重启时间）。
- **依赖**：← §5.1-5.4；→ §6（相关工作定位）、§7（结论）。

## §6 Related Work & §7 Conclusion（P14）— 目的：定位与收束

- **§6 Related Work（P14）**
  - **A** 硬件/软件故障现实（DRAM/SRAM/CPU 静默损坏、FS bug 40% 数据损坏）；故障容忍系统（Recon/WAFL 快速失败、Membrane/Rio/Otherworld/Nova-Fortis 内核恢复、CuriOS/OSIRIS/TxIPC 微内核恢复、Rust 微内核 Redleaf/Theseus）。
  - **B** 对比：Membrane 需常见路径额外 flush+内存损坏脆弱；Rio 无法处理缓存语义状态损坏；Otherworld 复用地址空间有损坏风险；CuriOS 内存权限/进程隔离开销大；OSIRIS/TxIPC 只能回滚在飞请求。
  - **C** 定位：Ananke 只信任 p-log、干净新进程、处理内存损坏。
- **§7 Conclusion（P14）**
  - **A** Ananke 处理广泛故障、在运行应用下透明恢复。
  - **B** 常见路径高性能——故障容忍不需过度成本。
  - **C** 收束。
- **图表**：无。
- **依赖**：← §5；→ 结束。

---

## 依赖图（dot）

```dot
digraph Ananke_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(问题+动机)"];
  s2 [label="§2 Background\n(崩溃模型+状态缺口+挑战)"];
  s3 [label="§3 Design\n(p-log+AIM+推测重启)"];
  s4 [label="§4 Implementation\n(uFS+4K LoC)"];
  s5 [label="§5 Evaluation\n(透明/开销/恢复时间)"];
  s6 [label="§6 Related Work\n(定位)"];
  s7 [label="§7 Conclusion"];

  s1 -> s2 -> s3 -> s4 -> s5;
  s5 -> s6 -> s7;
  s2 -> s3 [style="dotted", label="挑战→设计"];
  s3 -> s4 [style="dotted"];
}
```

---

## 图表索引（E0 提取，10 图 + 3 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | uFS/uFS-Sync/Ananke 下 LevelDB 三负载恢复与吞吐 | P4 | `figures/fig-01.png` ✅ |
| Figure 2 | Ananke p-crash 恢复示意（状态缺口） | P6 | `figures/fig-02.png` ✅ |
| Figure 3 | p-log 设计（条目结构与操作序列） | P7 | `figures/fig-03.png` ✅ |
| Figure 4 | P-Log 与 AIM 直觉（API 抽象分类） | P8 | `figures/fig-04.png` ✅ |
| Figure 5 | 示例系统调用序列与 AIM 输出 | P8–9 | `figures/fig-05.png` ✅ |
| Figure 6 | 五应用使用的系统调用 | P11 | `figures/fig-06.png` ✅ |
| Figure 7 | 应用透明恢复（uFS vs Ananke） | P11 | `figures/fig-07.png` ✅ |
| Figure 8 | 性能开销（uFS-Sync/Membrane/Ananke 变体） | P12 | `figures/fig-08.png` ✅ |
| Figure 9 | p-log 内存使用/阈值权衡/CRC 内存开销 | P13 | `figures/fig-09.png` ✅ |
| Figure 10 | uFS/uFS-Sync/Ananke 重启时间 | P13 | `figures/fig-10.png` ✅ |
| Table 1 | 与相关系统定性对比（C1–C5 挑战） | P5 | 文本 |
| Table 2 | Ananke 内存损坏恢复 | P12 | 文本 |
| Table 3 | （其他表，见 figures.md） | — | 文本 |

> 注：E0 提取 10 图；Table 1/2 在文本内联。
