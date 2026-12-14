# 原生 EXT4 元数据重构后的前台写延迟分解（2026-12-02）

## 配置

- 设备：`/dev/nvme1n1p2`，每轮重新格式化为 nojournal EXT4。
- 负载：4 KiB buffered `psync` 顺序 append，每线程独立文件，每线程 128 次写。
- 并发：1、32 线程，各重复三轮。
- rNVPCe：128 MiB NVM 区域、64 MiB metadata reserve、64 MiB data limit、fast persist、8 个 virtqueue。
- 本实验只测前台短路径，不执行测试结束后的完整 rTIO 同步。
- 六个阶段均按 `total_ns / successful writes` 计算；所有阶段均为每次 write 调用一次，没有重试放大。

历史对照采用
[`rnvpce-write-step-profile-20261201`](../rnvpce-write-step-profile-20261201/README.md)。
旧实现的 Step 5 是 SSD 分配与 allocation intent 发布，Step 6 是 NVPage 与映射提交；
当前实现已将 SSD 分配移出前台，因此 Step 5 改为 NVPage/redirect 发布，Step 6 改为原生
inode image 发布及成功收尾。Step 5/6 合计仍代表前台提交阶段，可直接比较。

## 结果

单位为 µs/4 KiB write，数值为三轮均值。

| 阶段 | 当前职责 | 旧 1T | 新 1T | 变化 | 旧 32T | 新 32T | 变化 |
|---|---|---:|---:|---:|---:|---:|---:|
| Total | `write_rnvpce_at()` 总延迟 | 16.55 | 28.69 | +12.14 | 156.95 | 554.34 | +397.39 |
| Step 1 | 请求检查与范围建立 | 0.07 | 0.06 | -0.00 | 2.19 | 0.22 | -1.97 |
| Step 2 | 迁移冲突检查、inode 锁和缓存失效 | 1.28 | 0.32 | -0.96 | 17.55 | 0.64 | -16.92 |
| Step 3 | 映射解析与 write plan | 1.36 | 0.86 | -0.50 | 23.69 | 1.95 | -21.75 |
| Step 4 | span 构建与 NVPage 预留 | 0.65 | 0.59 | -0.06 | 8.57 | 1.24 | -7.32 |
| Step 5 | NVPage 与 redirect 发布 | 5.62 | 2.77 | -2.85 | 34.79 | 6.06 | -28.74 |
| Step 6 | 原生 inode image 发布与成功收尾 | 6.46 | 23.31 | **+16.85** | 47.92 | 542.63 | **+494.71** |
| 未覆盖 | 阶段边界和计时调用 | 0.27 | 0.77 | +0.50 | 6.12 | 1.60 | -4.52 |

当前 Step 5/6 合计为 26.08 µs（1T）和 548.69 µs（32T），旧实现分别为
12.08 µs 和 82.72 µs。32 线程提交阶段增加 465.97 µs/write。

## 定位结论

性能回退全部发生在 Step 6。Step 1--5 在 32 线程下均比旧实现更快；Step 6
则从 47.92 µs 增至 542.63 µs，总值达到旧实现的 11.3 倍。

当前每次 4 KiB append 都执行以下操作：

1. 按原生 inode-table block 获取 publication gate；
2. 读取当前 residency record 和 4 KiB NVM image；
3. 修改其中一个 256 B inode；
4. 重新校验并持久化整个 4 KiB image；
5. 替换 residency record，更新 DRAM `BTreeMap`，回收旧 image/record；
6. 释放 gate 并唤醒等待者。

测试卷的 inode 大小为 256 B，因此一个 4 KiB inode-table block 容纳 16 个 inode。
32 个测试文件使用 inode 13--44，对应的共享块内并发分布为 4/16/12。最多 16 个前台
线程因修改同一个 inode-table image 而串行，且每次串行操作都重写整个 image。这解释了
Step 6 从 1T 的 23.31 µs 增长到 32T 的 542.63 µs。

因此，回退不是 NVPage 预留、write plan 或 redirect 发布造成的；直接原因是原生
inode-table image 的块级同步发布把不同文件的 append 写重新串行化。

## 原始证据

原始日志、fio JSON、文件布局和 e2fsck 结果位于：

```text
/home/zn/asterinas-build-env/native-metadata-refactor-write-profile-split-20261202/
```

六轮 `e2fsck -fn` 均返回 0。诊断结束后源码中的 pipeline profiling 已恢复为关闭状态。
