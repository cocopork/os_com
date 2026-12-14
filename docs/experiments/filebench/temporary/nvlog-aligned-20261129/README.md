# NVLog 对齐配置复测（2026-11-29）

## 配置

- 设备：`/dev/nvme1n1p2`
- workload：fileserver、varmail、webserver-10r1w、webserver-1r1w
- 每个 workload 独立重复 3 次
- 16 个 Filebench 线程，60 秒计量
- 数据集：1.25 GiB
- DRAM data cache：64 MiB
- NVLog data cache：512 MiB；NVDIMM 总容量 1 GiB
- NVMe：8 virtqueue、8 IOThread
- 每点重新格式化，结束后执行 `sync`、NVLog close、卸载和 `e2fsck -fn`

以上参数与 `nvme-full-matrix-sparse-fix-20261129` 中的 Achilles 测试对齐。

## NVLog 结果

下表为三轮算术平均值。

| workload | ops/s | MiB/s | 平均延迟 |
| --- | ---: | ---: | ---: |
| fileserver | 10,728.9 | 3,920.0 | 1.487 ms |
| varmail | 4,305.6 | 5,458.4 | 3.710 ms |
| webserver-10r1w | 30,673.6 | 16,836.3 | 0.520 ms |
| webserver-1r1w | 18,742.1 | 4,373.4 | 0.852 ms |

12/12 个测试点均完成 Filebench、同步、关闭、卸载和文件系统检查，所有
`e2fsck.status` 均为 0。

## 与 Achilles 对比

Achilles 数据取自同配置测试
`../nvme-full-matrix-sparse-fix-20261129`。为了完整比较 Filebench 阶段，以下
Achilles 均值包含 workload 已完成、但随后同步或 metadata cutover 失败的轮次。

| workload | Achilles ops/s | NVLog ops/s | NVLog 相对差距 | Achilles 延迟 | NVLog 延迟 |
| --- | ---: | ---: | ---: | ---: | ---: |
| fileserver | 9,928.7 | 10,728.9 | +8.1% | 1.622 ms | 1.487 ms |
| varmail | 2,595.3 | 4,305.6 | +65.9% | 6.153 ms | 3.710 ms |
| webserver-10r1w | 30,945.4 | 30,673.6 | -0.9% | 0.513 ms | 0.520 ms |
| webserver-1r1w | 10,561.4 | 18,742.1 | +77.5% | 1.504 ms | 0.852 ms |

两者在 fileserver 和读密集型 webserver-10r1w 上接近。NVLog 在 varmail 和
webserver-1r1w 上明显领先，差距集中在同步写密集和读写均衡负载。

完整收敛口径下，NVLog 为 12/12；Achilles 为 7/12。Achilles 的 5 个失败点
均已完成 Filebench，其中 3 点在同步阶段连续堆分配失败，2 点在 metadata cutover
时发现非 clean PageCache 槽位。

## 文件

- `raw-results.csv`：12 个单点原始汇总
- `summary.csv`：按 workload 聚合的中位数、均值和范围
- `summary.txt`：文本摘要
- 各测试点目录：`case.json`、`result.json`、QEMU 日志和 `e2fsck` 证据

