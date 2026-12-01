# HLS-L1 — Chipmunk Section Flow Chain Reconstruction

**Paper:** Chipmunk: Investigating Crash-Consistency in Persistent-Memory File Systems（EuroSys 2023）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Hayley LeBlanc, Shankara Pailoor, Om Saran K R E, Isil Dillig, James Bornholt, Vijay Chidambaram（UT Austin / VMware）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P1–2）— 目的：建立 PM FS 测试困境与双贡献

- **A** PM 新存储级内存、商用化，催生大量 PM 文件系统（in-kernel/kernel-bypass/hybrid）；文件系统职责是在掉电/内核 bug 崩溃后保持一致。
- **B** PM 文件系统同步写、绕过页缓存、load/store 直访、无需 fsync——修改的存储栈与增强保证使既有测试工具（CrashMonkey/Hydra 靠块层、只 fsync 后崩溃）不兼容。
- **C** 双贡献：Chipmunk 框架（函数级拦截记录 PM 写 + 新崩溃点策略 + oracle 检查）+ 23 个 bug 的分析与教训。
- **图表**：无。
- **依赖**：→ §2（背景与动机）。

## §2 Background and Motivation（P2–4）— 目的：阐明为什么现有工具不够

- **§2 崩溃一致性 + PM 语义（P3）**
  - **A** 文件系统崩溃一致（掉电/内核 bug 后恢复一致态）；POSIX 要求 rename 即使崩溃也原子；应用（emacs/vim 保存文件用临时文件+rename）依赖此保证。
  - **B** PM：字节可寻址、内存总线、CPU load/store 访问；写经 CPU 缓存层次不立即持久（需 clflush/clflushopt/clwb 或 movnt 非临时存储 + sfence）；未刷写的写称 in-flight write（崩溃可能丢失，多 in-flight 可任意顺序持久）。
  - **C** PM 文件系统同步写多数更新、无 fsync（强保证），ext4-DAX/XFS-DAX 保留弱保证。
- **§2 现有工具不足（P3–4）**
  - **A** 四个原因：块层工具无法记录 PM 写；只在 fsync 后崩溃漏中间状态；PM 工具不扩展（Yat 5 年/PMTest 高开销）；一般 PM 应用工具不查高层崩溃一致性。
  - **B** PM 编程错误工具（缺 flush/fence）覆盖不了逻辑 bug；需高层一致性检查且不要求开发者提供规范。
  - **C** 需新框架。
- **图表**：无。
- **依赖**：← §1；→ §3（Chipmunk）。

## §3 Chipmunk: Interception & Crash States（P4–5）— 目的：解决写拦截与崩溃状态爆炸

- **§3.1-3.2 Overview & Challenges（P4–5）**
  - **A** 记录-重放框架：跑工作负载→记录 PM 写→构造崩溃状态→挂载检查恢复；要求集中式持久化函数（non-temporal memcpy/memset、flush、fence）。
  - **B** 三大挑战：拦截写（黑盒不可行→函数级灰盒 Kprobes/Uprobes）；新崩溃语义（强保证系统在系统调用中间+store fence 后崩溃）；状态爆炸（元数据操作在途写平均 3/最多 10→可穷举；文件数据写合并+cap）。
  - **C** 拦截整个文件系统级写、减少插桩点；用 oracle 检查原子性/同步性。
- **依赖**：← §2；→ §4（架构与测试）。

## §4 Chipmunk: Architecture, Workloads & Implementation（P5–8）— 目的：给出四步流程、双负载生成与实现

- **§3.3 Architecture（P5–6）**
  - **A** 四步（Figure 2）：(1) 跑工作负载并记录 PM 操作（Kprobes/Uprobes 自动插桩集中式持久化函数，虚拟地址转物理地址）；(2) 构造崩溃状态（强保证：每次 store fence 后注入崩溃；in-flight vector 子集重放 → 2^n−1 状态）；(3) 检查（挂载 + oracle 并行重放比对，检查原子性/同步性/未修改文件）；(4) 生成 bug 报告。
  - **B** oracle 缓存各文件版本；崩溃状态可变（记录 undo log 回滚）；可配置写重放 cap。
  - **C** 兼容 CrashMonkey 框架但核心大量重写（9000 行 C++）。
- **§3.4-3.5 Workload Generation & Implementation（P6–8）**
  - **A** ACE（修改 CrashMonkey 的 ACE：seq-1/2/3 系统小负载；强保证系统不插 fsync）+ Syzkaller（灰盒模糊：长复杂随机负载 + 覆盖引导 + bug 去重 triage）。
  - **B** 强保证系统崩溃点在每系统调用间 + 最后一个成功调用中间；弱保证系统（DAX）只在 fsync/sync/fdatasync 后。
  - **C** 实现：~9000 行 C++ 核心 + 5 个 logger（各 ~1000 行 C）+ ~1000 行 Go（Syzkaller）。
- **§3.6 Discussion（P8）**
  - **A** 局限：不能测所有工作负载/所有崩溃状态；假设集中式持久化函数（内联汇编/宏不兼容）；不支持并发工作负载（未来工作）。
  - **B** 但自动化程度使新/in-development PM 文件系统可高效测试；x86 epoch 模型实现、可扩展新持久化模型。
  - **C** 通用性边界清晰。
- **图表**：Figure 1（P4，Chipmunk 架构总览）；Figure 2（P5，Chipmunk 工作流：rename 崩溃状态构造与 bug 报告示例）。
- **依赖**：← §3；→ §5（评估）。

## §5 Testing PM File Systems（P8–10）— 目的：评估框架有效性（方法论 + 结果）

- **§4.1-4.2 Methodology & Setup（P8–9）**
  - **A** 7 个文件系统：NOVA/NOVA-Fortis/PMFS/WineFS/SplitFS（强）+ ext4-DAX/XFS-DAX（弱）；10 个系统调用（creat/mkdir/fallocate/write/link/unlink/remove/rename/truncate/rmdir）。
  - **B** QEMU/KVM VM（1 CPU/8GB，2×128MB 模拟 PM）；ACE 在 EC2 m5d.metal（96 vCPU）；Syzkaller 在 Chameleon baremetal（15 VM/host × 7 host）。
  - **C** 资源规模设定。
- **§4.3-4.4 Evaluation & Results（P9–10）**
  - **A** ACE：seq-1 <1 小时（多数 <15 分钟）、seq-2 7-20 小时、seq-3 16-26 小时（并行）；19 个 bug。
  - **B** Syzkaller：18 小时 × 15 VM = 270 CPU 小时、检查 >4000 万崩溃状态；23 个 bug（其中 4 个 ACE 找不到）；Figure 3 显示 ACE 前 19 个 bug <3 CPU 小时、Syzkaller 20× 慢但多找 4 个。
  - **C** 23 个新 bug（Table 1）：NOVA 8、SplitFS 5、NOVA-Fortis 4、PMFS 2、WineFS 2、共享 2；3 个无法挂载、3 个破坏 rename 原子性；ext4-DAX/XFS-DAX 无 bug（成熟基座）；8 个额外非崩溃一致性 bug。
- **图表**：Figure 3（P9，ACE vs Syzkaller 累计找 bug 时间）。
- **依赖**：← §4；→ §6（bug 分析）。

## §6 Bug Analysis（P10–12）— 目的：提炼 bug 性质与测试教训

- **§5.1.1 观察 1-4（P10–11）**
  - **A** Obs1：19/23 为逻辑 bug（非 PM 编程错误，Table 2）——高层一致性属性而非个体写重排。
  - **B** Obs2：in-place update 优化是 bug 源（6/23，NOVA rename 删除目录项 in-place 但 journal 其他变化致文件丢失；修复常需多 journal 数据，rename 微基准 25% 慢、真实负载 <1%）。
  - **C** Obs3：重建 volatile state（DRAM 中 free list/per-CPU journal）恢复代码易错（9/23，PMFS truncate 重放空指针）；Obs4：韧性机制（NOVA-Fortis 校验和/副本）引入新 bug（4 个，checksum 与数据/元数据更新不原子）。
- **§5.1.2 观察 5-7（P11–12）**
  - **A** Obs5：11/23 需系统调用中间崩溃（强保证系统同步、调用结束已 flush）。
  - **B** Obs6：短工作负载足够（19/23 可用 ACE 找到；Syzkaller 的 4 个也都在短负载上，只是 ACE 的枚举模式漏）。
  - **C** Obs7：多数 buggy 崩溃状态只含少量在途写（10/11 只需重放单个写，1 个需两个）——按子集大小递增枚举、cap=2 足够。
- **§5.2 Lessons Learned（P12–13）**
  - **A** Lesson1：同步崩溃一致性简化用户体验但复杂实现与测试（in-place+一致性机制混合、volatile 重建、新日志协议）。
  - **B** Lesson2：多样测试机制 + 检查器帮助证伪假设（PM 与磁盘 FS 的假设不通用；模糊有效暴露未对齐写/per-CPU 路径）。
  - **C** Lesson3：轻量级测试可扩展（ACE <15 分钟快速迭代 + Syzkaller 长期跑找 corner case）。
- **图表**：Table 1（P10，23 个 bug：文件系统/后果/系统调用/类型）；Table 2（P11，观察与关联 bug）。
- **依赖**：← §5；→ §7（相关工作定位）+ §8（结论）。

## §7 Related Work & §8 Conclusions（P13–14）— 目的：定位与收束

- **§6 Related Work（P13–14）**
  - **A** 传统文件系统测试（CrashMonkey/Hydra 靠块层、不兼容 PM）；PM 文件系统测试（Yat 慢/PMTest 无崩溃 bug/Vinter 并发开发类似但 9 bug vs Chipmunk 23、指令级插桩慢）；PM 应用测试（Pmemcheck/PMTest/XFDetector/PMFuzz/Agamotto/Witcher/PmDebugger——需注解或硬编码 oracle、不查高层逻辑）。
  - **B** 对比：Chipmunk 函数级拦截更快、ACE+Syzkaller 兼容、oracle 通用一致性检查（不要求开发者规范）。
  - **C** 定位：记录-重放 + 高层一致性检查的 PM 文件系统测试工具。
- **§7 Conclusions（P14）**
  - **A** Chipmunk 记录-重放框架测试 PM 文件系统崩溃一致性。
  - **B** 结合 ACE + Syzkaller 发现 23 个唯一 bug（最大 PM FS 崩溃一致性 bug 语料库）。
  - **C** bug 分析提炼 PM 文件系统设计与测试洞察。
- **图表**：无。
- **依赖**：← §5；→ 结束。

---

## 依赖图（dot）

```dot
digraph Chipmunk_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(困境+双贡献)"];
  s2 [label="§2 Background\n(PM语义+工具不足)"];
  s3 [label="§3 Interception\n& Crash States"];
  s4 [label="§4 Architecture\n& Workloads"];
  s5 [label="§5 Evaluation\n(7 FS + 23 bugs)"];
  s6 [label="§6 Bug Analysis\n(观察+教训)"];
  s7 [label="§7 Related Work\n§8 Conclusions"];

  s1 -> s2 -> s3 -> s4 -> s5 -> s6 -> s7;
  s3 -> s4 [style="dotted"];
  s5 -> s6 [style="dotted"];
}
```

---

## 图表索引（E0 提取，2 图 + 2 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | Chipmunk 架构总览 | P4 | `figures/fig-01.png` ✅ |
| Figure 2 | Chipmunk 工作流（rename 崩溃状态 + bug 报告） | P5 | `figures/fig-02.png` ✅ |
| Figure 3 | ACE vs Syzkaller 累计找 bug 时间 | P9 | 文本内联 |
| Table 1 | 23 个 bug（文件系统/后果/系统调用/类型） | P10 | 文本内联 |
| Table 2 | 观察与关联 bug | P11 | 文本内联 |

> 注：E0 提取 2 图（fig-01~fig-02），Figure 3 与 Table 1-2 为文本内联（figures.md 列为 2 图 + 2 表）。
