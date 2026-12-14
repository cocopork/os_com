# Achilles SQLite smoke

## 目的

验证 SQLite 能够在 Achilles `rnvpc_extend` 上完成一次最小只读负载，
并在运行后通过 `PRAGMA integrity_check`。本实验只验证环境和功能链路，
不作为性能结果。

## 配置

- 负载：SQLite 自带 CLI 对预置的100个键执行1,000次 YCSB-C风格的只读键查询；
- SQLite 模式：`journal_mode=OFF`、`synchronous=OFF`，仅用于功能链路 smoke；
- 数据集准备：先用原生 EXT4 创建100行种子数据，卸载后改用 Achilles
  执行后续查询；
- 文件系统：nojournaling EXT4，Achilles `rnvpc_extend=on`；
- 设备：`/dev/nvme1n1p2`；
- rNVPC：256 MiB，其中 metadata reserve 64 MiB、data limit 192 MiB；
- VM：64 vCPU、16 GiB DRAM；
- 重复：1轮；
- 验收：查询负载退出码为0，且 `PRAGMA integrity_check` 返回 `ok`。

`speedtest1` 曾用作第一候选，但会触发仓库中已记录的 Asterinas
mega-buffer/堆内存问题，即使 `--size 10` 也会使 guest 提前退出。
因此 smoke 改用 SQLite CLI 的最小只读负载，不把该已知问题扩展为本轮修复。

另一个已确认的阻塞是 SQLite 写事务：同一 SQLite CLI 在原生 EXT4 上
能完成创建和更新，但在 Achilles 上一进入写事务 guest 就提前退出；
即使关闭 SQLite journal/synchronous 并只覆盖已存在键也会复现。因此本轮
smoke 只验证 SQLite 读路径，写事务兼容性留作后续修复项。

## 运行

```bash
bash scripts/run.sh
```

`/dev/nvme1n1p2` 会被重新格式化。脚本在运行前检查设备未挂载，
并调用共享 SQLite harness 构建 benchmark initramfs、启动 QEMU、运行负载和解析结果。

## 结果

2026-12-09 的 smoke 通过：

- Achilles 挂载成功，SQLite 负载退出码0；
- 1轮运行状态为 `ok`；
- `PRAGMA integrity_check` 返回 `ok`；
- QEMU 返回码为0；
- 该1,000次查询的最小负载记录为 `0.010 s`，仅作功能验证，
  不作为性能数据。

原始摘要见 [`raw/summary.csv`](raw/summary.csv)，完整 guest/QEMU 输出见
[`logs/baseline_run.log`](logs/baseline_run.log)。
