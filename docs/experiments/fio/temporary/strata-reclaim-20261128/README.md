# Strata 迁移回收快速实验（2026-11-28）

## 目的

在与 NVLog 快速实验相同的 128 MiB NVM 容量下，让写入集显著超过 NVM，观察
Strata 的 log digest 与 NVM-to-SSD migration 稳态性能，并和 Linux buffered
writeback 比较。

## 配置

- Strata：`/mnt/data/zn/Rust_EXT4/strata`，提交 `f368da4ce`；原仓库未修改，兼容性
  修改仅存在于 `/home/zn/asterinas-build-env/strata-reclaim-20261128/src/`。
- 设备：真实 NVMe 分区 `/dev/nvme1n1p2`。
- Strata NVM：64 MiB operation log + 64 MiB shared NVM，总计 128 MiB。
- Strata SSD 后端：4 GiB 原始分区空间；启用 `USE_SSD` 和 `MIGRATION`。
- shared-NVM migration 高水线：60%。默认 91% 高水线只留下约 6 MiB 空间，
  小于一次约 18 MiB 的 digest 批次，会在下一批迁移前耗尽 64 MiB shared NVM。
- 负载：768 MiB 顺序 append，128 KiB，单线程，三轮。数据集是 NVM 总容量的
  6 倍，每轮均频繁发生 digest 和 NVM-to-SSD migration。
- Linux 对照：同设备、同负载；EXT4 buffered write，cgroup
  `memory.high=136 MiB`、`memory.max=512 MiB`，末尾执行 `sync`。
- Strata 的 `IOMERGE` 和 `DIGEST_OPT` 可选优化在当前工具链及小容量布局下分别
  命中不支持路径和 extent 断言，因此使用基础 digest 路径。

本机没有 DAX/PMEM 设备。实验以两个 64 MiB 普通文件模拟 Strata 的 DAX 映射，
保留原型的 `pmem_memmove_persist` 调用，但不具备真实 PMEM 的持久性语义。因此本结果
只用于比较软件路径和回收趋势，不作为论文中的 PMEM 实机性能数据。

## 结果

Strata 输出中的 `MB` 由 `>> 20` 计算，以下统一记为 MiB/s。

| 系统 | 第 1 轮 | 第 2 轮 | 第 3 轮 | 均值 | 标准差 |
|---|---:|---:|---:|---:|---:|
| Strata，前台写入 | 824.46 | 770.95 | 772.19 | 789.20 | 30.54 |
| Strata，含退出时剩余 log digest | 775.71 | 731.70 | 718.27 | 741.89 | 30.04 |
| Linux writeback，前台写入 | 1090.07 | 1110.16 | 1168.32 | 1122.85 | 40.64 |
| Linux writeback，含末尾 `sync` | 1058.27 | 1074.15 | 1127.10 | 1086.51 | 36.04 |

每个 Strata 有效轮次记录到 41 个完整 migration 日志，完整日志合计迁移
696--703 MiB；测试结束时还有最后一轮约 17 MiB 的迁移日志未完整输出。因此 768 MiB
写入中的绝大部分数据确实经过 shared NVM 回收并进入 SSD，结果不是只测到 NVM
吸收带宽。

按前台阶段计算，Strata 达到 Linux writeback 的 70.3%，低 29.7%；反过来 Linux
比 Strata 高 42.3%。包含 Strata 退出 digest 和 Linux 末尾 `sync` 后，两者均值分别为
741.89 和 1086.51 MiB/s。

## 2 GiB 限制

同样尝试了 2 GiB 数据集，但该轮不能形成有效性能结果。累计迁出约 1.55 GiB 后，
边界探针发现 Strata 将 SSD 物理块号 `424224` 当作 root-NVM 块号写入：目标偏移约
1.62 GiB，超过 64 MiB NVM 映射，随后原型退出。此前无探针轮次在约 0.63 GiB
迁移量处也曾于 `libpmem` 中 SIGSEGV。

这说明 2017 年原型在小 operation log 多次环绕后存在旧映射重放或设备身份混淆，
不能通过扩大 mmap 范围来掩盖。768 MiB 是本次能够重复完成、同时又充分超过 NVM
容量的最大快速测试规模；2 GiB 失败本身是当前 Strata 原型的可扩展性限制。

## 结论

1. Strata 的后台 digest/migration 确实能在 128 MiB NVM 压力下持续回收，短测试中
   不是每次写入都等待 SSD 完成；但稳定吞吐仍低于同配置 Linux writeback。
2. Strata 的同步写先提交到 NVM log，而 Linux `fsync=0` 在末尾 `sync` 前不提供相同的
   返回即持久语义。该对照用于衡量回收流水线相对 writeback 的软件开销，不是语义等价
   的同步写比较。
3. 这次结果不支持“Strata 的迁移回收比 Linux writeback 更快”的结论；更准确的结论是，
   它在频繁回收下达到约七成 Linux writeback 前台带宽，并暴露出小 NVM 多次环绕时的
   原型正确性缺陷。

原始输出、实验副本和运行脚本位于：
`/home/zn/asterinas-build-env/strata-reclaim-20261128/`。Linux 最后一轮卸载后执行
`e2fsck -fn`，检查通过。
