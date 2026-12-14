# 256 MiB NVM、2 GiB数据集NVMe结果

本轮仅重新测试NVMe。每个workload运行3轮，表中使用Filebench吞吐中位数；SATA未纳入
本轮矩阵，总图中的SATA柱仍来自既有历史结果。

## 配置

- 16个Filebench线程，固定大小2 GiB文件集，计量60秒；
- Achilles：256 MiB NVM，其中数据上限192 MiB、元数据保底32 MiB；
- NVLog：256 MiB统一NVPC池，数据页、WB log和控制记录共享；
- EXT4：128 MiB PageCache上限；Achilles和NVLog的DRAM数据缓存目标为64 MiB；
- NVMe：8个virtqueue和8个IOThread；Achilles使用8个rTIO worker。

## 吞吐结果

| workload | EXT4 (ops/s) | NVLog (ops/s) | Achilles (ops/s) |
| --- | ---: | ---: | ---: |
| fileserver | 4,240 | 13,589 | 3,418 |
| varmail | 2,477 | 5,129 | 6,455 |
| webserver 10R:1W | 18,238 | 33,713 | 5,573 |
| webserver 1R:1W | 5,798 | 21,533 | 1,690 |

Achilles的fileserver三轮波动较大，为1,286--4,009 ops/s；表中3,418 ops/s是中位数。
其余Achilles workload三轮结果相对集中。

## 完整性与产物

- EXT4与Achilles共24个点、NVLog共12个点均生成`result.json`并通过后置`e2fsck -fn`；
- Achilles镜像使用`rnvpc_size=256M rnvpc_meta_reserve=32M rnvpc_data_limit=192M`；
- ISO SHA-256：`2b1b5b7b3f2e054b350fc9da7f4a53d2eafd24f5f3d79716601697a2a6fa3836`；
- 新NVMe结果位于`raw/retest-256m-2g-nvme-20261209/`；
- 汇图为[`plots/filebench-ops-reference.png`](plots/filebench-ops-reference.png)。

绘图脚本从本轮目录读取NVMe数据，从`raw/retest-low-metadata-20261208/`读取旧SATA
数据，两种配置不得在数值分析中视为同一实验矩阵。
