# SSD baseline guard 删除后的 append 验证（2026-12-01）

本实验验证删除 rNVPCe 前台写路径中的全局、逐页 SSD baseline 保护后，4 KiB
append write 在 1/16/32 jobs 下是否改善。

## 配置

- 设备：`/dev/nvme1n1p2`；
- VM：64 vCPU、8 GiB、8 virtqueue、8 IOThread、8 rTIO worker；
- rNVPCe：128 MiB NVPool、64 MiB data limit、fast persistence simulation；
- fio：4 KiB sequential append、`psync`、buffered I/O、`iodepth=1`、`fsync=1`；
- 每点总写入 2 GiB，每点重复 3 轮；
- 每轮重新格式化，结束后卸载并执行 `e2fsck -fn`。

当前镜像 SHA-256：

```text
5c06c949fec7e705fdf98c1950cb1b993cca0c1efb859788f0cec8cf81b845bf
```

改动前数据取自相同日期、相同配置的
`redirect-inode-changed-ablation-20261201/baseline-results.csv`。该基线镜像 SHA-256
为 `bf01f1bfb61b42da94f641031c0a16903b546a52a10bc243d72adacc002ff781`。

## 结果

带宽和延迟均为三轮算术平均；标准差为样本标准差。

| jobs | 改动前带宽 | 改动后带宽 | 带宽变化 | 改动后标准差 | 改动前平均延迟 | 改动后平均延迟 |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 250.92 MiB/s | 232.85 MiB/s | -7.20% | 4.39 MiB/s | 14.70 us | 15.81 us |
| 16 | 556.05 MiB/s | 540.16 MiB/s | -2.86% | 34.71 MiB/s | 95.49 us | 106.47 us |
| 32 | 649.12 MiB/s | 647.20 MiB/s | -0.30% | 48.41 MiB/s | 178.50 us | 170.36 us |

改动后的逐轮带宽如下：

| jobs | round 1 | round 2 | round 3 |
|---:|---:|---:|---:|
| 1 | 237.59 | 232.07 | 228.90 |
| 16 | 527.84 | 579.35 | 513.28 |
| 32 | 604.31 | 637.61 | 699.69 |

单位为 MiB/s。所有 9 轮的 `e2fsck -fn` 状态均为 0。

## 结论

删除 SSD baseline 全局逐页保护没有改善 append write。32 jobs 吞吐仅变化
`-0.30%`，远小于该点的轮间波动；16 jobs 也没有稳定收益。1 job 不存在并发争用，
但本轮下降 `7.20%`，更应视为回归或环境波动信号，而不是该并发机制带来的变化。

因此，这项改动可以简化前台事务和删除无效保护，但不能作为 append 扩展性优化。
当前 16/32 jobs 的主要成本仍需在 NVM mutation guard、redirect entry 更新以及
SSD allocation/EXT4 元数据路径中继续定位。

逐轮数据见 `results.csv`。完整 QEMU、fio、mkfs 和 e2fsck 日志位于：

```text
/home/zn/asterinas-build-env/baseline-guard-removal-20261201/results/
```
