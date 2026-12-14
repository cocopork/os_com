# Strata、NVLog 与 Linux writeback 持续迁移快速实验（2026-11-28）

## 目的

将 NVM 容量提高到 GiB 级，并用超过 NVM 容量的数据集快速比较 Strata、NVLog
和 Linux buffered writeback 在持续向 SSD 写回时的吞吐。本实验用于判断迁移回收路径的
数量级，不作为论文正式数据。

## 配置

- 后端设备：真实 NVMe 分区 `/dev/nvme1n1p2`；每个测试对象前重新格式化或初始化。
- 虚拟机：16 vCPU、16 GiB DRAM、8 个 virtio-blk 队列；后端均为同一 NVMe 分区。
- 负载：16 GiB 顺序 append、128 KiB、单线程，每个对象快速测试一轮。
- Strata：1 GiB operation log、8 GiB shared NVM 和 64 GiB SSD 地址空间；NVM 由
  QEMU `memory-backend-memfd,prealloc=on` 提供两个 DEV-DAX namespace，启用原型默认的
  91% migration 高水线。
- NVLog：9 GiB 逻辑 NVPage 池，使用前一轮实验表现较好的 100 ms compact 周期；EXT4
  PageCache 所在 memcg 设置 `memory.high=136 MiB`、`memory.max=512 MiB`。
- Linux writeback：EXT4 buffered write，`fsync=0`，使用相同 memcg 限制，完成后执行
  一次 `sync`。
- NVLog 和 Linux 使用 fio；Strata 使用原型自带的 `iotest sw`。Strata 的 MLFS 路径不在
  末尾调用额外 `fsync`，写入由其 NVM log 协议提交。

Strata 与 NVLog 的 NVM 总预算均为 9 GiB，但内部用途不同：Strata 将其划分为 1 GiB
operation log 和 8 GiB shared NVM，NVLog 则将 9 GiB 全部配置为统一 NVPage 池。因此该
对比控制了总容量，不能解释为完全相同的内部缓存布局。

## 结果

Strata 输出中的 `MB` 由二进制字节数计算，以下统一记为 MiB/s。

| 系统 | 前台带宽 (MiB/s) | 前台/工具时间 (s) | 含退出处理或末尾 `sync` | 实际 SSD 写入 | 持续迁移证据 |
|---|---:|---:|---:|---:|---|
| Strata | 322.57 | 50.79 | 295.15 MiB/s（55.51 s） | 8.73 GiB | 20 轮完整 migration，NVM 在 91%--99.3% 间循环 |
| NVLog，100 ms compact | 200.75 | 81.62 | 末尾 `sync` 约 0.02 s | 20.00 GiB | NVPage 占用持续升降，PageCache writeback 周期性出现 |
| Linux writeback，`fsync=0` | 821.54 | 19.94 | 末尾 `sync` 小于 0.01 s | 19.97 GiB | 每秒采样持续出现 dirty/writeback 页面 |

按前台带宽计算，Linux writeback 分别是 Strata 的 2.55 倍和 NVLog 的 4.09 倍；Strata
是 NVLog 的 1.61 倍。

![持续迁移负载下的前台带宽](plots/sustained-migration-throughput.png)

## Thread sweep（2026-11-29）

补充测试固定总写入量为 16 GiB，块大小为 128 KiB，线程数依次为
1、2、4、8、16、32。NVLog使用默认10秒compact周期。

| 线程数 | Strata | NVLog | Linux writeback | NVMe raw device |
|---:|---:|---:|---:|---:|
| 1 | 267.29 | 368.75 | 893.45 | 991.47 |
| 2 | 304.14 | 400.46 | 1179.04 | 2110.80 |
| 4 | 456.38 | 676.63 | 1309.46 | 4978.43 |
| 8 | 401.44 | 843.28 | 1474.71 | 5572.79 |
| 16 | 381.08 | 1251.07 | 1834.10 | 5494.30 |
| 32 | 379.70 | 1440.10 | 1639.88 | 5497.99 |

单位为MiB/s。

![持续迁移负载的线程扩展性](plots/sustained-migration-thread-sweep.png)

NVMe raw在8线程达到约5.57 GiB/s，之后保持稳定。Linux writeback在16线程达到
1.83 GiB/s，32线程回落到1.64 GiB/s。NVLog从单线程368.75 MiB/s增长到32线程
1440.10 MiB/s。Strata在4线程达到456.38 MiB/s，继续增加线程后稳定在约380--401 MiB/s。

各Strata测试点完成19--21轮migration，合计迁移约8.94 GiB。NVLog的NVM占用峰值为
5.38--6.10 GiB，设备写入18.59--21.03 GiB；两者均在前台负载期间持续迁移数据。

## SATA单线程补充实验（2026-11-29）

保持16 GiB总写入量、128 KiB请求、单线程、16 vCPU、16 GiB DRAM和8个virtio-blk
队列不变，将后端替换为真实SATA SSD分区`/dev/sda4`。NVLog继续使用默认10秒compact
周期。

| 系统 | 带宽（MiB/s） |
|---|---:|
| Strata | 182.49 |
| NVLog | 286.65 |
| Linux writeback | 414.57 |
| SATA raw device | 256.81 |

![SATA持续迁移负载的单线程带宽](plots/sustained-migration-sata-one-thread.png)

Linux writeback的数值是fio计量阶段的前台带宽，测试结束后另行执行`sync`；SATA raw
device使用direct I/O。因此414.57 MiB/s高于单队列raw结果不表示文件系统超过设备的
持久化带宽上限。

## NVLog no-journal A/B实验（2026-11-29）

为判断JBD2是否是NVLog单线程带宽低于Linux writeback的主要原因，在NVMe
`/dev/nvme1n1p2`上交替运行三轮EXT4 journal和`^has_journal`。其余配置保持不变：
16 GiB顺序写、128 KiB、单线程、逐请求`fsync`、9 GiB NVLog池和默认10秒compact。
每轮均重新格式化并启动全新VM。

| 模式 | 三轮带宽（MiB/s） | 平均带宽 | 平均延迟 | P99平均值 |
|---|---|---:|---:|---:|
| EXT4 journal | 352.63 / 352.25 / 352.18 | 352.35 +/- 0.24 | 351.88 us | 1286.14 us |
| EXT4 no-journal | 384.48 / 361.43 / 388.87 | 378.26 +/- 14.74 | 328.21 us | 857.43 us |

no-journal将NVLog平均带宽提高7.35%，但仍只有Linux writeback单线程893.45 MiB/s的
42.34%。相对于fresh journal与Linux writeback之间541.09 MiB/s的差距，关闭journal
只缩小了25.91 MiB/s，即4.79%。JBD2会增加开销，但不是NVLog与Linux writeback之间
主要的性能差距。下一步应分解NVLog前台NVM复制和持久化、per-inode log锁与日志提交、
writeback完成记账以及compact扫描，而不是继续优化JBD2。

## NVLog预分配覆盖写实验（2026-11-29）

为隔离首次写的数据块分配和文件元数据更新，每轮先使用direct I/O顺序写入16 GiB文件并
执行`sync`，重新挂载并启用NVLog后，再计量同一文件上的16 GiB顺序覆盖写。计量阶段继续
使用128 KiB、单线程、逐请求`fsync`、EXT4 journal和默认10秒compact。按快速实验约定，
本轮不执行`e2fsck`。

| 场景 | 三轮带宽（MiB/s） | 平均带宽 | 平均延迟 | P99平均值 | 设备写入量均值 |
|---|---|---:|---:|---:|---:|
| 首次append | 352.63 / 352.25 / 352.18 | 352.35 +/- 0.24 | 351.88 us | 1286.14 us | 20.24 GiB |
| 预分配顺序覆盖 | 484.73 / 499.07 / 523.73 | 502.51 +/- 19.73 | 246.80 us | 817.83 us | 16.83 GiB |

预分配覆盖将带宽提高42.62%，平均延迟降低29.86%，设备写入量减少约3.41 GiB。这证明
首次写路径中的块分配、extent插入、inode扩展及其元数据I/O是重要成本。该实验同时消除
了整组首次分配操作，不能把全部收益归因于单个分配函数。

覆盖写仍只有Linux writeback单线程带宽的56.24%，剩余差距为390.93 MiB/s。以fresh
journal append到Linux writeback的541.09 MiB/s差距为基准，预分配覆盖消除了其中
27.75%。剩余开销主要应继续从NVLog的PageCache到NVM复制与持久化、日志提交、writeback
完成记账和compact路径中分解。

### Strata

Strata 完成了 20 轮 NVM-to-SSD migration，日志报告合计迁移 8,942 MiB，块设备计数器
记录 8.73 GiB 实际 SSD 写入。shared NVM 多次从约 99.3% 回落到 91%，测试结束时仍有
7.27/7.99 GiB 数据由 NVM 保存，符合分层文件系统无需在退出前将全部权威数据同步到
SSD 的设计。

本轮 16 GiB 测试正常退出，没有复现 128 MiB 小容量实验中多次 log 环绕后出现的设备
身份混淆或越界访问。这说明增大 NVM 能绕开该原型的小容量环绕缺陷，但单轮快速实验
不能证明缺陷已经被修复。

### NVLog

NVLog 的 9 GiB 池并未接近满载：82 个一秒采样中的峰值为 110,222 页，即约
430.6 MiB，平均约 299.7 MiB。100 ms compact 足够积极，日志不断被转交给 Linux
writeback，因此池占用保持较低；与此同时，块设备累计写入 20.00 GiB，证明后台迁移
贯穿整个 16 GiB 前台负载。

因此，这一轮表示“持续迁移负载”，而不是“NVLog 池容量饱和”。在池未满的情况下仍只
达到 200.75 MiB/s，说明主要限制已经不是 9 GiB 容量，而是同步写日志生成、compact
扫描/记账，以及依赖 PageCache writeback 后才能回收日志的组合开销。

### Linux writeback

Linux 基线在约 128 MiB PageCache 预算下持续施加回压，dirty 峰值约 14.9 MiB，
writeback 峰值约 10.3 MiB。末尾 `sync` 在 10 ms 计时分辨率内完成，且设备累计写入
19.97 GiB，因此 821.54 MiB/s 不是只由 DRAM 吸收得到的短时带宽。

## 解释边界

Linux `fsync=0` 不提供 NVLog 和 Strata 的“写返回即由 NVM 持久保存”语义。它是后台
写回能力上限，用于量化混合系统迁移路径相对原生 writeback 的额外开销，不是语义等价
的同步写对照。

三个对象各只运行一轮，结果适合快速定位数量级和决定后续实验，不适合报告误差范围或
直接写入论文。NVLog 若要专门测“池接近满载”的状态，需要降低 compact 频率；但那会
同时改变回收策略，不应与本轮 100 ms 稳态结果混为一个变量。

## 正确性与原始数据

- Strata workload 和 guest 均以状态 0 退出。
- NVLog 与 Linux 均完成正常卸载，宿主侧 `e2fsck -fn` 返回 0。
- 原始输出、实验镜像、guest 脚本和运行脚本位于
  `/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/`。
- 原始 Strata 仓库 `/mnt/data/zn/Rust_EXT4/strata` 未被修改；兼容性改动只存在于实验
  副本中。
