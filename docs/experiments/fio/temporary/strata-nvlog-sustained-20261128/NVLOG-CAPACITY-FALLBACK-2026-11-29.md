# NVLog 容量不足时的前台写入开销（2026-11-29）

> 本文记录1 GiB池下的极端容量压力实验。与Strata及thread-sweep配置对齐的9 GiB池结果见
> `NVLOG-CAPACITY-9G-2026-11-30.md`，不应将本文的884.37 us/write与9 GiB带宽结果直接比较。

## 目的

通过比较NVLog容量充足时的NVM写路径和容量不足时的SSD `fsync` fallback路径，快速
估算NVM空间不足给前台同步写带来的性能影响。

## 配置

- 后端：真实NVMe分区 `/dev/nvme1n1p2`，EXT4 journal模式。
- 负载：128 KiB顺序同步写，单线程，`psync`，每个请求执行一次 `fsync`。
- NVM路径：9 GiB NVPage池，16 GiB数据集；运行期间空闲空间保持在fallback阈值以上。
- 容量压力路径：1 GiB NVPage池，4 GiB数据集；记录进入底层EXT4 `fsync` fallback
  的请求次数和累计时间。

## 结果

| 指标 | NVM容量充足 | SSD `fsync` fallback |
|---|---:|---:|
| 平均请求延迟 | 337.41 us | 953.07 us |
| 128 KiB等效带宽 | 368.75 MiB/s | 131.16 MiB/s |
| 相对NVM路径 | 1.00x | 2.83x延迟 |

单次请求从NVM路径退化到SSD `fsync`后，平均增加615.66 us，等效带宽降低64.4%。

容量压力实验共执行32,768次写入，其中14,255次进入fallback，占43.50%。fallback累计
耗时13.586秒，占该轮29.067秒前台运行时间的46.74%。该轮整体带宽为140.92 MiB/s，
相比容量充足时的368.75 MiB/s下降61.79%。

## 结论

NVLog在NVM容量充足时能够以约337 us完成128 KiB同步写；容量不足后，请求退化为底层
SSD `fsync`，平均延迟增至约953 us。该差值可作为NVLog容量不足所带来的前台写入
惩罚：每个fallback请求增加约616 us，带宽由约369 MiB/s降至约131 MiB/s。

## 原始数据

- NVM容量充足：
  `/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/results/thread-sweep/nvlog/j1.log`
- 容量压力与fallback计数：
  `/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/results/nvlog-capacity-20261129/nvlog/j1.log`

