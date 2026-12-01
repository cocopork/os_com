# 023：rTIO durability epoch 自适应聚合

日期：2026-11-03

状态：已实现并完成真实 NVMe 验证；机制通过，性能部分通过。

## 1. 问题

022 将 completion 分散到 inode owner 后，四个 worker 会在单个迁移 batch 完成时立即竞争
durability leader。4 KiB 随机写、16 job 实验因此产生 70,790 次 epoch/设备 FLUSH，
而单 worker 只有 520 次。问题不是数据 BIO 并行度不足，而是 epoch 在繁忙期封闭过早。

## 2. 目标与非目标

目标：

- 繁忙期让多个 owner 的完成 batch 共用一次设备 FLUSH；
- 没有尚未完成的数据 BIO 时立即推进尾部 batch；
- sync、unmount 和显式 drain 不等待聚合阈值；
- 保持 022 的 NVM 保存最新副本、失败隔离和 inode owner 语义。

非目标：

- 不使用固定毫秒级定时器；
- 不改变 BIO 提交批次、inode owner 或 virtqueue 映射；
- 不允许 callback 执行 FLUSH、元数据发布或回收。

## 3. 计数与推进条件

`DurabilityArbiter` 增加两个挂载级原子页计数：

- `pending_data_pages`：已经提交、但所属 batch 尚未完成全部数据 BIO 的页数；
- `ready_pages`：已经进入 owner data-complete 队列、尚未被 leader 取走的页数。

batch 开始提交前一次性增加 `pending_data_pages`。最后一个数据 BIO callback 发布 batch
时，将整个 batch 的页数从 pending 转入 ready。leader 快照各 owner 队列后，从 ready
扣除快照页数。计数只描述 DRAM 调度状态，不参与掉电恢复。

后台 worker 分两个阶段竞争 leader：

1. 繁忙阶段仅在 `ready_pages >= WRITEBACK_BATCH` 时推进，当前阈值为 1024 页；
2. 候选选择未提交任何页后进入 idle 阶段；此时仅当 `pending_data_pages == 0` 才推进
   小尾部。

候选选择结果和 pending 计数共同负责低负载与尾部进展，因此不需要定时器。单独使用
`pending_data_pages == 0` 不能证明 dirty 工作耗尽。显式 drain 使用 force 模式，只要
存在 ready batch 就立即推进。

## 4. 并发与一致性

提交端必须先登记 pending，再让 callback 可见。最后一个 callback 使用原子转移后才把
batch 放入 owner 队列并唤醒 worker。leader 仍先获得非阻塞 leader 标志，再快照队列；
FLUSH 期间不持有 worker 队列、inode 或 extent 锁。

在 leader 快照之后完成的 batch 保留在下一 epoch，并通过已有 generation 和显式唤醒
交接。数据 BIO 或 FLUSH 失败不清除 NVM 最新副本状态。计数不平衡视为实现错误；sync 完成
时 pending、ready、owner 队列和 in-flight 必须同时为零。

## 5. 验证

- ktest：未达到阈值且仍有 pending 数据时不执行 FLUSH；
- ktest：最后一个 pending batch 完成后立即封闭尾部 epoch；
- ktest：达到 1024 页时即使仍有 pending 数据也推进；
- ktest：force drain 忽略阈值；
- 回归：跨队列失败、sync quiescence、完整 EXT4 research routes；
- 真实 NVMe：复测 4 KiB 随机写和 128 KiB 顺序写的 1/16 job、1/4 worker 矩阵，
  比较 epoch/FLUSH 数、含 sync 带宽、容量等待和尾延迟。

## 6. 实现与实验结论

实现最终将后台推进拆成两个入口：繁忙阶段只在 ready 达到 1024 页时推进；候选选择
提交零页后才允许推进小尾部。第一次实验发现仅使用 `pending_data_pages == 0` 会在候选
选择前误判尾部，该时序已由 ktest 覆盖并修复。

最终八点真实 NVMe 矩阵全部通过正确性门禁。四 worker 的 4 KiB/16 job epoch 从
70,790 降至 1,791，含 sync 带宽提高 3.6%；128 KiB/16 job epoch 从 14,307 降至
2,549，但含 sync 带宽下降 11.5%。机制消除了 FLUSH 放大，新的权衡是 completion
等待增加。完整数据见[实验报告](../../../experiments/reports/RTIO-DURABILITY-EPOCH-COALESCING-2026-11-03.md)。

## 7. Dirty 队列批量门控（2026-11-04）

后续 4 KiB 覆盖写诊断发现，durability epoch 已聚合并不等于候选提交已聚合。原实现每次
发布 dirty entry 都唤醒 inode owner；当数据池处于高水位状态时，worker 会立即 claim
刚发布的少量 entry。两个前台线程因此把 524,288 页拆成约 521,443 个迁移 batch。

rNVPCe 后台迁移现增加挂载级 dirty 页计数门控：

- 普通后台迁移仅在所有 owner 的 queued dirty 页总数达到 `WRITEBACK_BATCH`（1024 页）
  时开始；本 owner 没有 dirty 页时不参与空扫描；
- 高水位状态本身不能绕过批量门槛；
- 容量等待和显式 migration-progress 等待可以强制处理不足一批的尾项；
- sync、unmount 继续使用 exclusive drain，不受后台门槛限制；
- idle durability 推进还必须确认 queued dirty 页为零，不能把尚未 claim 的 dirty entry
  误判为尾部已经排空。

真实 NVMe 诊断中，双线程测量阶段的 migration batch 从约 521,443 降至 1,013，候选
选择从约 3,809,397 次降至约 1,020 次，设备 FLUSH 从 221,394 次降至约 509 次。机制
达到预期，但 release 吞吐仅从 56.19 MiB/s 变为 57.23 MiB/s，说明当前双线程瓶颈已不
再是候选唤醒或 durability 封闭频率。完整证据见
[实验报告](../../../experiments/reports/RTIO-FLUSHER-BATCH-GATING-2026-11-04.md)。
