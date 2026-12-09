# rTIO flusher 数量敏感性实验

本实验测量 rTIO flusher 数量对 Achilles 写入性能的影响。唯一实验变量为
`rtio_workers=1/4/8/16`，图例分别记为 `Achilles-1F`、`Achilles-4F`、
`Achilles-8F` 和 `Achilles-16F`。

## 固定配置

- 设备：`/dev/nvme1n1p2`，每个测试点重新格式化为 no-journal EXT4；
- 虚拟机：64 vCPU、8 GiB DRAM；
- NVDIMM/rNVPC：128 MiB，总池中 metadata reserve 64 MiB、data limit 64 MiB；
- 块层：16 个 virtqueue、16 个独立 IOThread，四组 flusher 配置完全一致；
- fio：`psync`、buffered I/O、`fsync=1`、`iodepth=1`；
- 每个坐标重复 3 次，结果取算术平均值；
- overwrite 在测量前使用原生 EXT4 顺序创建低碎片文件。

固定 16 个 virtqueue 是实现 16F 的必要条件：内核要求 rTIO worker 数不超过块设备的
submission queue 数。四组实验均使用 16 队列，因此曲线间只改变 flusher 数量。

## 矩阵

- 工作负载：append sequential write、overwrite random write；
- bs sweep：1 job，`4/8/16/32/64/128/256/512/1024 KiB`，每点写 2 GiB；
- thread sweep：4 KiB，`1/4/8/12/16/20/24/28/32 jobs`，每 job 写 1 GiB；
- 总计 432 次运行、144 个聚合坐标。

实验生成一张 2×2 PNG 总图：

- `plots/rtio-flusher-bandwidth-summary.png`

总图上排为 block-size sweep、下排为 thread sweep，左列为 append、右列为
random overwrite。

## 结论：迁移并行度与数据聚合粒度的取舍

`Achilles-16F` append thread sweep 在 12 jobs 之后的性能下降可以稳定复现，但它不表示
rTIO 缺少并行度，也不属于必须修复的正确性问题。低开销 8F/16F 对照表明，在当前
128 MiB NVM 池和 append 负载下，16 个 worker 的迁移速度超过了前台形成长连续脏区间的
速度：文件内尚未积累出较大的连续 redirect 范围，局部 worker 就取得候选、分配 SSD
extent 并提交迁移，因而产生更多、更小的 migration batch 和 BIO。

32 jobs 下的代表性结果如下：

| 指标 | Achilles-8F | Achilles-16F |
|---|---:|---:|
| FIO 带宽 | 1118.8 MiB/s | 744.6 MiB/s |
| 数据 BIO 迁移带宽 | 1111.6 MiB/s | 740.1 MiB/s |
| 每轮 candidate 页数 | 982.8 | 336.3 |
| 每个 BIO 页数 | 501.8 | 261.5 |
| 平均在途 BIO | 1.87 | 21.07 |

16F 的平均在途 BIO 是 8F 的 11.3 倍，但每轮候选页数减少 65.8%、每个 BIO 页数减少
47.9%，最终数据迁移带宽下降 33.4%。这说明增加 worker 已经成功提高并发请求数量，性能
下降来自聚合窗口缩短和 I/O 碎片化，而不是 worker、virtqueue 或在途请求数量不足。

多个 worker 完成的数据 batch 仍会在同一个 durability epoch 中聚合并共享设备 flush。
16F 会增加 durability leader 竞争和全局唤醒，但这些属于更高迁移并行度带来的协调成本，
不是本实验需要单独优化的核心问题。若主动延迟迁移以扩大 extent/BIO，本质上也是用更大
聚合窗口换取吞吐，与直接采用较少 worker 是同一种取舍。

因此，本实验采用以下配置结论：

- 对当前 128 MiB NVM 池，默认使用 `rtio_workers=8`；
- 不再以恢复 16F 的高线程 append 带宽为独立优化目标；
- 16F 更适合更大的 NVM 池、更多互不相关的文件，或前台脏数据生成速度足以维持大批次的
  场景；后续若使用这些配置，应重新进行 worker 数量敏感性测试；
- worker 数量应视为与 NVM 容量、负载并发度和期望聚合粒度相关的调优参数，而不是越多
  越好。

详细复现、低开销指标和历史重插桩偏差见
[`TURNING-POINT-DIAGNOSIS.md`](TURNING-POINT-DIAGNOSIS.md)。

## 运行

先构建四个仅内核命令行不同的镜像：

```bash
mkdir -p /home/zn/asterinas-build-env/rtio-flusher-sweep-20261206/source
SOURCE_ROOT=/home/zn/asterinas-build-env/rtio-flusher-sweep-20261206/source \
AUX_SOURCE=/home/zn/asterinas-build-env/rnvpce-sata-extent-install-coalesce-20261204/source \
scripts/build-images.sh
```

然后运行完整矩阵：

```bash
mkdir -p /home/zn/asterinas-build-env/rtio-flusher-sweep-20261206/results
ROOT_ART=/home/zn/asterinas-build-env/rtio-flusher-sweep-20261206/results \
SOURCE_ROOT=/home/zn/asterinas-build-env/rtio-flusher-sweep-20261206/source \
scripts/run-sweep.sh
```

`CASES="..."` 可用于重跑指定测试点。已有且能通过解析验证的点会自动跳过。
