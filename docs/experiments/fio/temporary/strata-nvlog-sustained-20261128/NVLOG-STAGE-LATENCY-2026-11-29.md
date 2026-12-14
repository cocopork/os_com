# NVLog 写回与容量压力延迟分解（2026-11-29）

## 目的

分别测量 NVLog 页从 NVM 提交到 SSD 写回完成的后台迁移延迟，以及 NVM 空间不足对前台
同步写路径造成的影响。二者统计对象不同，不能拼接成单个 4 KiB 页的端到端回收延迟。

## 统计口径修正

原实验得到 `WB log commit -> compact reclaim = 16.555 s`。该值表示一个已写回页面继续
驻留在 NVM 中、直到周期性 compact 最终扫描并释放的时间，不表示前台线程阻塞 16.555
秒，也不表示 compact 处理一个 4 KiB 页需要 16.555 秒。

源码确认当前 NVLog 没有等待 NVM 空间的前台等待队列：

- `nvpc_fsync_range()` 发现空闲页低于池容量 10% 时，直接调用底层文件系统 `fsync`；
- `nvpc_get_new_page()` 耗尽时返回 `NULL`，不会等待 compact；
- compact 释放足够页面后，后续同步写才重新进入 NVM 日志路径。

因此，面向应用的正确指标是一次**容量压力区间**：从首个同步写因低空间不能进入 NVM
路径开始，到 compact 释放空间且首个后续同步写重新通过 NVM 路径完成为止。同时统计区间
内退化到底层 SSD `fsync` 的前台调用。

## 实验配置

### 页面迁移实验

- 设备：真实 NVMe 分区 `/dev/nvme1n1p2`；
- 负载：预分配 16 GiB 文件顺序覆盖写，128 KiB、单线程、buffered I/O、每请求 `fsync`；
- NVLog：9 GiB 池，默认 10 秒 compact 周期；
- fio 带宽：427.81 MiB/s。

### 容量压力实验

- 设备：真实 NVMe 分区 `/dev/nvme1n1p2`；
- 负载：4 GiB 顺序首次写，128 KiB、单线程、buffered I/O、每请求 `fsync`；
- NVLog：1 GiB 池，默认 10 秒 compact 周期；
- 工作集为池容量的 4 倍，确保触发 10% 低水位；
- 不执行 `e2fsck`。

## 结果

### WB log 提交到日志空间回收复测

使用 1 GiB NVLog 池、4 GiB 预分配文件顺序覆盖写、128 KiB 单线程同步写和默认 10 秒
compact 周期复测。fio 结束后继续等待 25 秒，确保 compactor 完成后续扫描。

| 阶段 | 平均延迟 | 最大延迟 |
|---|---:|---:|
| NVM commit -> writeback start | 33.508 ms | 342.570 ms |
| SSD writeback I/O | 6.066 ms | 19.245 ms |
| SSD completion -> WB log commit | 9.792 ms | 27.115 ms |
| WB log commit -> allocator-visible reclaim | 13.791 s | 32.665 s |
| NVM commit -> allocator-visible reclaim | 13.840 s | 32.980 s |

本轮得到 219,668 个完整页面样本。前三个迁移阶段合计平均为 49.366 ms；WB log 提交后
等待 compact 回收占整个页面生命周期的 99.64%。该比例表示后台驻留延迟，不表示
compactor 处理单页需要 13.791 秒。

compact 线程在完成全局扫描后休眠 10 秒。两次统计输出分别出现在 24.787 秒和 45.111 秒，
间隔 20.324 秒；按线程的 `scan -> sleep(10 s)` 循环结构扣除固定休眠后，下一轮全局扫描、
调度和统计输出合计约 10.324 秒。首次统计还包含启动后的无样本扫描和一次固定休眠，不能
将线程启动到首次输出的全部时间算作单轮扫描。结果仍表明该阶段的长延迟同时来自等待
下一轮扫描和全局扫描本身，而不是单条 WB log 的局部处理。

原始日志位于：
`/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/results/nvlog-reclaim-latency-20261129/nvlog/j1.log`。

### Compaction 单条记录本地处理

为排除扫描周期和全局遍历时间，将 compactor 的局部工作拆成两个连续处理片段：

1. 进入 WB entry 分支，到完成页状态查询、`abandoned_jid` 更新和 entry 状态更新；
2. 进入对应 WRITE entry 分支，到完成查询、有效性判断、`nvpc_free_page()` 和
   `WRFRE/WRCLR` 标记。

| 局部处理 | 样本数 | 平均延迟 | 最大延迟 |
|---|---:|---:|---:|
| WB entry 本地处理 | 437,624 | 122 ns | 81.714 us |
| 匹配 WRITE entry 并回收范围 | 218,799 | 760 ns | 240.369 us |

按一条 WB entry 和一次对应回收相加，局部服务时间平均为 **882 ns**。本轮 WB entry 被处理的
次数约为回收次数的两倍；按实际累计处理量除以回收页数，compactor 的局部工作约为
**1.00 us/页**。因此 14.758 秒的 `WB log commit -> reclaim` 延迟不来自单条记录处理，
而来自周期等待和全局日志遍历。

### 页面迁移

完整页样本中，NVM commit 到 WB log commit 平均为 26.014 ms：

| 阶段 | 平均延迟 | 迁移路径占比 |
|---|---:|---:|
| NVM commit -> writeback start | 16.634 ms | 63.94% |
| writeback start -> SSD completion | 1.702 ms | 6.54% |
| SSD completion -> WB log commit | 7.678 ms | 29.52% |

`WB log commit -> compact reclaim = 16.555 s` 仍可作为后台页面驻留或 GC 滞后指标，但不再
纳入前台可见延迟分解。

### 容量压力

| 指标 | 结果 |
|---|---:|
| 低空间首次触发 -> NVM 路径恢复 | 17.299 s |
| 进入 SSD fallback 的同步写 | 14,255 次 |
| 已完成 SSD fallback | 14,255 次 |
| fallback `fsync` 累计执行时间 | 13.586 s |
| 压力开始时空闲页 | 25,432 页 |
| NVM 路径恢复时空闲页 | 227,674 页 |

![NVLog写回与容量压力延迟分解](plots/nvlog-stage-latency-breakdown.png)

## 结论

1. SSD 数据写回本身平均仅 1.702 ms；页面迁移的主要毫秒级开销是等待 Linux writeback
   启动和提交 WB 日志。
2. 当前 NVLog 在空间不足时不是让前台等待 compact，而是把同步写退化到底层 SSD
   `fsync`。本轮低空间状态持续 17.299 秒，期间 14,255 次同步写全部走 fallback。
3. 16.555 秒的逐页 compact 数值反映页面驻留和周期扫描滞后；真正影响应用的是容量压力
   持续期间大量写入失去 NVM 快速路径。
4. 若未来把 fallback 改成显式空间等待，应另外记录 `wait_enter -> wakeup -> allocation_success`
   三个时间点；不能复用当前页面生命周期指标。

## 数据位置

- 页面生命周期原始日志：`/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/results/nvlog-stage-latency-20261129-r2/nvlog/j1.log`
- 容量压力原始日志：`/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/results/nvlog-capacity-20261129/nvlog/j1.log`
- 容量压力解析器：`/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/parse-nvlog-capacity.sh`
- 诊断内核：`/home/zn/asterinas-build-env/nvlog-capacity-20261129/`

