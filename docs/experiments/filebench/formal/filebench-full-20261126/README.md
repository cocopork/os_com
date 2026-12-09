# Filebench 正式复测（2026-11-26）

本实验遵循上级 [`../README.md`](../README.md) 的统一规范，对比Asterinas EXT4、
AchillesFS rNVPCe-SU和Linux NVLog。

- workload：fileserver、varmail、webserver-10r1w、webserver-1r1w；
- 16线程、固定文件大小、1.25 GiB数据集、60秒计量、3次独立重复；
- Achilles和NVLog使用1 GiB NVM、512 MiB数据区；
- NVMe使用8 virtqueue/8 IOThread/8 rTIO worker；
- SATA使用1 virtqueue/1 IOThread/1 rTIO worker；
- 每点重新格式化，结束后执行sync、卸载与`e2fsck -fn`。

首次快速采集使用`BEST_EFFORT=1`。单点失败时，runner将该点证据移到
`raw/<system>/failed/`并追加`failures.tsv`，随后继续余下测试；失败点不进入汇总结果，
待首版数据完成后再单独补测。

2026-11-29起，runner按上级正式规范使用低元数据压力的1.25 GiB文件集：fileserver
为1,280个1 MiB文件，其余用例均为2,560个512 KiB文件。本目录现有`raw/`数据来自
此前的2,500 MiB或256 MiB配置，必须保留原始`case.json`标识，不能与新配置结果
混合汇总；下一次执行应使用新的结果目录和按1 GiB NVM参数重建的Achilles镜像。

1 GiB NVM配置的Asterinas启动文件位于：

```text
/home/zn/asterinas-build-env/filebench-formal-1g-20261129/source
```

`selected.iso`的SHA-256为
`49a3064232d116b709c9e53957b5598a68126dae396080ed5dcf10c27ce08b4c`；
构建参数和其余文件哈希记录在同目录`build-metadata.json`。NVMe和SATA的
`SOURCE_NVME`、`SOURCE_SATA`均指向该目录，worker数量由实际提交队列数选择。
逐点证据分别保存在`raw/asterinas/`和`raw/nvlog/`，复现脚本快照位于`scripts/`。

2026-12-08 已按上述低元数据压力配置完成 EXT4、NVLog 和 Achilles 的全矩阵复测。
新逐点证据位于 `raw/retest-low-metadata-20261208/`，配置、完整性检查和汇总结果见
[`RETEST-LOW-METADATA-20261208.md`](RETEST-LOW-METADATA-20261208.md)。
