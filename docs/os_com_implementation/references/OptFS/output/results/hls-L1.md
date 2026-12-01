# HLS-L1 — OptFS Section Flow Chain Reconstruction

**Paper:** Optimistic Crash Consistency (OptFS)（SOSP 2013）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Vijay Chidambaram, Thanumalayan Sankaranarayana Pillai, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau（UW–Madison）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P1–2）— 目的：建立问题、动机与核心洞察

- **A** 磁盘接口看似简单，但写缓冲使写乱序完成、完成通知仅表示"收到"；乱序完成使崩溃恢复复杂化。应用靠昂贵的 cache flush 保排序，flush 是"悲观"的（假设崩溃会发生），性能差、混淆排序与持久化。
- **B** 悲观导致一些系统禁用 flush（概率崩溃一致性），论文研究其风险：某些负载很少不一致、另一些（DBMS 场景）风险高，需超越概率的保证。
- **C** 洞察：排序只在崩溃时才重要、崩溃罕见 → 提出乐观崩溃一致性（类似乐观并发控制）：让磁盘自由调度、用恢复时纠错保一致；引入 osync()/dsync() 解耦排序与持久化。
- **图表**：无。
- **依赖**：→ §2（悲观基线）；→ §3（概率风险量化）。

## §2 Pessimistic Crash Consistency（P2–4）— 目的：刻画悲观日志记录的机制与性能代价

- **§2.1 Disk Interface（P2–3）**
  - **A** 假设有磁盘级 cache flush 命令（ATA "flush cache"/SCSI "synchronize cache"），可单独发或作为写 D 的一部分；FUA 读写绕过缓存。
  - **B** flush 把全部挂起脏写强制写盘面；FUA 常与 flush 配合（写 A、再带 flush+FUA 写 B，保证 A 先持久）。
  - **C** 基础接口：排序=发 flush。
- **§2.2 Pessimistic Journaling（P3）**
  - **A** 有序模式 ext3/ext4：D→J_M→J_C→M 写序，每个 `→` 发 flush；数据不日志（每块写两次性能差）。
  - **B** 两个优化（数据-日志顺序可省略；事务校验和去掉 J_M→J_C 顺序）不能组合；事务间顺序 Tx_i→Tx_{i+1} 也必须保持。
  - **C** 结论：悲观方法"每当需排序就发昂贵 flush"，为罕见崩溃付出沉重代价。
- **§2.3 Flushing Performance Impact（P3–4）**
  - **A** Varmail 负载在 ext4 上跑（带/不带 flush、带/不带校验和）。
  - **B** 禁用 flush 性能提升近 5 倍；校验和略增性能。
  - **C** 结论：flush 是性能瓶颈，需消除。
- **图表**：Figure 1（P3-4，Varmail 在不同 ext4 配置下的性能）。
- **依赖**：← §1；→ §3（概率方案研究）。

## §3 Probabilistic Crash Consistency（P4–6）— 目的：量化禁用 flush 的风险，揭示机会

- **§3.0 引入（P4）**
  - **A** 禁用 flush 引入不一致风险；但实践中常仍一致，Ts'o 假说解释（日志连续、commit 后写、脏块不立即刷出）。
  - **B** 形式化：脆弱窗口 W=t2−t1，P_inc=ΣW/总运行时间。
  - **C** 概率一致性无保证，但因性能增益仍被采用。
- **§3.1 Quantifying Probabilistic Consistency（P4–5）**
  - **A** 用 DiskSim 仿真（禁用 ext4 flush、提取块级 trace）确定 P_inc。
  - **B** 六负载下 P_inc：读多负载低、随机写/fsync 强制落盘负载高；早期提交（J_C→D）占不一致 90%+。
  - **C** 结论：概率方案的 P_inc 与负载强相关、方差大。
- **§3.2 Factors Affecting P_inc（P5–6）**
  - **A** 工作负载（读 vs 写、随机 vs fsync）、队列深度（8+ 时大量不一致）、日志与数据距离（距离增 P_inc 降但非灵丹）。
  - **B** 其他因素（日志位置、盘边界）影响不显著。
  - **C** 结论：设备越复杂、在途请求越多，崩溃不一致风险越高。
- **§3.3 Summary（P6）**
  - **A** 经典日志过悲；概率方案某些负载可行、随机写/强制落盘负载风险高。
  - **B** 需机制"避免导致不一致"或"检测并恢复"。
  - **C** 引出乐观崩溃一致性。
- **图表**：Figure 2（P4，脆弱窗口示例与 P_inc 计算）；Figure 3（P5，六负载 P_inc 分解）；Figure 4（P5，队列大小效应）；Figure 5（P6，数据-日志距离效应）。
- **依赖**：← §2；→ §4（乐观设计）。

## §4 Optimistic Crash Consistency（P6–10）— 目的：给出乐观设计（接口扩展、性质、技术、原语）

- **§4.1 Asynchronous Durability Notification（P6–7）**
  - **A** 现接口（flush/FUA）命令式、过度约束；磁盘应自由调度读写优化性能（常见情形无崩溃）。
  - **B** 提议最小扩展：异步持久化通知（收到 vs 已持久两个通知）；FUA 是同步单通知且暗示紧迫。
  - **C** 解耦确认与持久化，支持更高 IO 并发。
- **§4.2 Optimistic Consistency Properties（P7–8）**
  - **A** 有序日志的性质（Tx:i+1 元数据可见前提 Tx:i 可见；元数据不指向无效数据）。
  - **B** 乐观日志允许磁盘任意重排，但崩溃时保持性质；图 6 示例四事务推进（Tx:0 durable 可 checkpoint；Tx:1 等 D durable；Tx:2 与 Tx:1 并行但 JC 未 durable 不 checkpoint；Tx:3 等前序事务 durable）。
  - **C** 性质：Tx:i+1 持久仅当 Tx:i 持久。
- **§4.3 Optimistic Techniques（P8–9）**
  - **A** 五技术：按序日志恢复、按序日志释放、校验和（元数据+数据事务校验和）、通知后后台写、通知后重用。
  - **B** 每个技术解决一个正确性缺口（恢复序、释放序、检测不一致、checkpoint 时序、块重用防悬垂指针）。
  - **C** 组合保证乐观日志正确性（无块重用假设下）。
- **§4.3.6 Selective Data Journaling（P9–10）**
  - **A** 覆盖写场景需数据日志语义；COW 式（分配新 durably-free 块）失局部性。
  - **B** 选择性数据日志：常见情形有序日志、覆盖写时数据块也入日志，checkpoint 等全部日志写持久通知。
  - **C** 覆盖写正确 + 保持盘上布局（图 7）。
- **§4.4 Durability vs. Consistency（P10）**
  - **A** 乐观排序保证一致性但不保证持久化；部分应用要持久不要排序。
  - **B** 定义 osync()（排序+最终持久，前缀语义）与 dsync()（立即持久+排序）。
  - **C** 两个原语构成高层一致性的基础。
- **图表**：Figure 6（P7，乐观日志记录四事务推进）；Figure 7（P10，选择性数据日志）。
- **依赖**：← §3；→ §5（实现）、§7（案例）。

## §5 Implementation of OptFS（P10–12）— 目的：给出 Linux ext4 上的实现

- **§5.1 Asynchronous Durability Notifications（P10–11）**
  - **A** 现盘无异步持久化通知 → 用持久化超时 T_D 近似（盘可延迟提交写请求的最大间隔）。
  - **B** T_D 从盘确认时刻计、OptFS 取 30s（偏安全）。
  - **C** 超时可能高估（性能/内存压力）或低估（一致性）。
- **§5.2 Handling Data Blocks（P11）**
  - **A** 新分配数据块只校验和（内容不入日志）；覆盖写块选择性数据日志；需逐块校验和（跨事务覆盖导致整体校验和失效）。
  - **B** 校验和块内存中收集、提交时大批量写出。
  - **C** 数据块处理策略落地。
- **§5.3 Optimistic Techniques（P11–12）**
  - **A** 各技术实现：按序恢复（两遍扫描：第一遍找校验和失配块与最早出错事务，第二遍恢复到出错事务前）；按序释放（T+T_D 后释放）；校验和（CRC32 + 数据 tag）；通知后后台写（VM 子系统到期才写）；通知后重用（全局列表+到期后台线程，日志满/内存压力时安全 flush 回退）；选择性数据日志（用 buffer head 的 New 状态判断新分配/覆盖写）。
  - **B** 回退机制：日志空间不足、内存压力时发 flush。
  - **C** 完整实现落地。
- **图表**：无独立图。
- **依赖**：← §4；→ §6（评估）。

## §6 Evaluation（P11–13）— 目的：验证可靠性与性能

- **§6.1 Reliability（P12）**
  - **A** 崩溃鲁棒性框架：trace 重排、生成崩溃前写入子集的盘镜像、挂载恢复检查。
  - **B** append/overwrite 两负载 400 崩溃场景全部一致恢复（Table 1）。
  - **C** 正确性确认。
- **§6.2 Performance（P12–13）**
  - **A** 平台：Core i3-2100/16GB/1TB Hitachi/Linux 3.2。
  - **B** 微基准：随机写 3×、Createfiles 2×、顺序覆盖降一半（每块写两次）；宏基准：Fileserver/Webserver 与无 flush 相当、Varmail 7×、MySQL OLTP 比带 flush 快 10×、比无 flush 慢 40%（原地覆盖触发选择性日志）。
  - **C** 小结：多数负载显著优于带 flush 有序模式、与无 flush 相当但保一致；不适合顺序覆盖为主负载。
- **§6.3 Resource Consumption（P12–13）**
  - **A** OptFS 比无 flush ext4 多 10% CPU、更多内存（延迟 checkpoint、延迟数据写）。
  - **B** 来源：CRC32 校验、到期回收线程。
  - **C** 代价量化。
- **§6.4 Journal Size（P13）**
  - **A** 日志 ≥512MB 性能良好；小日志触发安全 flush。
  - **B** 即使压力场景（小日志）仍比带 flush ext4 好 5×。
  - **C** 日志压力下性能边界。
- **图表**：Figure 8（P12，各负载归一化性能）；Figure 9（P13，小日志下 MySQL 性能）；Table 1（P12，可靠性）；Table 2（P13，资源消耗）。
- **依赖**：← §5；→ §7（案例）、§8（相关工作定位）。

## §7 Case Studies & §8 Related Work & §9 Conclusion（P13–15）— 目的：展示应用价值、定位、收束

- **§7 Case Studies（P13–14）**
  - **A** gedit 原子更新（create 临时→osync→rename）；SQLite 临时日志（写 log→osync→原地更新 DB→删 log）。
  - **B** 用 osync() 替代 fsync()：OptFS 下崩溃总一致（旧或新完整内容）；ext4 无 flush 下大量不一致。
  - **C** gedit 比带 flush ext4 快约 40×/操作、SQLite 快 10×。
- **§8 Related Work（P14–15）**
  - **A** 对比 SoftUpdates（发 flush）、Featherstitch（pg_depend≈osync）、Rethink the Sync（延迟持久到外部观察）、NoFS（免排序但无法原子 rename）、分布式最终一致性量化。
  - **B** Table 4 对比各一致性技术：乐观崩溃一致性是唯一同时支持事务、按需立即持久（dsync）、高性能、免 flush 的。
  - **C** 定位：乐观方法非万能，需同步持久时用 dsync。
- **§9 Conclusion（P15）**
  - **A** 提出乐观崩溃一致性，用多种新技术同时获得高一致性与高性能。
  - **B** 新原语 osync()/dsync() 解耦排序与持久化，为开发者提供高性能+有意义语义。
  - **C** 解耦是解决一致性-性能持续张力的关键。
- **图表**：Table 3（P13，gedit/SQLite 案例崩溃结果）；Table 4（P15，一致性技术对比）。
- **依赖**：← §4/§6；→ 结束。

---

## 依赖图（dot）

```dot
digraph OptFS_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(问题+动机+洞察)"];
  s2 [label="§2 Pessimistic\n(机制+flush代价)"];
  s3 [label="§3 Probabilistic\n(风险量化)"];
  s4 [label="§4 Optimistic Design\n(接口/技术/原语)"];
  s5 [label="§5 Implementation\n(ext4变体)"];
  s6 [label="§6 Evaluation\n(可靠+性能)"];
  s7 [label="§7 Case Studies\n(gedit/SQLite)"];
  s8 [label="§8 Related Work\n(定位)"];
  s9 [label="§9 Conclusion"];

  s1 -> s2 -> s3 -> s4;
  s4 -> s5 -> s6;
  s4 -> s7;
  s6 -> s7;
  s7 -> s8 -> s9;
  s3 -> s4 [style="dotted", label="风险→机会"];
  s6 -> s8 [style="dotted"];  // 评估→对比定位
}
```

---

## 图表索引（E0 提取，13 图 + 3 表）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | Varmail 在不同 ext4 配置下性能（flush 代价） | P3–4 | `figures/fig-01.png` ✅ |
| Figure 2 | 脆弱窗口示例与 P_inc 计算 | P4 | `figures/fig-02.png` ✅ |
| Figure 3 | 六负载 P_inc 分解（重排类型占比） | P5 | `figures/fig-03.png` ✅ |
| Figure 4 | 队列大小对 P_inc 与 I/O 完成时间的影响 | P5 | `figures/fig-04.png` ✅ |
| Figure 5 | 数据-日志距离对 P_inc 与性能的影响 | P6 | `figures/fig-05.png` ✅ |
| Figure 6 | 乐观日志记录（四事务推进） | P7 | `figures/fig-06.png` ✅ |
| Figure 7 | 乐观日志：选择性数据日志 | P10 | `figures/fig-07.png` ✅ |
| Figure 8 | 各负载归一化性能（OptFS vs ext4） | P12 | `figures/fig-08.png` ✅ |
| Figure 9 | 小日志下 MySQL OLTP 性能 | P13 | `figures/fig-09.png` ✅ |
| Table 1 | 可靠性评估（400 崩溃场景） | P12 | 文本 |
| Table 2 | 资源消耗（Varmail 660s） | P13 | 文本 |
| Table 3 | gedit/SQLite 案例崩溃结果 | P13 | 文本 |
| Table 4 | 各一致性技术对比（表头在 P15） | P15 | 文本 |

> 注：E0 提取 13 图，其中部分为混合/多子图（如 fig-08 含多负载小图）；References 未由 E0 提取（0 references），正文 §末尾含完整参考文献列表（[1]–[39]），已在 `full-text.md` P14–16 中保留。
