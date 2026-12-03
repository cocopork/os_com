# 028：NVM 原生 EXT4 元数据镜像基础

日期：2026-12-01，2026-12-02 重构。状态：**基础阶段已实施；剩余工作并入 029，不再独立推进。**

## 1. 文档定位

028最初计划先完整替换rNVPCe的自定义文件系统元数据，再由029移除前台SSD分配。该顺序会产生多项
最终仍需删除的过渡实现：永久SSD最新副本记录、持久化写回中间状态、旧前台分配兼容路径，以及围绕
`InodeRecord`、`ExtentNodeRecord`和`SpaceReservationRecord`继续扩展的桥接代码。

重构后，028只定义和记录已经完成、且最终设计仍需要的**原生元数据基础**。原生inode/extent修改、
持久化延迟SSD分配、rTIO迁移、最新副本位置切换、恢复和旧格式删除，统一由
[029](../029-durable-delayed-allocation/README.md)及其实施计划完成。

## 2. 保留的设计基础

### 2.1 原生元数据镜像

NVM中的文件系统元数据镜像保持与SSD上的EXT4块相同的4 KiB字节布局，包括superblock、GDT、
block/inode bitmap、inode-table、extent、directory和xattr block。镜像内不嵌入rNVPC header。
EXT4元数据指针始终保存原生SSD物理块号，不转换为NVM slot编号。

### 2.2 元数据驻留记录

最终设计使用`NativeMetadataResidencyRecord`，中文称为**原生元数据NVM驻留记录**。其持久身份为
`(fs_id, native_block)`，生命周期只覆盖该原生块的最新副本驻留NVM的阶段：

- 记录不存在：SSD保存该原生元数据块的最新副本；
- 记录存在：`image_ref`指向的NVM原生镜像保存最新副本；
- SSD写回完成且generation仍匹配：先持久化解除驻留记录，再回收image slot。

不存在永久的`LatestOnSsd`记录，也不持久化`NvmWriteback`状态。在途BIO、写回完成和重新修改标志属于
DRAM迁移状态。崩溃发生在解除记录前时继续使用NVM镜像；发生在解除记录后、image回收前时使用SSD，
残留image作为孤儿回收。

### 2.3 原生块解析器

EXT4读取元数据块时使用原生物理块号查询DRAM解析索引：

```text
resolve(fs_id, native_block)
    residency = resident_index.lookup(fs_id, native_block)
    if residency exists: read residency.image_ref
    else:                read SSD native_block
```

该索引从持久化驻留记录重建，只是DRAM加速结构，不是崩溃一致性的来源。extent child pointer保持原生
SSD block号，因此同一棵树可以同时包含NVM驻留节点和仅存在于SSD的节点。

### 2.4 块冻结与子对象发布

每个`(fs_id, native_block)`使用一个写者优先的块级准入门和彼此独立的子对象slot：

- 前台先取得块共享准入，再只取得目标slot；不同inode slot可以并行更新；
- 后台取得块独占准入，等待既有前台更新退出并阻止新更新进入；后台不再逐个取得slot锁；
- 独占准入内只合成稳定的4 KiB快照、记录block generation和标记in-flight，SSD BIO和flush均在释放准入后执行；
- completion重新短暂取得独占准入；generation未变化才解除驻留，发生并发更新则保留NVM最新副本；
- 禁止shared到exclusive升级，禁止持有slot后反向取得块准入，禁止任何准入或slot锁跨设备I/O。

共享块中的前台更新不再以CoW after-image作为最终协议。非重叠slot仍通过各自的slot锁并行原地修改同一
4 KiB原生镜像；不能由单次原子写完成的slot内部修改由2.6节的局部metadata undo record保护。掉电不会要求
恢复代码解释部分更新的`RawInode`、extent entry或失配checksum：存在`Prepared` record时回滚该对象，
没有对应record时该对象处于稳定状态。

该协议只有固定的局部次序`block shared admission -> one slot`。后台只取得`block exclusive admission`，
因而不要求所有文件系统操作建立全局slot编号，也不存在后台持有一个slot再等待另一个slot的锁环。

该设计采用Linux文件系统冻结协议的工程结构：前台更新登记为共享writer，冻结方等待已有writer退出并阻止
新writer进入；读侧优化可参考per-CPU rw semaphore。它没有照搬RefFS的DLDR证明框架，而是主动消除了
需要动态分层证明的嵌套阻塞：后台不会持有任意slot并等待其他slot，准入也不跨I/O。RefFS说明了动态嵌套
阻塞需要显式的活性证明；本协议通过单层块准入把证明义务收敛为“已有共享持有者最终退出”和“等待中的
独占者阻止后来共享请求插队”。参考：Linux `sb_start_write()`/freeze API、Linux per-CPU rw semaphore、
RefFS（OSDI'24）《Using Dynamically Layered Definite Releases for Verifying the RefFS File System》。

### 2.5 原生元数据块运行时索引

`NativeMetadataDirectory`更名为`NativeMetadataBlockIndex`。该结构只驻留DRAM，并在恢复时从NVM
residency和slot记录重建；持久化key继续使用`(fs_id, native_block)`，本阶段不改变NVM区域划分和
持久记录格式。

索引按`NativeMetadataKey`分为256个block partition。每个block entry持有自己的coordinator、
residency引用和8个slot partition：

```text
NativeMetadataBlockIndex
  -> block partition[(fs_id, native_block)]
       -> NativeMetadataBlockEntry
            -> block coordinator
            -> residency reference
            -> slot partitions[(offset, length)]
```

前台和后台操作只在入口查找一次block entry。顶层partition锁只覆盖entry查找或首次创建，residency锁
只覆盖当前驻留记录引用，slot partition锁只覆盖slot引用查找和安装。NVM记录构建、持久化和回收均在
这些索引锁之外执行；同一slot的完整更新仍由slot mutation lock保护，后台整块迁移仍由block独占准入
形成稳定快照。

block entry创建后保留到卸载。迁回SSD只清除residency和slot引用，不删除coordinator，从而避免并发
路径因entry删除和重建获得不同的块协调器。整块替换和回收在block独占准入内遍历全部slot partition。

### 2.6 Per-worker局部metadata undo WAL

SSU只维护多个元数据对象之间的依赖顺序，例如“初始化目标块后发布指针”和“持久化bitmap分配后发布
extent引用”。一个原生元数据对象内部无法由单次原子写完成的多字段修改，使用局部undo record实现故障
原子性；不再为每次更新分配after-image、替换对象引用和回收旧对象。首次发布仍建立一个稳定的
`NativeMetadataSlotRecord`作为NVM子对象容器，后续更新在该对象内原地修改差异字节。

每个rTIO worker拥有一个固定大小的metadata WAL lane。lane只保存当前正在进行的操作，不保存迁移历史，
也不为每个metadata slot预留记录。前台根据已有inode owner或原生块owner选择lane，通过原子槽位预留取得
一条record；不增加WAL mutex，不改变`block shared admission -> one slot`的锁范围。记录至少包含目标原生
块、slot/byte范围、image allocation generation、操作类型、被覆盖字段的旧值、record checksum、sequence
和独立8字节状态字。

```text
acquire existing block shared admission and slot lock
    -> reserve one owner-worker WAL record without a new lock
    -> persist old fields and publish Prepared(sequence)
    -> update native metadata and its native checksum in place
    -> persist all modified cache lines
    -> publish Committed(sequence)
    -> retire/reuse the record
    -> release the existing slot lock and block admission
```

恢复扫描全部持久WAL lane：无有效record时不处理目标；`Prepared`表示原地更新可能只完成一部分，按旧字段
回滚并恢复原生checksum；`Committed`表示目标已经完整持久化，只清理record。record不得在目标持久化和
`Committed`发布前消失，因此“没有对应WAL record”严格表示该元数据对象没有未完成的部分更新。已提交
record可以短暂存在于等待复用状态，但不承担长期日志或checkpoint职责。

WAL只保证单个元数据对象内部的原子更新，不建立跨lane分布式事务。inode、extent entry、bitmap word和
group descriptor各自可以使用操作特定的固定长度undo payload；这些对象之间的依赖仍由SSU顺序保护。
后台取得block独占准入前等待已有slot writer退出，因而形成的4 KiB快照不包含`Prepared`更新；后台不扫描
WAL、不逐个取得slot锁，BIO和flush期间也不持有准入或slot锁。

## 3. 已完成且继续复用的实现

截至2026-12-02，当前分支已经实现：

- 完整4 KiB原生metadata image；
- 以`(fs_id, native_block)`为键的读取解析路径；
- 每个原生块的块冻结准入、slot发布和generation检查；
- 恢复扫描、镜像校验和孤儿image识别；
- block bitmap、GDT、superblock、inode bitmap和inode-table接入；
- 共享inode-table block的独立slot更新与冻结快照合成；
- metadata batch先提交BIO、统一等待并执行一次设备flush；
- 外部extent节点按原生物理块号选择NVM镜像或SSD读取。

这些实现应在029中复用。2026-12-03已经用2.6节的局部undo record替换前台inode slot的重复
after-image更新：首次发布的slot对象保持稳定，后续更新不再分配新对象或更换引用；恢复在重建
native metadata索引前先处理`Prepared/Committed`。`NativeMetadataLatestCopyRecord`也已经替换为
生命周期受限的`NativeMetadataResidencyRecord`，并删除`LatestOnSsd`与持久化`NvmWriteback`。

## 4. 不再单独实施的028工作

以下工作不得继续以“先兼容旧路径、再由029删除”的方式实施：

- 围绕永久SSD最新副本记录完善写回和恢复；
- 继续扩展自定义`InodeRecord`、`ExtentNodeRecord`或repair-image路径；
- 为旧前台SSD分配路径补充原生extent发布；
- 继续生产新的`SpaceReservationRecord`；
- 为旧格式和新格式实现在线双轨兼容；
- 先完成整套028持久格式、随后再次升级为029格式。

## 5. 与029的边界

028保留的是**原生元数据块的表示、定位和细粒度发布机制**。029负责原生inode/extent修改、前台
mapping-free同步写、SSD admission ledger、rTIO迁移时SSD分配、最新副本位置切换、恢复、sync/unmount、
旧格式删除，以及后续命名空间协议所需的原生directory/inode-table访问基础。create/unlink/link/rename的
跨块崩溃状态机需要单独设计，不在029中用概括性步骤代替。

数据redirect和元数据驻留记录共享“持久记录存在表示NVM保存最新副本”的原则，但两者不是同一种记录：
redirect按文件逻辑范围索引数据页；residency record按原生物理块号索引EXT4元数据块。

## 6. 验收边界

- NVM image与对应原生EXT4块具有相同字节布局；
- 原生物理块号在NVM/SSD混合位置遍历中保持不变；
- 共享物理元数据块的非重叠slot并发更新不丢失，也不因整块伪共享而串行；
- 只有正在执行非原子原地更新的对象占用metadata WAL record；稳定对象不维护WAL状态；
- metadata WAL不增加锁，不扩大既有block admission和slot锁的保护对象；
- `Prepared`恢复为完整旧对象，`Committed`保留完整新对象，任一故障点均不产生部分字段或失配checksum；
- 跨对象依赖继续由SSU保护，不存在跨worker WAL事务；
- 后台冻结不逐个获取slot锁，且等待中的后台写者不会被后来前台写者无限越过；
- 旧generation completion不能解除新generation的驻留记录；
- 未被驻留记录引用的image可在恢复时识别为孤儿；
- 不引入全局metadata publication锁。

## 7. 实现验证

2026-12-02的ktest已验证slot崩溃恢复、同块多slot保留、旧快照失效和写者优先准入。NVMe短路径
append实验中，32线程带宽从整块独占发布时的159.71 MiB/s提升到623.59 MiB/s，平均延迟从
557.07 µs降到83.83 µs；32线程吞吐不再低于16线程。完整配置和三轮数据见
[`native-metadata-block-freeze-20261202`](../../../experiments/fio/temporary/native-metadata-block-freeze-20261202/README.md)。

2026-12-03进一步验证了分区式`NativeMetadataBlockIndex`。在相同4 KiB append短路径下，
16/32线程的三轮平均带宽分别由605.13/623.59 MiB/s提高到728.94/847.06 MiB/s，平均延迟
由50.26/83.83 µs降到31.45/32.88 µs。相同插桩方式下，32线程原生inode-slot发布从
64.38 µs降到51.70 µs，其中块级共享准入从15.19 µs降到10.40 µs，slot持久发布及索引
推进从13.19 µs降到9.28 µs。15轮正式测试及一个冒烟点的`e2fsck -fn`均通过。完整配置、
波动范围和原始数据路径见
[`rnvpce-native-block-index-20261202`](../../../experiments/fio/temporary/rnvpce-native-block-index-20261202/README.md)。
