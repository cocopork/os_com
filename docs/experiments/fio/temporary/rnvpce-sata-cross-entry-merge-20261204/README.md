# rNVPCe SATA 跨 redirect entry 合并验证（2026-12-04）

## 改动

rTIO 在领取候选 redirect entry 后，先按 inode 和逻辑页号排序。对于同一 inode、
逻辑连续且尚未分配 SSD 映射的 entry，本轮迁移在 DRAM 中将其组成最多 128 页的
分配组：

1. 对整个分配组执行一次 SSD 空间分配；
2. 将返回的物理范围切分并分别记录到原 redirect entry；
3. 汇总本轮所有 entry 的 `(SSD block, NVPage segment)`，按 SSD block 排序；
4. 跨 entry 构造物理连续 BIO，并遵守设备的最大 segment 数。

持久化 redirect entry 的边界、完成后的重脏检查和回收粒度均未改变。

## 配置与口径

- SATA：`/dev/sda4`，单 virtqueue、单 IOThread、单 rTIO worker；
- 4 KiB append，buffered I/O，`psync`，`fsync=1`；
- 1/4/32 jobs，每 job 写 1 GiB；
- rNVPC 总池 128 MiB，其中数据上限 64 MiB；
- 正式结果关闭 pipeline probe，每个点执行一轮；
- 诊断结果开启 pipeline probe，仅用于计算 rTIO 带宽、BIO 大小与在途请求；
- 历史基线取 `rnvpce-sata-single-rtio-profile-20261204` 报告中的三轮正式均值。

正式镜像 SHA-256：

```text
43cfdcb602f6f5ffa3172fee2f5397d3a4d3d747ca8cc5d6a2fa4e1771932471
```

外部原始证据：

```text
/home/zn/asterinas-build-env/rnvpce-sata-cross-entry-merge-20261204/results
/home/zn/asterinas-build-env/rnvpce-sata-cross-entry-merge-20261204/profile-results
```

## 端到端结果

| jobs | 历史正式均值 | 合并后正式结果 | 变化 | 平均 write 延迟 | P99 write 延迟 |
|---:|---:|---:|---:|---:|---:|
| 1 | 245.68 MiB/s | 286.83 MiB/s | +16.75% | 12.74 us | 18.56 us |
| 4 | 135.06 MiB/s | 141.91 MiB/s | +5.07% | 100.66 us | 75.26 us |
| 32 | 251.68 MiB/s | 321.87 MiB/s | +27.88% | 343.22 us | 11.73 ms |

新结果每点只有一轮，而历史值是三轮均值，因此百分比表示本轮相对变化，不作为正式的
统计显著性结论。

## rTIO 行为验证

| jobs | 历史平均 BIO | 合并后平均 BIO | 合并后 rTIO 带宽 | 平均迁移延迟/页 | 在途 BIO 均值/峰值 |
|---:|---:|---:|---:|---:|---:|
| 1 | 28.78 页 | 513.00 页 / 2052.01 KiB | 227.25 MiB/s | 8.78 ms | 1.00 / 2 |
| 4 | 1.24 页 | 504.85 页 / 2019.40 KiB | 133.60 MiB/s | 9.16 ms | 1.13 / 22 |
| 32 | 2.58 页 | 523.83 页 / 2095.32 KiB | 248.50 MiB/s | 10.48 ms | 1.56 / 10 |

平均 BIO 增至约 2 MiB，证明整段分配和跨 entry BIO 构造已经进入实际迁移路径。
此前 4/32 jobs 的近乎逐页提交问题已经消除。

## 结论

该优化对 1 和 32 jobs 有明显收益，32 jobs 本轮达到 321.87 MiB/s；它也把 SATA
请求从大量 4--10 KiB 小 BIO 改为约 2 MiB 的连续 BIO。

4 jobs 只从历史均值 135.06 MiB/s 增至 141.91 MiB/s，且插桩轮 rTIO 仍只有
133.60 MiB/s。由于该点平均 BIO 已达到 2 MiB，剩余瓶颈不再是跨 entry 合并缺失，
而更可能位于 SSD 映射提交、前后台元数据锁竞争或四个 append inode 的完成/发布协调。
