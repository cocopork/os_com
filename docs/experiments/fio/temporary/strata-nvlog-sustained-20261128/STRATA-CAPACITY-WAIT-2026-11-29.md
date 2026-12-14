# Strata 前台容量等待分解（2026-11-29）

## 目的

测量 Strata 在持续 NVM-to-SSD migration 期间，前台写入因 operation log
空间不足而同步等待 digest 释放空间的时间，并计算其在前台写阶段中的占比。

## 配置

- 后端设备：真实 NVMe 分区 `/dev/nvme1n1p2`。
- 虚拟机：16 vCPU、16 GiB DRAM、8 个 virtio-blk 队列。
- NVM：1 GiB operation log、8 GiB shared NVM。
- 负载：16 GiB 顺序 append，128 KiB，单线程，共 131,072 次 `write()`。
- 插桩：启用 Strata 原生 `MLFS_PROFILE`，未修改核心代码。
- 前台总时间采用 `iotest` 的 main stats，不包含退出时剩余日志的 digest。

## 计时边界

`log_alloc()` 在日志环绕且剩余空间低于阈值时发出同步 digest 请求，随后在
`wait_on_digesting()` 中等待 KernFS 返回 digest ACK。Strata 原生计数器
`digest_wait_tsc` 累计的就是这段时间。

该指标直接测量的是等待 digest ACK 的时间，而不是单独的 migration 时间。KernFS 在
发送上一轮 digest ACK 后，才在同一个事件线程同步执行常规 migration。因此前台可以
暂时继续写入，但下一轮 digest 请求可能排在尚未结束的 migration 后面；这种排队会
间接进入下一次容量等待。此外，如果 digest 内部因 shared NVM 分配失败而强制
migration，相应时间也会直接进入本指标。现有内置计数器不能继续区分 digest 执行、
等待上一轮 migration 和 digest 内部强制 migration。

## 结果

| 指标 | 结果 |
|---|---:|
| 前台写阶段总时间 | 56.679 s |
| 容量同步等待累计时间 | 30.274 s |
| 容量等待占前台时间 | 53.41% |
| 摊销前台延迟 | 432.43 us/write |
| 摊销容量等待 | 230.98 us/write |
| 摊销非等待时间 | 201.45 us/write |
| 同步容量等待次数 | 18 |
| 单次容量停顿平均时间 | 1.682 s |
| 完整 migration 次数 | 21 |
| migration 数据量 | 8,945 MiB |
| 前台带宽 | 289.07 MiB/s |

容量等待不是均匀地附加到每次写入。131,072 次写入中，只有触发日志空间回压的少数
请求进入同步等待；18 次停顿平均持续约 1.682 秒。把总等待时间摊销到所有请求后为
230.98 us/write，占平均前台时间的 53.41%。因此 Strata 的前台延迟呈现明显的突发式
长尾，而不是每次写入都等待 migration。

Strata 同时报告 `log commit = 40.716 s`。该计时范围包含 `log_alloc()`，与容量等待
重叠，不能和 30.274 秒相加。

## 结论

在本轮满载单线程实验中，由 operation-log 容量回压触发的 digest/migration 等待是
Strata 前台写入的主要成本，占前台阶段约 53.4%。剩余约 46.6% 包括日志分配、数据与
日志头持久化、文件系统处理以及基准程序开销。若要进一步区分 digest 与 migration，
需要在 KernFS 收到请求、发送 ACK、进入 migration 和退出 migration 四个边界增加探针。

原始日志位于：
`/home/zn/asterinas-build-env/strata-capacity-latency-20261129/results/strata-profile-16g.log`。

