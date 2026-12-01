# HLS-L1 — Crash-Consistency Models Section Flow Chain Reconstruction

**Paper:** Specifying and Checking File System Crash-Consistency Models（ASPLOS 2016）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** James Bornholt, Antoine Kaufmann, Jialin Li, Arvind Krishnamurthy, Emina Torlak, Xi Wang（UW）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P1–2）— 目的：用 2009 ext4 事件建立问题与核心类比

- **A** 应用依赖文件系统崩溃恢复，但 POSIX 未定义崩溃结果；2009 "ext4 数据丢失"事件：replace-via-rename 模式（Figure 1a）在崩溃时出现空/部分文件（Figure 1c），因 rename 可跨越 write 乱序落盘（只有 Figure 1b 的边被强制）。
- **B** 归责争论：应用方（文件系统太激进缓冲/重排）vs 文件系统方（POSIX 允许、为性能）；关键挑战是理解崩溃时文件系统的精确行为——POSIX 沉默、文档含糊，乐观/保守假设都代价高昂。
- **C** 洞察：类比内存一致性模型——用 crash-consistency models（litmus tests + axiomatic/operational 规范）精确描述崩溃行为；预告 FERRITE 工具包与三应用（验证/合成/新接口）。
- **图表**：Figure 1（P1，replace-via-rename 模式、强制顺序边、意外崩溃状态）。
- **依赖**：→ §2（背景）。

## §2 Background（P2–3）— 目的：铺垫 POSIX 接口与乱序写机制

- **§2.1 The POSIX File System Interface（P2–3）**
  - **A** POSIX 定义 open/write/read/link/unlink/mkdir 等系统调用；fsync 是崩溃时数据完整性的关键（强制物理写缓冲数据）。
  - **B** 但 POSIX 对除 fsync 外调用的崩溃保证几乎沉默（rename 无崩溃时原子、崩溃时未规定）。
  - **C** 需更精确描述崩溃保证。
- **§2.2 Out-of-order Writes（P3）**
  - **A** I/O 栈多层（VFS→文件系统+页缓存→device mapper→块层→驱动→磁盘缓存，Figure 2），各层缓存/批处理/重排；磁盘控制器也重排。
  - **B** 平时中间态不可见（应用从缓存读最新版，如顺序执行）；崩溃时中间态暴露。
  - **C** 目标：不深入 I/O 栈细节即可精确描述崩溃保证。
- **§2.3 Assumptions（P3）**
  - **A** 假设 POSIX 兼容、默认配置、单盘、单线程应用。
  - **B** 聚焦干净重启（fail-stop crash）后应用应期待什么；不考虑内核 bug/硬件损坏/恶意用户。
  - **C** 界定模型适用范围。
- **图表**：Figure 2（P3，Linux I/O 路径：应用→系统调用→内核→硬件）。
- **依赖**：← §1；→ §3（litmus tests）。

## §3 Litmus Tests（P3–6）— 目的：用可读示例精确刻画崩溃行为并实证文件系统

- **§3.1 Specifying（P3–4）**
  - **A** litmus test 三部分：initial setup（可选，隐含全系统 flush）/ main body（可任意点崩溃，mark 标记外部事件）/ final checking（exists? 谓词）。
  - **B** 例：append+fsync 后文件应含 data；谓词 `marked("done") ∧ content("f")≠"data"` 检查违反。
  - **C** 谓词 holds 当存在（可能崩溃的）执行满足——精确刻画允许/禁止崩溃行为。
- **§3.2-3.4 File/Directory/File-Directory Operations（P4–5）**
  - **A** 文件操作：prefix-append（PA，崩溃后文件须是追加数据的前缀）、ordered-same-file-overwrites、ordered-two-file-overwrites；目录操作类似；文件-目录交互：implied-directory-fsync、atomic-replace-via-rename（ARVR）、atomic-create-via-rename（ACVR）。
  - **B** 这些测试刻画应用常见但可能不成立的假设。
  - **C** 顺序文件系统（不重排）将禁止所有意外行为。
- **§3.5 Characterizing File Systems（P5–6）**
  - **A** 用 FERRITE 在 Linux（ext4/xfs/f2fs/nilfs2/btrfs）与 FreeBSD（ufs2/SU+J）上跑 litmus tests（Figure 3 符号：红=允许意外行为）。
  - **B** 结果：PA 不被 ext4/f2fs/ufs2 保证（data=ordered 文档被误读，观测 4096B 文件含 2500'a'+1596 nulls）；ARVR 不被多数保证（ext4 rename 不等 flush、btrfs 例外）；ACVR 与 ARVR 不同（btrfs 保证 ARVR 不保证 ACVR）。
  - **C** litmus tests 纠正文献中错误/不精确的崩溃模型（GNOME/dpkg 移除 fsync 优化被证明 unsound）。
- **图表**：Figure 3（P5，FERRITE 用 litmus tests 刻画各文件系统）。
- **依赖**：← §2；→ §4（形式规范）。

## §4 Formal Specifications（P6–8）— 目的：给出可自动化推理的完整崩溃契约

- **§4.1 Axiomatic Specifications（P6–8）**
  - **A** 定义：文件系统 σ（meta+data 映射）、事件（update：write/setattr/extend/link/unlink/rename；synchronization：fsync/sync/mark/begin/commit）、trace、valid trace（规范 trace 的排列 + 满足同步/更新语义）、crash trace（前缀、事务平衡）。
  - **B** Crash-consistency model（Definition 4）判定 trace 是否允许；SCC（Definition 5）只允许规范 trace（类比顺序一致性）；弱模型定义（Definition 6）；ext4 模型（Definition 7，四条排序规则：同文件元数据、同文件同块写、同目录更新、写-扩展依赖）。
  - **C** 例：ext4 允许 f/g 交叉覆盖（Example 4），加 fsync(f) 屏障可恢复 SCC 行为；FSCQ 的 begin/commit 事务语义嵌入 canonical trace。
- **§4.2 Operational Specifications（P8）**
  - **A** 非确定状态机 M：状态为 <σ_inCore, σ_onDisk> + 程序计数器；事件更新易失态、非确定持久化到盘或崩溃。
  - **B** SCC 操作模型（Figure 4）：STEPSEQ 每步 FLUSH（inCore=onDisk）+ CRASH；ext4 操作模型（Figure 5）：NONDET 规则任意推进 + PARTIALFLUSH 非确定刷子集。
  - **C** 两类规范互补：axiomatic 简洁适合推理，operational 直接支撑模拟/验证工具。
- **图表**：Figure 4（P8，SCC 操作模型规则）；Figure 5（P8，ext4 操作模型示例规则）。
- **依赖**：← §3（litmus tests 验证规范）；→ §5（FERRITE）。

## §5 Making Specifications Executable（P8–10）— 目的：实现 FERRITE（枚举器 + 模型检查器）

- **§5.1 Executing Tests Against Implementations（P9–10）**
  - **A** 枚举器在 QEMU 上执行 litmus tests，拦截系统调用转发给 guest OS；guest 文件系统对虚拟磁盘发 disk commands（write/flush/trim/mark，Figure 6），记录为 trace。
  - **B** 磁盘模型（Figure 6 规则：只禁止同块写/flush/mark 重排）产生硬件的所有可能重排 + 前缀 → 崩溃磁盘镜像 → loopback 挂载恢复文件状态。
  - **C** 局限：依赖具体实现与 I/O 栈；不能证明"必须有序"（用文档/开发者交叉验证）。
- **§5.2 Executing Tests Against Specifications（P10）**
  - **A** 模型检查器用 Rosette 符号执行 litmus test 对 axiomatic 规范；规范写作"两事件可否重排"的过程（Figure 7：SCC/ext4 的 Rosette 翻译）。
  - **B** 生成规范允许的所有 crash traces、检查 exists? 谓词；Rosette 部分求值使数千字节文件的操作可扩展。
  - **C** SCC 规范禁止所有意外行为、ext4 规范与实现行为一致（所有检查数秒内完成）。
- **图表**：Figure 6（P9，虚拟磁盘支持的 disk commands + 重排规则）；Figure 7（P10，SCC/ext4 的 Rosette 规范）。
- **依赖**：← §4；→ §6（应用）。

## §6 Experience with Specifications（P10–11）— 目的：用模型构建面向应用的工具

- **§6.1 Synthesis（P10）**
  - **A** 应用按 SCC 写程序，合成器在弱模型（如 ext4）下插入最小 fsync 集使程序保留保证。
  - **B** 用 Rosette CEGIS 生成候选程序并验证；ARVR 只需插入单个 fsync(f)（naive 方案需每个调用后 fsync），<30s 验证。
  - **C** 自动化最小屏障合成。
- **§6.2 Verification（P10–11）**
  - **A** Dafny 操作模型（文件=字符串、目录=映射、系统调用=带 pre/post 条件的过程、非确定用 havoc）；证明无界（任意文件大小），FERRITE 有界。
  - **B** 验证 ARVR 无界版本等小程序崩溃安全（仅 6 个注解）；持久日志属性证明（25 注解）。
  - **C** 操作模型支撑形式验证。
- **§6.3 OS Support（P11）**
  - **A** 暴露文件系统特性（如 `FC_ATOMIC_REPLACE_VIA_RENAME` 标志，经 statfs 保留位）；应用显式查询而非猜文件系统 magic number。
  - **B** 端到端 I/O 栈：移植 Arrakis 持久日志 + megaraid 驱动到 Linux（200+4000 LOC，绕过文件系统栈），提供强保证（日志条目按序落盘、崩溃后只见完整条目）。
  - **C** LevelDB append 100K 条目 14.4s→4s；提出面向崩溃保证的编程抽象方向。
- **图表**：无新图。
- **依赖**：← §5；→ §7（相关工作定位）。

## §7 Related Work & Conclusions（P11–12）— 目的：定位与收束

- **§7 Related Work（P11–12）**
  - **A** 存储系统 bug（模型检查 FiSC/eXplode、静态分析）；崩溃安全 bug 实证（Pillai/Zheng）；文件系统形式化验证（Synergy/Commuter/SibylFS/FSCQ/BilbyFs）；文件系统接口扩展（fbarrier/Featherstitch/OptFS/xsyncfs/事务文件系统）；内存一致性模型（litmus tests/axiomatic/operational 三形式）。
  - **B** 对比：FERRITE 聚焦提炼接口崩溃保证（非找实现 bug）；首次崩溃一致性模型形式化（可用自动推理工具）；较内存模型更简单的排序约束（canonical trace 重排）但更丰富的数据结构（文件/目录/崩溃）。
  - **C** 定位：崩溃一致性模型填补"POSIX 欠规范 → 应用猜保证"的鸿沟。
- **§8 Conclusions（P12）**
  - **A** POSIX 欠规范使应用猜测崩溃保证；崩溃一致性模型（litmus tests + 形式规范）有效描述文件系统-应用契约。
  - **B** FERRITE 探索崩溃行为、澄清文献中广泛误解的保证。
  - **C** 模型使能合成/验证工具与改进接口，惠及文件系统开发者与应用编写者。
- **图表**：无。
- **依赖**：← §6；→ 结束。

---

## 依赖图（dot）

```dot
digraph CrashModel_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(ext4事件+类比)"];
  s2 [label="§2 Background\n(POSIX+乱序写)"];
  s3 [label="§3 Litmus Tests\n(示例契约+实证)"];
  s4 [label="§4 Formal Specs\n(axiomatic+operational)"];
  s5 [label="§5 FERRITE\n(枚举器+模型检查器)"];
  s6 [label="§6 Applications\n(合成/验证/OS支持)"];
  s7 [label="§7 Related Work\n§8 Conclusions"];

  s1 -> s2 -> s3 -> s4 -> s5 -> s6 -> s7;
  s3 -> s4 [style="dotted", label="测试验证规范"];
  s4 -> s5 [style="dotted"];
  s5 -> s3 [style="dotted", label="实证回填"];
}
```

---

## 图表索引（E0 提取，6 图 + 0 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | replace-via-rename 模式 + 强制顺序 + 崩溃状态 | P1 | `figures/fig-01.png` ✅ |
| Figure 2 | Linux I/O 路径（应用→硬件） | P3 | `figures/fig-02.png` ✅ |
| Figure 3 | FERRITE 用 litmus tests 刻画文件系统 | P5 | `figures/fig-03.png` ✅ |
| Figure 4 | SCC 操作模型规则 | P8 | `figures/fig-04.png` ✅ |
| Figure 5 | ext4 操作模型示例规则 | P8 | `figures/fig-05.png` ✅ |
| Figure 6 | 虚拟磁盘 disk commands + 重排规则 | P9 | `figures/fig-06.png` ✅ |
| Figure 7 | SCC/ext4 的 Rosette 规范 | P10 | `figures/fig-07.png`（文本内联）|

> 注：E0 提取 6 图（fig-01~fig-06），Figure 7 为 Rosette 代码（文本内联在 full-text.md）。表格 0（无表格）。
