# HLS-L1 — Rio Section Flow Chain Reconstruction

**Paper:** The Rio File Cache: Surviving Operating System Crashes（ASPLOS VII, 1996）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Peter M. Chen, Wee Teck Ng, Subhachandra Chandra, Christopher Aycock, Gurushankar Rajamani, David Lowell（University of Michigan）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`，Rio 无图）/ 依赖。

---

## §1 Introduction（P1–2）— 目的：建立问题、权衡与核心洞察

- **A** 磁盘可靠、内存因断电/OS 崩溃被视为不可靠；内存"不可靠"迫使性能/可靠性权衡——同步穿透写盘（吞吐限磁盘）、异步写（不保证落盘时机）、延迟 30 秒（冒丢失风险，1/3–2/3 新写数据存活超 30 秒）、纯写回（仅限可靠性无关应用）。
- **B** 内存对断电脆弱易修（UPS/非易失内存）；对 OS 崩溃的脆弱更富挑战——系统崩溃时重要数据唯一副本在内存中令人不安。
- **C** 洞察：Rio 目标=主内存性能+磁盘可靠性（写回性能+写直达可靠性）——消除可靠性写 + 崩溃时保护内存 + warm reboot 恢复；预告可靠性（无保护也近写直达）与性能（4–22×/2–14×/1–3×）结果。
- **图表**：无。
- **依赖**：→ §2（设计实现）；→ §3（可靠性评估）。

## §2 Design and Implementation of a Reliable File Cache（P2–4）— 目的：给出三块设计（保护、warm reboot、对 FS 的影响）

- **§2.1 Protection（P2–3）**
  - **A** 内存接口简单（任何内核过程任何 store 都能改任意内存），故易意外破坏；磁盘接口显式复杂故受保护。
  - **B** 用虚拟内存保护（关文件缓存页写权限位、过程写前开启写后关闭）；但 KSEG 物理地址绕过 TLB——①强制所有地址经 TLB（Alpha 21064/x86/Sparc/PowerPC，近零开销）；②代码补丁（无法禁 TLB 绕过时，每条内核 store 前插检查，20–50% 慢）。
  - **C** 用户 mmap 文件不需内核修改；此方案只防内核 panic 崩溃（用户程序仍可破坏其有写权限的文件）。
- **§2.2 Warm Reboot（P3）**
  - **A** 需在重启时读回崩溃前物理内存中的文件缓存并更新文件系统；两个问题：正常运行维护的附加数据、恢复时机。
  - **B** 维护"寄存器（registry）"内存区记录恢复信息（物理地址/文件 id/偏移/大小，每 8KB 页 40 字节、低频低开销）；warm reboot 两步：VM/FS 初始化前把物理内存转储到 swap（保存文件缓存+寄存器，系统健康必成功）+ 恢复元数据到盘（fsck 前完整）；启动后用户态进程用正常 open/write 恢复 UBC。
  - **C** 实现优先"易实现"而非"恢复快"（崩溃罕见）。
- **§2.3 Effects on File System Design（P3）**
  - **A** 可靠文件缓存改变文件系统：①不再需要可靠性驱动写（bwrite/bawrite→bdwrite、sync/fsync 立即返回、避免崩溃前写回）；②元数据更新须像对磁盘般仔细排序（缓冲数据现永久）；③内存高吞吐使关键元数据原子更新可行（影子页+注册表原子切换）。
  - **B** 采用极端延迟写（写盘仅在 UBC/缓冲缓存溢出时）。
  - **C** 可靠性写归零、元数据有序/原子。
- **图表**：无。
- **依赖**：← §1；→ §3（可靠性测试保护机制效果）。

## §3 Reliability：Fault Models & Detecting Corruption（P3–5）— 目的：定义故障注入与检测方法

- **§3.1 Fault Models（P3–4）**
  - **A** 注入 13 类故障（位翻转、内核指令修改、编程错误注入：初始化/指针/分配/复制越界/off-by-one/同步），源自商用 OS 崩溃研究与先前故障注入。
  - **B** 每轮注入 20 故障；多数 15 秒内崩溃、10 分钟未崩溃则丢弃重跑（约一半）；1950 次崩溃、74 种错误信息。
  - **C** 覆盖面广，虽不能模拟全部真实崩溃。
- **§3.2 Detecting Corruption（P4–5）**
  - **A** 直接破坏（非 I/O 过程意外写文件数据，内存更脆弱）vs 间接破坏（事件链致 I/O 过程用错参数）；保护机制只防直接破坏。
  - **B** 两种检测：校验和（检测直接破坏，写前标记 changing）；memTest 合成负载（可复现、记录进度、崩溃后重建比对，检测直接+间接）。
  - **C** 校验和+memTest 互补。
- **图表**：无。
- **依赖**：← §2；→ §3.3（可靠性结果）。

## §3 Reliability：Results（P5–6）— 目的：量化内存 vs 磁盘的可靠性，验证 Rio 目标

- **A** 三系统（写直达磁盘 / Rio 无保护 / Rio 有保护）×13 故障×每类 50 次=每系统 650 崩溃（6 机器-月）。
- **B** 结果：磁盘 7/650 (1.1%)、Rio 无保护 10/650 (1.5%)、Rio 有保护 4/650 (0.6%)；无保护时 MTTF 约 11 年 vs 磁盘 15 年（每两月崩溃一次）；有保护比写直达更可靠（8 次拦截非法写，写直达可能继续运行传播损坏）。
- **C** 结论：即便无保护 warm reboot 已近磁盘可靠；有保护更优——与"崩溃常破坏内存文件"的普遍直觉相反（生产 OS 大量一致性检查及早停机限制损害）。
- **图表**：Table 1（P5，三系统各故障类型可靠性对比）。
- **依赖**：← §3.1/3.2；→ §4（性能）。

## §4 Performance（P6–7）— 目的：量化消除可靠性写带来的性能收益

- **A** 对比七系统（Memory FS、UFS 延迟数据+元数据、AdvFS、UFS、UFS 写直达-on-close、UFS 写直达-on-write、Rio 无保护/有保护）×三负载（cp+rm 40MB、Sdet、Andrew）。
- **B** 结果（Table 2）：Rio 接近内存文件系统性能；比 UFS 写直达-on-write 快 4–22 倍、比标准 UFS 快 2–14 倍、比延迟 30 秒优化系统快 1–3 倍（cp+rm 上仍 3 倍）；保护机制近零开销（cp+rm 24→25 秒）。
- **C** 结论：消除可靠性写实现写回性能 + 写直达可靠性；保护开启无代价且更安全（推荐开启）。
- **图表**：Table 2（P6，各文件系统三负载性能对比）。
- **依赖**：← §3.3；→ §5（架构含义）、§6（相关工作定位）。

## §5 Architectural Support for Reliable File Caches（P7）— 目的：讨论内存可靠化的架构含义

- **A** 内存管理硬件应继续提供"强制所有访问经 TLB"能力（否则需代码补丁）。
- **B** 系统应把内存当"可移除外设"（板级失败可移板、复位/重启不清内存——DEC Alpha 支持、PC 不支持）；存永久数据于内存+磁盘增加硬件故障脆弱性，但软件崩溃是当今主因故非严重限制。
- **C** 架构建议：可靠内存组件。
- **图表**：无。
- **依赖**：← §4；→ §6（相关工作定位）。

## §6 Related Work & §7 Conclusions（P7–8）— 目的：定位与收束

- **§6 Related Work（P7–8）**
  - **A** 对比 Phoenix（周期 checkpoint 非每写可靠、多副本）、Harp（复制日志、warm reboot 受限）、Recovery Box（视为 hint 非唯一副本、校验和）、Sullivan "expose page"（7% 开销 vs Rio 近零）、Banatre 稳定事务内存（专用硬件/复制）、eNVy/Durable Memory（硬件故障防护、互补）。
  - **B** Rio 差异：每写可靠（非 checkpoint）、单一副本、把内存当唯一副本存文件数据。
  - **C** 定位：Rio 是首个把内存当可靠文件存储（每写可靠）的系统。
- **§7 Conclusions（P8）**
  - **A** 可靠文件缓存：主内存能存活 OS 崩溃、像磁盘一样安全永久。
  - **B** 无保护时 warm reboot 已使内存可靠性接近写直达；有保护更高；性能 4–22×/2–14×/1–3×。
  - **C** Rio 提供"如主内存般快速、大、常见、便宜、又如磁盘般可靠稳定"的新存储组件。
- **图表**：无。
- **依赖**：← §4/§5；→ 结束。

---

## 依赖图（dot）

```dot
digraph Rio_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(问题+权衡+洞察)"];
  s2 [label="§2 Design\n(保护/WarmReboot/FS影响)"];
  s3 [label="§3 Reliability\n(故障注入+结果)"];
  s4 [label="§4 Performance\n(消除可靠性写)"];
  s5 [label="§5 Architecture\n(硬件支持)"];
  s6 [label="§6 Related Work\n(定位)"];
  s7 [label="§7 Conclusion"];

  s1 -> s2 -> s3 -> s4;
  s4 -> s5 -> s6 -> s7;
  s3 -> s4 [style="dotted", label="可靠→性能"];
  s5 -> s6 [style="dotted"];
}
```

---

## 图表索引（E0 提取，0 图 + 4 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Table 1 | 磁盘与内存可靠性对比（三系统 × 故障类型） | P5 | 文本 |
| Table 2 | 各文件系统三负载性能对比（cp+rm/Sdet/Andrew） | P6 | 文本 |
| Table 3 | （故障注入分布/其他数据表，见 figures.md） | P3–4 | 文本 |
| Table 4 | （其他数据表，见 figures.md） | P7–8 | 文本 |

> 注：Rio 无图（E0 提示 no figure captions）；4 张表均在文本内联，`figures.md` 中列出。
