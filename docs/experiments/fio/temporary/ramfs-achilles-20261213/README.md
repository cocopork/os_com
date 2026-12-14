# 星绽 ramfs 与 Achilles 的异步随机覆盖写

同一 release ISO 0974f83d1b8f6034c36a9d70f137901b6f6b8a7490c31fff0c2b8b615a19e8f8。64 vCPU、8 GiB RAM、单 virtqueue 文件后端。每轮先 ramfs 后 Achilles，分别启动 VM。2 GiB 文件集按 job 等分，ramfs 缓冲预写，Achilles 在原生 EXT4 direct 预写后卸载并重挂。每点共覆盖 64 MiB，4 KiB psync、iodepth=1、direct=0、fsync=0，随机种子 20261213。NV 模拟 fast，数据额度 768 MiB。统计 fio write.bw_bytes 和 write.lat_ns.mean，排除结束后的 sync。

|jobs|文件系统|三轮 MiB/s|平均 MiB/s|平均延迟 µs|
|---:|---|---|---:|---:|
|4|ramfs|914.29 / 1641.03 / 1828.57|1461.30|8.36|
|4|Achilles|146.12 / 96.68 / 53.20|98.67|173.80|
|16|ramfs|2000.00 / 1939.39 / 2560.00|2166.46|22.56|
|16|Achilles|1454.55 / 1828.57 / 1122.81|1468.64|30.14|

12 次预写量、计量字节数、fio 状态、卸载均核对通过，Achilles 六次离线检查通过。池内负载仍会触发暂存排空，未插桩统计迁移。复测时为各轮指定独立空目录 ART，SOURCE_ART 指向含 selected.iso、ext2.img、exfat.img 的镜像目录，VARIANT 取 ramfs 或 achilles，运行 bash scripts/run.sh。日志见 raw/。
