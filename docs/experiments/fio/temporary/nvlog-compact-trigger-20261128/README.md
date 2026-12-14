# NVLog compact 触发策略快速实验（2026-11-28）

## 目的

快速判断 NVLog 默认每 10 秒扫描 inode logs 是否限制同步写吞吐，并与不经过
NVLog 同步写路径的 Linux buffered writeback（`fsync=0`）比较。

## 配置

- 设备：真实 NVMe 分区 `/dev/nvme1n1p2`；每个测试点前重新格式化 EXT4。
- 虚拟机：Linux 5.15.125 NVLog 内核，64 vCPU，8 GiB DRAM。
- NVM 数据池：128 MiB（`nvpc_pages=32768`）。
- PageCache：memcg `memory.high=136 MiB`，目标约 128 MiB。
- fio：2 GiB 顺序 append，`bs=128 KiB`，`numjobs=1`，buffered I/O。
- 重复次数：`100 ms`、`10 ms` 和 `1 ms` 各 3 轮，其余测试点各 1 轮；
  本实验只用于快速判断趋势。
- 正确性检查：全部测试完成正常卸载，宿主侧 `e2fsck -fn` 均通过。

`WB-event-driven` 是最直接的实验实现：每当持久化 WB completion entry 后唤醒
compact 线程；一个 pending bit 合并尚未被线程消费的唤醒，但不设置最小批处理时间。
compact 本身仍扫描全部 inode logs。

## 结果

| 模式 | 轮数 | fio 阶段带宽 (MiB/s) | 含末尾 sync (MiB/s) | 平均延迟 (us) | P99 (us) | NVLog 峰值页数 |
|---|---:|---:|---:|---:|---:|---:|
| NVLog, 10 s | 1 | 88.07 | 83.59 | 1414.64 | 3981.31 | 28,852 |
| NVLog, 1 s | 1 | 117.80 | 110.40 | 1017.78 | 4358.14 | 29,085 |
| NVLog, 100 ms | 3 | 292.82 +/- 8.05 | 260.48 | 425.24 | 2430.29 | 25,852 |
| NVLog, 10 ms | 3 | 251.73 +/- 27.06 | 217.31 | 498.46 | 12298.92 | 19,833 |
| NVLog, 1 ms | 3 | 236.27 +/- 30.18 | 210.50 | 532.89 | 15772.33 | 16,282 |
| NVLog, WB-event-driven | 1 | 38.50 | 37.99 | 3220.80 | 38010.88 | 27,361 |
| Linux writeback, `fsync=0` | 1 | 677.02 | 503.19 | 184.34 | 544.77 | 0 |

毫秒级三个测试点的各轮 fio 带宽如下：

| 间隔 | 第 1 轮 | 第 2 轮 | 第 3 轮 | 均值 |
|---|---:|---:|---:|---:|
| 100 ms | 300.69 | 284.60 | 293.16 | 292.82 |
| 10 ms | 282.68 | 232.54 | 239.98 | 251.73 |
| 1 ms | 270.51 | 213.51 | 224.78 | 236.27 |

原始输出位于：
`/home/zn/asterinas-build-env/nvlog-compact-trigger-20261128/results/`。

## 初步结论

1. compact 周期是当前 NVLog 同步写的重要反压来源。将周期由 10 秒缩短到
   100 毫秒后，fio 阶段平均吞吐提高约 3.33 倍，平均延迟降至原来的约 30%。
2. 性能不会随着间隔无限缩短而单调提高。`10 ms` 和 `1 ms` 的平均吞吐分别比
   `100 ms` 低 14.0% 和 19.3%，P99 延迟则显著增加。更频繁的全 inode-log 扫描
   减少了 NVM 占用，却带来了扫描、持久化记账和 inode log 锁竞争；本配置下的
   较优平衡点在约 100 毫秒，而不是 1 毫秒。
3. 100 毫秒仍只达到 `fsync=0` fio 阶段吞吐的约 43.3%。因此扫描周期可以解释
   一部分差距，但不能解释 NVLog 与 Linux writeback 的全部差距；同步写日志生成、
   NVM 持久化以及依赖 PageCache writeback 才能失效日志仍有显著成本。
4. 朴素 WB-event-driven 策略更差。原因不是事件通知本身，而是每个完成事件都可能
   触发一次全 inode-log compact；持续写回期间 pending bit 很快再次置位，导致近似连续
   全量扫描。可行的事件驱动设计必须加入合并窗口、按 inode/范围维护待回收队列，或
   只扫描产生 WB completion 的日志，而不能把“发生事件”等同于“立即全局扫描”。
5. `fsync=0` 的含末尾 sync 带宽为 503.19 MiB/s，低于 fio 阶段的 677.02 MiB/s，
   说明 fio 运行期间仍积累了一部分 dirty PageCache；该对象表示 Linux 异步 writeback
   基线，不提供 NVLog 同步 write 的返回即持久语义。

由于长间隔、事件驱动和 `fsync=0` 测试点仍只有一轮，本结果适合决定下一步机制和
实验方向，不应直接作为论文数据。
