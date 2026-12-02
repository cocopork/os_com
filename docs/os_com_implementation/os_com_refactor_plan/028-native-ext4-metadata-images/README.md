# 028：NVM 原生 EXT4 元数据镜像与独立最新副本控制层

日期：2026-12-01，2026-12-02 更新。状态：实施中；Task 1--5 主体及 Task 6 的共享块接入已完成，
Task 7--10 尚未完成。

## 0. 当前实施边界

截至 2026-12-02，代码已经具备完整 4 KiB 原生镜像、独立 sidecar、物理块 publication gate、恢复扫描、
generation 检查和通用批量写回。block bitmap、GDT、superblock、inode bitmap 与 inode-table 已接入该接口。
本轮进一步完成：

- mount 初始 superblock 读取按 sidecar 选择 SSD 或 NVM 原生镜像；
- 两个 inode 共享同一 inode-table block 时，通过物理块 gate 合并相邻槽位更新；
- 多个 block group 共享同一 GDT block 时，保留各 descriptor 的更新；
- metadata batch 先提交所有 4 KiB BIO，再等待并整批执行一次设备 flush；
- group metadata 只在锁内生成短时快照，设备读取和 NVM 持久化均移到 group 锁外；仅当缓存仍匹配已发布
  快照时清除 dirty 标志。

仍未完成的部分包括 native extent mutation、自定义 inode/extent graph 的替换、目录与命名空间操作、旧格式
删除、完整 crash-boundary 注入和元数据容量水位策略。因此当前结果不能视为 028 全部完成。

Task 7 的第一阶段已经使原生 extent 外部节点读取经过 native-block resolver：树中的 child pointer 保持
SSD block 号不变，resolver按sidecar选择NVM镜像或现有journal/SSD读取漏斗。当前仅完成混合位置遍历，
原生extent修改与split持久化协议仍未完成。

## 1. 问题

当前 rNVPCe 持久化格式混合了两类职责：

1. rNVPC/rTIO 的跨介质最新副本位置、对象身份、事务和恢复信息；
2. 文件系统本身的 inode、extent tree 和块分配状态。

`InodeRecord`、`ExtentNodeRecord`、`AllocationGroupDirectoryRecord` 和
`AllocationBitmapChunkRecord` 因而形成了一套不同于原生 EXT4 的 NVM 元数据格式。当前 block bitmap
的位布局与 EXT4 兼容，但它被拆成两个 2 KiB chunk，并由自定义 directory record 管理；directory
record 只保存 block-group 编号、空闲块计数、generation 和最新副本状态，不包含 inode bitmap 或完整
EXT4 group descriptor。inode 和 extent node 则使用完全自定义的结构。

这会带来三项成本：

- NVM 与 SSD 最新副本位置切换时需要重建或转换原生 EXT4 元数据；
- 同一文件系统语义由两套结构实现，更新、校验和恢复逻辑重复；
- rNVPC 控制协议与 EXT4 元数据格式耦合，目录、inode bitmap 等未覆盖对象难以接入同一最新副本模型。

## 2. 设计原则

重构后严格分为两层：

```text
rNVPC control plane
    latest-copy location / generation / state / intent / NVM slot reference

EXT4 metadata image plane
    byte-identical native EXT4 metadata blocks
```

NVM 上的 EXT4 元数据保持与 SSD 相同的字节布局。rNVPC 不再定义另一套 inode、extent、bitmap 或
directory 格式，只记录某个原生 SSD 元数据块的最新镜像位于哪个 NVM slot，以及该镜像的持久化
generation 和最新副本状态。

第一版以 **4 KiB 原生元数据块**作为最小副本选择单位，沿用当前 EXT4 4 KiB block-size 约束。一个原生
元数据镜像独占一个 4 KiB NVM slot，不在镜像内部加入 rNVPC header。所有 rNVPC 字段放入独立
sidecar record。

## 3. 持久化格式

### 3.1 原生元数据镜像

`NativeMetadataImage` 的 payload 恰好为一个原生 EXT4 block：

- block bitmap block；
- inode bitmap block；
- GDT block；
- superblock（含free-block计数）；
- inode-table block；
- extent index/leaf block；
- directory block；
- xattr block；
- 后续纳入最新副本管理的其他原生 metadata block。

镜像不携带 magic、generation 或 rNVPC 对象引用。写回时可将4 KiB payload直接提交到其原生SSD
block，不进行字段级格式转换。

### 3.2 最新副本 sidecar

每个被 NVM 接管的原生元数据块由一个独立的 `NativeMetadataLatestCopyRecord` 描述：

```rust
struct NativeMetadataLatestCopyRecord {
    header: PersistentMetadataHeader,
    native_block: u64,
    metadata_kind: u16,
    latest_copy_state: u16,
    image_ref: PersistentObjectRef,
    image_checksum: u32,
    reserved0: u32,
    ssd_durable_generation: u64,
    reserved: [u8; 32],
}
```

字段语义：

- `native_block`：该镜像在 EXT4 设备上的原生物理块号；
- `metadata_kind`：bitmap、GDT、inode table、extent、directory 等用途，只用于校验和观测；
- `latest_copy_state`：`LatestOnSsd`、`LatestOnNvm` 或 `NvmWriteback`；
- `image_ref`：指向完整4 KiB原生镜像；
- `header.generation`：NVM镜像版本；
- `ssd_durable_generation`：已确认在SSD持久化的版本；
- `image_checksum`：验证sidecar选中的原生镜像，而不改变EXT4原生checksum字段。

最新副本索引的持久身份为 `(fs_id, native_block)`。DRAM索引可以按元数据类型建立辅助入口，但恢复不能
依赖DRAM索引。

### 3.3 rNVPC协议记录

以下对象继续采用rNVPC自定义格式，因为它们描述的是跨介质协议，而不是EXT4磁盘格式：

- `PersistentMetadataHeader`：对象类型、格式版本、owner和generation；
- `PersistentObjectRef`：NVM slot及其分配代数；
- `SpaceReservationRecord`：仅供029启用前的旧pool格式记录空间预留与消费；029新格式由可见mapping-free
  redirect重建SSD admission credit；
- `AllocationIntentRecord`：未完成分配的恢复依据；
- 数据redirect extent及migration/reclaim状态；
- 多块操作确实需要的持久化intent记录。

`PersistentMetadataRecord`只表示“可编码、可校验的rNVPC持久记录”。现有持久元数据标记应拆分为：

- `LatestCopyRecord`：只表示跨介质最新副本选择器；
- `ProtocolRecord`：reservation、intent和恢复状态；
- 原生4 KiB镜像不实现这两个trait，只由sidecar引用。

## 4. 查找与访问

EXT4仍使用原生物理块号作为元数据引用。读取元数据块时统一经过resolver：

```text
resolve(fs_id, native_block)
    sidecar = latest_copy_index.lookup(fs_id, native_block)
    if sidecar.state == LatestOnNvm/NvmWriteback:
        return NVM image_ref
    else:
        return SSD native_block
```

因此，原生extent节点中的child block仍是SSD物理块号。若child已经驻留NVM，resolver将同一个物理
块号重定向到NVM镜像；否则直接读取SSD。NVM结构不再保存另一种child pointer格式。

inode的内联extent root保存在原生inode-table block镜像中。inode table、GDT等共享块以整个物理块为
副本选择单位，避免两个inode或block group各自写回旧的整块镜像而相互覆盖。

## 5. 元数据接管

SSD元数据块第一次在rNVPCe中修改时：

1. 读取原生SSD block；
2. 分配一个NVM image slot并逐字节复制原生块；
3. 校验原生EXT4结构；
4. 持久化完整image；
5. 创建并持久化`NativeMetadataLatestCopyRecord`；
6. 最后把sidecar发布到`(fs_id, native_block)`最新副本索引。

sidecar发布是最新副本从SSD切换到NVM的线性化点。发布前崩溃继续使用SSD；发布后崩溃使用NVM镜像。
未被sidecar引用的image slot是孤儿，由恢复扫描回收。

新建extent或directory metadata block时，必须先获得其最终SSD物理块号。操作顺序为：

```text
在NVM最新block bitmap中分配native block
  -> 初始化并持久化该native block的NVM原生镜像
  -> 发布该block的latest-copy sidecar
  -> 在父级原生元数据镜像中发布native block号
```

这样原生EXT4指针从创建开始就保持合法，不需要导出时重写pointer格式。

## 6. NVM内修改

EXT4继续通过现有`RawBlockGroup`、`RawInode`、原生extent和directory访问器修改镜像字节，不增加第二套
语义结构。每个native metadata block使用独立的publication gate和generation：

- 同一原生块的修改串行发布；
- 不同原生块可以并行修改；
- 每次已持久化修改递增sidecar generation；
- 原生EXT4 checksum随镜像内容一起更新；
- 多块操作使用soft-update顺序或专用`ProtocolRecord`，不依赖整文件系统全局事务。

extent split遵循“分配目标块、初始化目标块、发布父引用”的soft-update顺序。bitmap、GDT、inode table
和目录操作分别定义跨块依赖；单个sidecar只解决某个原生块的最新副本位置，不自动提供多块操作原子性。

## 7. 写回与最新副本位置切换

rTIO按原生物理块写回元数据：

1. 认领一个`LatestOnNvm` sidecar并记录generation；
2. pin对应原生image，提交4 KiB写请求到`native_block`；
3. 数据及其依赖元数据可以orderless提交；
4. 批次设备flush完成后重新检查sidecar generation；
5. generation未变化，持久化`CleanOnSsd`并清除`image_ref`；
6. sidecar切换完成后回收NVM image slot；
7. generation已变化则继续以NVM副本为最新版本，由后续批次重试。

一个物理metadata block同一时刻只允许一个写回generation在途。旧completion只能完成自己的generation，
不能把后来修改的NVM镜像错误标记为SSD最新副本。

### 7.1 删除数据路径的全局逐页 SSD baseline 保护

当前数据写入路径使用`BaselineGenerationMap`协调前台写与rTIO completion：前台事务按`PageKey`为写入
范围建立mutation集合并递增逐页generation；迁移线程为相同范围建立migration集合并保存逐页token；事务结束
后再从全局集合删除这些键。该机制保护的是“completion发布旧SSD映射”与“前台发布新NVM redirect”之间的
竞争，不负责保护NVPage内容本身。

该实现不纳入重构后的数据路径，原因如下：

- 所有inode和CPU共享一个`BaselineGenerationMap`锁；
- 一个范围写需要逐页构造`PageKey`，并在`BTreeMap/BTreeSet`中查询、插入和删除；
- 请求完成时需要再次获取全局锁并逐页删除mutation状态；
- rTIO completion需要保存并逐页校验baseline token；
- 这些操作的成本随请求页数和并发线程数增加，而不是随实际修改的redirect entry数量增加。

028最初要求前台首次写在返回前建立最终SSD数据映射。该数据路径已被029的持久化延迟分配设计取代：

```text
预留SSD容量额度
  -> 初始化并持久化NVPage
  -> 发布无SSD mapping的数据redirect extent，标记最新副本位于NVM
  -> 发布inode generation/size/block count
```

SSD block分配及原生bitmap/GDT/extent镜像更新由rTIO在迁移时执行；data BIO与这些NVM元数据更新并行。
rTIO completion不在BIO完成后遍历或重建文件树，而是等待迁移开始时创建的metadata branch结果，并条件式
更新redirect的最新副本状态。详细协议见[029](../029-durable-delayed-allocation/README.md)。数据迁移采用以下协议：

1. rTIO按redirect extent认领迁移，并记录entry identity和data generation；
2. mapping-free entry在迁移时成段选择SSD目标，并将目标选择与原生分配/映射元数据持久化分离；
3. data BIO与NVM原生元数据更新并行，零拷贝BIO完成前保持精确范围写保护；
4. 两条分支完成后检查entry identity、迁移状态和`redirtied`；
5. 检查通过时，才能将entry从NVM保存最新副本切换为`LatestOnSsdPendingFree`；
6. 发生重新写入时，NVM继续保存最新副本，旧completion不得回收NVPage；
7. 前台或回收线程解除redirect引用后，才能释放对应NVPage。

该协议以redirect entry作为数据并发控制和最新副本切换单位，不再建立独立的全局逐页baseline所有权
索引。实施时删除或停止使用：

- `BaselineGenerationMap`及其全局`SpinLock<BaselineState>`；
- `BaselineMutationGuard`、`BaselineRangeClaim`和`BaselineRangeToken`；
- `commit_range_write_with_mutation()`中的`baseline_keys`与`begin_baseline_mutation()`；
- rTIO候选认领中的逐页baseline claim；
- completion中的逐页baseline generation和target校验；
- 仅用于旧completion发布SSD baseline extent的结构修改路径。

本项改动不删除NVM数据修改保护。当前`RangeDataMutation`和redirect entry的writer/migration状态用于避免
块设备读取NVPage的同时，前台原地修改相同字节。是否继续采用迁移期间互斥，或改为不可变迁移快照加
generation校验，作为独立设计问题处理。

## 8. 恢复

恢复流程先扫描latest-copy sidecar，再恢复EXT4运行时索引：

1. `LatestOnSsd`：SSD保存最新原生块，不加载NVM image；
2. `LatestOnNvm/NvmWriteback`：验证`image_ref`、generation和checksum，NVM保存最新原生镜像；
3. sidecar有效但image缺失或损坏：报告`EUCLEAN`，不能静默使用旧SSD块；
4. image存在但没有已发布sidecar：作为未发布孤儿回收；
5. 重建`(fs_id, native_block) -> image_ref` DRAM resolver；
6. 重建allocation、dirty和writeback队列，未完成DRAM任务不恢复。

恢复后的EXT4解析器读取原生镜像，因此不再需要把`InodeRecord`或`ExtentNodeRecord`转换回EXT4结构。

## 9. 分阶段迁移

### 阶段一：block allocation metadata

- 用一个完整4 KiB原生bitmap image替代两个`AllocationBitmapChunkRecord`；
- sidecar替代`AllocationGroupDirectoryRecord`的最新副本定位职责；
- block-group free count和checksum仍通过原生GDT字段表达；
- 保留allocation intent作为rNVPC协议记录。

### 阶段二：共享原生元数据块

- 纳入GDT block、inode bitmap、inode-table block和directory block；
- 实现物理块级publication gate、generation和共享块写回；
- create/unlink/rename在此阶段才能建立完整命名空间崩溃协议。

### 阶段三：inode与extent

- 用原生inode-table block替代`InodeRecord`；
- 用原生extent block替代`ExtentNodeRecord`和自定义`ExtentRecordEntry`树；
- extent child始终保存原生SSD block号，通过resolver选择NVM或SSD镜像；
- 数据redirect extent继续独立管理数据页最新副本位置，不嵌入原生extent entry。
- 前台首次写只发布mapping-free redirect；rTIO迁移时在原生extent镜像中建立SSD映射，completion不再遍历
  extent tree重新发布映射。
- 以redirect entry的identity、data generation和状态转换替代全局逐页`BaselineGenerationMap`。

### 阶段四：清理与元数据驱逐

- 删除不再使用的自定义FS元数据记录和转换路径；
- 升级NVM pool格式版本并拒绝旧格式池，不在第一版实现在线格式转换；
- 在新格式上实施027的元数据最新副本导出、slot回收与容量水位管理。

## 10. 与现有计划的关系

- 018的数据redirect extent保持不变，只负责文件数据页最新副本位置。
- 027依赖当前自定义fixed inode/extent graph；028实施后，应改为按原生metadata block驱逐和切换最新副本位置。
  因此028是027实现前的表示层前置重构。
- 009的nojournal目标保持不变，但其“完整替代JBD2”必须建立在阶段二和阶段三覆盖命名空间之后。
- 当前`PendingExtentMutationRecord`只能作为过渡实现；原生extent接入后应改为记录native block identity，
  或由明确的soft-update顺序替代。
- [029](../029-durable-delayed-allocation/README.md)依赖028的原生bitmap/GDT/extent镜像，并取代本计划原有的
  “前台分配最终SSD数据块”安排。

## 11. 验收标准

正确性：

- NVM原生镜像与写回后的SSD块逐字节一致；
- latest-copy记录发布前后、SSD flush前后和image回收前后崩溃均选择正确副本；
- 旧generation completion不能覆盖新NVM修改；
- 多inode共享inode-table/GDT块的并发更新不丢失；
- extent split、block/inode分配和rename的每个持久化边界均有崩溃注入；
- 恢复后可重新挂载、继续读写，并通过元数据一致性检查。

结构与性能：

- rNVPC控制记录不再复制EXT4 inode、extent、bitmap或directory字段；
- 正常写回不执行自定义结构到原生EXT4结构的转换；
- 一个4 KiB block bitmap只占一个image slot，外加可共享管理的sidecar记录；
- 不同native metadata block的更新和写回保持并行，不引入全局metadata锁。
- 前台范围写和rTIO迁移不再查询、插入或删除全局逐页SSD baseline所有权索引；
- 4 KiB随机覆盖写的baseline协调成本不随全局dirty页数增长；
- 128 KiB范围写只按命中的redirect entry数量进行迁移协调，不执行32次逐页baseline登记和清理；
- 旧generation completion不能将并发更新后的redirect entry切换为SSD最新副本或回收其NVPage。
