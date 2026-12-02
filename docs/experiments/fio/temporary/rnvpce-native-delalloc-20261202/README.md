# rNVPCe 原生 delayed allocation 性能与碎片验证

该实验在正确性聚合测试通过后运行，比较重构前基线与当前提交。每个点重复五次，保存原始
fio JSON，不用单次最好值替代均值。

固定配置：128 MiB NV pool、2 GiB 数据集、4 个 rTIO worker、真实 NVMe 分区。工作负载为
4 KiB/128 KiB append 与 overwrite，线程数为 1/16/32。每轮记录 fio-period 带宽与延迟、
物理 extent 数、`nv_migration_physical_runs`、`nv_migration_bios`、pages/run、平均 BIO 大小、
redirty、mapping reuse、residency removal 和 quarantined target。

接受条件：append 前台 SSD allocation 次数为 0；连续四个 4 KiB append 在有连续空间时形成
一个 SSD run 和一个 BIO；128 KiB mapping publication 次数等于物理 run 数而不是页数；
overwrite 各点均值不低于基线均值的 95%。

`scripts/run-five.sh` 是 guest 内执行器。它要求显式提供已经挂载的测试目录，避免脚本自行
格式化设备。设备准备、QEMU 直通和崩溃注入沿用现有正式 harness。
