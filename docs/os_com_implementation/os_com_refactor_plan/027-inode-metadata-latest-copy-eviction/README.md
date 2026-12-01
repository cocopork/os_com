# 027：inode/extent 元数据最新副本位置导出与 NVM slot 回收

日期：2026-11-28。状态：Planned，设计已确认，尚未修改代码或执行验证。

## 1. 背景

当前 Achilles Native 路径会为新文件持久化 fixed inode 和 extent root，并在后续结构更新中继续
分配 NVM metadata frame。一个逻辑上很小的 inode 或 extent node 仍占用一个 4 KiB slot。
rTIO 已能把数据页切换为 SSD 保存最新副本并回收 NVPage，但 inode、extent node 等最新元数据仍长期驻留
NVM。包含大量小文件的 filebench 预创建阶段因此可能先耗尽 metadata slot，即使 SSD 仍有充足空间。

现有 `export_nv_for_sync()` 能把 NVM 映射导出到 native EXT4，说明序列化和 SSD 发布已有部分基础，
但它是显式 sync/unmount 使用的同步、全局导出路径，且不回收 NVM 元数据。后台容量管理不能直接
调用该入口，应复用其底层转换逻辑并实现 inode 粒度的异步最新副本位置切换。

## 2. 设计决定

采用**整 inode 最新副本导出**：只有当 inode 已不存在 NVM 最新数据时，才把该 inode 的完整 native
inode/extent 结构持久化到 SSD，并用一次 inode 级条件发布把元数据最新副本位置从 NVM 切换到 SSD。切换
成功后，原 NVM inode、extent node 和辅助 metadata slot 全部成为不可达对象并可回收。

第一版不实现叶节点或 extent 子树的混合最新副本。一个 inode 的元数据要么由 NVM fixed inode root
及其可达图最新副本管理，要么完全由 SSD native inode/extent tree 最新副本管理。该约束避免在恢复时解释
跨介质父子指针，也把最终发布点缩小为一个 inode latest-copy location selector。

后台采用“常驻空闲水位 + 高压力加速”策略：平时提前导出长期未修改的冷 inode，维持 metadata
slot 空闲储备；低于低水位时降低扫描频率，高于高水位时增加并发和批量。前台只有在空闲储备耗尽
时才等待后台，而不是为每次新建文件同步执行 SSD 元数据写回。

## 3. 目标与非目标

目标：

1. 使 fixed inode、extent node 等最新元数据 slot 能在 SSD 接管最新副本后安全复用。
2. 最新副本位置切换前保证 SSD inode、extent、分配位图和组描述符已经持久化。
3. SSD I/O 期间不持有 inode 写锁、pool state 全局锁或 metadata index 全局锁。
4. 不同 inode 可并行导出；共享 SSD metadata block 的整块写回不会互相覆盖。
5. 崩溃恢复只依据持久化最新副本状态，不恢复 DRAM 中的导出任务。
6. 已导出的 inode 再次写入时，能够按需重新建立 NVM 最新元数据图。

非目标：

- 第一版不做单个 extent leaf 或子树驱逐。
- 不因元数据导出而主动回收 DRAM PageCache 中的 clean page。
- 不改变 018 定义的数据 redirect entry 迁移协议。
- 不把后台导出任务、BIO 完成进度或候选队列持久化到 NVM。
- 不用一次全文件系统 sync 作为正常容量回收机制。

## 4. 候选条件

一个 inode 同时满足以下条件时才可进入导出：

1. 不存在 `DirtyNv` 页面或仍NVM 保存最新副本的 redirect entry。
2. 不存在该 inode 的 rTIO migration、completion 或 reclaim-pending 工作。
3. 不存在未完成的 extent mutation、allocation intent 或 metadata publication。
4. SSD 已拥有该 inode 全部文件数据的最新副本。
5. inode 当前未被另一个 metadata export worker 认领。

第一版在 metadata latest-copy location cutover 前必须把该 inode 的所有 `CleanNv` 转换为 `CleanDram` 或回收，
并清除已经 SSD 保存最新副本、仍处于 pending-free 的 redirect record。这样切换后不会遗留可见性仍绑定旧
fixed-inode generation 的持久化 redirect。将 `CleanNv` 作为完全脱离元数据树的非最新缓存副本属于
后续优化，不进入第一版。

候选索引按 inode 维护以下 DRAM 信息：NVM metadata slot 数、最后修改时间、dirty/claimed/in-flight/
reclaim-pending 计数以及 export owner。优先选择占用 slot 多且长期未修改的 inode。索引仅用于调度；
最终发布仍必须重新验证持久化 root 和 generation。

## 5. 状态机

```text
LatestOnNv
    -> Exporting                 (DRAM-only owner and snapshot)
    -> DurableSsdImage           (all writes + allocation metadata + flush complete)
    -> LatestOnSsdPendingFree
    -> SsdCurrent

Exporting/DurableSsdImage --validation failure--> LatestOnNv
SsdCurrent --foreground metadata mutation--> importing -> LatestOnNv
```

- `LatestOnNv`：fixed inode root 及其可达 NVM extent graph 是恢复所依据的最新副本。
- `Exporting`：后台正在构造 SSD 副本；NVM 仍是唯一最新副本。
- `DurableSsdImage`：SSD 副本已经满足发布条件，但尚未切换最新副本位置。
- `LatestOnSsdPendingFree`：持久化发布点已经越过，恢复必须选择 SSD；旧 NVM 图尚未完全释放。
- `SsdCurrent`：旧图已释放，不再占用 NVM inode/extent slot。

`Exporting` 和 `DurableSsdImage` 不要求持久化。第一版用 fixed-inode frame 的 commit selector 表达
最终最新副本：有效 fixed inode 存在表示 NVM 保存最新副本；故障原子地清除其 commit selector 表示 SSD 保存最新副本。
`LatestOnSsdPendingFree` 由“fixed inode 已失效，但其旧 child frames 尚未全部清除”表达，不额外
保留永久 tombstone 占用 NVM slot。清除 fixed inode commit selector 是整个事务唯一的最新副本位置切换点。

## 6. 导出流程

### 6.1 认领和快照

worker 通过 inode 本地的原子 owner 认领候选，随后在短临界区内记录：

- fixed inode reference 和 generation；
- NVM extent root reference/generation；
- inode size、blocks、timestamps 等需要写入 native inode 的属性版本；
- 当前 metadata mutation sequence；
- 本次导出包含的 NVM metadata slot 集合。

临界区结束后立即释放 inode 锁。遍历和序列化使用已 pin 的稳定节点或只读快照，不能跨 SSD I/O
长期持有前台写锁。前台在导出期间仍可修改 inode；此时 sequence 改变，最终条件发布会失败。

### 6.2 构造并写入 SSD 元数据

worker 分配并构造 native EXT4 表示，包括：

1. inode table 中对应的 native inode；
2. 必要的 extent index/leaf blocks；
3. 新分配 metadata blocks 的 block bitmap 和 GDT 更新；
4. native inode 已由当前文件创建路径分配，正常导出不新分配 inode，也不新建目录引用；只有未来
   支持尚无 native inode 的对象时，才需要额外处理 inode bitmap、目录引用及相关计数。

extent blocks、inode table、bitmap 和 GDT 可以 orderless 提交，但最终发布前必须全部成功完成，并被
同一次设备 flush 覆盖。SSD 分配资源在此之前不能被其他任务复用。

inode table block、bitmap block 和 GDT block 都可能被多个 inode 共享。每个物理 metadata block
同一时刻只允许一个整块镜像在途；新修改可以进入下一代镜像，旧 completion 只能确认自己快照中
包含的更新，不能用旧镜像覆盖后来分配。该约束与 Achilles latest-copy location model 中共享位图写回规则一致。

### 6.3 条件发布

所有 SSD 写和 flush 完成后，worker 重新进入短 inode publication 临界区并检查：

- fixed inode reference、root reference 及其 generation 与快照一致；
- metadata mutation sequence 未变化；
- 没有新出现的 NVM 保存最新副本 redirect entry；
- migration/completion/reclaim-pending 计数仍为零；
- 本次 SSD allocation metadata 的持久化确认仍有效。

检查失败时不切换最新副本位置。NVM 图继续服务读写；本次 SSD 临时 extent blocks 进入可核对的孤儿清理队列，
或在确认没有持久引用后释放。检查成功时，持久化发布 SSD 保存最新副本 selector/状态。这一写入是整个导出
事务的线性化点。

### 6.4 NVM 元数据回收

最新副本位置切换持久化后，旧 NVM 图不再参与恢复：

1. 关闭从 fixed inode root 进入旧图的新读者；
2. 等待已有 metadata pins 退出；
3. 批量清除 extent node、辅助 metadata frame 和 fixed inode frame；
4. 按 allocation domain 批量归还 metadata slot；
5. 聚合更新容量计数并一次通知容量等待者。

回收顺序不能反过来：任何 NVM 节点都不得在 SSD 保存最新副本 selector 持久化前归还 allocator。切换后可按
任意顺序清理旧图，因为恢复已不再沿旧 root 访问；崩溃遗留的不可达 slot 由恢复扫描回收。

当前恢复路径不能完整发现“fixed inode 已清除、只剩 extent node”的 owner。实现必须先按 owner 收集
所有 Native rNVPCe metadata frame，而不能只从 fixed inode 或少数 selected record kind 建立 managed
集合。存在有效 fixed inode 的 owner 恢复 NVM 图；没有有效 fixed inode 的 owner 以 native SSD inode
为最新副本，并清除该 owner 遗留的全部 NVM metadata frame。即使 managed fixed-inode 集合为空，也不得
在孤儿 frame 扫描前提前返回。

## 7. 再次写入与 NVM 重新接管

对 `SsdCurrent` inode 的写入先从 native EXT4 inode/extent tree 读取元数据。完整页覆盖不必读取
旧数据；部分页覆盖仍按 PageCache/NVPage 规则补齐未覆盖字节。元数据重新接管遵循：

```text
allocate NVM metadata slots
  -> initialize and persist required leaf/index nodes
  -> initialize and persist fixed inode record
  -> persist NVM-latest selector/root
  -> expose the foreground metadata mutation
```

子节点必须先于父引用持久化，fixed inode root/latest-copy location selector 最后发布。发布前崩溃时继续使用 SSD；
发布后崩溃时恢复使用完整的 NVM 图。当前 extent entry 格式不能从 NVM internal node 路由到尚未加载的
SSD child subtree，因此第一版在发布 NVM 保存最新副本前必须完整导入整个 extent tree。按路径导入和显式 SSD
child reference 留给单独的子树级最新副本设计，不能作为第一版的隐式混合状态。

## 8. 并发与锁边界

- 每个 inode 至多一个 metadata export owner；不同 inode 可以由不同 worker 并行处理。
- export owner、候选计数和 mutation sequence 使用 inode 本地原子状态，不通过全局 pool lock 维护。
- SSD 共享 metadata block 使用物理块级 writeback owner，不锁整个 inode 或整个 block group。
- NVM metadata allocator 继续按 allocation domain 分配和批量回收；容量统计采用分区原子计数。
- 当前 inode 中的 `rnvpce_latest_inode_ref`、allocation-intent references 等一次性缓存不能跨最新副本位置切换继续
  使用。实现必须改为可清除、generation-validated 的 inode 本地缓存：SSD cutover 后清除，完整 re-import
  发布后按新 generation 重建。生命周期稳定的 publication coordinator 可以保留。
- 任何容量等待、SSD I/O 等待和设备 flush 都发生在 inode publication 临界区之外。
- `export_nv_for_sync()` 应拆出可复用的 serializer、native metadata builder 和 durability primitives；后台
  worker 不调用其全局同步入口。

## 9. 水位与调度

水位按可分配 metadata slot 计算，而不是总 NVPage 数：

当前 capacity ledger 只维护共享 pool 总量，没有独立 metadata hard cap。实现调度前必须增加一个只作
观测和水位决策的 metadata 使用量/空闲量视图；它不能把共享池静态切成不可借用的两半，也不能在
每次分配时引入全局锁。

- 空闲 slot 高于低压力水位：低频扫描，只导出超过冷却时间且回收收益较大的 inode。
- 空闲 slot 介于低压力和高压力水位：持续维持目标空闲储备，每轮导出有界 inode/slot 数。
- 空闲 slot 低于高压力水位：唤醒更多 worker，优先最大收益 inode，并缩短冷却时间。
- 空闲 slot 低于前台保留量：新 metadata 分配等待，但已取得容量的事务允许完成；worker 不受前台
  等待者数量限制，持续导出直到恢复到低压力水位。

建议初始值用 metadata 容量比例表达：目标空闲储备 25%，高压力阈值 12.5%，前台紧急保留 6.25%。
这些是实现默认值，不是持久格式的一部分；验证时应同时记录候选数量、导出成功率、因并发修改放弃
次数、每 inode 回收 slot 数和容量等待时间，再据此调整。

## 10. 崩溃恢复矩阵

| 崩溃点 | 恢复所依据的最新副本 | 处理 |
| --- | --- | --- |
| SSD 元数据写入前或部分写入 | NVM | 忽略未发布 SSD 副本；核对并回收孤儿块 |
| SSD flush 完成、最新副本状态发布前 | NVM | SSD 副本不参与读取；可重试导出 |
| SSD 保存最新副本 selector 持久化后、NVM 回收前 | SSD | 旧 NVM 图不可达，恢复扫描回收其 slot |
| NVM 图部分回收后 | SSD | 不访问任何旧节点，回收剩余不可达 slot |
| SSD inode 再导入 NVM 的 root 发布前 | SSD | 回收未发布 NVM 图 |
| NVM root/latest-copy location selector 发布后 | NVM | 从新图恢复，SSD 保留为 backing/baseline |

恢复必须先解析 inode latest-copy location selector，再决定扫描哪一介质的图。不能因发现旧 NVM extent node 就
自动把它恢复为最新副本，也不能因 SSD inode 看似完整就越过仍有效的 NVM selector。

## 11. 实现分解

1. 定义“fixed inode commit selector 有效即 NVM 保存最新副本、无效即 SSD 保存最新副本”的恢复规则，升级镜像版本。
2. 建立 inode 本地 export owner、mutation sequence、slot footprint 和候选索引。
3. 从 `export_nv_for_sync()` 提取 inode serializer/native metadata builder，不改变现有 sync 语义。
4. 实现共享 inode-table/bitmap/GDT block 的单镜像在途写回器。
5. 实现异步 export worker、flush 覆盖确认和 generation-checked 条件发布。
6. 实现旧 NVM 图的 pin drain、批量清除与 allocation-domain 回收。
7. 修改恢复流程：按 owner 扫描所有 Native metadata frame，按 fixed inode selector 选择最新副本并回收孤儿。
8. 把 inode 最新副本引用和 allocation-intent 引用改为可重置、generation-validated 的本地缓存。
9. 实现 `CleanNv -> CleanDram/free` 收敛以及 SSD-latest inode 的完整 NVM tree 重新导入。
10. 增加 metadata 使用量观测视图，接入容量水位和前台等待/唤醒机制。

## 12. 验证要求

正确性：

- 对 SSD 数据/extent/inode table/bitmap/GDT 的每个写入和 flush 边界注入崩溃。
- 对 latest-copy location selector 发布前后、每个 NVM slot 清除点和重新导入 root 发布前后注入崩溃。
- 恢复后校验文件内容、inode 属性、extent 可达性、SSD/NVM allocation bitmap 和重复分配。
- 并发覆盖写使 export 条件发布失败时，确认恢复仍读取新 NVM 内容。
- 多 inode 共享 inode-table/bitmap block 时，交错导出不得丢失任一 inode/分配位更新。

容量与性能：

- 使用 filebench 规定的小文件数量完成预创建，确认 metadata slot 使用量不再随历史 inode 数单调增长。
- 记录导出吞吐、平均/尾部导出时延、每次回收 slot 数、条件发布失败率和容量等待时间。
- 比较1/8/16/32线程 append，确认 metadata allocation 时间不随线程数出现全局锁式线性增长。
- 验证后台导出期间不同 inode 的前台读写仍可并行，且正常数据 rTIO 吞吐无明显回退。

## 13. 与现有设计的关系

- 遵守 Achilles 跨介质最新副本模型：旧最新副本在新副本 durable 且条件发布成功前始终有效。
- 018 继续负责数据 redirect entry 的 `NV -> SSD -> pending free`；本设计只在所有数据均已 SSD 保存最新副本后
  导出 inode/extent 元数据。
- 025 的 PageCache 热路径保持独立；metadata eviction 不强制驱逐 `CleanDram`。
- 本设计补足 `rNVPC-rTIO/design.md` 中明确保留的“metadata eviction/SSD-only recovery 未实现”项。
