# NVMe Filebench 全矩阵复验（2026-11-29）

## 结论

本次执行完 24 个 NVMe 测试点，共 19 点通过、5 点失败，不能判定完整矩阵通过。

| 对象 | 通过 | 总数 |
| --- | ---: | ---: |
| Asterinas EXT4 | 12 | 12 |
| Achilles rNVPCe-SU | 7 | 12 |
| 合计 | 19 | 24 |

此前 `snapshot_range(0..u64::MAX)` 导致的同步忙循环未再出现。Achilles 剩余失败
属于两个不同问题：同步路径的大块连续堆分配，以及 metadata cutover 偶发发现仍未
转为 clean 的 rNVPCe PageCache 槽位。

## 配置

- 设备：`/dev/nvme1n1p2`
- workload：fileserver、varmail、webserver-10r1w、webserver-1r1w
- 每个 workload 独立重复 3 次
- 16 个 Filebench 线程，60 秒计量
- 数据集：1.25 GiB
- guest：16 GiB DRAM
- Achilles：1 GiB NVM，其中 metadata 512 MiB、data 512 MiB；64 MiB DRAM PageCache
- NVMe：8 virtqueue、8 IOThread、8 rTIO worker
- 每点重新格式化，结束后执行 sync、卸载和 `e2fsck -fn`

## 失败点

| 测试点 | Filebench | sync | umount | e2fsck | 原因 |
| --- | --- | --- | --- | --- | --- |
| rnvpce-fileserver-r2 | 通过 | 通过 | 失败 | 0 | cutover 返回 `EBUSY`，仍有非 clean cache slot |
| rnvpce-varmail-r1 | 通过 | 未完成 | 未执行 | 0 | 申请 32 MiB 连续堆对象失败 |
| rnvpce-varmail-r2 | 通过 | 未完成 | 未执行 | 0 | 申请 64 MiB 连续堆对象失败 |
| rnvpce-varmail-r3 | 通过 | 未完成 | 未执行 | 0 | 申请 64 MiB 连续堆对象失败 |
| rnvpce-webserver-1r1w-r3 | 通过 | 通过 | 失败 | 0 | cutover 返回 `EBUSY`，仍有非 clean cache slot |

其余 19 点的 QEMU 状态为 33，Filebench、sync、umount 均返回 0，`e2fsck -fn`
返回 0。

## 证据说明

每个测试点目录保留 `case.json`、`qemu.log`、`qemu-exit.txt`、`e2fsck.log` 和
`e2fsck.status`。QEMU 状态 65 的 varmail 失败点位于 `failed/` 子目录。

runner 对两个 `umount_status=1` 点的最终汇总解析报错，导致它们未移动到
`failed/`，但原始证据仍完整保留在对应测试点目录中。
