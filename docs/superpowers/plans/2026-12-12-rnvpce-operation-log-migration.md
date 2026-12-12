# rNVPCe 操作日志路径改造计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 将旧版 rNVPCe 的前台持久化写路径改为 033 定义的 `write → fsync → checkpoint → writeback/reclaim` 流程。

**Architecture:** 普通 `write` 只分配和写入 NVPage，更新 PageCache、内存 inode 和 per-file op-log。`fsync` 只建立顺序边界并合并日志，掉电保护窗口负责保存未刷写日志。rTIO 消费封存的 checkpoint 批次，批量建立 NVRecord、block mapping 和 redirect，再继续现有 migration/reclaim。

**Tech Stack:** Rust、Asterinas kernel、现有 rNVPC frame/metadata API、现有 rTIO worker 和 PageCache。

**Spec:** `docs/os_com_implementation/os_com_refactor_plan/033-cross-media-operation-log-model/README.md`

## Global Constraints

- 普通 `write()` 不执行 `clflush`，只使用顺序栅栏保证 op-log 插入顺序。
- 普通 `write()` 不构建持久 redirect、NVRecord、SSD block mapping 或 SSD 分配元数据。
- `fsync` 不等待 SSD 写回。
- op-log 达到 256 条或 64 KiB 时封存 checkpoint 批次。
- checkpoint 批次按文件顺序处理，不能跨文件合并操作语义。
- writeback/reclaim 不在 I/O 等待期间持有 inode、extent 或全局 pool 锁。
- 目录操作使用独立的 per-dir op-log，rename-in 和 rename-out 必须成对处理。
- 暂不加入软件 panic、死锁、活锁和线程恢复逻辑。

## Review Focus

- write 与 checkpoint 并发追加时，checkpoint 只能消费边界之前的日志。
- truncate 覆盖多个 write 范围时，保留 block mapping 回收信息。
- fsync 连续调用不能生成无法消费的空批次。
- checkpoint 重试不能重复分配 SSD block 或重复建立 redirect。
- migration 期间新的 write 必须进入新日志，不能修改已封存批次。

### Task 1: 完善操作日志批次接口

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/operation_log.rs`
- Test: `kernel/src/fs/fs_impls/ext4/operation_log.rs`

**Interfaces:**
- Produces `FileCheckpointBatch { sequence, operations }`。
- Produces `FileOperationLog::seal_checkpoint(sequence) -> Option<FileCheckpointBatch>`。
- Produces `FileOperationLog::take_pending_checkpoint() -> Option<FileCheckpointBatch>`。

- [ ] **Step 1: 写失败测试**

覆盖连续 fsync、空 checkpoint、truncate 保留和重复 seal。断言同一个 sequence 只能消费一次。

- [ ] **Step 2: 运行测试确认失败**

运行独立 `rustc --test` 操作日志测试，确认缺少接口或断言失败。

- [ ] **Step 3: 实现批次状态**

增加 sealed batch 状态，禁止重复消费同一 marker，并将空操作批次过滤掉。

- [ ] **Step 4: 运行测试确认通过**

运行操作日志测试，要求全部通过。

### Task 2: 将普通 rNVPCe write 改为最新视图更新

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/rnvpce_page_cache.rs`
- Test: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`

**Interfaces:**
- Produces `Inode::append_file_write(range, nv_pages, inode_size)`。
- Produces `Inode::append_file_truncate(range)`。
- Keeps `FileOperationLog` as the only frontend operation record.

- [ ] **Step 1: 写失败测试**

新增 write path test，断言普通 rNVPCe write 返回后只存在 PageCache/NVPage 和 op-log 状态，未创建新的 SSD mapping allocation request。

- [ ] **Step 2: 运行测试确认失败**

运行对应 ktest，确认当前 `commit_rnvpce_native_write` 仍执行 redirect/NVRecord/SSD admission。

- [ ] **Step 3: 拆出 `write_rnvpce_latest_view`**

从 `write_rnvpce_at` 中保留请求校验、NVPage 分配、用户数据复制、PageCache 更新和内存 inode 更新。删除该路径对 `commit_rnvpce_native_write` 的调用，改为追加 `write` op-log。

- [ ] **Step 4: 处理容量等待**

普通 write 只等待 NVPage/PageCache 容量。SSD admission、block allocation 和 extent mutation 移到 checkpoint worker。

- [ ] **Step 5: 运行测试确认通过**

验证首次写、追加写、覆盖写、跨页写和容量压力下的返回数据及 op-log 范围。

### Task 3: 改造 fsync 边界

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/operation_log.rs`
- Test: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`

**Interfaces:**
- `Inode::append_file_checkpoint()` 返回封存批次序号。
- `Inode::take_file_checkpoint_batches()` 返回待处理批次。

- [ ] **Step 1: 写失败测试**

验证 fsync 阻塞同文件新 write，范围合并后只封存边界前操作，且不等待 SSD BIO。

- [ ] **Step 2: 实现文件同步状态**

增加 per-file checkpoint gate 和待同步计数。fsync 建立边界、封存批次并等待批次进入 NVM protected view。

- [ ] **Step 3: 移除 fsync 前台 NVM flush**

普通 fsync 不调用 `clflush`。保留 `sfence` 顺序保证。掉电保护窗口和 rTIO checkpoint 负责后续 NVM 刷写。

- [ ] **Step 4: 运行测试确认通过**

验证连续 fsync、fsync 与 write 并发、fdatasync 范围和空日志行为。

### Task 4: 建立 rTIO checkpoint consumer

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/worker.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Test: `kernel/src/fs/fs_impls/ext4/migration.rs`

**Interfaces:**
- Produces `Ext4::claim_file_checkpoint_batches(inode) -> Vec<FileCheckpointBatch>`。
- Produces `Ext4::checkpoint_file_batch(inode, batch) -> Result<CheckpointResult>`。

- [ ] **Step 1: 写失败测试**

验证 worker 能取到封存批次，批次处理期间新 write 进入下一日志，重复消费同一批次被拒绝。

- [ ] **Step 2: 接入 inode owner worker**

worker 只处理其负责 inode 的 checkpoint，不扫描全局 inode 集合。取批次时不持有 inode write lock 等待 I/O。

- [ ] **Step 3: 实现 checkpoint mapping 分配**

对 `write` 范围检查现有 SSD mapping。缺失范围调用现有批量 SSD block allocator，已有范围只登记数据写回。`truncate` 生成 mapping 回收项。

- [ ] **Step 4: 建立 NVRecord 和内存 redirect**

使用现有 rNVPC range/extent API 批量建立 NVRecord 和连续 redirect entry。操作必须可重入，已存在目标 mapping 时复用并继续。

- [ ] **Step 5: 运行测试确认通过**

验证首次写、追加写、覆盖写、truncate、checkpoint 重试和多 inode worker 分配。

### Task 5: 接通现有 migration/reclaim

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/batch.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration/worker.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Test: `kernel/src/fs/fs_impls/ext4/migration.rs`

**Interfaces:**
- `CheckpointResult` 提供可迁移 NVPage 范围、SSD target 和 mapping 状态。
- 现有 `finish_rnvpce_durable_result` 消费 checkpoint 产生的批次。

- [ ] **Step 1: 写失败测试**

验证 checkpoint 批次产生的连续 NVPage 可以被一次 migration batch 处理，device flush 后才进入 reclaim。

- [ ] **Step 2: 合并迁移入口**

让 mapping-free checkpoint entry 和已有 redirect entry 共用候选、BIO、completion 和 reclaim 状态机。

- [ ] **Step 3: 保持回收顺序**

先清理 redirect，再清理 PageCache 索引，最后清零 NVPage bitmap。迁移期间不持有全局资源锁。

- [ ] **Step 4: 运行测试确认通过**

验证迁移成功、BIO 失败、redirty、重复 completion、容量等待和批量 reclaim。

### Task 6: 接入目录 op-log

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/dir/*.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/operation_log.rs`
- Test: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`

**Interfaces:**
- `Inode::append_directory_operation(DirectoryOperation)`。
- `Inode::take_directory_checkpoint_batches()`。

- [ ] **Step 1: 写失败测试**

验证 create、delete、rename-in/out 生成目录日志，rename 两端共享 transaction ID。

- [ ] **Step 2: 接入 create/delete**

目录内存索引先更新，目录 op-log 记录 inode 分配或回收，checkpoint 再提交 directory mapping。

- [ ] **Step 3: 接入 rename**

成对生成 rename-out 和 rename-in，checkpoint 不允许只提交一端。

- [ ] **Step 4: 运行测试确认通过**

验证创建、删除、跨目录 rename 和 checkpoint 重试。

### Task 7: 恢复与旧路径切换

**Files:**
- Modify: `kernel/src/fs/fs_impls/ext4/fs.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/migration.rs`
- Modify: `kernel/src/fs/fs_impls/ext4/inode/mod.rs`
- Test: `kernel/src/fs/fs_impls/ext4/nv_tests.rs`

- [ ] **Step 1: 写失败测试**

注入 write、fsync、checkpoint、migration 各阶段的停止点，验证恢复只接受 NVM protected view 和 SSD mapping。

- [ ] **Step 2: 实现 checkpoint 重放**

恢复扫描 per-file/per-dir op-log，重新执行未完成 block/directory mapping 分配。重复分配必须复用已有 mapping。

- [ ] **Step 3: 实现 migration 重试**

未完成迁移的 NVPage 重新标记 dirty，丢弃旧 DRAM attempt，不恢复旧锁和在途计数。

- [ ] **Step 4: 删除旧前台提交入口**

确认普通 rNVPCe write 不再调用 `commit_rnvpce_native_write`、`publish_rnvpce_clean_nv` 之外的前台持久发布逻辑。保留旧函数仅供迁移兼容或删除未使用实现。

- [ ] **Step 5: 运行完整验证**

运行操作日志单元测试、EXT4 ktests、rNVPC integrity tests、4 KiB random write、128 KiB append、fsync 和迁移回收测试。

## 提交顺序

每个任务单独提交，建议使用以下提交主题：

1. `Add bounded file operation checkpoint batches`
2. `Route rnvpce writes through latest-view operation logs`
3. `Separate fsync ordering from NVM flush`
4. `Consume file checkpoints in rTIO workers`
5. `Migrate checkpoint ranges through batched reclaim`
6. `Add directory operation logs`
7. `Replay operation logs during recovery`
