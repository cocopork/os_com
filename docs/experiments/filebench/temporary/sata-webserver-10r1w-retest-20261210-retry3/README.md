# Achilles Filebench SATA `webserver-10r1w` 五轮复测

## 配置

- 设备：`/dev/sda4`，SATA，1 virtqueue、1 IOThread、1 个 rTIO worker；
- workload：`webserver-10r1w`，16 个 Filebench 线程，4096 个 512 KiB 文件，数据集 2 GiB；
- 计时：每轮 60 秒，工作集在计时前预分配；
- Achilles：256 MiB NVM，其中 192 MiB 数据空间、32 MiB 元数据保留区；
- 镜像：`/home/zn/asterinas-build-env/filebench-formal-256m-20261209/source/`，哈希见
  `source.sha256`。每轮均重新格式化测试分区。

## 结果

| 轮次 | operations/s | MB/s | 平均延迟 (ms) |
|---:|---:|---:|---:|
| 1 | 9,736.660 | 4,045.9 | 1.620 |
| 2 | 8,698.308 | 3,583.9 | 1.803 |
| 3 | 9,620.073 | 3,997.5 | 1.636 |
| 4 | 9,262.245 | 3,841.3 | 1.715 |
| 5 | 9,036.007 | 3,738.6 | 1.741 |
| **均值** | **9,270.659** | **3,841.44** | — |
| **中位数** | **9,262.245** | **3,841.3** | **1.715** |

operations/s 的样本标准差为 424.843（变异系数 4.58%），范围为 8,698.308--9,736.660，
没有复现此前的 69,530 operations/s 高值。

逐点原始证据在本目录的 `sata-rnvpce-webserver-10r1w-r{1..5}/`，汇总数据见
`raw-results.csv`、`summary.csv` 和 `summary.txt`。

此前的 69,530--73,619 operations/s 样本使用的是 1 GiB NVM/512 MiB 数据缓存和
1.25 GiB 数据集，记录于 `filebench-full-20261126/raw/retest-low-metadata-20261208/`；
它与本次 256 MiB/2 GiB 配置不能直接合并。旧镜像在本次重跑时还因大元数据分配触发
`Failed to allocate a large slot`，因此未将其失败轮次计入结果。
