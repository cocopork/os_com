# redirect 合并 `inode_unchanged` 条件消融（2026-12-01）

本实验临时取消 `try_commit_existing_baseline_redirect_write()` 中 redirect entry
扩展对 `inode_unchanged` 的要求，检查其能否改善 Achilles 的 4 KiB append 性能。
该修改仅保存在隔离工作树
`/mnt/data/zn/Rust_EXT4/.worktrees/os_com-redirect-merge-ablation`，未合并到主分支。

## 配置

- 设备：`/dev/nvme1n1p2`；
- VM：64 vCPU、8 GiB，8 virtqueue、8 IOThread、8 rTIO worker；
- Achilles：128 MiB NVPool，64 MiB data limit，`fsync=1`；
- fio：4 KiB sequential append、`psync`、buffered I/O、`iodepth=1`；
- 线程：1/16/32 jobs；每点总写入 2 GiB，每点重复 3 轮；
- 每轮重新格式化，测试后卸载并执行 `e2fsck -fn`。

镜像 SHA-256：

```text
bf01f1bfb61b42da94f641031c0a16903b546a52a10bc243d72adacc002ff781  baseline
88be532a3c22275c91b06af7c01f21c8bf22e64b2ce654d71e994f908131b640  relaxed
```

## 结果

| jobs | 原版 MiB/s | 取消限制 MiB/s | 变化 | 原版平均延迟 | 取消限制平均延迟 |
|---:|---:|---:|---:|---:|---:|
| 1 | 250.92 | 256.38 | +2.18% | 14.70 us | 14.34 us |
| 16 | 556.05 | 558.68 | +0.47% | 95.49 us | 95.87 us |
| 32 | 649.12 | 606.42 | -6.58% | 178.50 us | 196.52 us |

取消限制没有产生稳定收益。逐轮结果正负交错，32 jobs 反而降低且方差增大。

代码原因是该条件只存在于“已有且已经写入 SSD baseline”的快速路径。普通首次 append
包含新 SSD block 分配，会在进入该函数前回退到通用事务路径，因此不会执行
`try_extend_preceding_redirect()`。这说明 `inode_unchanged` 条件不是当前普通 append
性能的直接限制。

另外，直接删除该条件会让旧 generation 的 redirect entry 先扩展，再发布新 inode size。
若 inode 发布失败，现有错误回滚只处理新建 entry，不会缩回已经扩展的 entry。因此该
消融修改不具备可直接合入的掉电一致性条件。

逐轮结果见 `baseline-results.csv` 和 `relaxed-results.csv`；完整 QEMU 日志保存在
`/home/zn/asterinas-build-env/redirect-merge-ablation-20261201/`。
