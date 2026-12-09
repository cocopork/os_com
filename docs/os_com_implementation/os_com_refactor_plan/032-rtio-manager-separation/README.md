# 032：rTIO运行时与EXT4迁移策略分离

日期：2026-12-08。状态：**主要实现完成并通过回归验证。**

实现与验证记录见[验证报告](./VERIFICATION-2026-12-09.md)。最终实现保留了原有
`migration.rs`中的迁移策略编排，只把运行时状态所有权和文件系统操作边界迁出；这样避免在结构整理中
重写已经验证过的候选选择、批次提交、durability epoch和回收状态机。

## 1. 问题

当前rTIO的worker、队列、完成处理、持久化批次和回收状态全部直接嵌入`Ext4`。迁移调度也实现为
`impl Ext4`方法，导致通用运行时机制与EXT4块分配、extent更新和PageCache处理混在同一模块中。

本次重构建立独立`RtioManager`。它是rNVPC配套的通用运行时组件，只管理迁移执行；EXT4通过
`Ext4RtioOps`适配器实现文件系统相关操作。

## 2. 目标

- 将worker、队列、唤醒、完成、持久化批次和回收状态从`Ext4`移入`RtioManager`。
- 让每个`RtioManager`显式绑定一个`Arc<Rnvpc>`和一个`fs_id`，迁移路径不再查询全局pool。
- 通过`RtioFilesystemOps`隔离通用rTIO和EXT4内部实现。
- 用独立`Ext4RtioOps`限制rTIO可访问的EXT4状态。
- 保持现有迁移协议、错误语义、批次大小、BIO合并策略和性能参数不变。

本计划不修改候选选择、SSD分配算法、durability epoch协议、redirect持久化协议或回收策略。

## 3. 模块边界

```text
kernel/src/fs/rnvpc/rtio/
├── mod.rs
├── filesystem_ops.rs
├── manager.rs
└── reclaim.rs

kernel/src/fs/fs_impls/ext4/migration/
├── rtio_ops.rs
├── metadata_pager.rs
├── worker.rs
├── batch.rs
└── durability.rs
```

`RtioManager`通过associated types拥有worker runtime、completion queue、durability、reclaim queue
和profile。上述对象的EXT4具体类型继续定义在适配器一侧，通用层不依赖EXT4。WAL与redirect-entry
两条流水线仍沿用原有独立对象和编排代码，没有为了目录形式增加统一枚举或重复状态机。

`fs/rnvpc/rtio`不得引用`fs_impls::ext4`中的类型。`Ext4RtioOps`可以使用rTIO公开的批次描述、
redirect entry lease和通用块地址，但所有EXT4 allocation-group lease、extent mutation和缓存对象
必须保留在适配器内部或其associated type中。

`RtioManager`同时服务rNVPC WAL和rNVPCe。两种模式共享生命周期、唤醒、失败状态和I/O提交接口，
但不强行统一候选与完成对象：`wal_pipeline`处理per-page `EvictingDataPage`，
`redirect_pipeline`处理`NvExtentEntryLease`及其metadata分支。rNVPC WAL继续使用单一串行迁移路径；
rNVPCe继续使用多worker、durability epoch和并行回收。

## 4. `RtioManager`

```rust
pub(crate) struct RtioManager<O: RtioFilesystemOps> {
    pool: Arc<Rnvpc>,
    fs_id: u64,
    config: RtioConfig,
    ops: O,

    migration_lock: Mutex<()>,
    migration_gate: MigrationGate,

    worker_triggers: Box<[Arc<WaitQueue>]>,
    worker_epochs: Box<[AtomicUsize]>,
    worker_wake_pending: Box<[AtomicBool]>,
    worker_runtimes: Box<[Arc<RtioWorkerRuntime>]>,

    durability: Arc<DurabilityArbiter>,
    capacity_waiters: AtomicUsize,
    progress_waiters: AtomicUsize,

    completion_lock: Mutex<()>,
    completion_queue: CompletionQueue,
    completion_trigger: Arc<WaitQueue>,

    reclaim_queue: ReclaimQueue,
    reclaim_pending: AtomicUsize,
    in_flight: AtomicUsize,
    failed: AtomicBool,
    profile: RtioQueueProfile,
}
```

字段应保持私有。EXT4通过`RtioManager`方法启动worker、请求迁移、等待容量、排空在途请求、读取
profile和检查失败状态，不直接修改原子变量或操作内部队列。

## 5. EXT4保留的状态

```rust
pub struct Ext4 {
    rnvpc_mode: RnvpcModeConfig,
    rnvpc_fs_id: u64,
    cache_pressure: Arc<CachePressure>,
    block_capacity: Arc<Capacity>,
    allocation_metadata_pager: Ext4MetadataPager,
    rtio: Once<Arc<RtioManager<Ext4RtioOps>>>,
    // 其他EXT4状态
}
```

`cache_pressure`和`block_capacity`描述EXT4的缓存及设备容量，继续由EXT4管理。`cache_pressure`
不进入rTIO接口；SSD空间分配及其`block_capacity`记账封装在EXT4的target preparation hook中。

allocation bitmap、group descriptor等原生EXT4元数据的换入换出不属于通用迁移运行时。
`nv_allocation_pager_trigger`和`nv_allocation_pager_epoch`收敛到`Ext4MetadataPager`，不移入
`RtioManager`。

## 6. 文件系统接口

接口使用associated type保留文件系统私有的分配lease和mapping batch，避免用`Any`或向通用层暴露
EXT4类型。

```rust
pub(crate) trait RtioFilesystemOps: Send + Sync + 'static {
    type AllocationLease: Send + 'static;
    type MappingBatch: Send + 'static;

    fn io_limits(&self) -> RtioIoLimits;

    fn prepare_ssd_targets(
        &self,
        entries: &[NvExtentEntryLease],
    ) -> Result<PreparedTargets<Self::AllocationLease>>;

    fn install_ssd_mappings(
        &self,
        entries: &[NvExtentEntryLease],
        targets: &PreparedTargets<Self::AllocationLease>,
    ) -> Result<Self::MappingBatch>;

    fn commit_ssd_mappings(
        &self,
        entries: &[NvExtentEntryLease],
        mappings: &Self::MappingBatch,
    ) -> Result<()>;

    fn submit_data(
        &self,
        submission: RtioSubmission,
        completion: RtioCompletion,
    ) -> Result<()>;

    fn flush_device(&self) -> Result<()>;

    fn publish_wal_page_mapping(&self, mapping: &RtioWalPageMapping) -> Result<()>;

    fn publish_clean_cache(&self, entries: &[NvExtentEntryLease]) -> Result<usize>;

    fn detach_reclaimed_cache(&self, entries: &[NvExtentEntryLease]) -> Result<()>;
}
```

最终签名可以按现有所有权要求拆分，但必须保持以下边界：

- rTIO拥有候选claim、batch、completion和reclaim work item的生命周期。
- EXT4拥有SSD空间分配、原生元数据更新、块设备提交和文件缓存更新语义。
- 通用层不读取EXT4 inode、block group、journal或`Capacity`内部字段。
- 适配器不得把`Arc<Ext4>`强引用交给`RtioManager`。

通用目标表示固定为：

```rust
pub(crate) struct PreparedTargets<L> {
    pub(crate) allocation_leases: Vec<L>,
    pub(crate) entries: Vec<RtioEntryTargets>,
}

pub(crate) struct RtioEntryTargets {
    pub(crate) lease_index: usize,
    pub(crate) ranges: Vec<Range<u64>>,
}

pub(crate) struct RtioIoLimits {
    pub(crate) submission_queues: u16,
    pub(crate) max_segments_per_bio: usize,
}

pub(crate) type RtioCompletion = BioCompleteFn;
```

manager根据`RtioEntryTargets`、rNVPC数据segment和`RtioIoLimits`执行物理地址排序及跨entry BIO
合并。EXT4只返回目标范围和设备限制，并逐个提交manager构造好的`RtioSubmission`。这样合并算法属于
rTIO，块地址分配与设备访问仍属于EXT4。

`publish_wal_page_mapping`只服务rNVPC WAL pipeline：它把完成写回的单页SSD映射安装到EXT4并按
现有语义提交文件系统元数据。rTIO随后通过rNVPC pool完成该页的持久状态转换。它不参与rNVPCe的
redirect-entry mapping batch。

## 7. `Ext4RtioOps`

```rust
pub(crate) struct Ext4RtioOps {
    fs: Weak<Ext4>,
}
```

每个hook先升级`Weak<Ext4>`；卸载期间升级失败返回`ESHUTDOWN`。适配器只实现以下职责：

- 为mapping-free redirect entry批量分配SSD block；
- 更新原生EXT4 bitmap、group descriptor和extent tree；
- 提交按物理地址合并后的data BIO；
- 执行块设备durability flush；
- 将完成状态发布到EXT4 inode/PageCache；
- 在回收前解除EXT4缓存对clean NV范围的引用；
- 维护EXT4 delayed SSD credits和`block_capacity`记账。

`Ext4RtioOps`不管理worker、触发器、完成队列、durability leader或回收队列。

`cache_pressure`不进入`RtioFilesystemOps`。当前它只服务普通EXT4 PageCache/writeback，继续由
EXT4直接使用。`RtioManager::capacity_waiters`表示rNVPC数据池容量压力，是独立状态；前台rNVPC写
通过manager的容量等待接口登记、休眠和唤醒。

## 8. 运行流程

```text
RtioManager claim rNVPC redirect entries
    ↓
Ext4RtioOps::prepare_ssd_targets
    ↓
RtioManager构造migration batch和完成回调
    ↓
Ext4RtioOps::submit_data
    ↓                         ↘
BIO completion                 Ext4RtioOps安装并提交SSD mapping
    ↓                         ↙
RtioManager关闭batch完成门
    ↓
DurabilityArbiter合并ready batches
    ↓
Ext4RtioOps::flush_device
    ↓
RtioManager发布redirect stable state
    ↓
Ext4RtioOps::publish_clean_cache
    ↓
RtioManager排队或直接执行reclaim
```

BIO失败、metadata失败和flush失败继续使用现有batch级错误语义。重构不得把batch失败改成entry级提交，
也不得改变`nv_migration_failed`的fail-stop行为。

## 9. 生命周期

挂载先建立`Arc<Ext4>`，再安装rTIO：

```rust
let ops = Ext4RtioOps::new(Arc::downgrade(&fs));
let rtio = Arc::new(RtioManager::new(pool, fs_id, config, ops)?);
fs.install_rtio(rtio)?;
fs.rtio()?.start_workers()?;
```

卸载顺序固定为：

```text
拒绝新迁移
→ 排空data/metadata completion
→ 完成durability和reclaim
→ 停止worker
→ 释放RtioManager
→ 释放Ext4
```

`Weak<Ext4>`消除`Ext4 → RtioManager → Ext4`强引用环。worker只能通过manager持有运行时状态，不能
永久持有升级后的`Arc<Ext4>`。

## 10. 锁和阻塞约束

- 不改变现有redirect entry、allocation group、inode和native metadata锁序。
- rTIO内部spinlock只保护短队列操作，不跨文件系统hook、BIO提交或等待。
- `migration_gate`负责生命周期和quiesce；`migration_lock`只保留现有串行迁移模式所需的范围。
- `RtioFilesystemOps`方法不得在持有rTIO内部队列锁时调用。
- manager失败状态一旦设置，只负责唤醒等待者和拒绝新工作；恢复策略仍由上层挂载流程决定。

## 11. 验收条件

- `Ext4`不再直接保存worker、completion、durability和reclaim字段。
- `fs/rnvpc/rtio`不引用EXT4模块。
- 迁移热路径不再调用全局`rnvpc::pool()`。
- EXT4分配及mapping逻辑只通过`Ext4RtioOps`进入rTIO。
- 现有rNVPC WAL migration以及rNVPCe mixed-error、flush-error、redirty和reclaim ktest全部通过。
- 重构前后的1/16/32线程4 KiB append结果没有结构性回退；性能只作为回归检查，不在本计划内优化。

具体实施步骤见[IMPLEMENTATION.md](./IMPLEMENTATION.md)。
