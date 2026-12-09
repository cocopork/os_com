# EXT4、NVLog 与 Achilles 低元数据压力复测（2026-12-08）

本轮按当前 Filebench 正式配置重新采集 EXT4、NVLog 和 Achilles。新结果保存在：

- `raw/retest-low-metadata-20261208/ext4/`
- `raw/retest-low-metadata-20261208/nvlog/`
- `raw/retest-low-metadata-20261208/achilles/`

## 实验配置

- workload：fileserver、varmail、webserver-10r1w、webserver-1r1w；
- 16 个 Filebench 线程，60 秒计量，每点 3 次独立重复；
- fileserver：1,280 个 1 MiB 文件；
- 其余 workload：2,560 个 512 KiB 文件；
- 各 workload 的数据集均为 1.25 GiB；
- NVLog：1 GiB NVM 池，其中 512 MiB 为数据区；
- Achilles：1 GiB NVM 池，其中 512 MiB 为数据区、512 MiB 为元数据区；
- NVMe：8 个 virtqueue/IOThread；SATA：单队列；
- 每点重新格式化，结束后执行 `sync`、卸载和 `e2fsck -fn`。

构建版本：

- Asterinas EXT4 ISO：`33721239cbcb74d0d2a2a3453d07019db209830030435622231780cfeead2970`；
- NVLog Linux `bzImage`：`06ea2dcca70d690e5ec99f10d5e68dff57827144e7f33cb354cb3f6a2eef16ba`；
- NVLog rootfs：`c93b94ea3084a1ef70d22fb88873fd77bedd9899f241df57c607c2496583cf98`；
- Achilles ISO：`82c3a40a50bf0e7e0d27c921f46abe924259281ad51d7372a5cb02b1a1983d13`。

## 完整性检查

| 系统 | 预期样本 | 成功样本 | 失败样本 | `e2fsck` 非零 |
|---|---:|---:|---:|---:|
| EXT4 | 24 | 24 | 0 | 0 |
| NVLog | 24 | 24 | 0 | 0 |
| Achilles | 24 | 24 | 0 | 0 |

每个结果目录均保存 `case.json`、`result.json`、QEMU 日志和文件系统检查状态，
并提供 `results.csv` 与 `summary.csv`。旧 `raw/asterinas/`、`raw/nvlog/` 等历史
结果未被修改。

Achilles 首轮诊断发现 Filebench 在结束 workload 时可能停在
`Shutting down processes`：前台写线程正在等待 redirect entry、迁移进度或 NVM
容量，而这些等待使用不可中断队列，因而不能响应 Filebench 的终止信号。本轮镜像将
三类前台慢路径改为 signal-aware wait，并在中断时正确撤销 waiter 计数。正式矩阵的
24 个样本均完成 Filebench 退出、`sync`、卸载和 `e2fsck -fn`。

## 结果汇总

下表报告三次重复的中位数。

双设备吞吐量对比图见 [`plots/filebench-ops-reference.png`](plots/filebench-ops-reference.png)。
图中三组柱分别为 EXT4、NVLog 和 Achilles。

| 设备 | 系统 | workload | ops/s | MiB/s | 平均延迟（ms） |
|---|---|---|---:|---:|---:|
| NVMe | EXT4 | fileserver | 4,048.594 | 923.3 | 3.900 |
| NVMe | EXT4 | varmail | 1,955.278 | 1,152.0 | 8.009 |
| NVMe | EXT4 | webserver-10r1w | 16,475.794 | 7,795.2 | 0.958 |
| NVMe | EXT4 | webserver-1r1w | 5,091.863 | 795.9 | 3.110 |
| NVMe | NVLog | fileserver | 10,695.811 | 3,905.9 | 1.492 |
| NVMe | NVLog | varmail | 4,238.297 | 5,219.7 | 3.768 |
| NVMe | NVLog | webserver-10r1w | 30,898.979 | 16,996.7 | 0.515 |
| NVMe | NVLog | webserver-1r1w | 18,581.162 | 4,315.2 | 0.859 |
| NVMe | Achilles | fileserver | 8,877.030 | 2,825.9 | 1.781 |
| NVMe | Achilles | varmail | 5,145.358 | 8,263.8 | 3.089 |
| NVMe | Achilles | webserver-10r1w | 14,360.120 | 6,640.2 | 1.099 |
| NVMe | Achilles | webserver-1r1w | 4,345.583 | 660.4 | 2.737 |
| SATA | EXT4 | fileserver | 1,494.860 | 290.2 | 10.549 |
| SATA | EXT4 | varmail | 811.420 | 251.3 | 19.234 |
| SATA | EXT4 | webserver-10r1w | 5,686.043 | 2,354.9 | 2.788 |
| SATA | EXT4 | webserver-1r1w | 1,726.777 | 234.8 | 9.148 |
| SATA | NVLog | fileserver | 2,221.897 | 459.9 | 7.188 |
| SATA | NVLog | varmail | 1,124.624 | 392.7 | 14.198 |
| SATA | NVLog | webserver-10r1w | 8,083.306 | 3,443.0 | 1.975 |
| SATA | NVLog | webserver-1r1w | 3,087.799 | 443.5 | 5.175 |
| SATA | Achilles | fileserver | 5,438.039 | 1,304.3 | 2.889 |
| SATA | Achilles | varmail | 3,966.999 | 3,984.9 | 3.994 |
| SATA | Achilles | webserver-10r1w | 69,530.680 | 54,934.6 | 0.227 |
| SATA | Achilles | webserver-1r1w | 2,475.348 | 351.4 | 6.428 |

## 数据说明

SATA EXT4 fileserver 的三次结果波动明显：`383.624`、`1,494.860` 和
`1,599.974 ops/s`。报告保留全部原始样本并按统一规则取中位数，没有删除或替换
离群值；后续若用该点做定量比较，应增加重复次数确认稳定性。其余测试点未出现同等
幅度的离群结果。
