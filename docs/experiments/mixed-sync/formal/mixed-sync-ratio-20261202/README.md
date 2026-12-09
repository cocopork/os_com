# Mixed-sync ratio · 2026-12-02

已完成。参照 [full-e2e 20261126 的 overwrite thread sweep](../../../fio/formal/full-e2e-20261126/protocol.md) 的 8-job 坐标，测量预分配文件内的随机读写。保留 [旧 mixed-sync](../mixed-sync-ratio-20261119/README.md) 的读写比例、逐写同步比例和三次重复。正式结果包含 Linux EXT4、NVLog 和 Achilles（rNVPCe+rTIO）；Strata 因随机读故障移出本矩阵并改由独立的 write-only fsync sweep 覆盖。

| 项目 | 本轮设置 |
|---|---|
| 工作集 | 8 线程各独占 1 GiB 常规文件和独立 FD，总计 8 GiB。逐文件 128 KiB direct 顺序预写，sync、卸载、重新挂载 |
| 计量 | 无预热、无固定秒数，每线程按随机置换访问全部 262144 个 4 KiB 页一次，共 2097152 次、8 GiB 读写合计。预写和后置 sync 单独处理 |
| 负载 | Buffered pread/pwrite，每线程一个在途操作，CPU 0–7。种子 20261117，按线程和操作序号独立决定读写及写后是否立即在同一 FD 调用 fsync。与 fio 采用相同的数据量和种子，随机序列由专用程序生成 |
| 扫描 | R/W = 0:10、3:7、5:5、7:3。写后同步比例 0/20/40/60/80/100%，分母仅含写操作。所有系统均扫描全部比例 |
| 设备 | NVMe /dev/nvme1n1p2（8 virtqueue、8 IOThread，CPU 56–63），SATA /dev/sda4（1/1，CPU 63）。64 vCPU、8 GiB，cache=none、aio=threads |
| 计数 | 3 系统 × 2 设备 × 4 读写比 × 6 同步比 = 144 个坐标，每点 3 次，共 432 轮 |
| 指标 | 主指标为计量期间读写总 MiB/s、ops/s 和每操作 p99。写后 fsync 计入该次写的延迟，保留 reads、writes、fsyncs 实测计数 |

## 系统配置

| 系统 | 数据缓存预算 | 其他设置 |
|---|---|---|
| Linux EXT4 | DRAM PageCache 目标 128 MiB | cgroup v2 memory.high=136 MiB、memory.max=512 MiB、禁用 swap |
| Linux NVLog | DRAM 目标 128 MiB + NV data 128 MiB | 同上 cgroup；32768 个 4 KiB NV 页，strict 挂载。非零同步比例记录 NVLog 页使用量 |
| Achilles | NVM data 128 MiB | rNVPCe+rTIO，64 vCPU，默认 8 个 rTIO worker；使用本轮修复后的 release 镜像 |

Linux 的 memory.high 是近似预算。两种 Linux 模式都显式绑定 IOThread；历史 NVLog fio runner 仅设置 virtqueue 数，本轮按 full-e2e 的设备队列规范对齐。

## Strata失败记录与移出原因

[历史 Strata 适配器](../../../fio/formal/full-e2e-20261126/scripts/strata/README.md) 的 syscall-intercept shim 在 stock fio/通用程序执行实际 I/O 时会段错误。本轮曾保持相同的负载生成与统计代码，仅在 `STRATA_NATIVE` 构建中把 open/pread/pwrite/fstat/close 映射到Strata原生POSIX接口，并显式调用`init_fs()`/`shutdown_fs()`。SSD逻辑空间由4 GiB扩到16 GiB，以容纳固定的8 GiB工作集。

18个纯写坐标能够完成，但所有54个包含30%/50%/70%随机读的NVMe坐标均在两次尝试中失败，典型错误为`pread EIO`。因此Strata数据不进入本实验结果、聚合或绘图；失败现场仅作为诊断证据保存在`raw/failed/`。Strata后续只参加[write-only fsync sweep](../../../fio/formal/full-e2e-20261126/protocol.md#25-fsync-间隔扫描)。

此外，Strata当前实现中的`fsync()`和`fdatasync()`明确是no-op。旧纯写数据只能说明其原生写和迁移吞吐，不能解释为与EXT4/NVLog等价的fsync语义。

## 操作

从本实验目录运行。默认入口只打印矩阵，不接触设备。

```sh
python3 scripts/matrix.py list
```

正式运行前确认两块分区可清空且无其他实验。需要 cc、debugfs、Docker/KVM 及历史工具镜像。Linux 默认复用 /home/zn/asterinas-build-env/full-e2e-nvlog-sync-write-20261125/build 中的 bzImage 和 rootfs-v5.ext4。以下命令会格式化对应测试分区。

```sh
python3 scripts/matrix.py run --case mixed-nvme-nvlog-read30-sync40-r1
python3 scripts/matrix.py run
```

仅补充 Achilles 数据时，使用当前 release artifact，并逐项运行矩阵中的 `rnvpce` case：

```sh
python3 scripts/matrix.py list | grep rnvpce | while read -r case; do
  SOURCE_ART=/home/zn/asterinas-build-env/full-e2e-20261203-achilles-sync-drain-source \
    python3 scripts/matrix.py run --case "$case"
done
```

每轮在 raw/ 下保存 case 对应的运行日志、检查记录和 result.json。已有数据需重新通过 validate.py 才能跳过。失败点移动到 `raw/failed/` 后自动重试一次；两次均失败则列入最终失败清单，矩阵继续执行其他坐标。比较旧 mixed-sync 结果时，须注明数据集从 2.5 GiB 增至 8 GiB、固定时间改固定 I/O 量。

## 正式结果

`results.csv` 包含全部 432 轮结果，`summary.csv` 包含 144 个坐标的三轮均值和标准差。校验器重新解析了全部运行现场；432/432 轮通过配置、操作数、读写比例、同步比例、guest 生命周期和 e2fsck 检查，每个坐标均有三次有效重复。其中 Achilles 新补充 144 轮，NVMe 和 SATA 各 72 轮。

下表给出跨全部读写比例和同步比例坐标的概览均值。该均值用于确认矩阵整体趋势，具体比较应使用 `summary.csv` 中相同坐标的数据。

| 设备 | 系统 | 坐标平均带宽（MiB/s） | 坐标带宽中位数（MiB/s） |
|---|---|---:|---:|
| NVMe | Linux EXT4 | 241.43 | 230.85 |
| NVMe | NVLog | 225.70 | 205.11 |
| NVMe | Achilles | 559.38 | 512.75 |
| SATA | Linux EXT4 | 100.94 | 85.79 |
| SATA | NVLog | 91.37 | 74.95 |
| SATA | Achilles | 197.03 | 200.28 |

在纯写端点，Achilles 对同步比例的敏感度明显低于两个 Linux 系统。例如，NVMe 下同步比例从 0% 增至 100% 时，Achilles 从 894.49 降至 764.09 MiB/s；Linux EXT4 从 283.60 降至 167.34 MiB/s，NVLog 从 284.09 降至 166.07 MiB/s。SATA 下 Achilles 两个端点分别为 201.97 和 203.80 MiB/s。

## Achilles 补测修复记录

首次补测暴露了同步导出与既有 rTIO 批次之间的生命周期竞争：同步路径取得独占迁移门后，未先排空门外已经提交的批次，可能与新一轮同步迁移同时持有同一 allocation group，最终以 `EBUSY` 终止卸载。修复后，同步导出先排空所有既有在途批次，再在独占门内提交并排空新的迁移轮次；对应回归测试覆盖“一个 worker 已提交、另一个 worker 尚未提交”的顺序。

修复后的 Achilles 144/144 轮均通过，未再出现 allocation-group ownership、卸载或 e2fsck 失败。最后一个 SATA 坐标的首次尝试在 workload 内长时间无进展，现场保存在 `raw/failed/`；相同坐标重试通过并进入正式结果。

## 早期冒烟结果

以下数据只记录早期runner冒烟；Strata行不进入正式矩阵汇总。

| 设备 | 系统 | 读比例 | 同步比例 | 带宽（MiB/s） | 平均延迟（µs） | 状态 |
|---|---|---:|---:|---:|---:|---|
| NVMe | Linux EXT4 | 0% | 0% | 272.14 | 111.85 | 通过 |
| NVMe | NVLog | 0% | 0% | 276.33 | 111.11 | 通过 |
| NVMe | Strata | 0% | 0% | 468.83 | 64.20 | 通过，观察到后台迁移 |
