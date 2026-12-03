# 028实施状态与统一计划入口

028不再作为独立实施阶段继续执行。

已完成并保留的原生元数据镜像、原生块解析、共享块发布和恢复扫描基础记录在
[README.md](README.md)中。剩余工作已经合并到唯一实施计划：

[`docs/superpowers/plans/2026-12-01-rnvpce-durable-delayed-allocation.md`](../../../superpowers/plans/2026-12-01-rnvpce-durable-delayed-allocation.md)

后续Agent不得继续执行本文件历史版本中的Task 7--10，也不得为了保持旧前台SSD分配路径可运行而新增
桥接持久格式。当前分支是回退依据；统一计划允许中间提交只通过编译和面向新格式的单元测试，最终在新路径
闭合后再执行完整端到端测试。

2026-12-03协议调整：共享metadata slot的CoW after-image不再是终态。统一计划必须实现per-worker局部
metadata undo WAL，以操作特定的旧字段record保护单对象原地修改；跨对象依赖继续使用SSU。WAL不得为
每个slot预分配持久记录、不得增加锁或扩大现有slot/block准入范围。具体任务和验收门禁见统一计划的
“Task 2A”。

2026-12-03实现收敛：首次发布保留一个稳定的`NativeMetadataSlotRecord`作为NVM子对象容器；“删除
slot CoW”具体指删除后续更新中的新对象分配、引用替换和旧对象回收，而不是删除该稳定容器。当前
`commit_native_range_write()`的inode slot路径已接入固定lane局部undo WAL；其他元数据对象仍按统一
计划逐步接入，不得把本次inode路径验证表述为所有metadata类型均已完成。
