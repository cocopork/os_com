# SQLite 实验

SQLite 的完整矩阵放入 `formal/<实验名称>-<日期>/`，问题定位实验放入
`temporary/<实验名称>-<日期>/`。当前尚无已归档实验。

## 当前已知问题

Achilles 当前不区分普通异步 `write()` 与同步写：普通文件写也会经过
NVPage 数据持久化、redirect entry 发布和 append inode slot 的局部 WAL 提交。
相比之下，EXT4 和 NVLog 的普通异步写只需更新 DRAM PageCache 并标记脏页。

Filebench `fileserver` 快速诊断中，热路径的第二次 append 平均延迟为
Achilles 0.170 ms、NVLog 0.032 ms。因此 SQLite 等同时包含异步写和同步提交的
应用负载，必须分开解释“普通写路径额外工作”和“同步持久化收益”，
不能把两者合并成一个总吞吐结论。

## Smoke 环境

当前最小可运行环境使用 initramfs 中的 SQLite CLI，执行 YCSB-C
风格的只读键查询，运行完后使用 `PRAGMA integrity_check` 检查数据库。
`speedtest1` 和 SQLite 写事务目前仍会使 Achilles guest 提前退出，已作为
后续兼容性问题记录。可复现脚本和本轮结果位于
[`temporary/achilles-speedtest-smoke-20261209`](temporary/achilles-speedtest-smoke-20261209/README.md)。
