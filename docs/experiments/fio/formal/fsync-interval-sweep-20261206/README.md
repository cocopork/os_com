# fsync interval sweep 实验计划

## 1. 实验目标

测量同步间隔对持续写性能的影响。实验固定 4 KiB、8 jobs，对比 EXT4、NVLog、
Strata 和 Achilles 在 append 与 overwrite 下的带宽和延迟变化。

`fsync=N` 表示每个 job 每完成 N 次 4 KiB 写入，便在自己的文件描述符上调用一次
`fsync()`。扫描点为 `1/4/16/64`，分别对应每写入 `4/16/64/256 KiB` 同步一次。

## 2. 固定配置

| 项目 | 配置 |
|---|---|
| 对比对象 | EXT4、NVLog、Strata、Achilles |
| 设备 | NVMe `/dev/nvme1n1p2`；SATA `/dev/sda4` |
| 负载 | sequential append；random overwrite |
| fsync 间隔 | 1、4、16、64 次写 |
| I/O | 4 KiB、8 jobs、`psync`、buffered I/O、`iodepth=1` |
| 文件关系 | 每个 job 独占一个文件和文件描述符 |
| 数据量 | 每个 job 1 GiB；每轮共 8 GiB；`time_based=0` |
| 重复 | 每个坐标 3 轮 |
| VM | 64 vCPU、8 GiB；fio 使用 CPU 0--31 |
| NVMe 队列 | 8 virtqueue、8 IOThread |
| SATA 队列 | 1 virtqueue、1 IOThread |
| Achilles rTIO | NVMe 8 workers；SATA 1 worker；CPU isolation 开启 |
| NVM | 容量对齐口径待确认，见第 9 节 |

完整矩阵为：

```text
4个系统 × 2种设备 × 2种负载 × 4个fsync间隔 × 3轮 = 192轮
```

## 3. 负载定义

### 3.1 Append

- 每轮重新格式化目标分区；
- 创建 8 个空文件，每个 job 顺序追加 1 GiB；
- 计量过程包含数据块、inode、extent 和分配位图更新；
- fio 结束后执行一次单独的系统 `sync`，但主带宽只使用 fio 计量期数据。

### 3.2 Overwrite

- 每轮重新格式化目标分区；
- 先以 128 KiB direct sequential write 创建 8 个低碎片 1 GiB 文件；
- 完成 `sync` 并重新挂载后，8 个 job 分别随机覆盖自己的文件；
- 计量期不扩展文件，不应产生新的数据块分配；
- fio 结束后的系统 `sync` 单独记录，不计入主带宽。

## 4. 同步语义

四个系统接收相同的用户态调用序列：buffered `write()`，每 N 次写后调用一次
`fsync()`。结果解释基于各系统实际提供的同步边界。

| 系统 | 本实验使用的同步边界 |
|---|---|
| EXT4 | Linux EXT4 的 `fsync()`，提交对应文件的数据和必要元数据 |
| NVLog | NVLog 拦截写入与 `fsync()`，按其同步日志协议处理该文件此前的更新 |
| Achilles | 同步写已在 NVM 上越过 durable point；仍按相同间隔调用 `fsync()` |
| Strata | 每次 `write()` 同步提交 NVM operation log；`fsync()`/`fdatasync()` 按设计为 no-op |

源码核验表明，Strata 的 `write()` 在返回前依次持久化 operation-log 数据块和 commit
header，因此普通写已经越过 NVM durable point；数据无需在返回前 digest 到 SSD。
Strata 的各个 fsync 间隔具有相同持久化语义，曲线差异只反映 no-op 调用开销和实验
波动。结果和图注明 `write-durable; fsync no-op`，不能将其解释为不同同步频率。

## 5. 测量指标

每轮保存以下数据：

- fio 计量期带宽（MiB/s）和 IOPS；
- 平均写延迟、P50、P95、P99 和最大延迟；
- `fsync_blocks` 与实际 `fsync()` 调用次数；
- 实际写入字节数；
- fio 结束后的 `sync` 时间和 including-sync 带宽；
- fio、sync、卸载和文件系统检查状态；
- 内核提交、工作树状态、镜像 SHA-256、设备与队列配置。

每轮理论 fsync 次数为：

```text
8 × (1 GiB / 4 KiB) / fsync_blocks
```

若工具在文件尾执行额外收尾同步，runner 必须单独记录，不能混入周期性 fsync 次数。

## 6. 结果组织

计划目录结构如下：

```text
fsync-interval-sweep-20261206/
├── README.md
├── scripts/
│   ├── matrix.py
│   ├── run-sweep.sh
│   ├── summarize.py
│   └── plot-results.py
├── results.csv
├── aggregate.csv
├── raw/
│   ├── ext4/
│   ├── nvlog/
│   ├── strata/
│   └── achilles/
└── plots/
    └── fsync-bandwidth-summary.png
```

`results.csv` 保存逐轮数据，`aggregate.csv` 保存三轮均值、标准差和样本数。总图包含
四个子图：上排为 NVMe、下排为 SATA，左列为 append、右列为 overwrite。横坐标为
fsync 间隔，纵坐标只展示 fio 计量期带宽；每个系统一条曲线。原始日志和
中间镜像保存在实验工作目录，不提交 Git。

## 7. 执行顺序

1. 实现并测试统一矩阵生成器，确认恰好生成 192 个 case。
2. 核验四个系统的 fsync 调用路径，先解决 Strata 的同步接口。
3. 冻结 Achilles、NVLog 和 Strata 镜像，记录提交与 SHA-256。
4. 先在 NVMe 上各运行一个 `fsync=1` 的 append 冒烟点。
5. 使用 `BEST_EFFORT=1` 完成全矩阵，保留失败现场并继续后续坐标。
6. 单独修复和重跑失败点，直到每个聚合坐标包含 3 个有效样本。
7. 汇总 CSV，生成一张 2×2 带宽总图，并在本文件中补充结果与分析。

## 8. 有效性检查

每个有效样本必须同时满足：

- fio 正常结束且实际写入量为 8 GiB；
- 实际周期性 fsync 次数与配置一致；
- 后置 `sync` 和卸载成功；
- 文件系统检查通过；
- NVLog 测试期间观察到 NVM 日志被实际使用；
- Achilles 日志中不存在 migration failure 或 recovery latch；
- Strata 每次 `write()` 均已提交 NVM operation log，并明确记录 `fsync_semantics=no-op`。

未满足上述条件的样本移入 `raw/<system>/failed/`，不进入 `results.csv`、聚合结果或
绘图。

## 9. 执行前需要确认的口径

### 9.1 Achilles fsync

建议维持 Achilles 的同步写语义：每次 `write()` 返回时数据已经在 NVM 上持久化，
周期性 `fsync()` 不强制等待 rTIO 将数据迁移到 SSD。这样实验比较的是相同 API 调用
序列下各系统的实际开销，而不是要求每个系统在 fsync 后形成 SSD 独立镜像。

### 9.2 Strata

Strata 普通 `write()` 已经是同步 NVM 日志写，`fsync()` no-op 是其原生语义。正式矩阵
保留 Strata 的四个调用间隔，但应把它们视为同一持久化模式的重复API开销实验，而不是
四种不同的同步频率。

### 9.3 NVM 容量

历史 full-e2e 配置并不具有相同的可用数据容量：Achilles 使用 128 MiB pool，其中
64 MiB 为 metadata reserve、64 MiB 为 data limit；Strata 使用 64 MiB data NVM 和
64 MiB operation-log NVM；NVLog 使用 128 MiB NVM data cache。需要在以下两种口径中
选择一种：

1. **统一物理 NVM 总容量 128 MiB**：延续历史配置，比较各系统在相同硬件预算下的
   实际空间划分与性能；
2. **统一可用数据容量 64 MiB**：将 NVLog data cache 降为 64 MiB，使三种混合系统
   更接近相同的容量压力和迁移频率。

建议采用第一种，保持与 full-e2e 历史结果一致，并在结果中同时报告总 NVM 容量和
可用数据容量。

### 9.4 EXT4 基线

建议沿用 full-e2e 现有 Linux EXT4 配置：`mkfs.ext4 -F -b 4096`、默认 journal、
默认 mount options 和现有 cgroup PageCache 限额。NVLog 使用同一套底层 EXT4 配置，
仅增加 NVLog。runner 应冻结并记录实际 mount options、内核版本和 writeback sysctl。

## 10. 预计写入量

fio 计量阶段共写入 1.5 TiB。overwrite 预建文件额外写入 0.75 TiB，因此全矩阵最低
设备写入量约为 2.25 TiB，即每台设备约 1.125 TiB，尚未计入日志、元数据和设备写放大。

## 11. 实验结果

实验于 2026-12-07 完成，共获得 192 个有效样本；每个系统、设备、负载和 fsync
间隔组合均包含 3 轮结果。下表为 fio 计量期带宽均值，单位为 MiB/s。

### 11.1 NVMe

| 负载 | 系统 | fsync=1 | fsync=4 | fsync=16 | fsync=64 |
|---|---|---:|---:|---:|---:|
| Append | EXT4 | 70.78 | 231.07 | 725.69 | 1545.09 |
| Append | NVLog | 1254.76 | 1247.47 | 1258.09 | 1217.39 |
| Append | Strata | 476.43 | 484.86 | 491.19 | 488.49 |
| Append | Achilles | 1265.47 | 1283.48 | 1274.84 | 1345.11 |
| Random overwrite | EXT4 | 163.87 | 203.28 | 250.31 | 278.51 |
| Random overwrite | NVLog | 547.77 | 572.45 | 527.22 | 568.15 |
| Random overwrite | Strata | 437.97 | 419.62 | 427.33 | 438.85 |
| Random overwrite | Achilles | 1022.02 | 917.00 | 957.60 | 822.88 |

### 11.2 SATA

| 负载 | 系统 | fsync=1 | fsync=4 | fsync=16 | fsync=64 |
|---|---|---:|---:|---:|---:|
| Append | EXT4 | 32.03 | 88.64 | 194.51 | 304.56 |
| Append | NVLog | 472.75 | 471.87 | 470.98 | 472.64 |
| Append | Strata | 471.07 | 487.18 | 487.25 | 494.15 |
| Append | Achilles | 315.65 | 322.04 | 328.97 | 309.47 |
| Random overwrite | EXT4 | 64.49 | 122.75 | 155.14 | 176.34 |
| Random overwrite | NVLog | 232.59 | 231.37 | 237.60 | 234.39 |
| Random overwrite | Strata | 418.22 | 436.43 | 439.58 | 440.82 |
| Random overwrite | Achilles | 205.07 | 208.00 | 201.60 | 207.82 |

### 11.3 观察

- EXT4 append 明显受 fsync 频率限制。NVMe 上，间隔从 1 增至 64 后带宽由
  70.78 MiB/s 增至 1545.09 MiB/s；SATA 上由 32.03 MiB/s 增至 304.56 MiB/s。
- NVLog、Strata 和 Achilles 的 append 曲线整体较平。三者在 `write()` 返回前已经
  将同步更新写入 NVM，因此改变后续 fsync API 的调用间隔不会产生 EXT4 式趋势。
- Achilles NVMe append 保持约 1.27--1.35 GiB/s；SATA append 约 309--329 MiB/s，
  说明 SATA 上的后台迁移能力仍限制持续追加性能。
- Achilles NVMe random overwrite 的三轮波动较大，`fsync=64` 的变异系数为 20.0%；
  该坐标的均值下降不能直接解释为稳定的 fsync 间隔效应。其余 Achilles 坐标最大
  变异系数不超过 8%。
- Strata 在一个 NVMe append 样本中发生无进展循环。runner 加入 10 分钟单点超时后，
  该样本单独重试成功（506.81 MiB/s）；最终聚合只使用成功重试的结果。

逐轮数据见 `results.csv`，三轮统计见 `aggregate.csv`，2×2 带宽总图位于 `plots/`。
