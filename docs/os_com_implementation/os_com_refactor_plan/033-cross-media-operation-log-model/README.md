# 033：跨介质操作日志与延迟一致性模型

状态：设计已确认，已完成操作日志接口和前台记录骨架，checkpoint、迁移接入、目录日志和恢复仍在实现中。

对应实现计划和进度记录见 [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md)。

## 1. 设计前提

Achilles 的 CPU→NVM、NVM→SSD 全链路由电池保护。NVDIMM 具有掉电保护窗口，掉电发生时能够把窗口内的 op-log 写回 NVDIMM。本计划暂不处理软件 panic、死锁、活锁和线程永久休眠。

目标是保证文件系统一致性，不保证单个普通 write 的原子性。没有进入 NVM protected view 的 write 可以在恢复时被丢弃。

## 2. 三层视图

| 视图 | 内容 | 作用 |
|---|---|---|
| latest view | PageCache、NVPage、DRAM inode、目录 PageCache 和 DRAM Page | 响应普通读写 |
| NVM protected view | 已按顺序写入 NVDIMM，或仍处于掉电保护窗口的 per-file/per-dir op-log 与对应 NVPage | 记录掉电后可恢复的最新文件状态 |
| disk persistent view | SSD block mapping 与 SSD 数据块 | 提供独立的 SSD 文件系统状态 |

## 3. per-file op-log

文件级日志包含 `write`、`truncate` 和 `checkpoint`。

`write` 不区分首次写入、追加写和覆盖写。前台分配 NVPage、复制数据、更新内存 inode 和 PageCache，然后追加 write 记录。checkpoint 根据已有 block mapping 判断是否分配 SSD block。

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

fsync 阻塞该文件的新请求，合并边界之前的日志范围，并使用 `sfence` 保证日志项顺序。fsync 不执行 `clflush`，也不等待 NVDIMM 持久化或 SSD 写回。掉电保护窗口负责保存尚未刷写的 op-log。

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

checkpoint 先向当前 op-log 插入边界记录，再收集边界之前的操作，批量 `clflush` 封存的 op-log，分配 block mapping。它为相关 NVPage 建立 NVRecord，并为连续 NVPage 建立内存 redirect entry。checkpoint 之后，writeback 才能使用这些映射进行迁移。

### op-log 窗口

每个文件和目录维护有界 op-log。日志达到长度或字节阈值时，rTIO 封存当前窗口并批量刷写：

```text
追加 op-log
    ↓
sfence 保证插入顺序
    ↓
达到窗口阈值
    ↓
rTIO 批量 clflush op-log
    ↓
checkpoint 批量建立 block/directory mapping
    ↓
writeback/reclaim
```

窗口未满时，普通 write 和 fsync 不触发单条日志的 `clflush`。

## 4. per-dir op-log

目录级日志包含 `create`、`delete`、`rename-in`、`rename-out` 和 `checkpoint`。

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

1. 不在掉电保护窗口内、且尚未完成 `clflush` 的 op-log 及其 NVPage 视为未成功写入并回收。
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
