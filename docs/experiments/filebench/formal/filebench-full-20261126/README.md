# Filebench 正式复测（2026-11-26）

本实验遵循上级 [`../README.md`](../README.md) 的统一规范，对比Asterinas EXT4、
AchillesFS rNVPCe-SU和Linux NVLog。

- workload：fileserver、varmail、webserver-10r1w、webserver-1r1w；
- 16线程、固定文件大小、2 GiB数据集、60秒计量、3次独立重复；
- Achilles和NVLog均使用256 MiB总NVM预算；Achilles配置192 MiB数据上限和
  32 MiB元数据保底，剩余32 MiB作为非数据空间余量；
- NVLog的数据页、WB log和控制记录共享同一个256 MiB NVPC池，不另计固定控制区；
- NVMe使用8 virtqueue/8 IOThread/8 rTIO worker；
- SATA使用1 virtqueue/1 IOThread/1 rTIO worker；
- 每点重新格式化，结束后执行sync、卸载与`e2fsck -fn`。

## Workload操作组成

每个workload启动1个Filebench进程和16个并发线程。文件集在计量前全部创建并预分配；
fileserver使用2,048个1 MiB文件，其他workload使用4,096个512 KiB文件。每个线程在
60秒计量期间重复执行下列操作序列。

| workload | 每轮操作 | 主要特征 |
| --- | --- | --- |
| fileserver | 打开文件 → 读取整个文件 → 两次`appendfilerand` → 关闭 → `stat` | 每次追加写的`iosize`配置为16 KiB；不执行单文件`fsync` |
| varmail | 打开文件 → 读取整个文件 → 重写整个文件 → `fsync` → 关闭 → `stat` | 每轮都要求单文件同步持久化，同时包含整文件读写和元数据查询 |
| webserver-10r1w | 打开文件 → 连续10次读取整个文件 → 一次`appendfilerand` → 关闭 | 读密集；追加写`iosize`为16 KiB；不执行单文件`fsync` |
| webserver-1r1w | 打开文件 → 读取整个文件 → 一次`appendfilerand` → 关闭 | 读写flowop数量为1:1；追加写`iosize`为16 KiB；不执行单文件`fsync` |

整文件读的`iosize`上限为1 MiB，重写和追加写的`iosize`为16 KiB。因此，
`webserver-10r1w`和`webserver-1r1w`中的`r:w`仅描述每轮读写操作次数，不应解释为
实际I/O字节比。

runner可通过`BEST_EFFORT=1`在单点失败后继续执行剩余测试。失败点证据保存到
`raw/<system>/failed/`并记录在`failures.tsv`，不进入汇总结果。

Achilles测试镜像必须使用以下启动参数构建：

```text
rnvpc_size=256M rnvpc_meta_reserve=32M rnvpc_data_limit=192M
```

`SOURCE_NVME`和`SOURCE_SATA`必须指向对应的256 MiB构建目录，worker数量由实际
提交队列数选择。不得继续使用1 GiB NVM历史镜像生成当前协议的数据。复现脚本快照
位于`scripts/`。

`raw/retest-low-metadata-20261208/`中的逐点证据采用旧容量配置，只作为历史参考，
不得与当前256 MiB NVM、2 GiB数据集协议混合汇总。执行当前协议时必须使用新的结果
目录。

当前NVMe复测结果见[`RESULTS-256M-NVME.md`](RESULTS-256M-NVME.md)。
