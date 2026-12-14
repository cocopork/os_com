# 033 实现计划：rNVPCe 跨介质操作日志路径

本文档把 033 设计落到旧版 rNVPCe 的代码路径上，并记录当前实现进度。实现目标是把普通 `write()` 从“立即完成 NVM 元数据事务”改为“更新最新视图并追加操作日志”，再由 `fsync` 建立顺序边界，最后由 rTIO 批量执行 checkpoint、迁移和回收。

## 1. 代码目标和不变量

### 1.1 三种视图

| 视图 | 代码承载 | 允许的更新者 |
|---|---|---|
| 最新视图 | PageCache、NVPage、DRAM inode/目录状态 | 前台文件和目录操作 |
| NVM 保护视图 | NVPage、NVRedirectExtentRecord、可重放的文件与目录元数据日志 | drain 发布 NV mapping 并记录元数据操作，rTIO 应用 SSD mapping |
| SSD 持久视图 | SSD 数据块和 block/directory mapping | checkpoint 和迁移 worker |

### 1.2 路径约束

1. 普通 `write()` 不分配 SSD block，不创建持久 redirect/NVRecord，不等待 SSD I/O。
2. `write()` 只等待 NVPage/PageCache 容量，完成用户数据复制、内存 inode 更新、PageCache 更新和日志追加后返回。
3. `fsync()` 封存文件操作边界。返回前，边界内数据和 NV mapping（或已完成的 SSD 副本）可恢复，所需元数据日志进入掉电保护范围。
4. checkpoint 才负责批量分配 SSD mapping、建立 NVRecord/redirect，并把结果交给现有 rTIO 迁移状态机。
5. migration completion 负责设备 flush、发布完成状态和 reclaim，不在 I/O 等待期间持有 inode 或全局 pool 锁。
6. 重试必须可重入。已有 mapping、redirect 或 checkpoint sequence 不能被重复分配或重复提交。

## 2. 旧路径与目标路径

### 2.1 旧版前台路径

```text
write()
  -> write_rnvpce_at()
  -> prepare/plan
  -> commit_rnvpce_native_write()
  -> NVPage 持久化
  -> redirect/NVRecord 发布
  -> inode slot/WAL 更新
  -> 返回用户
```

旧路径把数据写入、SSD 资源预留、redirect 发布和 inode 元数据持久化绑定在一次前台调用中，导致小写入重复执行元数据事务和持久化屏障。

### 2.2 033 目标路径

```text
write()
  -> 分配并写入 NVPage
  -> 更新 PageCache 和内存 inode
  -> 追加 file op-log（sfence 保证插入顺序）
  -> 返回用户

fsync()
  -> 阻塞同文件新请求
  -> 插入 checkpoint 边界
  -> 合并边界前操作
  -> 封存 FileCheckpointBatch
  -> 返回

rTIO checkpoint worker
  -> 消费 FileCheckpointBatch
  -> 批量分配 SSD mapping
  -> 批量建立 NVRecord/redirect
  -> 交给 migration/reclaim

migration/reclaim
  -> 提交数据和元数据 I/O
  -> device flush
  -> 标记完成
  -> 清理 redirect/PageCache 索引
  -> 回收 NVPage
```

## 3. 分阶段实现计划

### Task 1：操作日志和批次边界

涉及文件：

- `kernel/src/fs/fs_impls/ext4/operation_log.rs`
- `kernel/src/fs/fs_impls/ext4/inode/mod.rs`

实现内容：

- `FileOperation` 支持 `Write`、`Truncate`、`Checkpoint`。
- `DirectoryOperation` 支持 `Create`、`Delete`、`RenameOut`、`RenameIn`、`Checkpoint`。
- 维护有界窗口，默认上限为 256 条或 64 KiB。
- checkpoint 只拥有 marker 之前的日志，marker 之后的新写入进入下一批次。
- append 与 overwrite 都追加到 DRAM。drain 合并后按范围生成持久元数据 op-log，记录待构建或修改的 SSD mapping 和最终关键 inode 更新。纯数据范围发布 NV mapping 即可。所有目录更新均记录可重放日志。
- 验收用例包含一次写跨越已有 SSD extent 和文件内空洞：两段都记录 DRAM write，drain 只为填洞段记录待构建的 SSD mapping。连续追加另验证恢复后的精确 EOF。
- 连续/重叠 write 合并，truncate 保留回收范围。
- 空 checkpoint 不生成可消费批次，重复 sequence 只能消费一次。

完成标准：独立单元测试覆盖连续 fsync、空 checkpoint、truncate 分割、批次边界和重复消费。

### Task 2：普通 write 只更新最新视图

涉及文件：

- `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- `kernel/src/fs/fs_impls/ext4/inode/rnvpce_page_cache.rs`
- `kernel/src/fs/fs_impls/ext4/inode/write_transaction.rs`

改造内容：

- 从 `write_rnvpce_at()` 拆出 latest-view 操作。
- 保留请求校验、NVPage 分配、用户数据复制、PageCache 更新和内存 inode 更新。
- 删除普通 write 对 `commit_rnvpce_native_write()`、持久 redirect、NVRecord 和 SSD block 分配的调用。
- 成功写入后追加 `Write` op-log，并在窗口达到阈值时请求所属 rTIO worker。
- 覆盖写、追加写、跨页写统一使用 `Write`，前台不区分是否需要后续 mapping 分配。

完成标准：普通 write 的路径测试能证明没有新的 SSD allocation request，返回数据仍可从 PageCache/NVPage 读取。

### Task 3：fsync 作为顺序边界

涉及文件：

- `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- `kernel/src/fs/fs_impls/ext4/operation_log.rs`

改造内容：

- fsync 阻塞同文件新请求，插入 checkpoint marker 并封存前缀。
- 只使用顺序栅栏，删除每条日志的 `clflush` 和 SSD 等待。
- `fdatasync` 只封存数据范围，`fsync` 同时封存 inode size、mtime 等元数据更新。
- 连续 fsync 对空日志直接返回，不生成空批次。

完成标准：fsync 与并发 write 的边界清晰，边界前操作只进入一个批次，fsync 不等待 SSD BIO。

### Task 4：rTIO checkpoint consumer

涉及文件：

- `kernel/src/fs/fs_impls/ext4/migration.rs`
- `kernel/src/fs/fs_impls/ext4/migration/worker.rs`
- `kernel/src/fs/fs_impls/ext4/inode/mod.rs`

改造内容：

- 增加按 inode owner worker 取批次的接口。
- worker 只取自己负责 inode 的 `FileCheckpointBatch`，不扫描全局 inode 集合。
- 首次覆盖范围调用批量 SSD allocator，已有 mapping 复用已有 block。
- 为同一 batch 的 NVPage 生成 `NVRecord` 和连续内存 redirect entry。
- checkpoint 失败可重试，不能重复占用 SSD block。

完成标准：首次写、追加写、覆盖写、truncate 和 checkpoint 重试都能生成可重复消费的批次。

### Task 5：接入 migration/reclaim

涉及文件：

- `kernel/src/fs/fs_impls/ext4/migration.rs`
- `kernel/src/fs/fs_impls/ext4/migration/batch.rs`
- `kernel/src/fs/fs_impls/ext4/migration/worker.rs`

改造内容：

- checkpoint 产出的连续 NVPage 范围复用现有候选、BIO、completion 和 reclaim 状态机。
- `finish_rnvpce_durable_result()` 只处理批次完成、device flush 和回收，不重新构造文件树。
- 回收顺序固定为 redirect、PageCache 索引、Clean DRAM/NVPage 状态、NVPage bitmap。

完成标准：checkpoint 批次可以一次迁移和回收，BIO 失败会 redirty，重复 completion 不会重复释放。

### Task 6：目录操作日志

涉及文件：

- `kernel/src/fs/fs_impls/ext4/inode/dir/`
- `kernel/src/fs/fs_impls/ext4/operation_log.rs`

改造内容：

- create/delete 先更新内存目录索引，再追加目录日志。
- rename-out 和 rename-in 使用同一个 transaction ID，checkpoint 只能成对提交。
- inode 分配、目录 dentry 发布、inode 回收由目录 checkpoint 批量完成。

完成标准：跨目录 rename 不会只提交一端，重复 checkpoint 不会重复分配 inode。

### Task 7：恢复和旧路径切换

涉及文件：

- `kernel/src/fs/fs_impls/ext4/fs.rs`
- `kernel/src/fs/fs_impls/ext4/migration.rs`
- `kernel/src/fs/fs_impls/ext4/inode/mod.rs`

改造内容：

- 恢复时扫描 per-file/per-dir op-log，继续未完成 checkpoint。
- 复用已有 mapping，避免重试造成重复 SSD 分配。
- 未完成 migration 的 NVPage 重新标记 dirty，丢弃旧的在途状态。
- 删除普通 write 对旧前台提交入口的依赖，仅保留迁移兼容入口或删除无调用实现。

完成标准：注入 write、fsync、checkpoint、migration 各阶段停止点后，恢复能读取一致的文件系统结构。

## 4. 已实现阶段

当前代码已完成 Task 1 的基础结构，以及 Task 2 的日志接入骨架。它们还没有完成旧持久化路径切换。

### 4.1 已加入的文件和字段

- 新增 `kernel/src/fs/fs_impls/ext4/operation_log.rs`。
- `ext4/mod.rs` 注册 `operation_log` 模块。
- `Inode` 新增 `file_operation_log` 和 `file_checkpoint_batches`。
- `Inode::record_file_write()` 在成功的 rNVPCe write 后追加范围日志，并在窗口达到阈值时唤醒迁移 worker。
- `Inode::append_file_checkpoint()` 封存 checkpoint 批次。
- inode 按 FIFO 领取封存批次，成功确认队首后出队，失败时保留原批次供重试。
- `sync_data_and_meta()` 已插入 checkpoint 边界调用。

### 4.2 已验证内容

`operation_log.rs` 已通过独立 `rustc --test` 测试，覆盖：

- 相邻和重叠 write 合并。
- truncate 分割已有 write 范围。
- checkpoint 只消费 marker 前缀。
- 日志窗口按条目数触发。
- 封存批次保留 marker 后的新 write。

`cargo fmt` 和 `git diff --check` 已通过。

### 4.3 当前未完成内容

- 旧 `commit_rnvpce_native_write()` 仍可能由前台路径调用。
- `FileCheckpointBatch` 尚未接入 rTIO worker 的实际 mapping 分配。
- SSD block allocation、NVRecord、redirect 构建尚未移动到 checkpoint consumer。
- fsync 尚未完全移除旧的同步持久化语义。
- 目录 op-log 尚未接入 create/delete/rename。
- 恢复扫描、checkpoint 重放和 migration 重试尚未实现。

因此，当前状态是“操作日志接口和前台记录骨架已落地”，不是 033 全路径完成。

## 5. 验证和提交顺序

每个 Task 单独验证和提交，建议提交主题如下：

1. `Add bounded file operation checkpoint batches`
2. `Route rnvpce writes through latest-view operation logs`
3. `Separate fsync ordering from NVM flush`
4. `Consume file checkpoints in rTIO workers`
5. `Migrate checkpoint ranges through batched reclaim`
6. `Add directory operation logs`
7. `Replay operation logs during recovery`

验证顺序：

```text
operation_log 单元测试
  -> inode write/fsync ktest
  -> checkpoint 重试测试
  -> migration/reclaim 测试
  -> 4 KiB random write
  -> 128 KiB append
  -> fsync 混合负载
  -> 崩溃恢复测试
```

可在 `os-com-rnvpc-rebuild` 容器的 `/root/asterinas` 下运行 `CARGO_NET_OFFLINE=true cargo osdk check --package aster-kernel`，另加 `--ktests` 检查内核测试配置。QEMU 运行测试另行执行。
