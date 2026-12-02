# 029：rNVPCe 持久化延迟 SSD 分配与并行迁移

日期：2026-12-01。状态：Approved design，待实现。

## 1. 问题

当前 rNVPCe 的同步写在返回前不仅持久化 NVPage、redirect 和 inode，还为每个首次写入页分配最终
SSD block、更新分配元数据并建立 SSD extent mapping。4 KiB append 因而把一次可在 NVM 上独立提交的
同步写扩大为一次完整的 SSD 空间分配事务。多个线程交织 append 时，每次写独立选择 SSD block，逻辑连续的
数据容易形成大量短 extent；rTIO 随后只能提交短 BIO，并重复处理分配和映射状态。

这项前台工作不是同步写可恢复性的必要条件。只要 NVPage 数据、逻辑范围到 NVPage 的持久 redirect，以及
使该范围可见的 inode generation/size 已在 NVM 上按顺序发布，Achilles 恢复后就能从 NVM 读取最新数据。
SSD block 在此时可以尚未分配。

本设计引入 **持久化延迟分配（durable delayed allocation）**：前台仅预留未来所需的 SSD 容量额度；rTIO
在形成迁移批次后成段分配物理空间，并让 data BIO 与 NVM 中原生 EXT4 分配/映射元数据的持久化并行。

## 2. 目标与非目标

目标：

- 同步 `write()` 返回时，最新数据和可恢复映射已在 NVM 上持久化；
- 首次写和 append 的前台路径不选择 SSD block，不修改 SSD bitmap/GDT/extent mapping；
- 相邻的多个前台写可在迁移时共同获得连续 SSD extent，并形成大 BIO；
- SSD data I/O 与 NVM 原生分配/映射元数据更新之间没有持久化顺序等待；
- 任一迁移阶段崩溃后仍从 redirect 找到 NVM 最新副本，并可幂等地重新迁移；
- BIO 读取 NVPage 期间只保护精确迁移范围，不阻塞同 inode 的其他范围。

非目标：

- 不保证未完成的写在崩溃后可见；
- 不要求未完成迁移产生的SSD空间立即在线回收，允许Achilles恢复协调后再由fsck清理剩余孤儿分配；
- 不实现 inode/locality-group 长期预分配；迁移批次只为当前候选范围分配空间；
- 不改变 rNVPC WAL 模式；本设计仅适用于 rNVPCe/rTIO；
- 不允许在缺少 Achilles 恢复层时把尚未迁移的 SSD 单独挂载为最新文件系统镜像。

## 3. 核心不变量

1. **可定位的 NVM 最新副本。** inode generation 使一个写入范围可见之前，其 NVPage 数据和 persistent
   redirect 必须已经持久化。
2. **最新副本先于回收。** 只有 data BIO 完成、SSD 分配/映射元数据在 NVM 中持久化，且迁移期间没有发生
   重叠写，才能把该范围标为 SSD 保存最新副本。
3. **单一在途迁移。** 每个 NVPage 同时至多属于一个在途 data BIO；旧 attempt 完成前不能再次选择该页。
4. **DMA 期间内容不可变。** 零拷贝 BIO 完成前，前台不能修改其引用的 NVPage；保护范围严格等于迁移范围。
5. **重新写入否决旧结果。** BIO 完成后允许前台覆盖 NVPage；一旦设置 `redirtied`，旧 attempt 不得发布
   SSD 最新副本或回收 NVPage。
6. **分配失败不破坏最新数据。** SSD 分配、元数据持久化或 data BIO 任一失败时，persistent redirect 继续
   指向 NVM 最新副本。
7. **容量不过量承诺。** 前台发布新的无 SSD mapping redirect 前，必须取得覆盖数据和最坏extent增长的
   SSD admission credit。

## 4. 持久化 redirect 状态

`NvRedirectExtentRecord` 不再复制 `ssd_block_start`。具体 SSD blocks 只保存在原生 EXT4 extent tree 中，
避免一段逻辑/NV范围对应多个物理extent时无法表示，也避免control plane与原生元数据各保存一份可能分歧
的SSD mapping。redirect只记录最新副本位置和是否已经建立可恢复的SSD mapping：

```rust
enum NvRedirectLatestCopy {
    LatestOnNvNoSsdMapping = 1,
    LatestOnNvWithSsdMapping = 2,
    LatestOnSsdPendingFree = 3,
}
```

- `LatestOnNvNoSsdMapping`：NVM保存最新副本，原生extent tree不保证存在该范围的SSD mapping；
- `LatestOnNvWithSsdMapping`：NVM仍保存最新副本，但SSD block、bitmap/GDT和extent mapping已在NVM
  中完成；恢复和下一轮迁移通过原生extent tree查找并复用目标；
- `LatestOnSsdPendingFree`：SSD 保存最新副本，NVPage 尚未解除引用或回收。

`visibility_generation` 的语义不变：恢复只接纳 generation 不晚于已恢复 inode generation 的 redirect。
迁移中的 `in_flight`、BIO 完成状态和 `redirtied` 只属于 DRAM 状态；崩溃后不恢复旧 attempt，而是从上述
持久状态重新选择候选范围。

## 5. 前台同步写协议

首次写和 append 采用以下顺序：

```text
1. 规划逻辑范围，并检查已有 redirect/SSD baseline
2. 从 DRAM SSD admission ledger 取得等量容量额度
3. 分配连续 NVPage range
4. 写入并持久化 NVPage 数据
5. 持久化 LatestOnNvNoSsdMapping redirect
6. 发布 inode generation、file size 和 block count
7. 激活 DRAM dirty redirect 索引
8. write() 返回
```

inode 发布是本次同步写的提交点。步骤 4 前崩溃不产生可见写；步骤 5 后、步骤 6 前崩溃时，恢复通过
`visibility_generation` 丢弃不可达 redirect；步骤 6 后崩溃时，恢复可由 redirect 定位并读取 NVPage。

前台不再执行：

- `allocate_rnvpce_ssd_blocks()`；
- SSD allocation intent 的物理范围发布；
- 新 SSD extent entry 的插入、分裂或 root 更新；
- bitmap/GDT 的 SSD 目标分配更新。

新 append 尚未迁移时，inode 的 SSD extent root 可以不覆盖该逻辑范围。读取路径先查询 persistent redirect
重建的 DRAM 索引；只有未命中 redirect 时才查询 SSD baseline extent tree。`i_size` 决定逻辑可见范围，
`i_blocks` 在前台按已提交 NVM 数据页计数，迁移时不得再次增加。

## 6. SSD 容量额度

容量额度解决“同步写已经成功，但以后没有 SSD 空间可迁移”的问题，同时不在前台选择物理块。

- 挂载时，`available_credit = NVM最新bitmap中的SSD free blocks - 尚无SSD mapping的可见redirect
  所承诺的数据和extent元数据blocks`；
- 前台使用原子 admission ledger 取得额度，额度不足时在任何 inode、redirect 或 allocator 锁外等待；
- redirect 未发布成功时归还额度；inode 已发布后，该额度由 redirect 的持久状态代表；
- 一个N页新redirect按最坏N个physical runs预留`N + N * (EXT4_MAX_EXTENT_DEPTH + 1)`个blocks；每个
  run的metadata额度覆盖一次extent插入在各层可能产生的新节点，迁移形成更少runs后立即归还未消费额度；
- 普通EXT4数据和元数据分配也必须查询同一ledger，只能使用`physical_free - outstanding_delayed_credit`；
  rTIO迁移持有reservation token，允许消费自己预留的数据和extent元数据额度；
- 迁移把redirect从`NoSsdMapping`转为`WithSsdMapping`时，额度转为bitmap中的实际占用；
- 恢复扫描 inode generation 和 redirect 即可重建未分配额度，无需频繁更新独立的全局持久计数；
- 新pool格式不再创建或恢复`SpaceReservationRecord`；开发期间旧路径只在功能激活前保留，最终格式升级时
  与旧pool image一起拒绝，不形成两套正式账本。

DRAM ledger 只负责并发 admission，不是崩溃一致性的来源。恢复发现 ledger、redirect 计数和 bitmap
free count 不一致时，以持久 redirect 与 NVM 最新原生分配元数据为准重建。

## 7. rTIO 候选合并与目标选择

rTIO可以跨前台事务边界合并候选。例如A1、A2、A3、A4已分别完成同步写，只要它们属于同一inode、
逻辑连续、均为`LatestOnNvNoSsdMapping`且总长度不超过128页，就可组成一个迁移批次。NV slots不必连续；
BIO的内存侧用scatter-gather segments按逻辑顺序引用各NVPage。不同`visibility_generation`也不阻止合并，
因为各generation均已被当前inode generation覆盖。

迁移首先在 DRAM allocator 中选择并临时占用 SSD blocks。该步骤必须先于 BIO，因为块请求需要目标 LBA，
但它不要求分配元数据已经持久化。allocator 应优先为整个迁移范围返回一个连续 extent；物理碎片导致一次
返回不足时，优先选择最大连续区间并使用有界greedy fallback，同时仍属于同一迁移批次。

临时占用必须在释放 block-group 细粒度锁前进入 group 的 pending-allocation 索引，防止另一 worker 选择相同
blocks。一个迁移批次可以产生多个SSD extents和BIO，原生extent tree是这些mapping的唯一持久来源。
不得跨BIO持有group lock、spinlock或inode lock。

## 8. Orderless 迁移双分支

目标 blocks 选定后立即启动两个相互无依赖的分支：

```text
                           ┌─ data branch ─────────────────────┐
选择并临时占用 SSD blocks ─┤  零拷贝提交 NVPage BIO           ├─ join
                           └─ metadata branch ─────────────────┘
                              加载/修改/持久化 NVM 中原生
                              bitmap、GDT、extent mapping
```

metadata branch 采用 028 定义的原生 EXT4 元数据镜像和 sidecar，不向 SSD 同步写 bitmap、GDT 或 extent。
完成后发布`LatestOnNvWithSsdMapping`，使崩溃恢复可以从原生extent tree复用已完成分配；发布前崩溃允许
把data BIO目标视为孤儿，并重新分配。

“data与metadata并行”不取消metadata branch内部的soft-update依赖。原生block bitmap必须先持久化分配，
再更新GDT和superblock free-block计数，最后发布引用该block的extent mapping；共享同一个bitmap、GDT、
superblock或extent block的迁移通过028的物理metadata-block publication gate合并并串行发布，禁止旧镜像
覆盖新镜像。bitmap是恢复分配状态的最终依据；恢复/最终导出依据bitmap重新核对并持久化GDT与superblock
计数。这里消除的是data BIO与整条metadata branch之间的等待边，而不是EXT4元数据内部的必要依赖。

data branch 在当前 SSD PLP 契约下以成功 BIO completion 作为数据持久化完成。若设备不提供该契约，必须
在 join 前加入 durability epoch/FLUSH；这不是两分支之间的顺序依赖。

## 9. 精确范围写保护与重新写入

候选 entry 认领时获取一次精确范围 migration write pin：

- pin 覆盖 entry 中实际提交 BIO 的 NVPage 范围；
- BIO completion 前，重叠前台写在 wait queue 上等待；非重叠范围继续执行；
- BIO completion 后立即解除 DMA/write pin，不等待 metadata branch；
- 此后前台若覆盖该范围，在同一 entry 的 DRAM migration state 中设置 `redirtied`；
- attempt 尚未结束时，该 entry 不重新进入候选队列。

truncate、hole punch及其他会移除映射的操作必须参加同一范围协调：与`IoInFlight`范围重叠时等待BIO完成，
随后取消或吸收旧attempt，再解除redirect和SSD mapping。第一阶段若尚未接入某项操作，必须拒绝该操作，
不能绕过range state继续修改映射。

BIO完成到join之间，前台只允许对原NVPage范围原地覆盖并设置`redirtied`。需要split、replace或extend
redirect的写继续等待旧attempt关闭；旧attempt不允许把结果发布到successor entry。

不使用 bounce page，也不在 BIO 存续期间假设 virtio 已复制数据。virtqueue descriptor 可能持续引用原
NVPage，因此写保护必须保持到 completion。

## 10. Join、发布与回收

join 条件为：

```text
data BIO 成功完成
AND NVM 中 SSD allocation/mapping 已持久化
AND attempt记录的逻辑/物理runs等于当前原生extent tree解析结果
AND redirtied == false
```

满足全部条件时：

1. 将 redirect 持久化为 `LatestOnSsdPendingFree`；
2. 把 DRAM entry 标为 Clean；
3. 解除 redirect 对 NVPage 的持久引用；
4. 归还 NVPage range并唤醒容量等待者。

若BIO完成后发生重叠写，保持`LatestOnNvWithSsdMapping`和Dirty；下一轮迁移从原生extent tree复用该
SSD mapping。
若 data 或 metadata 分支失败，保持 NVM 最新副本；明确未发布且可安全撤销的 block 可在线归还，提交状态
不确定的 block 留给 fsck，不能为了避免泄漏而错误释放可能被映射引用的空间。

## 11. 崩溃状态解释

| 崩溃点 | 可恢复状态 | 恢复动作 |
| --- | --- | --- |
| NVPage/redirect 发布前 | 旧 inode generation | 回收未发布 NV slot |
| redirect 后、inode 前 | redirect generation 过新 | 丢弃 redirect并回收 NV slot |
| inode 后、SSD 目标选择前 | `LatestOnNvNoSsdMapping` | 从 NVPage 读取并重新迁移 |
| data BIO 在途 | `LatestOnNvNoSsdMapping` | 设备重置后重新选择目标；执行Achilles孤儿协调 |
| 分配元数据部分完成 | NVM redirect 仍保存最新副本 | 放弃旧 attempt，重新分配或复用完整目标 |
| `WithSsdMapping` 后、data 完成前 | NVM 保存最新副本 | 从原生extent tree取得mapping并重交data BIO |
| 两分支完成、最新副本切换前 | NVM 保存最新副本 | 可安全重新迁移 |
| `LatestOnSsdPendingFree` 后 | SSD 保存最新副本 | 完成 NVPage 回收 |

恢复挂载前，块层必须已重置设备并保证旧请求不会在新请求之后迟到完成；这是 Achilles 的块 I/O 前置契约。

恢复分两阶段进行：首先，rNVPC pool scan只按record自身字段校验redirect并返回待协调记录，同时恢复028的
native metadata latest-copy索引；随后，EXT4完成resolver及inode重建，再调用mapping reconciliation，通过
原生inode/extent tree验证`WithSsdMapping`和`LatestOnSsdPendingFree`并激活DRAM redirect索引。低层
redirect decode不能持有或调用尚未挂载的`Ext4`对象。

这里的“泄漏回收”分两层：Achilles恢复先用可见redirect、原生extent tree和allocation intent协调NVM最新
bitmap中的孤儿分配并导出一致元数据；e2fsck只在SSD镜像完成导出后处理仍未被任何extent引用的SSD空间，
不能要求e2fsck理解NVM sidecar或在途状态。

## 12. 与其他计划的关系

- 029 取代 028 中“前台首次写建立最终 SSD 数据映射”的部分；028 的原生 EXT4 元数据镜像、resolver 和
  metadata sidecar 仍是 metadata branch 的前置机制。
- 019 的范围写事务继续负责NVPage与redirect的批量发布，但新redirect可以没有SSD mapping。
- 022 的 inode-owner worker和多队列提交保持不变；worker 增加目标选择及 metadata branch。
- 023 的 durability epoch 仅在设备不满足 PLP completion 契约时启用。
- 024/017 的并行回收继续在 `LatestOnSsdPendingFree` 之后工作。
- 只要inode仍存在`LatestOnNvNoSsdMapping` redirect，027/028不得把该inode/extent元数据切换为SSD保存
  最新副本。`sync`/卸载必须先完成数据分配与迁移，再按依赖顺序导出inode、extent、bitmap、GDT和
  superblock计数。
- 现有逐页 SSD baseline guard 已删除；029 不重新引入该全局索引。

## 13. 实施阶段

1. 扩展redirect持久状态与恢复扫描，支持无SSD mapping的可见范围；
2. 建立可由 redirect 重建的 SSD admission ledger；
3. 在rTIO中实现连续候选合并、DRAM pending mapping reservation和迁移时分配；
4. 并行运行data/metadata branch，拆分BIO pin与attempt生命周期；
5. 实现`redirtied`否决、mapping复用及completion/reclaim状态转换；
6. 在上述后台能力可用后，从前台首次写中移除SSD物理分配和extent mapping发布；
7. 增加故障注入、恢复、空间泄漏检查和性能验证。

详细任务见
[`docs/superpowers/plans/2026-12-01-rnvpce-durable-delayed-allocation.md`](../../../superpowers/plans/2026-12-01-rnvpce-durable-delayed-allocation.md)。

## 14. 验收标准

正确性：

- 同步append返回后，在尚无SSD mapping的情况下重启仍能读回数据；
- redirect 发布和 inode 发布之间每个故障点均恢复旧状态或完整新状态；
- data BIO 与 metadata branch 的完成顺序互换不影响恢复结果；
- completion发布SSD最新副本前确认BIO目标与当前原生extent mapping完全相同；
- BIO completion 前重叠写等待，completion 后重叠写使旧 attempt 无法切换最新副本；
- 同一 NVPage 不出现两个同时在途 BIO；
- 迁移失败和重启后可继续写入、迁移和回收；
- mapping-free redirect存续期间inode/extent metadata export被阻止；
- `sync`/卸载完成后 SSD 原生文件系统包含全部已提交数据和一致元数据。

结构与性能：

- append 前台路径不调用 SSD block allocator，不修改 bitmap/GDT/extent；
- 四个连续4 KiB append可由一个迁移范围处理，并在 SSD 连续时提交一个多段 BIO；
- 128 KiB连续写的 SSD 分配、metadata publication 和 latest-copy切换按范围而非32个页执行；
- 4 KiB append 的前台延迟分解中不再包含物理分配和 SSD extent tree更新；
- 1/16/32线程 append 下的 extent 数量和平均 BIO 大小相较当前基线显著改善。
