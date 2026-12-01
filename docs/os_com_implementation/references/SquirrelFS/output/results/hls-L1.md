# HLS-L1 — SquirrelFS Section Flow Chain Reconstruction

**Paper:** SquirrelFS: using the Rust compiler to check file-system crash consistency (OSDI 2024)
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。图表引用为 E0 提取的 PNG。

---

## §1 Introduction（P2–3）— 目的：建立问题与核心洞察

- **A** 崩溃一致性是文件系统最重要的性质之一，但构建/检查都极难（P2）。
- **B** 两种既有路径各有缺陷：运行时测试不完备；全验证证明负担过重（7–13 行/行代码）（P2, P4）。
- **C** 洞察：崩溃一致性本质是顺序约束 → 可用 Rust typestate 在编译期静态检查；并借助 PM 低延迟提出 Synchronous Soft Updates；给出三点贡献清单与开源链接（P3）。
- **图表**：Table 1 三种路径对比（Testing / Verification / This work 在 Complete、Dev effort、Time to check 上的对比）（P2）；Figure 1（P3）。
- **依赖**：→ §2（提供背景与动机）；→ §3（给出设计）。

## §2 Background and Motivation（P3–5）— 目的：铺垫崩溃一致性、既有方法与本工作机会

- **§2.1 Crash Consistency（P3–4）**
  - **A** 崩溃一致的定义：崩溃后元数据一致（文件不误共享数据块、崩溃前文件仍在、数据有效）。
  - **B** 达成机制：journaling / copy-on-write / soft updates（根源都是"正确排序写入"）；确保方式：测试（eXplode/CrashMonkey/Hydra/Chipmunk/Vinter）或验证（FSCQ/VeriBetrKV/BilbyFS）。
  - **C** 结论：测试不完备、验证过贵 → 需要中间地带。
- **§2.2 The opportunity: Rust and PM（P4–5）**
  - **A** Rust typestate 可在编译期静态强制操作顺序（零运行时开销，所有权保证唯一类型）。
  - **B** 软更新纯靠顺序达成一致性 → 可把顺序不变量翻译成类型；PM 低延迟使操作可同步。
  - **C** 机会成立：可用未修改的 Rust 编译器做"廉价"崩溃一致性检查。
- **图表**：Listing 1（P5）typestate 编译报错示例；Figure 1（P3）。
- **依赖**：← §1；→ §3（设计）。

## §3 SquirrelFS（P5–9）— 目的：给出设计（机制 + 类型 + 实现）

- **§3.1 Synchronous Soft Updates（P5–6）**
  - **A** 传统软更新达成一致性但复杂（异步依赖跟踪、循环依赖），且无原子 rename。
  - **B** 借助 PM 低延迟同步化所有操作（消除依赖跟踪与循环依赖）；用 rename 指针 + 崩溃恢复实现原子 rename。
  - **C** SSU：纯顺序、简单、元数据崩溃原子；数据操作当前不原子（可后续叠加 journal/COW）。
- **§3.2 Using Rust to enforce ordering（P6–7）**
  - **A** 需要静态强制顺序。
  - **B** typestate：持久状态（Dirty/InFlight/Clean）+ 操作状态（Free/Init/Committed…）双类型参数，顺序编码进函数签名；flush/fence 保证持久。
  - **C** 编译器捕获乱序调用；所有权系统保证每个对象唯一类型；性能收益（避免冗余持久化操作、可共享 fence）。
- **§3.3 Example: mkdir（P7）**
  - **A** mkdir 的两条 SSU 规则（不指向未初始化资源；link count ≥ 实际链接数）。
  - **B** inode 初始化 → dentry 命名 → 父 inode link count 递增 → commit dentry（依赖关系）。
  - **C** typestate 保证依赖序；Figure 3 展示 mkdir 各对象的状态与依赖。
- **§3.4 Implementation（P7–9）**
  - **A** 简单持久布局（superblock / inode table / page descriptor table / data pages）+ 反向指针页管理。
  - **B** 易失索引与分配器挂载时重建；同步系统调用、fsync no-op。
  - **C** 架构落地（Figure 4）；Alloy 模型（§3.5）检验设计；限制（仅顺序类检查，§3.5）。
- **§3.5 Limitations / §3.6 Relevance beyond PM（P9）**
  - **A** typestate 只检查顺序不变量，弱于全验证。
  - **B** 但提供快速反馈与增量开发；应结合运行时测试与模型检查。
  - **C** 适用范围：任何字节可寻址、低延迟存储（含 CXL 内存）。
- **图表**：Figure 2（P6）原子 rename 步骤；Figure 3（P7）mkdir 依赖；Figure 4（P8）架构；Listing 2（P7）typestate 方法伪代码。
- **依赖**：← §2；→ §4（开发经验）；→ §5（评估）。

## §4 Experience developing SquirrelFS（P9–11）— 目的：分享开发过程中的 bug 与教训

- **A** 用 typestate + Alloy 模型并行指导开发（模型↔Rust 转换反馈闭环）。
- **B** 三类手段发现 bug：typestate（缺 flush/fence、链接计数错误）、Alloy 模型（rename 恢复、. / .. 依赖规则）、测试（易失索引/VFS inode bug、非对齐写偏移）。
- **C** 挑战：集合级性质不可判定（unlink 全页反向指针）、typestate 粒度权衡、Alloy 假阳性（frame conditions）。
- **图表**：无独立图。
- **依赖**：← §3；→ §5（评估合理性）。

## §5 Evaluation（P12–15）— 目的：回答性能/开销/正确性六个问题

- **A** 实验设置（Optane DC PM、Ext4-DAX/NOVA/WineFS 基线）。
- **B** 微基准（系统调用延迟）、宏基准（Filebench）、应用（YCSB/RocksDB、LMDB、git）、挂载时间、资源开销、正确性（Chipmunk/Alloy/xfstests）。
- **C** 结果：写密集/小追加场景相当或更优（fileserver +8%、varmail +13%、YCSB 小插入最优）；挂载时间与内存占用偏高；编译仅 ~10s；Chipmunk 未在 SSU 检查代码中发现顺序类 bug。
- **图表**：Figure 5（P13，a 系统调用延迟 / b Filebench / c YCSB / d LMDB）；Table 2（P14 挂载时间）；Table 3（P14 编译时间与 LOC）。
- **依赖**：← §3/§4；→ §6（相关工作定位）、§7（结论）。

## §6 Related Work（P15）— 目的：定位

- **A** Rust for PM（Corundum）、软更新 PM 文件系统（SoupFS/ArckFS）、Rust 存储系统（Bento、ShardStore）。
- **B** 对比：Corundum 只查底层属性、SoupFS/ArckFS 未用类型系统、Bento 不用类型检查 FS 性质、ShardStore 用 DepSynth 而非类型系统。
- **C** 定位：SquirrelFS 是首个用 Rust 类型系统静态检查高层文件系统崩溃一致性的系统。
- **依赖**：← §1/§2；→ §7。

## §7 Conclusion（P15）— 目的：收束

- **A** 提出用 typestate 静态检查崩溃一致性的新方法论 + SSU 机制 + SquirrelFS 原型。
- **B** 在保证强度与开发成本之间提供新的中间点。
- **C** 性能相当或更优、无需语言修改或验证专家即可构建。

---

## 章节依赖图

```dot
digraph squirrelfs_deps {
    rankdir=TB;
    "Introduction\n(problem + insight)" -> "Background\n(consistency + opportunity)";
    "Background\n(consistency + opportunity)" -> "Related Work\n(positioning)";
    "Background\n(consistency + opportunity)" -> "SSU\n(mechanism)";
    "Background\n(consistency + opportunity)" -> "Rust typestate\n(static checking)";
    "SSU\n(mechanism)" -> "Rust typestate\n(static checking)";
    "SSU\n(mechanism)" -> "mkdir example\n(illustration)";
    "Rust typestate\n(static checking)" -> "mkdir example\n(illustration)";
    "SSU\n(mechanism)" -> "Implementation\n(layout + architecture)";
    "Rust typestate\n(static checking)" -> "Implementation\n(layout + architecture)";
    "Implementation\n(layout + architecture)" -> "Experience\n(bugs + lessons)";
    "Implementation\n(layout + architecture)" -> "Alloy model\n(design validation)";
    "Alloy model\n(design validation)" -> "Experience\n(bugs + lessons)";
    "Experience\n(bugs + lessons)" -> "Evaluation\n(perf + correctness)";
    "Evaluation\n(perf + correctness)" -> "Related Work\n(positioning)";
    "Evaluation\n(perf + correctness)" -> "Conclusion\n(takeaway)";
    "Related Work\n(positioning)" -> "Conclusion\n(takeaway)";
}
```

## 图表引用索引

| 图表 | 内容 | 文件 | 引用位置 |
|---|---|---|---|
| Figure 1 | typestate 表达 inode 持久/初始化状态 | `fig-01.png` | §1, §2.2 |
| Figure 2 | SSU 原子 rename 步骤 | `fig-02.png` | §3.1 |
| Figure 3 | mkdir 的持久更新与依赖 | （未提取到独立 PNG） | §3.3 |
| Figure 4 | SquirrelFS 架构（per-CPU 页池、共享 inode 分配器） | `fig-04.png` | §3.4 |
| Figure 5 | 性能：a 延迟 / b Filebench / c YCSB / d LMDB | `fig-05.png` | §5.2–5.4 |
| Table 1 | 三种路径对比 | — | §1 |
| Table 2 | 挂载/恢复时间 | — | §5.5 |
| Table 3 | 编译时间与 LOC | — | §5.6 |
| Listing 1/2 | typestate 伪代码 | — | §2.2, §3.2 |
