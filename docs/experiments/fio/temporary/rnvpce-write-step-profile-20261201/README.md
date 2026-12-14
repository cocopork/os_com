# `write_rnvpce_at()` 七阶段延迟分解（2026-12-01）

## 目的

比较 1、16、32 个前台写线程下 `write_rnvpce_at()` 七个互斥阶段的摊销延迟，定位函数内部的多线程扩展性瓶颈。

## 配置

- 设备：`/dev/nvme1n1p2`，每个测试点重新格式化为 nojournal EXT4。
- 工作负载：每线程独立文件，4 KiB 顺序 append，`psync`、buffered I/O。
- 每线程 128 次写（512 KiB）；1/16/32 线程分别产生 128/2048/4096 次调用。
- 每个线程数重复 3 轮。
- rNVPCe：128 MiB NVM 区域、64 MiB metadata reserve、64 MiB data limit、fast persist 模拟、8 个 rTIO worker、NVMe 8 virtqueue/8 IOThread。
- 本实验不执行逐写 `fsync()`。诊断镜像在测试结束时只导出统计，不执行 rTIO 全量同步和 clean-unmount 收敛，避免把后台迁移延迟混入前台函数。
- 表中数值是 `total_ns / successful writes`；每个 Step 的 `count/write` 均为 1.0，没有重试放大。

## 七阶段结果

单位为 µs/4 KiB write；括号内是 32 线程相对 1 线程增加量。

| 阶段 | 内容 | 1 thread | 16 threads | 32 threads | 32-1 |
|---|---|---:|---:|---:|---:|
| Total | `write_rnvpce_at()` 外层总延迟 | 16.55 | 96.55 | 156.95 | +140.40 |
| Step 1 | 请求校验与范围建立 | 0.07 | 1.34 | 2.19 | +2.12 |
| Step 2 | migration 冲突检查、inode/publication guard、最新 inode 读取 | 1.28 | 10.21 | 17.55 | +16.27 |
| Step 3 | 当前映射解析与 write plan 构建 | 1.36 | 13.09 | 23.69 | +22.33 |
| Step 4 | span 构建与 NVPage 预留 | 0.65 | 5.41 | 8.57 | +7.92 |
| Step 5 | SSD 块分配与 allocation intent 发布 | 5.62 | 21.59 | 34.79 | +29.18 |
| Step 6 | NVPage 数据写入及 mapping/inode 持久化提交 | 6.46 | 31.60 | 47.92 | +41.47 |
| Step 7 | 成功收尾、未使用分配结算和迁移通知 | 0.27 | 3.70 | 6.12 | +5.85 |

七个 Step 覆盖总延迟的 89.7%--94.9%；剩余部分是阶段计时点之间的控制流和统计本身。fio 平均延迟分别为 17.37、99.33、160.57 µs，与函数总延迟一致。

## 关键子阶段

| 子阶段（µs/write） | 1 thread | 16 threads | 32 threads | 32-1 |
|---|---:|---:|---:|---:|
| `commit_range_write_with_mutation` (`persist`) | 5.90 | 25.78 | 37.72 | +31.82 |
| SSD allocation 总计 | 5.19 | 16.66 | 26.26 | +21.07 |
| ├─ block allocate | 3.75 | 6.34 | 7.78 | +4.03 |
| ├─ NVM allocation metadata | 0.81 | 4.03 | 6.35 | +5.54 |
| ├─ allocation record publish | 0.53 | 4.39 | 6.66 | +6.12 |
| └─ allocation record reclaim | 0.23 | 2.71 | 4.12 | +3.89 |
| extent-tree plan | 0.51 | 4.68 | 8.17 | +7.66 |
| redirect plan | 0.18 | 1.28 | 2.50 | +2.32 |
| pre-guard | 0.54 | 1.50 | 3.11 | +2.58 |
| publication guard acquire | 0.16 | 1.83 | 2.91 | +2.74 |
| guarded latest inode copy | 0.24 | 2.25 | 3.38 | +3.15 |

## 结论

多线程瓶颈不是由重试造成：所有阶段都是一次调用完成。主要问题是同一套元数据操作在并发下单次执行时间增长：

1. Step 6 是最大来源。`commit_range_write_with_mutation()` 本身解释了 Step 6 增量的约 77%，说明 NVPage 数据复制、redirect/extent/inode 状态发布和持久化仍共享热点。
2. Step 5 次之。增长并非只在磁盘空闲块搜索；NVM allocation metadata、allocation record 发布和回收的增长合计更大，说明分配事务的内存元数据路径仍存在共享 cache line 或锁竞争。
3. Step 3 的 extent-tree 规划从 0.51 µs 增到 8.17 µs，是 write plan 增长的主体。
4. Step 2 的三个已测子阶段只解释约一半增量；剩余部分位于 inode inner lock、PageCache 失效以及 inode 记录准备范围，下一轮应在这些边界继续细分。

因此后续优化优先级应为：Step 6 持久化事务共享状态 → Step 5 allocation metadata/record → Step 3 extent-tree plan → Step 2 未分解区间。

## 数据与复现

- [`summary.csv`](summary.csv)：三轮均值与七阶段结果。
- [`per-run.csv`](per-run.csv)：每轮原始汇总。
- [`detail-summary.csv`](detail-summary.csv)：关键子阶段均值。
- [`scripts/run.sh`](scripts/run.sh)：运行入口。
- [`scripts/analyze.py`](scripts/analyze.py)：日志解析。
- [`raw/`](raw/)：九个测试点的 QEMU/fio 原始日志、用例配置和 e2fsck 状态；外部构建产物另存于 `/home/zn/asterinas-build-env/rnvpce-write-step-profile-20261201/`。
