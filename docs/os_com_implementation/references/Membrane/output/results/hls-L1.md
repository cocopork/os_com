# HLS-L1 — Membrane Section Flow Chain Reconstruction

**Paper:** Membrane: Operating System Support for Restartable File Systems（ACM TOS 2010）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Swaminathan Sundararaman, Sriram Subramanian, Abhishek Rajimwale, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau, Michael M. Swift（UW–Madison）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P2–3）— 目的：建立问题、动机与三机制

- **A** OS 崩溃是常态（软件 bug/硬件位翻转）；驱动故障容忍有进展（地址空间隔离+微重启），但文件系统含大量 bug 且不是驱动——有状态、状态散布内核各处、盘上状态重启须一致。
- **B** 驱动恢复技术不能直接用；标准 Linux 下 FS 崩溃使应用被杀、FS 不可用（需 fsck）。
- **C** 洞察：轻量有状态恢复——Membrane（日志+检查点+重启）；三机制（通用检查点、页偷取、skip/trust 展开）；复用 FS 已有错误检查转恢复；软边界固有弱点（wild writes）。
- **图表**：无。
- **依赖**：→ §2（背景）；→ §3（设计）。

## §2 Background（P4–6）— 目的：两轴分类既有方法，定位 Membrane

- **A** 按"开销"（lightweight/heavyweight）与"可恢复状态量"（stateless/stateful）两轴分类；文件系统恢复需 stateful 技术。
- **B** 三个代表性系统：Nooks/Shadow（地址空间隔离、高开销 6×、stateless）、SafeDrive（断言自动注入、轻量、stateless）、CuriOS（微内核边界+会话状态独立域、贵、部分 stateful）；Table I 汇总。
- **C** 结论：需 lightweight + transparent + stateful 的故障恢复——这是 Membrane 的贡献点。
- **图表**：Table I（P5，方法分类：Heavyweight/Lightweight × Stateless/Stateful）。
- **依赖**：← §1；→ §3（设计）。

## §3 Design（P6–12）— 目的：给出五目标、故障模型与三块设计

- **§3.1 Goals（P6–7）**
  - **A** 五目标：fault tolerant、lightweight、transparent、generic、maintain file-system consistency。
  - **B** 目标间冲突：更高容错需更重检测；Membrane 明确选择"性能/透明/通用优先于能处理更广故障"。
  - **C** 允许少量文件系统修改。
- **§3.2 Fault Model（P7）**
  - **A** 主要处理 transient + fail-stop 故障；确定性故障（如内存损坏）难在无代码修改下恢复，返回 -EIO 防复发。
  - **B** 非 fail-stop（如 wild write）在无边界下难处理——检测前可能已静默破坏内核。
  - **C** 检测到故障后"FS 任何方面都不被信任"。
- **§3.3 Overview（P7–8）**
  - **A** 检查点划分 epoch（无操作跨多 epoch）；回滚到受信检查点 + 重放检查点后操作。
  - **B** 图 1 示例：检查点→继续写→崩溃→(1)展开当前写并停靠线程 (2)清理对象+恢复检查点 (3)重放当前 epoch (4)解除停靠重发写。
  - **C** 三块：故障检测、故障预期、故障恢复。
- **§3.4 Fault Detection（P9）**
  - **A** 硬件异常（空指针/除零等，经指令指针判断是否在 FS 模块）；软件技术复用 FS 已有断言/panic/BUG + 边界参数检查。
  - **B** 把"崩溃系统"转"触发恢复"；SafeDrive 式可自动加检查。
  - **C** 轻量、覆盖面广。
- **§3.5 Fault Anticipation（P9–11）**
  - **A** 检查点（epoch 边界，一致态）+ 五类日志/栈（op-log/s-log/m-table/l-stack/u-stack）。
  - **B** 通用检查点：对无事务 FS（ext2/VFAT）在 VFS 层把操作组成事务 + COW 标记页；对现代 FS（ext3）复用内建 journaling。
  - **C** 状态跟踪覆盖操作/会话/内存/锁/执行状态。
- **§3.6 Fault Recovery（P11–12）**
  - **A** 七阶段协议：停驻线程→展开在飞线程（u-stack）→提交上一 epoch 脏页→卸载→重挂载→前滚（s-log 恢复会话+op-log 重放）→重启执行。
  - **B** 补偿性（m-table/l-stack/u-stack 撤销已动作）与恢复性（op-log/s-log 恢复状态）结合。
  - **C** 透明重启协议成型。
- **图表**：Figure 1（P8，Membrane 概览：创建/写文件→检查点→崩溃→恢复流程）。
- **依赖**：← §2；→ §4（实现）。

## §4 Implementation：Detection & Anticipation（P12–17）— 目的：给出 Linux 实现的检测与预期部分

- **§4.1 Linux Background（P13）**
  - **A** Linux 2.6.15；VFS 层理想插桩点；统一页缓存与 FS 紧密交织；pdflush 后台写脏页。
  - **B** Membrane 用两后台线程（CPM/RM）+ 大量插桩。
  - **C** 环境铺垫。
- **§4.2 Fault Detection（P13–14）**
  - **A** 硬件检测器（空指针/无效操作/GPF/对齐/除零/段不存在/栈段），检查故障指令指针是否在 FS 模块；软件检测器插桩 BUG()/BUG_ON()/panic()/assert()（Table II 统计各 FS 调用数）。
  - **B** 另加约 100 个 FS/内核边界参数检查（防坏参数传播）。
  - **C** 检测即触发恢复协议。
- **§4.3 Fault Anticipation（P14–17）**
  - **A** 页偷取（op-log 低成本）：脏页在检查点前留内存→重放时偷页写盘、只记引用、同块只重放最后写。
  - **B** 其他跟踪：s-log（会话/文件位置）、m-table（GFP_RESTARTABLE）、l-stack（全局锁）、u-stack（寄存器状态）；COW 检查点（内核页 COW、按检查点号关联、pdflush 闲时刷上一 epoch 脏页）；策略：5 秒 + 40MB + 应用强制落盘。
  - **C** 预期开销最小化。
- **图表**：Table II（P13，各文件系统 assert/BUG/panic 调用数）；Figure 2（P15，页偷取：有/无页偷取的 op-log 大小）；Figure 3（P17，COW 检查点：写 A→COW 标记→写 B 触发 COW 新页→刷上一 epoch）。
- **依赖**：← §3；→ §4.4（恢复）。

## §4 Implementation：Recovery（P18–21）— 目的：给出恢复协议实现（控制流捕获、skip/trust 展开、正确性）

- **§4.4 Fault Recovery（P18–21）**
  - **A** 控制流捕获（FS 代码页标不可执行、下一次执行即陷入停住其他线程）。
  - **B** skip/trust 展开协议（图 4）：跳过 FS 代码、信任内核处理错误返回——错误码放栈、模拟失败例程返回内核、内核清理后返回 FS 时再捕获展开；Linux 内核 12 处未检查返回值补代码。
  - **C** 正确性：丢弃损坏内存态（fail-stop 保证盘上数据未坏）、回滚检查点、重放 op-log（页偷取消除写重放非确定性）、任序执行在飞操作。
- **图表**：Figure 4（P19，skip/trust 展开协议调用路径示例）。
- **依赖**：← §4.1-4.3；→ §5（讨论）、§6（评估）。

## §5 Discussion（P20–21）— 目的：讨论软边界局限与副作用

- **A** 主要缺点：无地址空间边界下 FS 故障可能破坏内核其他组件（数据/代码/盘上数据），Membrane 无法恢复——需最小化故障到检测延迟。
- **B** 假设内核代码即使 FS 返回错误也正确（约 20 处需补）；重启可能对应用可见（inode 号重放时可能不同，应用需 sync）。
- **C** 副作用：鼓励快速打补丁（把损坏转 fail-stop）与放更多完整性检查。
- **图表**：无。
- **依赖**：← §4；→ §6（评估）。

## §6 Evaluation & §7 Conclusions（P21–27）— 目的：验证透明性/性能/一般性并收束

- **§6.1 Transparency（P21–24）**
  - **A** 对 ext2/VFAT/ext3 各注入 47 故障（虚拟内存/磁盘/内核正确性三类），比较 vanilla/+boundary/+Membrane。
  - **B** vanilla 91% oops、应用总被杀、1/3 FS 不可用需 fsck；+boundary 应用仍被杀、FS 不一致；+Membrane 故障处理、应用无感、FS 一致可用。
  - **C** 透明性确认。
- **§6.2 Performance（P24–26）**
  - **A** 微基准（seq/rand read/write、create/delete）与宏基准（Sort/OpenSSH/PostMark）开销 0%–2%。
  - **B** 恢复时间次线性、几毫秒（Table VIII：脏页 10→40MB 12.9→16.1ms、会话 200→800 12→22ms、日志 1K→100K 15.3→25.2ms）；崩溃后约 10ms 重启（Figure 5），后续读稍慢（间接块重读）。
  - **C** 低开销 + 快速恢复。
- **§6.3 Generality（P26–27）**
  - **A** ext2/VFAT（无崩溃一致性机制、盘布局不同）与 ext3（有 journaling）都只需最小改动（FS 4–5 行 + JBD 4 行）；无删改现有代码。
  - **B** 内核改动：无检查点版 3468 新增/41 修改、带检查点版 5369/89（多为补错误检查）。
  - **C** 通用性确认。
- **§7 Conclusions（P27）**
  - **A** FS 会失败；Membrane 把失败从"停机事件"转为"小性能问题"。
  - **B** 好处：开发者更快发布 FS、客户放心装新 FS、鼓励加固代码。
  - **C** 拥抱软件不完美：罕见难复现的 bug 被可容忍系统自动"修复"。
- **图表**：Table III/IV/V（P22-24，ext2/VFAT/ext3 故障注入研究）；Table VI/VII（P25，微/宏基准）；Table VIII（P26，恢复时间）；Table IX（P27，实现复杂度）；Figure 5（P26，崩溃后恢复开销：random-read 微基准）。
- **依赖**：← §4/§5；→ 结束。

---

## 依赖图（dot）

```dot
digraph Membrane_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(问题+动机+三机制)"];
  s2 [label="§2 Background\n(两轴分类)"];
  s3 [label="§3 Design\n(检测/预期/恢复)"];
  s4 [label="§4 Implementation\n(CPM/RM+三技术)"];
  s5 [label="§5 Discussion\n(软边界+激励)"];
  s6 [label="§6 Evaluation\n(透明/性能/通用)"];
  s7 [label="§7 Conclusions"];

  s1 -> s2 -> s3 -> s4;
  s4 -> s5 -> s6 -> s7;
  s3 -> s4 [style="dotted"];
  s6 -> s7 [style="dotted"];
}
```

---

## 图表索引（E0 提取，7 图 + 1 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | Membrane 概览（检查点+崩溃+恢复流程） | P8 | `figures/fig-01.png` ✅ |
| Figure 2 | 页偷取（op-log 大小对比） | P15 | `figures/fig-02.png` ✅ |
| Figure 3 | COW 检查点（epoch 划分） | P17 | `figures/fig-03.png` ✅ |
| Figure 4 | Skip/Trust 展开协议调用路径 | P19 | `figures/fig-04.png` ✅ |
| Figure 5 | 崩溃后恢复开销（random-read 微基准） | P26 | `figures/fig-05.png` ✅ |
| Figure 6 | （其余图，见 figures.md） | — | `figures/fig-06.png` ✅ |
| Figure 7 | （其余图，见 figures.md） | — | `figures/fig-07.png` ✅ |
| Table I | 方法分类（Heavyweight/Lightweight × Stateless/Stateful） | P5 | 文本 |
| Table II | 各文件系统 assert/BUG/panic 调用数 | P13 | 文本 |
| Table III/IV/V | ext2/VFAT/ext3 故障注入研究 | P22–24 | 文本 |
| Table VI/VII | 微/宏基准 | P25 | 文本 |
| Table VIII | 恢复时间（脏页/会话/日志） | P26 | 文本 |
| Table IX | 实现复杂度（内核改动） | P27 | 文本 |

> 注：E0 提取 7 图（fig-01~fig-07）；表格均在文本内联。
