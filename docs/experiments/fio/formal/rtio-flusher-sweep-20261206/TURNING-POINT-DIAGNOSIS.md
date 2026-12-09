# Achilles-16F append thread-sweep 转折点诊断

日期：2026-12-07

## 结论

`Achilles-16F` 在 12 jobs 之后的下降可以稳定复现，不是单个异常测试点。首要原因是
inode 到 rTIO worker 的分配失衡；16 个 worker 全部活跃后，未隔离的 rTIO 内核线程与
前台写线程发生调度和共享数据结构竞争，进一步放大了前台 `write plan` 与 `commit` 延迟。
块设备提交和完成路径的每页耗时基本不变，不支持“NVMe 队列已饱和”这一解释。

## 生产镜像复现

使用正式实验的镜像和配置，分别对 12 jobs 和 20 jobs 额外运行 5 次：

| jobs | 带宽均值 | 标准差 | CV | 平均延迟 | P99 延迟 |
|---:|---:|---:|---:|---:|---:|
| 12 | 1242.90 MiB/s | 111.91 MiB/s | 9.00% | 31.37 us | 52.48 us |
| 20 | 804.82 MiB/s | 114.90 MiB/s | 14.28% | 72.70 us | 119.09 us |

20 jobs 相比 12 jobs：

- 带宽下降 35.2%；
- 平均延迟增加 132%；
- P99 延迟增加 127%；
- 5 个 20-jobs 样本全部低于 5 个 12-jobs 样本。

原始测试产物位于：

```text
/home/zn/asterinas-build-env/rtio-flusher-16f-turning-points-20261207/
```

## 延迟分解

插桩会降低绝对带宽，因此下面只比较同一插桩镜像下的阶段变化：

| 阶段 | 12 jobs | 20 jobs | 变化 |
|---|---:|---:|---:|
| 前台 write 总计 | 69.42 us/page | 109.25 us/page | +57% |
| write plan | 9.50 us/page | 19.53 us/page | +106% |
| write commit | 41.50 us/page | 60.55 us/page | +46% |
| redirect 发布 | 10.91 us/page | 16.85 us/page | +54% |
| inode slot 发布 | 11.41 us/page | 13.58 us/page | +19% |
| 易失状态收尾 | 8.79 us/page | 13.85 us/page | +58% |
| rTIO candidate select | 0.171 us/page | 0.124 us/page | -27% |
| rTIO target prepare | 0.181 us/page | 0.152 us/page | -16% |
| rTIO data submit | 2.752 us/page | 2.813 us/page | +2% |
| rTIO completion | 0.492 us/page | 0.256 us/page | -48% |
| rTIO flush round | 3.113 us/page | 3.101 us/page | 基本不变 |

容量等待在两组实验中均为 0。新增延迟发生在前台软件路径，不在 SSD BIO 提交、完成或
容量回收等待中。

## worker 分配失衡

12 jobs 时，worker 0--11 各迁移约 262144 页，即每个 worker 负责一个 1 GiB 文件；
worker 12--15 没有数据。20 jobs 的三轮插桩实验均出现热点 worker：

| 轮次 | 热点分布 | 其余 worker |
|---:|---|---|
| 1 | worker 14/15 各约 786k 页，约 3 个文件 | 多数约 262k 页 |
| 2 | worker 13 约 786k 页；worker 14/15 各约 524k 页 | 多数约 262k 页 |
| 3 | worker 13/15 各约 786k 页，约 3 个文件 | 多数约 262k 页 |

fio 等待所有文件完成。负载较轻的 worker 提前退出后，测试后半程只剩少量热点 worker，
并行队列数量下降，整体带宽由最慢 worker 决定。

代码原因是 `MigrationWorkerState::load()` 只统计 queued、in-flight 和
completion-pending 页，不统计已经绑定的 inode 数；新 inode 到来时，某个 worker
可能恰好已清空页队列，于是再次被选中。inode 一旦持续产生 dirty entry，现有 rebalance
条件又很难允许其换 owner。

## 调度放大因素

当前 virtio queue forwarder 有独立 CPU 亲和性，但 `start_nv_migration()` 创建的 rTIO
worker 没有设置 `cpu_affinity`。16 个 worker 全部活跃时，它们可以与 fio 前台线程运行在
同一 CPU 集合。此外，每批 owner completion 会调用全局 `request_nv_migration()`，扫描并
尝试唤醒全部 worker。这与前台各阶段普遍变慢一致，但当前实验尚未直接记录每个 rTIO
worker 的运行 CPU，因此将其列为已由代码确认的放大机制，而不单独视为已量化根因。

## 后续修复顺序

1. 修复 inode 初始分配：worker load 至少纳入 `owned_inodes`，或者对新 inode 使用负载
   约束的轮转分配，避免 20 个文件形成 `3/3/1/...` 分布。
2. 为 rTIO worker 设置独立 CPU 集合，和 User/Virtio 角色隔离，再复测 12/16/20 jobs。
3. 将 owner completion 的全局唤醒改为 owner/有完成结果的 worker 定向唤醒；全局唤醒只
   保留给容量压力和显式全局同步。
4. 若上述修复后 `write plan` 仍随线程数翻倍，再细分当前未单独计时的
   `snapshot_ssd_extents()`；它目前每次写都会遍历该 inode 的 SSD extent tree 并构造快照。

## `owned_inodes` 修复后的复测

2026-12-07 按上述第 1 项实现了动态 inode 绑定：worker 压力定义为
`queued + in-flight + completion-pending + owned_inodes * 1024`；空闲 worker 仅在源、目标
压力差达到一个迁移批次时接管完整 inode，且不会迁移已有 in-flight、completion-pending
或 reclaim-pending 工作的 inode。

正式 16F 配置下，对 12/20 jobs 各复测 3 轮：

| jobs | 修复前带宽 | 修复后带宽 | 修复前平均延迟 | 修复后平均延迟 |
|---:|---:|---:|---:|---:|
| 12 | 1242.90 MiB/s | 1195.81 MiB/s | 31.37 us | 34.41 us |
| 20 | 804.82 MiB/s | 781.89 MiB/s | 72.70 us | 72.44 us |

修复后 20 jobs 的 worker 分布已经收敛到理论上的 `2/2/2/2/1/...`：4 个 worker 各迁移
约 524288 页，其余 12 个 worker 各迁移约 262144 页，不再出现修复前的 `3/3/1/...`。
然而 20 jobs 的带宽和平均延迟没有改善，且仍显著差于 12 jobs。因此，inode 分配失衡是
可复现的调度缺陷，但不是本次 20-jobs 性能转折的主要原因；后续应转向 CPU 调度/全局唤醒
以及前台 `write plan`、`commit` 的共享路径。

原始结果位于：

```text
/home/zn/asterinas-build-env/rtio-flusher-owner-balance-20261207/
```

## 64/72 vCPU 单变量验证

为验证 16F 在 64-vCPU 虚拟机中是否受 Kernel 角色 CPU 数量限制，使用同一份修复后的
16F 镜像，仅将 QEMU `-smp` 从 64 改为 72。两组均保留 16 个 rTIO worker、16 个
virtqueue/QEMU IOThread、128 MiB NVM 池和相同 fio append 配置；每个测试点重复 3 轮。

CPU 隔离策略在 64 vCPU 下为 32 个 User CPU、13 个 Kernel CPU 和 16 个 Virtio CPU；
72 vCPU 下为 36 个 User CPU、17 个 Kernel CPU 和 16 个 Virtio CPU。因此，本实验确实
为 rTIO worker 增加了 4 个可调度 Kernel CPU，而没有改变块设备队列数量。

| jobs | 64-vCPU 带宽 | 72-vCPU 带宽 | 带宽变化 | 64-vCPU 平均延迟 | 72-vCPU 平均延迟 | 64/72-vCPU P99 |
|---:|---:|---:|---:|---:|---:|---:|
| 16 | 853.21 MiB/s | 639.88 MiB/s | -25.0% | 55.97 us | 60.53 us | 76.29 / 106.50 us |
| 20 | 781.89 MiB/s | 445.05 MiB/s | -43.1% | 72.44 us | 83.85 us | 107.01 / 220.16 us |
| 32 | 658.73 MiB/s | 525.47 MiB/s | -20.2% | 120.36 us | 150.21 us | 406.19 / 408.92 us |

增加到 72 vCPU 没有缓解 16F 的多线程下降，三个测试点的带宽均下降，平均延迟均上升。
因此，“64 vCPU 只留下 13 个 Kernel CPU，导致 16 个 rTIO worker 无法并行”不是该转折的
主要原因。当前实验只能说明更多 guest vCPU 会引入额外运行时开销；要区分星绽调度器的
全局开销、更多 vCPU 的定时器/IPI 开销和宿主 QEMU vCPU 线程竞争，需要单独记录各 vCPU
运行时间、调度等待和跨 CPU 唤醒，不能由本次吞吐结果直接归因。

原始结果位于：

```text
/home/zn/asterinas-build-env/rtio-flusher-owner-balance-20261207/results
/home/zn/asterinas-build-env/rtio-flusher-vcpu-sweep-20261207/smp72
```

## rTIO 调度、唤醒与 CPU 分布重插桩（受扰结果）

随后在 64-vCPU、16F 配置下增加完整 pipeline profile，对 16/20/32 jobs 各运行一轮。
该镜像仍包含前台逐页阶段计时；事后的 8F/16F 对照发现，它把原本约 1.0--1.2 GiB/s
的 8F 路径压低到约 640 MiB/s，掩盖了两种 worker 配置之间的差异。因此，本节数据只保留
为历史定位记录，不再用于判断 8F/16F 迁移伸缩性；下一节低开销实验取代其机制结论。

| jobs | 唤醒到服务平均延迟 | 唤醒合并率 | rTIO 持续迁移带宽 | 活跃迁移 worker 峰值 |
|---:|---:|---:|---:|---:|
| 16 | 155.1 us | 3.9% | 620.0 MiB/s | 7 |
| 20 | 168.9 us | 5.9% | 652.6 MiB/s | 7 |
| 32 | 144.2 us | 5.8% | 648.5 MiB/s | 7 |

唤醒到服务延迟没有随 jobs 增长，迁移吞吐也保持稳定。所有测试中同时执行迁移轮次的
worker 峰值只有 7，低于现有 13 个 Kernel CPU。因此，没有证据表明 32 jobs 的下降来自
rTIO worker 等待 CPU。

worker 实际不会在 Kernel CPU 集合内迁移。worker 0/13、1/14、2/15 分别共享 CPU
32、33、34；worker 3--12 分别固定在 CPU 35--44。该放置方式证明 16F 在 64 vCPU 下有
三组 worker 共享 CPU，但它在 16/20/32 jobs 中保持不变，且迁移吞吐没有下降，因此只能
解释固定的并行度上限，不能解释高 jobs 点的额外退化。

每个迁移批次约产生 17--18 次 directed wake：

| jobs | directed wake | 迁移批次 | wake/批次 |
|---:|---:|---:|---:|
| 16 | 70,684 | 4,097 | 17.25 |
| 20 | 90,472 | 5,121 | 17.67 |
| 32 | 145,300 | 8,192 | 17.74 |

原因是每个 owner completion 在释放 in-flight 计数后调用全局 `request_nv_migration()`，
后者扫描并尝试唤醒全部 16 个 worker。重复请求仅有约 4%--6% 被 `pending` 合并，因此大多数
唤醒确实到达 worker。这是固定的 16 倍唤醒放大，但 wake/批次没有随 jobs 增加，且前台
`nv_commit_migration_notify` 仅从 2.14 us/call 增至 3.87 us/call，不是主要转折来源。

同一 profile 直接把退化定位到前台：

| 阶段 | 16 jobs | 20 jobs | 32 jobs | 16→32 增量 |
|---|---:|---:|---:|---:|
| 前台 write 总计 | 89.87 us | 109.32 us | 173.94 us | +84.07 us |
| write plan | 13.92 us | 19.09 us | 33.41 us | +19.49 us |
| write commit | 51.69 us | 60.54 us | 91.83 us | +40.14 us |
| redirect 发布 | 13.94 us | 16.54 us | 25.94 us | +12.00 us |
| inode slot 发布 | 12.46 us | 13.06 us | 14.62 us | +2.16 us |
| 易失状态收尾 | 11.57 us | 14.19 us | 23.59 us | +12.02 us |
| rTIO flush | 3.50 us/page | 3.81 us/page | 3.22 us/page | -0.28 us/page |

16 条 virtqueue 的 descriptor wait 均为 0；每队列最大在途请求随负载从 5 增至 15、16，
没有出现队列描述符不足。这些阶段数值说明完整 profile 下前台调用变慢，但不能据此断言
生产路径的主要瓶颈位于前台 write plan。低开销复测表明，rTIO 批次碎片化和容量压力下
的全局唤醒会直接降低迁移吞吐，并反过来延长前台写入。

原始结果位于：

```text
/home/zn/asterinas-build-env/rtio-scheduler-profile-20261207/
```

## 8F/16F 低开销单变量验证

为避免逐页 profile 改变系统瓶颈，只保留 worker/批次级计数，关闭全部前台阶段计时。
使用同一提交、64 vCPU、16 virtqueue、128 MiB NVM 池和 NVMe 后端，对 8F/16F 的
16/20/32 jobs 各运行 3 轮；每个 job 顺序 append 1 GiB。

### 端到端与迁移吞吐

| jobs | 8F FIO | 16F FIO | 变化 | 8F data BIO | 16F data BIO | 变化 |
|---:|---:|---:|---:|---:|---:|---:|
| 16 | 1035.0 MiB/s | 961.9 MiB/s | -7.1% | 1028.4 MiB/s | 949.8 MiB/s | -7.6% |
| 20 | 1130.5 MiB/s | 878.4 MiB/s | -22.3% | 1123.4 MiB/s | 866.6 MiB/s | -22.9% |
| 32 | 1118.8 MiB/s | 744.6 MiB/s | -33.4% | 1111.6 MiB/s | 740.1 MiB/s | -33.4% |

`data BIO` 按首个数据 BIO 提交到最后一个数据 BIO 完成的时间窗计算，不包含最终
metadata durability 和 clean-page reclaim。它与 FIO 带宽几乎同比下降，说明 16F 的
首要差距已经出现在持续数据迁移阶段，而不是只发生在测试结束后的同步收尾。
20-jobs 的 16F 三轮存在一次 579.2 MiB/s 的低值；32-jobs 的结论更稳定：16F 三轮
为 828.2/708.2/697.4 MiB/s，均低于 8F 三轮的 1165.3/1044.1/1147.0 MiB/s。

### 批次与设备利用率

| jobs | 配置 | candidate 页/轮 | 页/BIO | epoch 批次 | 平均在途 BIO | 峰值在途 BIO |
|---:|:---:|---:|---:|---:|---:|---:|
| 16 | 8F | 1012.2 | 515.5 | 1.05 | 1.52 | 10.7 |
| 16 | 16F | 432.9 | 340.4 | 2.30 | 8.13 | 86.3 |
| 20 | 8F | 991.5 | 508.2 | 1.07 | 1.80 | 33.0 |
| 20 | 16F | 494.9 | 336.1 | 2.39 | 11.90 | 111.3 |
| 32 | 8F | 982.8 | 501.8 | 1.09 | 1.87 | 30.3 |
| 32 | 16F | 336.3 | 261.5 | 3.54 | 21.07 | 171.7 |

16F 并非没有提供足够请求：32 jobs 的平均在途 BIO 是 8F 的 11.3 倍，峰值是 5.7 倍，
但迁移吞吐反而低 33.4%。问题是工作被拆碎：candidate 轮次从约 8.5k 增至 25.6k，
每轮页数下降 65.8%，每个 BIO 的页数下降 47.9%。16F 把 inode/dirty entry 分散给更多
owner worker，而跨 worker 没有再次合并 candidate 或数据 BIO，因此更多并发转化为更多
小批次，而不是更大的设备吞吐。

两个配置的 epoch 仍约为 1.1k 页，且 16F 的 flush/GiB 没有增加（32 jobs 为 225.1，
8F 为 244.5）。因此，本次退化不是“更多 worker 发出更多 SSD flush”，而是同一个
durability epoch 内聚合了更多、更小的 worker batch，数据 BIO 在进入 epoch 前已经碎片化。

### 容量压力与全局唤醒反馈

| jobs | 配置 | 压力 candidate 轮次 | wake 请求/页 | 唤醒合并率 | wake→service | leader 失败率 |
|---:|:---:|---:|---:|---:|---:|---:|
| 16 | 8F | 35 | 0.035 | 62.3% | 241.7 us | 8.3% |
| 16 | 16F | 5867 | 0.929 | 93.5% | 253.4 us | 85.8% |
| 20 | 8F | 188 | 0.061 | 70.2% | 309.0 us | 8.9% |
| 20 | 16F | 6545 | 0.774 | 94.7% | 301.3 us | 77.8% |
| 32 | 8F | 466 | 0.095 | 88.4% | 491.3 us | 12.9% |
| 32 | 16F | 18478 | 1.950 | 98.7% | 970.3 us | 68.9% |

代码行为解释了该反馈环：

1. 正常情况下，单个 worker 累积到 `MIGRATION_BATCH_PAGES`（1024 页）才启动；存在
   capacity/progress waiter 时，`should_run_background_migration()` 允许立即迁移局部队列。
2. 容量等待路径反复调用全局 `request_nv_migration()`；一次调用依次访问全部 worker。
3. 16F 将脏页分布到更多局部队列，压力下各 worker 提前取走不足 1024 页的工作，降低
   candidate 与 BIO 合并粒度。
4. 小批次降低回收吞吐，造成更多容量等待；更多 waiter 又产生更多全局唤醒和提前迁移。

32 jobs 下，16F 每页产生 1.95 次 worker wake 请求，是 8F 的 20.5 倍；98.7% 请求虽然
被 pending bit 合并，仍执行了原子状态访问。中央 durability leader 的失败率也从 12.9%
升至 68.9%，表明多个 worker 反复争用同一推进点。该协调开销和批次碎片化共同造成
16F 的迁移吞吐下降，并通过容量等待反馈到前台 write 延迟（平均 122.0 us 对 99.2 us）。

### 结论与优化靶点

本实验支持“16F 过度并行化”而不支持“16F 请求不足”：有效 worker 和在途请求均增加，
但跨 worker 批次不能合并，容量压力又触发全局唤醒和过早 drain。后续优化应按以下顺序：

1. 容量/进度等待只唤醒拥有可迁移页的 worker；禁止每个 waiter 广播全部 worker。
2. 压力模式仍设置最小批量或短聚合窗口，避免 16 个局部队列各自迁移小批次；极低容量时
   再允许立即 drain。
3. durability coordinator 接收已完成 batch 的定向通知，由单一推进者一次收集多个 batch，
   避免所有 worker 竞争 leader。
4. 若保留 16 worker，在提交前增加跨 worker 的连续 mapping/BIO 聚合；否则对 128 MiB 池
   设置自适应 worker 上限，当前负载下 8F 明显更合适。

原始产物位于：

```text
/home/zn/asterinas-build-env/rtio-scheduler-low-profile-20261207/results/
```

