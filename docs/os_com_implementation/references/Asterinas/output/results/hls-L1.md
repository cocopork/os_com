# HLS-L1 — ASTERINAS Section Flow Chain Reconstruction

**Paper:** ASTERINAS: A Linux ABI-Compatible, Rust-Based Framekernel OS with a Small and Sound TCB（ATC 2025）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Yuke Peng, Hongliang Tian, Junyang Zhang, Ruihan Li, Chengjun Chen, Jianfeng Jiang, Jinyi Xian, Xiaolin Wang, Chenren Xu, Diyu Zhou, Yingwei Luo, Shoumeng Yan, Yinqian Zhang（南科大/蚂蚁/北大/中关村实验室）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P2–4）— 目的：建立问题、动机与三贡献

- **A** C 内存安全困境（CrowdStrike 事故、60–70% 漏洞源于内存安全）；Rust 兴起（所有权/借用/生命周期免 GC）、Linux 采纳 RFL、Tock/RedLeaf/Theseus 净室 Rust 内核；但 Rust OS 必须含 unsafe（低层控制无法静态验证）。
- **B** unsafe 易误用（RustSec 数百 bug）；既有 Rust OS 不达标（unsafe crates 占 55%/93%/62%/32%，Table 1）；质疑驱动中 unsafe 的必要性（驱动占成熟 OS 代码库 70%）。
- **C** 洞察：框架内核——语言级特权分离（unsafe 集中到最小特权框架、其余纯 safe Rust）；提出 framekernel/OSTD/ASTERINAS；预告评估（LMbench 1.08、TCB 14.0% vs 43.8-66.1%、KERNMIRI）。
- **图表**：Table 1（P2，各 Rust OS unsafe-utilizing crates 统计）。
- **依赖**：→ §2（背景与动机）。

## §2 Background and Motivation（P4–5）— 目的：铺垫 Rust 安全机制与既有 Rust OS 教训

- **§2.1 The Rusty Way to Safety（P4）**
  - **A** Rust 所有权/借用/生命周期/类型系统提供时间与空间内存安全；unsafe 提供额外表达力（绕过编译检查，责任转移到用户）；UB 概念（数据竞争、悬垂/错位指针、越界、别名违规、改不可变字节）。
  - **B** Miri 是官方 UB 检测工具（事实上的可执行标准），但不适用于 Rust OS（未考虑低层系统编程的内存管理与硬件交互）。
  - **C** 需系统识别与防止 Rust OS 上下文的 UB。
- **§2.2 Rustification of Mainstream OSes（P4）**
  - **A** RFL 让 Linux 官方采纳 Rust（2022 合并、2024 打下基础、三个基本驱动入树）；但 RFL 为遗留 C API 提供安全抽象需大量 unsafe（19K+112K 行、预计数十万行）。
  - **B** 遗留代码库现状与哲学约束 Rust 有效性与 RFL 健全性（mutex guard 忘持有→use-after-free；sleep-in-atomic-context→数据竞争）。
  - **C** 教训：安全抽象于遗留单体内核需大量 unsafe；健全内存安全需净室 OS。
- **§2.3 Clean-Slate Rust OSes（P4–5）**
  - **A** Tock/RedLeaf/Theseus 未充分支持安全驱动开发（驱动依赖 unsafe 管低层资源，Table 2）；Theseus MappedPages 忽略敏感/外部可修改内存、驱动对 MMIO 建 &T 不健全。
  - **B** 语言层 UB 被 Rust 解决，但环境层（栈/堆被破坏）与架构层（DMA 破坏内存、伪造中断）UB 未解。
  - **C** 教训：Rust OS 须为外部可修改内存开发安全抽象；须防护语言层之外的架构/环境层 UB。
- **图表**：Table 2（P5，驱动中的代表性 unsafe Rust 模式）。
- **依赖**：← §1；→ §3（框架内核架构）。

## §3 Framekernel Architecture（P5–6）— 目的：提出框架内核架构与资源敏感/不敏感划分

- **A** 框架内核：整个 OS 单一地址空间（如单体内核）、用 Rust 实现；逻辑分特权 OS 框架（类似微内核、唯一允许 unsafe）与去特权 OS 服务（必须纯 safe Rust，含驱动）；结合单体内核速度与微内核安全。
- **B** 两条关键性质：健全性（框架在所有情形无 UB）与最小性（组件移出框架若阻止功能或损害健全性才留在框架）；TCB 超出框架（含 Rust 工具链、core 库、bootloader、固件、CPU/核心设备）。
- **C** 资源中心视角（Figure 2）：CPU/内存/设备资源分敏感（内核态寄存器、内核代码/栈/堆/页表、核心设备如 APIC/IOMMU——留框架）与不敏感（用户态寄存器/陷阱、用户虚拟内存、外设——移出）。
- **图表**：Figure 1（P3，framekernel 概念：单体内核/微内核/框架内核对比，TCB 与非 TCB）；Figure 2（P6，框架内核构建蓝图：资源敏感/不敏感分类与封装）。
- **依赖**：← §2；→ §4（OSTD）。

## §4 OSTD（P6–9）— 目的：给出特权框架实现（安全抽象、帧管理、不变量、策略注入）

- **§4.1 Expressive APIs（P6–7）**
  - **A** OSTD 提供三类安全抽象：安全用户-内核交互（UserMode/UserContext/VmSpace）、安全内核逻辑（SpinLock/Rcu/Mutex/WaitQueue/CpuLocal/LinkedList/RbTree）、安全内核-外设交互（IrqLine/IoMem/IoPort/DmaCoherent/DmaStream）；Frame/Segment 分配物理页。
  - **B** 图 3 示例系统调用安全处理流程（UserMode 跳用户空间执行直到 trap、解析参数、拷贝用户数据）。
  - **C** 小而有表达力的 API 集支撑三类开发需求。
- **§4.2 Frame Management（P7）**
  - **A** 帧元数据系统（引用计数 + 自定义元数据，存于大静态数组、boot 早期分配）；Frame/Segment 可表示敏感或不敏感内存。
  - **B** **Untyped memory**（UFrame/USegment，AnyUFrameMeta trait）：外部可修改内存不能保证 Rust 引用/类型安全→只允许 POD 读写的读写风格接口。
  - **C** 解决"安全处理 MMIO/DMA 内存"长期障碍。
- **§4.3 Privilege Separation（P7–8）**
  - **A** 需要防止敏感资源被非 TCB 实体（safe 客户端/用户程序/外设）篡改；OstD 强制 7 条不变量（Inv.1-7）：新分配帧来自未用内存、内核态 CPU 状态不可被客户端/外设篡改、敏感内存不可被客户端（栈保护页+编译期栈分析）/用户程序（VmSpace 只接受 UFrame）/外设（IOMMU）篡改、敏感 I/O 内存不可被客户端（IoMem/IoPort 只能实例化于不敏感区）篡改。
  - **B** IOMMU：初始无 DMA 可寻址区，驱动只能对 untyped memory 建 DMA 映射。
  - **C** 语言级特权分离的健全性保证。
- **§4.4 Safe Policy Injection（P8–9）**
  - **A** 动机：Linux 调度器/帧分配器/slab 分配器随版本膨胀（Table 3：17×/6×/6×）——TCB 应含机制非策略。
  - **B** 技术：定义 Scheduler/RunQueue、FrameAlloc、Slab/HeapSlot traits；客户端实现策略注入；安全构造方法（Frame::from_unused 强制 Inv.1）与运行标志（is_running 防双 CPU 调度，Inv.8）；HeapSlot 不超 Slab（Inv.9）、对象大小/对齐检查（Inv.10）。
  - **C** 享受先进实现性能而不膨胀 TCB。
- **图表**：Figure 3（P6，OSTD API 示例：系统调用处理）；Table 3（P8，Linux 组件复杂度增长）；Table 4（P8，任务调度器注入 API）；Table 5（P8，帧分配器注入 API）；Table 6（P9，slab 分配器注入 API）。
- **依赖**：← §3；→ §5（ASTERINAS）。

## §5 ASTERINAS（P9–10）— 目的：给出框架内核 OS 实现与优化

- **A** ASTERINAS 构建于 OSTD，实现 Linux 功能子集：虚拟内存、用户进程、抢占式调度、IPC、页缓存、VFS、套接字，210+ 系统调用；多文件系统（Ext2/exFAT32/OverlayFS/RamFS/ProcFS/SysFS）、套接字类型（TCP/UDP/Unix/Netlink）、设备（VirtioBlock/Network/Vsock/USB）；x86-64（tier-1）与 RISC-V（tier-2）；开发三年、开源 100K+ 行、50+ 贡献者（Figure 4）。
- **B** 小 TCB 方向：ASTERINAS（而非 OSTD）实现多数 OS 基础设施（softirq/tasklet/workqueue 经 OSTD 中断钩子、系统时间/TSC、Linux 风格多调度类调度器（RT+雏形 CFS）、buddy 帧分配器（per-CPU 缓存）、slab 分配器）；优化：DMA 内存池化（persistent mapping，省 IOTLB、提升 IOMMU 命中）。
- **C** 完全 safe Rust 的框架内核落地；优化集中于单核、SMP 为未来工作。
- **图表**：Figure 4（P9，Asterinas 概览：OSTD（TCB）+ ASTERINAS（非 TCB）分层）。
- **依赖**：← §4；→ §6（评估）。

## §6 Evaluation（P10–14）— 目的：验证性能、TCB 与健全性三维度

- **§6.1 Performance（P10–12）**
  - **A** 平台：i7-10700/32GB/SSD/QEMU、Linux 5.15 基线（关 mitigations/hugepages）、SMP=1。
  - **B** LMbench 归一化几何均值 1.08（Table 7：Proc/Mem/IPC/FS/Net 五类，部分优势因 smoltcp 无拥塞控制/无 RCU-walk）；I/O 应用（Figure 5）：Nginx 1.17（4KB 22,912 rps 高 19%，64KB 因 sendfile 中间缓冲拷贝接近）、Redis 1.31（GET 高 40.2%）、SQLite 0.85（Vacuum 最差 72%，pwrite64 4 字节小写）；安全机制开销（Table 8）：FrameAlloc 注入 6.7%、其余 <3%；IOMMU 池化（Figure 6）显著优于动态。
  - **C** 性能与 Linux 相当。
- **§6.2 TCB（P12–13）**
  - **A** 方法：crate 级分类（Rust 工具链可信、含 unsafe 的 crate、TCB crate 依赖都算 TCB）+ Linked Code Size（LCS，LLVM IR 后 LTO 的可执行代码行）。
  - **B** Table 9：ASTERINAS 相对 TCB 14.0% vs RedLeaf 66.1%/Theseus 62.4%/Tock 43.8%；Figure 7：三年代码库增长中非 TCB 快于 TCB（拟合显示 TCB 受控增长）。
  - **C** TCB 最小性确认。
- **§6.3 Safety（P13–14）**
  - **A** KERNMIRI：扩展 Miri（+1200 LoC）支持物理内存/页表，模拟物理内存+基础分页+shims 同步 OS 状态。
  - **B** 覆盖 mm 模块 134 测试 100% unsafe、>90% 行（Table 10），解释执行约 25× 慢；检测并修复两 UB（Figure 9：数据竞争 UB 于 Frame ref_count 并发修改、可变性 UB 于 HEAP_SPACE 引用转不可变指针）。
  - **C** 健全性验证。
- **图表**：Figure 5（P11，Nginx/Redis/SQLite I/O 应用基准）；Figure 6（P12，IOMMU 开销：动态 vs 池化静态映射）；Figure 7（P13，ASTERINAS 代码库增长）；Figure 9（P14，KERNMIRI 检测的 UB 案例）；Table 7（P11，LMbench 微基准）；Table 8（P11，OSTD 安全机制开销）；Table 9（P13，TCB 大小对比）；Table 10（P13，KERNMIRI 在 OSTD 上的覆盖与效率）。
- **依赖**：← §5；→ §7（相关工作定位）、§8（结论）。

## §7 Related Work & §8 Conclusions（P14）— 目的：定位与收束

- **§7 Related Work（P14）**
  - **A** 安全语言 OS（Biscuit/Go、JX/Java、MirageOS/OCaml、Verve/C#、Singularity/Sing#、Rust 系 Theseus/Tock/RustyHermit/Redox/rCore）；内核内特权分离（PerspicuOS 页表写保护、RustyHermit-MPK/CubicleOS/KDPM Intel MPK、LightweightVirtualizedDomains EPT、RedLeaf/Tock/Theseus Rust 安全特性）；调度器注入（ghOSt 用户态调度、Enoki 移回内核）。
  - **B** 对比：ASTERINAS 通过重定义必要 TCB 功能实现内核内特权分离的健全性与最小性；调度器注入 TCB 更小（ghOSt 依赖 C run-queue、Enoki 无法捕获全部语义 bug）且 API 更灵活。
  - **C** 定位：框架内核在安全 Rust OS 谱系中的独特位置。
- **§8 Conclusions（P14）**
  - **A** 通过 Rust 所有权与类型安全，框架内核强制内核内特权分离，达成内存安全小 TCB。
  - **B** 用 OSTD API，ASTERINAS（非 TCB）全 safe Rust 实现，支持 210+ 系统调用；评估显示性能与 Linux 相当。
  - **C** 证明功能齐全的通用 OS 可同时内存安全且高效。
- **图表**：无。
- **依赖**：← §6；→ 结束。

---

## 依赖图（dot）

```dot
digraph Asterinas_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(问题+三贡献)"];
  s2 [label="§2 Background\n(Rust安全+RFL+净室OS)"];
  s3 [label="§3 Framekernel\n(架构+资源划分)"];
  s4 [label="§4 OSTD\n(API/帧/不变量/策略注入)"];
  s5 [label="§5 ASTERINAS\n(实现+优化)"];
  s6 [label="§6 Evaluation\n(性能/TCB/健全性)"];
  s7 [label="§7 Related Work"];
  s8 [label="§8 Conclusions"];

  s1 -> s2 -> s3 -> s4 -> s5 -> s6;
  s6 -> s7 -> s8;
  s2 -> s3 [style="dotted", label="教训→架构"];
  s3 -> s4 [style="dotted"];
}
```

---

## 图表索引（E0 提取，14 图 + 15 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | 单体内核/微内核/框架内核对比（TCB 与非 TCB） | P3 | `figures/fig-01.png` ✅ |
| Figure 2 | 框架内核构建蓝图（资源敏感/不敏感分类与封装） | P6 | `figures/fig-02.png` ✅ |
| Figure 3 | OSTD API 示例：系统调用处理 | P6 | `figures/fig-03.png` ✅ |
| Figure 4 | Asterinas 概览（OSTD TCB + ASTERINAS 非 TCB 分层） | P9 | `figures/fig-04.png` ✅ |
| Figure 5 | Nginx/Redis/SQLite I/O 应用基准 | P11 | `figures/fig-05.png` ✅ |
| Figure 6 | IOMMU 开销（动态 vs 池化静态映射） | P12 | `figures/fig-06.png` ✅ |
| Figure 7 | ASTERINAS 代码库增长（TCB 受控） | P13 | `figures/fig-07.png` ✅ |
| Figure 8 | KERNMIRI 架构（Miri 扩展） | P13 | `figures/fig-08.png` ✅ |
| Figure 9 | KERNMIRI 检测的 UB 案例（数据竞争/可变性） | P14 | `figures/fig-09.png` ✅ |
| Table 1 | 各 Rust OS unsafe-utilizing crates 统计 | P2 | 文本 |
| Table 2 | 驱动中的代表性 unsafe Rust 模式 | P5 | 文本 |
| Table 3 | Linux 组件复杂度增长（调度器/slab/帧分配器） | P8 | 文本 |
| Table 4/5/6 | 任务调度器/帧分配器/slab 分配器注入 API | P8–9 | 文本 |
| Table 7 | LMbench 微基准（Proc/Mem/IPC/FS/Net） | P11 | 文本 |
| Table 8 | OSTD 安全机制开销 | P11 | 文本 |
| Table 9 | TCB 大小对比（RedLeaf/Theseus/Tock/Asterinas） | P13 | 文本 |
| Table 10 | KERNMIRI 在 OSTD 上的覆盖与效率 | P13 | 文本 |

> 注：E0 提取 14 图（fig-01~fig-14），其余图（附录 C 等）在 `figures.md` 列出；表格均在文本内联（figures.md 列为 Table 1–15）。
