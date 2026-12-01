# HLS-L1 — NVLog Section Flow Chain Reconstruction

**Paper:** Boosting File Systems Elegantly: A Transparent NVM Write-ahead Log for Disk File Systems (FAST 2025)
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P2–3）— 目的：建立问题、动机与贡献

- **A** NVM 具有持久与字节可寻址特性，是新的存储层级；但 DRAM+NVM+磁盘的异构系统带来挑战；现有三类路径各有缺陷（容量/兼容/迁移成本）（P2）。
- **B** 最新趋势是用 NVM 加速现有块设备文件系统（SPFS/P2CACHE），但它们有二次索引、拖慢异步写等副作用，未把 NVM 放在最优位置（P2）。
- **C** 提出 NVLog：透明 NVM 写前日志，只吸收同步写、保留 DRAM 快路径、以旁挂而非叠加方式实现（P3）。
- **图表**：无独立图（贡献点在第 3 段）。
- **依赖**：→ §2（背景与相关工作）；→ §3（动机与设计原则）。

## §2 Background（P3–5）— 目的：背景与相关工作定位

- **§2.1 Non-volatile Memory（P3–4）**
  - **A** NVM 定义与三类（NVDIMM-F/N/P），性能/容量/价格介于 DRAM 与 SSD。
  - **B** 利用 NVM 的三类路径（用户空间直接 / 第二层内存缓存 / 内核 NVM 文件系统）。
  - **C** 内核集成是"最平衡"路径。
- **§2.2 File Systems for NVM（P4）**
  - **A** NVM 专用文件系统（NOVA、DAX）与跨介质文件系统（Strata、Ziggurat）。
  - **B** 前者容量受限且 NVM 速度低于 DRAM 时反而更差；后者单体复杂、兼容性差。
  - **C** 两类都不能"只加速同步写且不降级"。
- **§2.3 Enhancing Disk File Systems with NVM（P4–5）**
  - **A** 早期方案：把日志移到 NVM（只加速 journaling 阶段）、叠 NVM 层加速同步写。
  - **B** SPFS（预测吸收，二次索引/预测失败仍慢/读走 NVM）、P2CACHE（连异步写也吸收、缺生产功能）。
  - **C** 结论：叠加式方案未把 NVM 放在正确层级位置。
- **图表**：Figure 1（P5）各文件系统/设备吞吐对比（铺垫动机）。
- **依赖**：← §1；→ §3（本工作动机与原则）。

## §3 Motivation（P4–5）— 目的：给出动机实验、两条洞察与四原则

- **A** 实验（Figure 1）：DRAM page cache 操作恒优于 NVM；磁盘文件系统瓶颈在同步写与 cache-missing；cache-missing 的减速主要来自同步 I/O 与软件栈开销（>90%），cache-missing 写主要来自缺页时的分配与索引（70%）。
- **B** 两条洞察：I1（DRAM cache 已足够高效，同步持久应关注"记录效率"而非"检索"）；I2（NVM 与磁盘的写时序定义是保证一致性与最小化 NVM 写入的关键）。
- **C** 四设计原则：P1 透明、P2 不改一致性语义、P3 不降级、P4 轻量最小持久足迹。
- **图表**：Figure 1（P5）。
- **依赖**：← §2；→ §4（设计）。

## §4 NVLog Design（P6–10）— 目的：给出完整设计

- **§4.1 Log Structure（P6–7）**
  - **A** 日志式设计两大收益：免索引（append-only 快写）+ 数据易回收（小 NVM 占用）。
  - **B** 结构：superlog（全局根，首页在物理 0 地址）+ 每 inode 日志；64B 条目/4KB 页/链表；OOP（整页对齐、独立数据页）与 IP（非对齐小段、条目内数据）双条目。
  - **C** 条目字段（flag/file_offset/data_len/page_index/last_write/tid）与两类条目语义。
- **§4.2 System Modification（P7）**
  - **A** 现状：Linux 同步写在 vfs_fsync_range 执行。
  - **B** 改动：NVLog 在 vfs_fsync_range 内吸收同步写，不改变 page cache 功能、不清脏标志，把同步磁盘写回转异步 + NVM 立即持久。
  - **C** 额外页标志避免重复记录；附加收益（聚合元数据写回、优化块分配）。
- **§4.3 Sync Write Steps（P8）**
  - **A** 同步写两类：O_SYNC 与 fsync 类。
  - **B** 每同步写视为事务（自增 tid），按页边界切分，整页用 OOP、非对齐用 IP 记录。
  - **C** 一致性技术：committed_log_tail 原子更新、clwb 显式刷回、两道 sfence 屏障。
- **§4.4 Active Sync Optimization（P8–9）**
  - **A** 问题：fsync 前的小而散写导致整页写放大。
  - **B** 方案：基于"两次同步间写入字节 vs 脏页数"预测，动态切换 O_SYNC（Algorithm 1）。
  - **C** 效果：小写 fsync 降到字节级写放大（敏感度参数防抖）。
- **§4.5 Consistency between NVM and Disk（P9）**
  - **A** 问题：磁盘页面是 cache 检查点（正确），但可能持久旧版本；NVM 只存必要字节 → 版本不一致/回滚。
  - **B** 方案：磁盘写回时追加 write-back 记录，把旧 NVM 条目标记过期，维持全局时钟。
  - **C** 恢复只重放未过期操作 → 无回滚、无错误（P2 满足），是本工作关键优势。
- **§4.6 Crash Recovery（P9–10）**
  - **A** 需要把 NVM 数据恢复到磁盘。
  - **B** 多遍扫描 inode 日志，用 last_write 串联同页条目、建索引、从最新回溯重放；未提交（tail 后）丢弃。
  - **C** 与 JBD 等 journal 不冲突（只记录事件非数据块）；恢复 ~10s；无运行时索引（I1）。
- **§4.7 Garbage Collection（P10）**
  - **A** 需要回收 NVM 空间（P4）。
  - **B** 内核线程后台无锁扫描，回收过期 log 页/数据页；保留每 inode 最新日志页。
  - **C** NVM 满时回退到磁盘同步写并等待 GC。
- **图表**：Figure 2（P6）架构与数据流；Figure 3（P6-7）日志结构；Figure 4（P7）同步写步骤；Figure 5（P9）异构设备页一致性。
- **依赖**：← §3；→ §5（实现）。

## §5 Implementation（P10）— 目的：给出实现细节

- **A** 规模：Linux 5.15，7.3K 内核代码 + <1K 工具。
- **B** 分工：VFS 0.3K（最小事件转发）、MM 6.2K（主体）、驱动 0.8K（DAX NVM 初始化/配置）；额外页标志；用户态工具。
- **C** 开源发布（GitHub BugJLU/NVLog）。
- **图表**：无。
- **依赖**：← §4；→ §6（评估）。

## §6 Evaluation（P10–14）— 目的：验证性能与设计权衡

- **A** 设置：Xeon 5218R / 128GB DRAM / 256GB Optane PMEM / NVMe SSD；对比 NOVA 与 SPFS；数据预载入 cache。
- **B** 微基准（混合读写、纯同步、ActiveSync、可扩展性、GC、容量限制）+ 宏基准（Filebench、RocksDB、SQLite+YCSB）。
- **C** 结果：多数场景优于 NOVA/SPFS 且不拖慢基础 FS（最高 15.09×）；16KB 大写与 varmail 双写场景不如 NOVA。
- **图表**：Figure 6–10（P11-12 微基准）；Figure 11–13（P13-14 宏基准）；Table 1（P13 Filebench 配置）。
- **依赖**：← §5；→ §7（结论）。

## §7 Conclusion（P14）— 目的：收束

- **A** 提出 NVLog：透明 NVM 写前日志。
- **B** 唯一在 DRAM/NVM/磁盘间取得平衡、且增强不引入任何降级的方案。
- **C** 多数常见用例优于先前方案，同时保持稳定与轻量。
- **图表**：无。
- **依赖**：← 全部。

---

## 章节依赖图

```dot
digraph nvlog_deps {
    rankdir=TB;
    "Introduction\n(problem + NVLog proposal)" -> "Background\n(NVM + 3 paths + overlays)";
    "Background\n(NVM + 3 paths + overlays)" -> "Motivation\n(Figure1 + I1/I2 + P1-P4)";
    "Motivation\n(Figure1 + I1/I2 + P1-P4)" -> "Log Structure\n(superlog + inode log + OOP/IP)";
    "Motivation\n(Figure1 + I1/I2 + P1-P4)" -> "Sync Write Steps\n(transaction + OOP/IP record)";
    "Sync Write Steps\n(transaction + OOP/IP record)" -> "Active Sync\n(dynamic O_SYNC)";
    "Sync Write Steps\n(transaction + OOP/IP record)" -> "Consistency NVM-Disk\n(write-back global clock)";
    "Consistency NVM-Disk\n(write-back global clock)" -> "Crash Recovery\n(multi-pass replay)";
    "Log Structure\n(superlog + inode log + OOP/IP)" -> "Garbage Collection\n(background reclaim)";
    "Consistency NVM-Disk\n(write-back global clock)" -> "Implementation\n(VFS + MM + driver)";
    "Crash Recovery\n(multi-pass replay)" -> "Implementation\n(VFS + MM + driver)";
    "Garbage Collection\n(background reclaim)" -> "Implementation\n(VFS + MM + driver)";
    "Implementation\n(VFS + MM + driver)" -> "Evaluation\n(micro + macro)";
    "Evaluation\n(micro + macro)" -> "Conclusion\n(takeaway)";
}
```

## 图表引用索引

| 图表 | 内容 | 文件 | 引用位置 |
|---|---|---|---|
| Figure 1 | 各 FS/设备吞吐对比（动机） | `fig-01.png` | §3 |
| Figure 2 | NVLog 架构与数据流 | `fig-02.png` | §4.1 |
| Figure 3 | 日志结构（superlog/inode log/OOP/IP） | `fig-03.png` | §4.1 |
| Figure 4 | 同步写步骤（O_SYNC vs fsync） | `fig-04.png` | §4.3 |
| Figure 5 | 异构设备页一致性（write-back 记录） | `fig-05.png` | §4.5 |
| Figure 6 | 混合读写测试（多 r/w 与同步比例） | `fig-06.png` | §6.1.1 |
| Figure 7 | 纯同步不同 I/O 大小 | `fig-07.png` | §6.1.2 |
| Figure 8 | ActiveSync 优化 | `fig-08.png` | §6.1.3 |
| Figure 9 | 多线程可扩展性 | `fig-09.png` | §6.1.4 |
| Figure 10 | 垃圾回收（NVM 占用与吞吐） | `fig-10.png` | §6.1.5 |
| Figure 11 | Filebench 性能 | `fig-11.png` | §6.2.1 |
| Figure 12 | RocksDB 性能 | `fig-12.png` | §6.2.2 |
| Figure 13 | SQLite（YCSB）性能 | `fig-13.png` | §6.2.3 |
| Table 1 | Filebench 工作负载配置 | — | §6.2.1 |
