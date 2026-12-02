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

### 2.4 并发与发布

- 每个`(fs_id, native_block)`使用独立publication gate；
- 同一原生块的修改串行发布，不同原生块可以并行；
- generation防止旧写回完成事件解除后来版本的驻留记录；
- 不跨设备I/O持有spinlock、block-group lock或inode lock；
- 多块操作仍需遵守各自的soft-update依赖，单个驻留记录不提供跨块原子性。

## 3. 已完成且继续复用的实现

截至2026-12-02，当前分支已经实现：

- 完整4 KiB原生metadata image；
- 以`(fs_id, native_block)`为键的读取解析路径；
- 每个原生块的publication gate和generation检查；
- 恢复扫描、镜像校验和孤儿image识别；
- block bitmap、GDT、superblock、inode bitmap和inode-table接入；
- 共享inode-table/GDT block的合并更新；
- metadata batch先提交BIO、统一等待并执行一次设备flush；
- 外部extent节点按原生物理块号选择NVM镜像或SSD读取。

这些实现应在029中复用，但当前命名和终态协议仍需收敛：`NativeMetadataLatestCopyRecord`应替换为
生命周期受限的`NativeMetadataResidencyRecord`，`LatestOnSsd`与持久化`NvmWriteback`应删除。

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
- 共享物理元数据块的并发更新不丢失；
- 旧generation completion不能解除新generation的驻留记录；
- 未被驻留记录引用的image可在恢复时识别为孤儿；
- 不引入全局metadata publication锁。
