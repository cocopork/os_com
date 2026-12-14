# rNVPCe 局部元数据 WAL 验证（2026-12-03）

## 目的

验证共享原生 EXT4 metadata slot 从 CoW 替换改为“稳定 slot 对象 + 局部 undo WAL + 差异字节
原地更新”后：

1. 更新中途崩溃是否恢复为完整旧值，提交后崩溃是否保留完整新值；
2. 4 KiB append 的端到端性能如何变化；
3. `commit_native_range_write()` 中 inode slot commit/发布延迟是否低于 CoW 历史版本。

## 实现与正确性门禁

- 固定 8 条 WAL lane，每条 8 个临时 record；稳定元数据不占用 record；
- record 通过原子 CAS 预留，不增加 WAL mutex，也不扩大既有 block admission 与 slot lock；
- `Prepared` 持久化后才修改目标字节，目标差异范围持久化后发布 `Committed`；
- 恢复在 native metadata 索引重建前扫描 WAL：`Prepared` 回滚，`Committed` 保留目标新值；
- 首次 slot 发布仍分配稳定 NVM 对象，后续更新不再分配新对象、替换引用或回收旧对象。

`cargo osdk check --ktests --package aster-kernel`通过。定向测试覆盖固定布局、无常驻 record、
`AfterPrepare`、首个目标 fragment 后、目标 fence 后和`AfterCommit`四类崩溃边界。当前容器中的
OSDK 测试命令能成功构建并启动测试 ISO，但输出在 UEFI handoff 后停止显示，未打印 guest 汇总；
真实 NVMe 端到端矩阵用于补充启动和完整写路径验证。

测试中还复现了既有`native slot residency disappeared`竞态：前台观察到 residency 后、取得
block shared admission 前，后台可取得独占 admission 并移除 residency。修复采用独占 admission
原子降级为共享 admission；若乐观检查后 residency 已消失，则在共享门内确认并重新加载。修复前
同一 32 线程点连续两次失败，修复后通过。

## 配置

- 设备：`/dev/nvme1n1p2`，每轮格式化为 nojournal EXT4；
- 负载：4 KiB buffered `psync`顺序 append，每线程独立 1 MiB 文件，`fsync=0`；
- 并发：1、16、32线程，各3轮；
- rNVPCe：128 MiB池，metadata reserve/data limit各64 MiB，fast persist，4个rTIO worker；
- VM：64 vCPU、8 GiB、8个NVMe virtqueue；
- 对比来源：`rnvpce-inplace-inode-ablation-20261203`中的CoW历史值和无保护原地更新消融值。

## 端到端结果

无插桩结果如下。1线程每轮仅写1 MiB，带宽存在明显量化和启动波动，应结合平均延迟判断。

| 线程 | CoW历史带宽 (MiB/s) | 无保护原地更新 (MiB/s) | 局部WAL (MiB/s) | 局部WAL平均延迟 (µs) |
|---:|---:|---:|---:|---:|
| 1 | 250.00 | 158.33 | 129.63 | 27.16 |
| 16 | 828.50 | 1028.57 | 615.38 | 27.12 |
| 32 | 785.52 | 1133.33 | 792.43 | 25.91 |

局部 WAL 的三轮带宽分别为：

- 1线程：166.67、55.56、166.67 MiB/s；
- 16线程：615.38、615.38、615.38 MiB/s；
- 32线程：1000.00、615.38、761.90 MiB/s。

因此，当前局部 WAL 并未延续无保护消融的全部端到端收益。与 CoW 历史相比，32线程基本持平，
16线程下降25.7%；与无保护原地更新相比，16/32线程分别下降40.2%和30.1%。

## inode slot commit/发布延迟

粗粒度探针`nv_commit_inode_slot`统计如下，单位为µs/4 KiB write。三版使用相同的探针定义；
局部 WAL 行来自本次带插桩镜像的三轮平均值。

| 线程 | CoW历史 | 无保护原地更新 | 局部WAL | 相比CoW降低 |
|---:|---:|---:|---:|---:|
| 1 | 15.53 | 4.46 | 9.74 | 37.3% |
| 16 | 59.58 | 7.71 | 14.55 | 75.6% |
| 32 | 119.32 | 8.79 | 16.21 | 86.4% |

该结果回答了本次核心问题：CoW 对象分配、引用替换和旧对象回收已从 slot commit 路径移除，
高并发下的发布延迟显著下降；WAL 的 undo body、`Prepared`和`Committed`持久化使其仍比无保护
原地更新多约5–8 µs/write。

## 结论

局部 WAL 达到了“单对象原子更新不依赖整对象 CoW”的正确性和 slot 延迟目标，但尚未达到无保护
原地更新的端到端性能。当前最直接的后续优化对象是 WAL 自身的持久化次数与 record body写放大，
而不是重新引入 slot CoW。该优化应保留`Prepared -> target ranges -> Committed`恢复语义。

原始 ISO、fio JSON、QEMU 日志和失败现场位于：

```text
/home/zn/asterinas-build-env/rnvpce-metadata-wal-20261203/
```
