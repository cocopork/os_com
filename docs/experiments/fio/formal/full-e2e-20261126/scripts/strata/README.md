# Strata fio full-e2e adapter

本目录保存 Strata 接入 full-e2e 的配置、执行脚本和结果校验器。已在 NVMe 上
完成append-write的bs sweep与thread sweep；每点重复3次，共54次运行。

shared/root data NVM和kernel/operation-log NVM各64MiB。两块NVM均由tmpfs
文件模拟，编译期映射边界、
文件大小和superblock容量保持一致。shared NVM的迁移阈值设为
60%，避免默认 91% 阈值留下的空间小于一次 digest/migration 批次。
Strata 的 SSD 逻辑地址空间按已验证 reclaim 配置限定为 4 GiB；本 smoke 的
768 MiB 数据集不会触及该边界，真实后端仍是 256 GiB NVMe 分区。

每个正式测试点在 `/dev/nvme1n1p2` 上累计写约768MiB。
写入量是64MiB data NVM的12倍；通过条件为写满目标容量、至少发生一次
shared NVM 到 NVMe 的迁移、kernfs 仍存活且进程正常退出。

- bs sweep：1 job，4--1024 KiB；
- thread sweep：4 KiB，1、4、8、12、16、20、24、28、32 jobs；
- append使用`iotest sw`；
- NVM：64 MiB shared/root + 64 MiB kernel/operation-log；
- 每点重新丢弃 SSD、重建 NVM 文件和文件系统，防止跨点复用状态。

随机 overwrite 先顺序预分配，再随机覆盖同一文件，并在 KernFS 重启前后分别
逐块校验。环形日志修复后，192 MiB、4 KiB 的1/4/16 jobs smoke以及完整
1--32 jobs thread sweep（每点3轮）均通过。正式矩阵同时暴露了独立的迁移容量
缺陷现已修复：逻辑所有者索引消除了256/512 KiB的陈旧候选，通用metadata
writeback清理消除了8/16 KiB及SATA慢后端上的数据覆盖。旧失败日志仍保留用于
回归分析。

Strata 的旧版 syscall-intercept shim 无法承载当前镜像中的 stock fio：fio 在首个
请求前会于 libc/shim 路径段错误。因此容量 smoke 使用 Strata 原生 `iotest sw`，
并把带宽适配到 full-e2e 的 `result.json` 字段。它测量的是 Strata 原生同步写入
在 NVM 满载、持续 digest/migration/reclaim 时的带宽，不是 stock fio 系统调用
结果；与其他系统作严格横向比较前仍需补齐 fio shim 兼容性。

```sh
./prepare-smoke.sh
./run-smoke.sh
./run-sweep.sh
STRATA_MATRIX=overwrite ./run-sweep.sh
python3 strata_matrix.py summarize \
  /home/zn/asterinas-build-env/strata-full-e2e-smoke-20261129/results \
  ../..
```

默认外部工作目录为
`/home/zn/asterinas-build-env/strata-full-e2e-smoke-20261129`。runner 会清空
`/dev/nvme1n1p2`，并要求其容量精确为 `274877906944` 字节且未挂载、未作为
swap、无 holder。可通过 `STRATA_SMOKE_ROOT`、`STRATA_NVME_DEVICE` 和
`STRATA_LINUX_KERNEL` 覆盖路径。

Strata 当前容量常量为编译期配置，`prepare-smoke.sh` 因此会复制已验证的 Linux
兼容构建树，同时修改 libfs/kernfs 两份容量、设备路径和迁移阈值后重新编译。
`run-smoke.sh` 自动通过特权容器进入宿主 chroot，以便使用宿主动态库并安全打开
真实块设备。SATA smoke使用独立构建树，例如：

```sh
STRATA_SMOKE_ROOT=/home/zn/asterinas-build-env/strata-sata-smoke \
STRATA_BACKEND_DEVICE=/dev/sda4 ./prepare-smoke.sh
STRATA_SMOKE_ROOT=/home/zn/asterinas-build-env/strata-sata-smoke \
./run-smoke.sh strata-sata-overwrite-randwrite-bs-4k-smoke
```

`run-sweep.sh` 会保留失败点并继续矩阵；`summarize` 要求54个正式
点全部存在、每点容量配置正确且确实发生迁移。单独的 smoke 不会进入正式汇总。
