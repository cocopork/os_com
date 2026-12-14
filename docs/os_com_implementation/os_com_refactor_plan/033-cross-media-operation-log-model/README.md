# 033：跨介质操作日志与延迟一致性模型

状态（2026-12-13）：前台暂存 NVPage，drain 在暂存索引锁内认领页面，释放索引锁后发布。文件完整页覆盖且已有 written SSD mapping、没有重叠 redirect 时，直接发布原 slot 的 NV mapping。其他情况保留逐页 native 提交。fsync 主动排空暂存页。每 inode 暂存上限为 32 页。独立的持久元数据操作日志与恢复重放待实现。[此前逐页排空版本的随机覆盖写实验](../../../experiments/fio/temporary/op-log-async-overwrite-20261213/README.md)

对应实现计划和进度记录见 [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md)。

## 1. 设计前提

Achilles 的 CPU→NVM、NVM→SSD 全链路由电池保护。NVDIMM 具有掉电保护窗口，掉电发生时能够把窗口内的 op-log 写回 NVDIMM。本计划暂不处理软件 panic、死锁、活锁和线程永久休眠。

目标是保证文件系统一致性，不保证单个普通 write 的原子性。没有进入 NVM protected view 的 write 可以在恢复时被丢弃。

## 2. 三层视图

| 视图 | 内容 | 作用 |
|---|---|---|
| latest view | PageCache、NVPage、DRAM inode、目录 PageCache 和 DRAM Page | 响应普通读写 |
| NVM protected view | NVPage、已发布的 NVRedirectExtentRecord，以及受保护的 inode/目录元数据操作日志 | 恢复文件内容、可见长度和目录关系 |
| disk persistent view | SSD block mapping 与 SSD 数据块 | 提供独立的 SSD 文件系统状态 |

## 3. per-file op-log

文件级日志包含 `write`、`truncate` 和 `checkpoint`。

追加写和覆盖写统一在 DRAM 的 per-file op-log 中追加 `write`。drain 按操作顺序合并封存边界内的范围，再根据最终 inode 状态和已有 SSD mapping，逐段判断恢复时需要重做哪些元数据更新。已有映射上的纯数据更新通过 NVPage 和已发布的 NVRedirectExtentRecord 恢复。对于需要创建或修改 SSD mapping 的范围，drain 将逻辑范围和待执行的映射操作记入持久元数据 op-log。inode size 等关键字段按合并后的结果记录。实际分配 SSD block 可留到 rTIO 迁移时执行。

`truncate` 记录新的文件长度和被删除范围。checkpoint 删除对应 block mapping，并回收 SSD block。

### write

```text
分配 NVPage
    ↓
复制用户数据
    ↓
更新内存 inode 和 PageCache
    ↓
追加 per-file write op-log
```

普通 write 不构建持久 redirect entry，不分配 SSD block，不更新 SSD extent，也不等待 NVM 持久化事务。追加 op-log 时使用 `sfence` 保证日志项插入顺序。

### fsync

fsync 捕获同一文件的操作边界。纯数据覆盖的 write 日志只在 DRAM 调度使用；返回前须保证该版本数据和指向它的 NVRedirectExtentRecord 可恢复。若已有 SSD 最新副本，则可使用已完成的 SSD 状态。追加写还须让准确的 inode size 更新进入受保护的元数据日志。元数据日志利用掉电保护窗口保证可恢复性，后台按窗口批量刷写。目录 create、unlink 和跨目录 rename 同样需要可重放的元数据记录。实现持久元数据日志前，涉及元数据的操作沿用已有的同步提交协议。

例如：

```text
write [0, 5)
write [5, 10)
truncate [4, 7)
```

合并结果为：

```text
write [0, 4)
write [7, 10)
```

### checkpoint

数据 checkpoint 认领边界前的 NVPage，发布已有 slot 的 NV mapping。逻辑和物理都连续的页可合并为同一条 redirect。rTIO 迁移时再解析 SSD mapping，复用已有块或分配缺失块。元数据 checkpoint 消费受保护的元数据日志。

### op-log 窗口

每个文件和目录维护有界 op-log。日志达到长度或字节阈值时，rTIO 封存当前窗口并批量刷写：

```text
追加 op-log
    ↓
sfence 保证插入顺序
    ↓
达到窗口阈值
    ↓
rTIO 批量刷写需要恢复的元数据日志
    ↓
发布 NV mapping / 应用元数据更新
    ↓
writeback/reclaim
```

窗口未满时，普通 write 和 fsync 不触发单条日志的 `clflush`。

## 4. per-dir op-log

每个目录更新都进入可重放的 per-dir 元数据 op-log，包括 create、unlink/delete 和 rename；跨目录 rename 的两端成对记录。checkpoint 标记日志边界。

- `create` 在内存目录索引中建立目录项并记录 inode 分配。
- `delete` 从内存目录索引中移除目录项并记录 inode 回收。
- `rename-out` 和 `rename-in` 共享 rename transaction ID，并相互指向对方。
- 目录 checkpoint 批量更新 directory mapping、inode 分配状态和父目录属性。

目录更新不能先把 dentry 写入目录 NVPage，再异步分配 inode。create 的持久化顺序为：

```text
分配 inode
    ↓
记录 create op-log
    ↓
持久化 inode 分配状态
    ↓
发布父目录 dentry
```

delete 的顺序为：

```text
删除父目录 dentry
    ↓
删除 directory mapping
    ↓
回收文件 block mapping
    ↓
回收 inode
```

## 5. writeback/reclaim

writeback 选择一个文件中未被 write 锁定的连续 NVPage，锁住后提交数据和 SSD 元数据 I/O。迁移批次完成后发出一次 device flush，再执行 reclaim。

reclaim 的顺序为：

```text
清理 redirect entry
    ↓
清理 PageCache 中的 NVPage 索引
    ↓
替换为 Clean DRAM Page 或保留 Clean NVPage
    ↓
清零 NVPage bitmap
```

## 6. 恢复

恢复只依赖 NVM protected view 和 disk persistent view。

1. 从已发布的 NVRedirectExtentRecord 定位有效 NVPage。普通 write 的 DRAM 日志在重启时丢弃；仅在确认没有持久映射或可恢复元数据操作引用后才能回收 slot。
2. 已持久化的 per-file/per-dir op-log 继续后续 checkpoint。
3. 未完成 checkpoint 重新扫描操作日志，重新执行 block mapping 分配。分配必须可重入，重复执行不能重复占用 SSD block。
4. 未完成 migration 的 NVPage 重新标记 dirty，再次迁移。
5. rename 必须按成对的 rename-out/rename-in 恢复，不能让两个目录同时可见。

恢复保证文件系统结构一致，允许丢弃未持久化 write 的数据。

## 7. 实现边界

需要新增 per-file 和 per-dir op-log 所有权、边界记录、范围合并和 checkpoint worker。普通 write 路径移除 redirect 构建、NVRecord 构建、SSD block 分配和 NVM 持久化等待。现有 rTIO 负责 checkpoint 之后的 migration/reclaim。

实现必须保持 per-file/per-dir 队列独立，不能重新引入全局 op-log、全局 metadata mutex 或持锁等待 SSD I/O。

## 8. 与旧计划的关系

本计划取代 029 中“同步 write 直接持久化 redirect 和 inode size”的前台路径。018 的 redirect 范围迁移、022 的 inode-owned worker、024 的批量回收和 025 的 PageCache 状态可复用，但需要适配新的 op-log 边界。
