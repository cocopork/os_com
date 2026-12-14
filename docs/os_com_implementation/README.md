# Achilles 与 EXT4 开发入口

按任务选读一份文档。当前工作是异步写入、页级 CoW 与逻辑重定向区间。计划中的行为需对照当前分支代码确认。

| 任务 | 首选入口 |
|---|---|
| 修改代码、确认实现缺口 | [模块、代码位置与验证计划](Achilles/IMPLEMENTATION.md) |
| 讨论前台、发布线程和 rTIO 的并发 | [架构设计](Achilles/DESIGN.md) |
| 判断同步边界、掉电或软件故障语义 | [一致性模型](Achilles/CONSISTENCY_MODEL.md) |
| 查实验配置和结果 | [实验目录](../experiments/README.md) |
| 撰写文档 | [术语规范](agent_language_guidelines.md) |

EXT4 实现从 [内核源码](../../kernel/src/fs/fs_impls/ext4/) 查起，NVPage 与 rTIO 从 [rnvpc](../../kernel/src/fs/rnvpc/) 查起。
按需查阅[旧机制沿革](../history/rNVPC-rTIO.md)。旧 STATUS、重构计划、恢复记录、论文和临时实验不作为默认阅读材料。

真实设备实验前核实目标设备、挂载和独占状态，避免并行干扰。保留代码版本、设备与缓存配置、工作负载、插桩开关、完成标志和逐轮结果。旧脚本的默认设备及模拟对照配置仅适用于相应历史实验。
