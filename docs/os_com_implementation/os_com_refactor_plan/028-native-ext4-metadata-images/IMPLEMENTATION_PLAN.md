# 028 原生元数据实现摘要

[原生元数据基础](README.md)与[延迟分配](../029-durable-delayed-allocation/README.md)保留历史实现。测试参见[元数据回归条件](../../../history/metadata-regression.md)。

2026-12-03实现收敛：首次发布保留一个稳定的`NativeMetadataSlotRecord`作为NVM子对象容器；“删除
slot CoW”具体指删除后续更新中的新对象分配、引用替换和旧对象回收，而不是删除该稳定容器。当前
`commit_native_range_write()`的inode slot路径已接入固定lane局部undo WAL；其他元数据对象仍按统一
计划逐步接入，不得把本次inode路径验证表述为所有metadata类型均已完成。
