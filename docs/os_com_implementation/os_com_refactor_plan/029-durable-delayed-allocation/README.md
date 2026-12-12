# 029：原生EXT4元数据驻留与持久化延迟SSD分配

> **模型状态：被 033「跨介质操作日志与延迟一致性模型」取代。**
> 本文保留原生 EXT4 元数据镜像和迁移基础。同步 write 直接持久化 redirect 与 inode 的旧前台路径不再作为目标设计。

[最新设计](../033-cross-media-operation-log-model/README.md)

日期：2026-12-01，2026-12-02 重构，2026-12-03补充局部metadata WAL。状态：**原生路径已实现；
局部WAL替换和整体验收待完成。**

## 1. 定位

本方案整合原028剩余工作和原029持久化延迟分配设计。实现不再先构造可兼容旧前台SSD分配路径的
中间系统，而是从现有原生元数据基础直接收敛到最终形态：

```text
foreground synchronous write
    persist NVPage + data redirect + native inode size when extending EOF
    do not allocate SSD blocks

rTIO migration
    reserve SSD targets
    submit data BIO ───────────────┐
    update native EXT4 metadata ──┤ join
                                  └─ remove NVM latest-copy records and reclaim
```

原028中已经完成的4 KiB原生镜像、原生块解析、共享块publication gate和恢复扫描继续复用。尚未完成的
原生inode/extent修改与029的mapping-free前台写、迁移时分配、恢复和回收在同一pool格式中一次完成。

## 2. 问题

当前rNVPCe前台同步写同时完成两类工作：

1. 在NVM上持久化用户数据及其可恢复映射；
2. 提前选择SSD block、更新分配元数据并构建最终SSD extent mapping。

第二类工作不是同步写返回的必要条件，却使4 KiB append执行完整SSD空间分配事务。多线程交织append还会
生成大量短extent，降低后续BIO合并和rTIO迁移效率。

旧实施顺序还会先完善永久`LatestOnSsd`记录、持久化写回中间状态和旧分配兼容路径，然后在延迟分配启用
后删除它们。统一方案取消这些过渡实现。

## 3. 目标与非目标

### 3.1 目标

- 同步`write()`返回时，NVPage、数据redirect以及扩展写所需的原生inode更新已在NVM持久化；
- append和首次写不选择SSD block，不修改bitmap/GDT/SSD extent mapping；
- NVM中的文件系统元数据使用原生EXT4块格式；
- 多个相邻前台写可由rTIO合并后成段分配SSD空间并形成大BIO；
- data BIO与NVM原生分配/映射元数据更新并行；
- 任一迁移阶段崩溃后仍能由持久化记录定位NVM最新副本；
- 数据页和元数据镜像在SSD确认保存最新副本前不得回收；
- 同一pool格式中一次完成旧自定义FS元数据和旧reservation记录的删除。

### 3.2 非目标

- 不改变rNVPC WAL模式；本方案只适用于rNVPCe/rTIO；
- 不保证未返回写入在崩溃后可见；
- 不实现inode/locality-group长期预分配；
- 不实现旧pool格式在线转换，版本升级后明确拒绝旧pool；
- 不在本计划中定义create/unlink/link/rename的完整崩溃状态机；命名空间soft-update协议作为后续独立设计，
  本计划只提供其所需的原生directory/inode-table驻留和修改基础；
- 不要求确定性回收所有未发布SSD分配，无法安全判定的空间可以泄漏并由恢复协调或离线检查处理；
- 不把数据redirect和元数据驻留记录合并成通用记录。

## 4. 持久化对象

### 4.1 数据redirect

数据redirect按`(fs_id, inode, logical range)`记录NVM最新数据的位置，不复制SSD物理块号。最终状态为：

```rust
enum NvRedirectLatestState {
    NvLatestSsdUnallocated,
    NvLatestSsdMapped,
    SsdLatestMapped,
}
```

- `NvLatestSsdUnallocated`：NVM保存最新副本，原生extent tree可无该范围映射；
- `NvLatestSsdMapped`：NVM仍保存最新副本，完整SSD分配和mapping已在原生元数据镜像中持久化；
- `SsdLatestMapped`：SSD保存最新副本且原生extent mapping已经发布；NVPage可以继续作为clean cache保留，也可以在容量压力下回收。

最终SSD物理映射只存在于原生EXT4 extent tree。redirect不再使用`visibility_generation`；record
generation只识别redirect自身的后续迁移状态更新。`in_flight`、BIO完成和`redirtied`属于DRAM状态。

### 4.2 原生元数据镜像与驻留记录

每个NVM metadata image是与SSD原生块字节布局相同的4 KiB镜像。其
`NativeMetadataResidencyRecord`按`(fs_id, native_block)`索引：

- 驻留记录存在：NVM image保存最新副本；
- 驻留记录不存在：SSD native block保存最新副本。

记录包含`image_ref`、metadata kind、generation和checksum。不存在永久`LatestOnSsd`记录，不持久化
`NvmWriteback`。写回完成后按generation条件式解除驻留记录，再回收image。

### 4.3 DRAM索引

以下结构只用于运行时加速，并从持久化记录重建：

- data redirect index；
- native metadata resident index；
- dirty redirect index和rTIO候选队列；
- SSD admission ledger；
- migration attempt、BIO pin和redirty状态。

DRAM索引缺失不能改变恢复结果。

## 5. 核心不变量

1. redirect发布前，所引用的NVPage必须已经持久化；原生inode `i_size`增大前，覆盖新增范围的redirect
   必须已经持久化。
2. 持久引用只能指向已经初始化并分配的对象。
3. SSD成为最新副本之前，NVM数据或元数据镜像不能回收。
4. 每个NVPage同一时刻至多属于一个在途data BIO。
5. 零拷贝BIO完成前，前台不能修改BIO引用的精确NVPage范围。
6. BIO完成后的重叠写设置`redirtied`，旧attempt不得发布SSD最新副本。
7. 同一原生metadata block同一时刻只允许一个generation执行SSD写回。
8. generation不匹配的completion不能解除驻留记录或回收image。
9. 前台发布mapping-free redirect前必须获得足够的SSD admission credit。
10. 原生extent tree是SSD物理映射的唯一持久来源。
11. 单个原生元数据对象的非原子更新由局部undo record保护；跨对象依赖仍由SSU保护。
12. 只有正在更新的对象占用WAL record；无对应record的对象没有未完成的部分更新。
13. metadata WAL不引入新锁，也不扩大既有slot和block准入的保护范围。

## 6. 前台同步写

首次写和append执行：

```text
1. 记录旧`i_size`，规划逻辑范围并检查已有redirect/SSD mapping
2. 取得SSD admission credit
3. 分配并写入NVPage range
4. 持久化NVPage数据
5. 持久化NvLatestSsdUnallocated redirect
6. 若写入越过旧EOF，用局部inode undo record保护`i_size`、`i_blocks`和checksum的原地更新
7. 激活DRAM dirty redirect index
8. write()返回
```

覆盖写的redirect发布是提交点。扩展写先持久化redirect，再在owner worker的metadata WAL中持久化一条
只包含旧inode字段的`Prepared` record，随后原地更新该inode slot中的`i_size`、`i_blocks`、时间字段和
EXT4 inode checksum。修改范围持久化后发布`Committed`并退休record，新增范围此时提交。该过程不复制
整个inode或4 KiB inode-table block，不复用EXT4 32-bit `i_generation`，也不增加永久per-inode日志。

崩溃恢复先读取最新原生inode镜像，再激活每条redirect与`[0, i_size)`的交集。完全位于EOF之外的redirect
不可达并可回收；跨越旧EOF且尚未完成`i_size`发布的写可以只保留旧文件范围内的覆盖部分，这符合未返回
重叠写允许部分保留的恢复语义。成功返回的扩展写已经完成`i_size`镜像发布，因此其完整范围可见。

覆盖已有SSD mapping时可以保留该mapping，但NVM数据仍通过redirect成为最新副本。前台不调用SSD block
allocator，也不为新范围更新bitmap、GDT或extent tree。

## 7. SSD容量额度

SSD admission ledger防止已经成功返回的同步写在未来无空间迁移：

- 前台在任何inode、redirect或allocator锁外申请额度；
- 未发布redirect时由临时reservation持有，发布后由持久redirect状态代表；
- 普通EXT4分配只能使用`physical_free - outstanding_delayed_credit`；
- rTIO可消费自身候选redirect对应的额度；
- 一个N页新redirect按最坏情况计算：`data_credit = N`、`maximum_physical_runs = N`、
  `metadata_credit = N * (EXT4_MAX_EXTENT_DEPTH + 1)`；所有计算使用checked arithmetic；
- 迁移观察到实际physical run和新增extent node数量后，归还未消费的保守元数据额度；
- 恢复根据可见mapping-free redirect和NVM最新原生bitmap重建ledger；
- 不创建新的`SpaceReservationRecord`，也不维护第二套持久全局计数。

## 8. 原生元数据修改

EXT4通过原生物理块号访问metadata。解析器在驻留索引中命中时读取NVM image，否则读取SSD块。
修改尚未驻留的块时：

1. 读取并校验原生SSD块；
2. 分配NVM image并复制4 KiB内容；
3. 修改原生字段并更新EXT4 checksum；
4. 持久化image；
5. 发布`NativeMetadataResidencyRecord`。

非共享结构和共享inode-table slot均按028的局部metadata undo WAL原地更新。前台不同slot持有共享准入和
各自slot锁并行修改，rTIO以独占准入取得稳定整块快照，不逐个获取slot锁。WAL只使一个inode、extent
entry、bitmap word或group descriptor内部的字段更新原子化；extent split仍遵循“分配目标块、初始化
目标块、发布子指针、更新父级”的SSU顺序，bitmap分配仍先于引用该block的extent mapping发布。

每个rTIO worker维护自己的固定大小WAL lane。record通过原子槽位预留取得，不建立WAL锁，不为稳定
metadata slot保留记录。恢复时回滚`Prepared`、忽略并清理`Committed`；没有有效record表示对象处于稳定
状态。metadata block迁移的freeze等待当前slot writer完成，因此SSD快照不包含部分原地更新。

原生inode/extent修改必须直接使用EXT4结构，不再继续扩展`InodeRecord`、`ExtentNodeRecord`、
`ExtentRecordEntry`或repair-image路径。

## 9. rTIO迁移

### 9.1 候选合并和目标预留

rTIO可以跨前台事务合并同一inode中逻辑连续、状态兼容且总长度不超过128页的redirect。NVPage物理slot
不要求连续，BIO使用scatter-gather segments。

迁移先在DRAM allocator中选择SSD targets并写入block-group pending-allocation索引，然后释放group锁。
优先选择一个连续范围，空间碎片时使用有界greedy fallback。不得跨BIO持有group lock、spinlock或inode lock。

### 9.2 两个并行分支

```text
target reservation
    ├─ data branch: submit NVPage -> SSD BIO
    └─ metadata branch: update native bitmap/GDT/extent/inode images
```

两个分支之间没有持久化顺序边。metadata branch内部仍遵守EXT4 soft-update依赖：bitmap allocation先于
extent引用；新extent node初始化先于父指针；共享bitmap/GDT/extent block通过per-block gate发布。

metadata branch完整发布后，redirect可转为`NvLatestSsdMapped`。发布前崩溃继续从NVM读取数据，
已发往SSD但未被完整mapping引用的目标视为孤儿。

### 9.3 Join和回收

只有以下条件全部满足，才可进入`SsdLatestMapped`：

```text
data BIO completed successfully
AND native allocation/mapping metadata is durable in NVM
AND attempt mapping equals current native extent mapping
AND redirtied == false
```

该状态只切换最新副本位置，不要求立即释放NVPage。实现先解除redirect的持久引用，再把NVPage转为
clean cache；容量充足时可以继续保留，容量紧张时再回收。若发生redirty，保留
`NvLatestSsdMapped`并在下一轮复用SSD mapping。

元数据image写回SSD时，块独占准入只覆盖稳定快照形成和generation记录；BIO/flush期间前台可以继续执行
新的slot原地事务。completion再次取得独占准入，只有block generation和镜像身份均未变化时才持久化解除
驻留记录，随后回收image。数据redirect与元数据驻留记录分别按自身粒度回收。

## 10. 恢复

恢复分为三步：

1. 扫描全部worker metadata WAL lane，回滚`Prepared`对象并清理`Committed`记录；
2. 扫描并校验data redirect和metadata residency record，标记其引用的NV对象；
3. 重建resident index，读取最新原生inode `i_size`，据此重建可见redirect index和SSD admission ledger；
4. 挂载EXT4解析器后，用原生extent tree协调`NvLatestSsdMapped`和`SsdLatestMapped`记录。

未被任何已发布记录引用的NV对象是孤儿。持久记录引用损坏或缺失的image返回`EUCLEAN`，不能静默退回旧
SSD内容。崩溃后不恢复旧DRAM migration attempt，而是从持久状态重新选择候选范围。

`sync`和unmount先迁移所有mapping-free数据，再写回依赖的inode/extent/bitmap/GDT/superblock镜像。
成功返回后SSD构成可独立挂载的一致镜像；失败时返回错误，不报告同步成功。

## 11. 直接收敛原则

实施过程中必须遵守：

- 不实现“永久LatestOnSsd记录”这一中间终态；
- 不持久化metadata writeback attempt；
- 不为保持旧前台SSD分配路径可运行而增加新接口；
- 不先建立旧`SpaceReservationRecord`与新ledger的双账本；
- 不继续完善自定义inode/extent graph；
- 持久化格式只在统一方案闭合时升级一次；
- 中间提交可以只保证编译和新格式聚合测试通过，不要求旧rNVPCe运行路径继续可启动；
- 当前实施前分支作为回退点，禁止用桥接代码替代版本控制提供的回退能力。

## 12. 与其他计划的关系

- 018的数据redirect按本方案删除SSD物理块身份并支持mapping-free状态；
- 019的范围写事务继续负责NVPage、redirect和inode的批量发布；
- 022的inode-owner worker和多队列提交继续使用；
- 023的durability epoch仅在设备不满足PLP completion契约时启用；
- 024/017的并行回收在`SsdLatestMapped`之后执行；
- 027的元数据驱逐改为按原生metadata image和residency record工作；
- 028只保留已完成的原生镜像基础，不再具有独立的后续实施阶段。

## 13. 验收标准

### 13.1 正确性

- mapping-free append返回后重启仍能读回数据；
- redirect/inode发布边界、两个迁移分支的任意完成顺序和驻留记录解除边界均有故障注入；
- 同一NVPage不存在两个在途BIO；
- redirty阻止旧attempt切换最新副本和回收NVPage；
- 共享原生metadata block并发更新不丢失；
- inode字段更新在每个WAL持久化边界崩溃后只能恢复为完整旧值或完整新值；
- 稳定metadata对象不占用WAL record，多个worker的局部WAL不存在跨lane事务；
- WAL追加不获取新mutex，前台仍只竞争原有slot锁和block共享准入；
- 旧generation completion不能解除新驻留记录；
- 恢复后可继续写入、迁移、回收和重新挂载；
- sync/unmount后SSD原生文件系统通过一致性检查。

### 13.2 结构

- rNVPC控制记录不复制EXT4 inode、extent、bitmap或directory字段；
- metadata undo record只保存当前操作覆盖的旧字段，不保存整个元数据对象或整个原生块；
- redirect不保存SSD物理块号；
- 不存在永久SSD最新副本metadata record或持久化writeback attempt；
- 新格式不创建`SpaceReservationRecord`、`InodeRecord`或`ExtentNodeRecord`；
- 不保留旧前台SSD分配兼容分支。

### 13.3 性能

- append前台路径的SSD allocator和native extent mutation调用次数为零；
- 四个相邻4 KiB append在连续空间充足时形成一个SSD allocation run和一个BIO；
- 128 KiB写按physical run而非32个page发布mapping；
- 不同native metadata block可并行修改和写回；
- overwrite性能不低于重构前五轮均值的95%；append延迟、extent数量和平均BIO大小单独报告。

详细任务见
[`docs/superpowers/plans/2026-12-01-rnvpce-durable-delayed-allocation.md`](../../../superpowers/plans/2026-12-01-rnvpce-durable-delayed-allocation.md)。

## 14. 2026-12-02 实现状态

代码已完成以下收敛：

- 前台首次写和append只发布NVPage、mapping-free redirect及必要的原生inode可见性镜像；
- SSD admission credit在前台预留，SSD物理块在rTIO中才选择；
- data BIO与原生bitmap/GDT/extent元数据发布是两个无先后依赖的迁移分支；
- join同时检查两个分支、当前mapping和redirty，BIO完成后即解除内容固定；
- 恢复按原生inode `i_size`裁剪或解除未完成EOF扩展留下的redirect；
- sync/unmount排空mapping-free数据并写回原生元数据镜像；
- 正式构建禁止发布旧自定义inode/extent/allocation记录，恢复遇到这类记录返回`EUCLEAN`；
- 旧自定义记录只在`ktest`构建中作为历史故障夹具保留，不属于正式运行时格式；
- 已提供九个聚合测试执行器及五轮fio/碎片化实验执行器。

正式构建与`--ktests`构建均已通过。当前容器中的部分QEMU聚合测试在UEFI阶段以
`WARNING: no console`退出，未产生guest断言结果；实机崩溃矩阵、独立SSD镜像检查和五轮性能测量留待
整体验收时使用既有设备harness执行，不改变本节的代码完成状态。
