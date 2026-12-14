# NVLog 9 GiB池容量压力分解（2026-11-30）

## 目的

在与单线程thread-sweep一致的9 GiB NVPage池和16 GiB数据集下，重新测量NVLog的
前台带宽与容量不足开销，修正此前将1 GiB极端压力实验与9 GiB带宽结果并列比较的问题。

## 配置

- 后端：真实NVMe分区`/dev/nvme1n1p2`，EXT4 journal模式。
- 虚拟机：32 vCPU、16 GiB DRAM、8个virtio-blk队列。
- NVM：2,359,296个4 KiB NVPage，即9 GiB数据池。
- 负载：16 GiB顺序append，128 KiB，单线程，`psync`，每个请求执行一次`fsync`。
- compact：NVLog默认10秒周期。
- 插桩：记录容量压力区间、fallback请求数和fallback累计执行时间。

## 结果

| 指标 | 结果 |
|---|---:|
| 前台带宽 | 346.85 MiB/s |
| 原thread-sweep带宽 | 368.75 MiB/s |
| 相对差异 | -5.94% |
| 平均请求延迟 | 358.36 us/write |
| 总请求数 | 131,072 |
| 容量压力episode | 3 |
| fallback请求数 | 11,911（9.09%） |
| fallback累计时间 | 10.801 s |
| fallback摊销延迟 | 82.41 us/write |
| 非fallback摊销延迟 | 275.95 us/write |
| fallback延迟占比 | 23.00% |

三次容量压力区间合计15.550秒。该时间表示从低空间状态开始到compact释放空间的墙钟
区间，其中前台仍可能执行NVM写入或fallback，因此不能直接除以请求数并作为附加延迟。
延迟分解采用fallback函数的累计执行时间10.801秒，除以全部131,072次写入，得到
82.41 us/write；再从fio平均请求延迟358.36 us中扣除，得到275.95 us/write。

## 结论

9 GiB配置下，NVLog保持346.85 MiB/s，与此前368.75 MiB/s处于同一性能水平。容量压力
仍然产生可观开销，但其占平均前台延迟的23.00%，明显低于1 GiB极端压力实验的46.88%。
更新后的延迟关系也与带宽一致：NVLog的358.36 us/write低于Strata的432.43 us/write。

## 原始数据

- 串口日志：
  `/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/results/nvlog-capacity-9g-20261130/nvlog/j1.log`
- episode数据：`nvlog-capacity-9g-episodes.csv`。
- 运行脚本：
  `/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/run-nvlog-capacity-9g.sh`。
