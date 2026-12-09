# Mixed-sync ratio · 2026-12-05

已完成。参照 [full-e2e 20261126 的 overwrite thread sweep](../../../fio/formal/full-e2e-20261126/protocol.md) 的 8-job 坐标，测量预分配文件内的随机读写。本目录保留 [2026-12-02 实验](../mixed-sync-ratio-20261202/README.md) 的 Linux EXT4 和 NVLog 数据，只用当前 Achilles 镜像重新测试 rNVPCe+rTIO 的全部 144 轮。Strata 因随机读故障不进入本矩阵。

| 项目 | 本轮设置 |
|---|---|
| 工作集 | 8 线程各独占 1 GiB 常规文件和独立 FD，总计 8 GiB。逐文件 128 KiB direct 顺序预写，sync、卸载、重新挂载 |
| 计量 | 无预热、无固定秒数，每线程按随机置换访问全部 262144 个 4 KiB 页一次，共 2097152 次、8 GiB 读写合计。预写和后置 sync 单独处理 |
| 负载 | Buffered pread/pwrite，每线程一个在途操作，CPU 0–7。种子 20261117，按线程和操作序号独立决定读写及写后是否立即在同一 FD 调用 fsync。与 fio 采用相同的数据量和种子，随机序列由专用程序生成 |
| 扫描 | R/W = 0:10、3:7、5:5、7:3。写后同步比例 0/20/40/60/80/100%，分母仅含写操作。所有系统均扫描全部比例 |
| 设备 | NVMe /dev/nvme1n1p2（8 virtqueue、8 IOThread，CPU 56–63），SATA /dev/sda4（1/1，CPU 63）。64 vCPU、8 GiB，cache=none、aio=threads |
| 计数 | 3 系统 × 2 设备 × 4 读写比 × 6 同步比 = 144 个坐标，每点 3 次，共 432 轮；其中 Achilles 144 轮为本次新测，EXT4/NVLog 288 轮复用 2026-12-02 数据 |
| 指标 | 主指标为计量期间读写总 MiB/s、ops/s 和每操作 p99。写后 fsync 计入该次写的延迟，保留 reads、writes、fsyncs 实测计数 |

## 系统配置

| 系统 | 数据缓存预算 | 其他设置 |
|---|---|---|
| Linux EXT4 | DRAM PageCache 目标 128 MiB | cgroup v2 memory.high=136 MiB、memory.max=512 MiB、禁用 swap |
| Linux NVLog | DRAM 目标 128 MiB + NV data 128 MiB | 同上 cgroup；32768 个 4 KiB NV 页，strict 挂载。非零同步比例记录 NVLog 页使用量 |
| Achilles | NVM data 128 MiB | rNVPCe+rTIO，64 vCPU，默认 8 个 rTIO worker；镜像 `selected.iso` SHA-256 为 `1694d18fe9f3973d203246d48c81b7a30f9fa80aeeec329d708ef88d3757780d` |

Linux 的 memory.high 是近似预算。两种 Linux 模式都显式绑定 IOThread；历史 NVLog fio runner 仅设置 virtqueue 数，本轮按 full-e2e 的设备队列规范对齐。

## Strata失败记录与移出原因

[历史 Strata 适配器](../../../fio/formal/full-e2e-20261126/scripts/strata/README.md) 的 syscall-intercept shim 在 stock fio/通用程序执行实际 I/O 时会段错误。2026-12-02 实验曾保持相同的负载生成与统计代码，仅在 `STRATA_NATIVE` 构建中把 open/pread/pwrite/fstat/close 映射到Strata原生POSIX接口，并显式调用`init_fs()`/`shutdown_fs()`。SSD逻辑空间由4 GiB扩到16 GiB，以容纳固定的8 GiB工作集。

当时 18 个纯写坐标能够完成，但所有 54 个包含 30%/50%/70% 随机读的 NVMe 坐标均在两次尝试中失败，典型错误为 `pread EIO`。因此 Strata 数据不进入本实验结果、聚合或绘图；历史失败现场保存在 `raw/failed/`。Strata 后续只参加 [write-only fsync sweep](../../../fio/formal/full-e2e-20261126/protocol.md#25-fsync-间隔扫描)。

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
  SOURCE_ART=/home/zn/asterinas-build-env/rnvpce-sata-extent-install-coalesce-20261204/source \
    python3 scripts/matrix.py run --case "$case"
done
```

每轮在 raw/ 下保存 case 对应的运行日志、检查记录和 result.json。已有数据需重新通过 validate.py 才能跳过。失败点移动到 `raw/failed/` 后自动重试一次；两次均失败则列入最终失败清单，矩阵继续执行其他坐标。比较旧 mixed-sync 结果时，须注明数据集从 2.5 GiB 增至 8 GiB、固定时间改固定 I/O 量。

## 正式结果

`results.csv` 包含合并后的 432 轮结果，`summary.csv` 包含 144 个坐标的三轮均值和标准差。`achilles-results-20261205.csv` 与 `achilles-summary-20261205.csv` 只含本次 Achilles 数据；`achilles-comparison-20261202-vs-20261205.csv` 给出相同坐标的新旧均值变化。校验器重新解析了本次 Achilles 的 144 个运行现场；144/144 轮通过配置、操作数、读写比例、同步比例、guest 生命周期和 e2fsck 检查，NVMe 和 SATA 各 72 轮。

下表给出跨全部读写比例和同步比例坐标的概览均值。该均值用于确认矩阵整体趋势，具体比较应使用 `summary.csv` 中相同坐标的数据。

| 设备 | 系统 | 坐标平均带宽（MiB/s） | 坐标带宽中位数（MiB/s） |
|---|---|---:|---:|
| NVMe | Linux EXT4 | 241.43 | 230.85 |
| NVMe | NVLog | 225.70 | 205.11 |
| NVMe | Achilles | 561.26 | 488.70 |
| SATA | Linux EXT4 | 100.94 | 85.79 |
| SATA | NVLog | 91.37 | 74.95 |
| SATA | Achilles | 192.00 | 193.49 |

在纯写端点，NVMe Achilles 的同步比例从 0% 增至 100% 时，带宽从 907.63 变为 900.14 MiB/s；SATA 从 198.74 变为 184.62 MiB/s。SATA 100% 同步坐标的标准差为 36.40 MiB/s，下降主要来自其中一轮 142.63 MiB/s 的慢态，另外两轮为 207.22 和 204.01 MiB/s。

与 2026-12-02 的 Achilles 数据相比，48 个坐标的平均变化在 NVMe 上为 -0.08%，中位变化为 +1.09%；SATA 平均变化为 -2.55%，中位变化为 -0.77%，整体性能基本持平。

NVMe 纯写、60% 同步坐标首次三轮为 469.18、473.47 和 817.73 MiB/s，表现出明显异常。保留现场后按完全相同配置重跑，三轮为 899.81、800.48 和 814.68 MiB/s，均值由 586.79 恢复至 838.32 MiB/s，标准差为 53.72 MiB/s。因此正式结果采用重跑数据；原始三轮完整现场保存在 `raw/retest-archive-read0-sync60-20261205/`，证明原低点来自偶发慢态，而不是 60% 同步比例的稳定性能特征。

![Mixed-sync 带宽对比](plots/mixed-sync-bandwidth-summary.png)

## 数据来源边界

本轮只重新执行 Achilles。`results-historical-20261202.csv` 和 `summary-historical-20261202.csv` 是合并前保存的完整历史数据；正式 `results.csv` 仅从中保留 EXT4/NVLog 行，再加入本轮 Achilles 行。`raw/` 顶层的 144 个 Achilles case 是本轮正式现场；`raw/failed/` 下带 20261202/20261203 时间戳的目录来自实验目录的历史副本，不计入本轮结果，也不表示本轮发生失败。

## 早期冒烟结果

以下数据只记录早期runner冒烟；Strata行不进入正式矩阵汇总。

| 设备 | 系统 | 读比例 | 同步比例 | 带宽（MiB/s） | 平均延迟（µs） | 状态 |
|---|---|---:|---:|---:|---:|---|
| NVMe | Linux EXT4 | 0% | 0% | 272.14 | 111.85 | 通过 |
| NVMe | NVLog | 0% | 0% | 276.33 | 111.11 | 通过 |
| NVMe | Strata | 0% | 0% | 468.83 | 64.20 | 通过，观察到后台迁移 |
