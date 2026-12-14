# rTIO 4/8 worker A/B（2026-11-26）

## 目的与配置

验证4个rTIO worker是否限制当前rNVPCe-SU写回吞吐量。实验使用同一份代码和
启动镜像，只将内核参数从`rtio_workers=4`改为`rtio_workers=8`。

- 真实设备：`/dev/nvme1n1p2`；
- 64 vCPU、8个virtqueue、8个独立IOThread；
- 128 MiB rNVPC池，64 MiB metadata reserve，64 MiB data limit；
- 4 KiB buffered `psync`，每个job独占1 GiB文件，`fsync=1`；
- append与随机overwrite，4/16/32 jobs，每点3轮；
- 每轮重新格式化，结束后卸载并执行只读`e2fsck -fn`。

4-worker基线来自相同代码的`write-scalability-goal-20261126/final-v2-results`。
8-worker完整QEMU日志和解析产物保存在：

```text
/home/zn/asterinas-build-env/write-scalability-goal-20261126/rtio8-results/
```

## 结果

| 负载 | jobs | 4 worker MiB/s | 8 worker MiB/s | 变化 |
| --- | ---: | ---: | ---: | ---: |
| append | 4 | 260.73 | 303.63 | +16.5% |
| append | 16 | 479.19 | 497.69 | +3.9% |
| append | 32 | 566.85 | 560.84 | -1.1% |
| overwrite | 4 | 819.53 | 868.37 | +6.0% |
| overwrite | 16 | 857.77 | 1080.94 | +26.0% |
| overwrite | 32 | 830.96 | 1007.09 | +21.2% |

8-worker的18轮均完成预期字节数、正常卸载并通过`e2fsck -fn`。启动日志确认
实际参数为`rtio_workers=8`。

## 结论

append在32 jobs没有收益，说明其当前上限不在rTIO worker数量。随机overwrite
在16/32 jobs获得稳定的21%--26%提升，说明4 worker只使用virtqueue 0--3时确实
限制了容量受压下的迁移速度。当前默认值因此改为
`min(8, submission_queue_count)`；SATA等单队列设备仍自动使用1 worker。

详细三轮数据见[results/summary.csv](results/summary.csv)。
