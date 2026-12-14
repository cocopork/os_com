# SATA Filebench 新配置复测

本轮完成 SATA 上 EXT4、NVLog 和 Achilles 的完整 Filebench 矩阵。每个 workload
运行 3 轮，每轮 60 秒，16 个 Filebench 线程；文件集为 fileserver 的 2,048 个
1 MiB 文件，其余 workload 的 4,096 个 512 KiB 文件，总数据集 2 GiB。

- EXT4：128 MiB 页缓存，关闭 rNVPC/rTIO；
- Achilles：256 MiB NVM，其中 192 MiB 数据空间、32 MiB 元数据保留区，1 个 SATA
  virtqueue/IOThread/rTIO worker；
- NVLog：256 MiB NVM，使用独立 Linux NVLog 镜像和 1 个 SATA virtqueue/IOThread；
- 每轮都重新格式化 `/dev/sda4`，并执行同步、卸载和 `e2fsck -fn`。

## 中位数结果

| workload | EXT4 ops/s | NVLog ops/s | Achilles ops/s |
|---|---:|---:|---:|
| fileserver | 1,762.073 | 2,356.809 | 7,798.049 |
| varmail | 908.052 | 1,371.844 | 3,600.433 |
| webserver-10r1w | 5,151.308 | 8,897.572 | 10,038.274 |
| webserver-1r1w | 1,894.133 | 3,299.308 | 2,894.654 |

对应中位数带宽（MB/s）为：

| workload | EXT4 | NVLog | Achilles |
|---|---:|---:|---:|
| fileserver | 327.2 | 458.4 | 1,786.8 |
| varmail | 231.2 | 399.8 | 2,400.8 |
| webserver-10r1w | 2,066.0 | 3,667.7 | 4,195.2 |
| webserver-1r1w | 251.7 | 454.6 | 397.1 |

逐轮原始结果位于：

- `ext4-achilles/raw-results.csv` 和 `ext4-achilles/summary.csv`；
- `nvlog-corrected/raw-results.csv` 和 `nvlog-corrected/summary.csv`。

NVLog 首次尝试曾错误注入 Asterinas 版 Filebench，Linux 报告不可执行；该批次未计入结果。
正式 NVLog 数据使用其 Linux 版 `/usr/local/bin/filebench`，并保存于 `nvlog-corrected/`。
