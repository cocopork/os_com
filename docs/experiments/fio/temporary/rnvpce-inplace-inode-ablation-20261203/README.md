# rNVPCe inode slot原地更新消融实验（2026-12-03）

## 目的

验证原生EXT4 inode slot从“分配新NVM对象、发布新引用、回收旧对象”的CoW更新，临时改为
同一NVM对象上的原地更新后，前台append性能和inode slot发布延迟是否改善。本实验只判断
性能潜力；它尚未实现按字段排序、崩溃点注入和恢复解释，因此不是完整的inode SSU协议。

实验前的工作区检查点为`fe99e3ec5`（`feat(ext4): spread inode allocation across table blocks`）。

## 改动与验证

已有slot的更新改为持有精确对象mutation guard，并调用
`update_latest_metadata_with_guard`。slot的NVM对象引用、frame和allocation generation保持不变；
首次发布仍使用原有分配路径。当前原地更新原语仍读取并写入完整4 KiB页，因此本实验只消除了
CoW对象分配、索引替换和旧对象回收，没有消除4 KiB读写放大。

新增定向ktest验证连续两次slot更新后对象引用保持不变且组合内容正确。以下测试通过：

- `native_metadata_repeated_slot_mutation_keeps_same_nvm_object`
- `native_metadata_slot_after_images_preserve_disjoint_shared_block_updates`
- `cargo osdk check --ktests --package aster-kernel`

第二项只验证完整更新后模拟重启可恢复，不证明更新中途任意崩溃均安全。

## 配置

测试设备为`/dev/nvme1n1p2`，nojournal EXT4，rNVPCe池128 MiB（metadata/data各
64 MiB），64 vCPU、8个NVMe virtqueue、4个rTIO worker。负载为4 KiB buffered append、
每线程独立1 MiB文件、`fsync=0`，1/16/32线程各3轮。配置和历史
`rnvpce-inode-placement-20261203`短路径实验一致。

- 无插桩镜像：`a021d37d4d605457798a23b0a060de570afa2ded89ad6a0d61764ab655d3420b`
- 粗粒度插桩镜像：`919f850d3e97f2130170a506bfa9b9460b952e32484cf832e3a4461e52f8cefd`

## 端到端结果

| 线程 | CoW历史带宽 (MiB/s) | 原地更新带宽 (MiB/s) | 变化 | CoW历史均延迟 (us) | 原地更新均延迟 (us) |
|---:|---:|---:|---:|---:|---:|
| 1 | 250.00 | 158.33 | -36.7% | 9.78 | 17.97 |
| 16 | 828.50 | 1028.57 | +24.1% | 35.46 | 13.10 |
| 32 | 785.52 | 1133.33 | +44.3% | 78.27 | 15.37 |

单线程点每轮只写入很小的数据量，带宽分别为125、250和100 MiB/s，量化和启动波动明显，
不能据此断言单线程稳定回退。16和32线程三轮分别为
`1142.86/1142.86/800.00`和`1066.67/1000.00/1333.33` MiB/s；高并发改善方向明确。

## inode slot发布延迟

粗粒度探针统计`nv_commit_inode_slot`，单位为us/4 KiB write：

| 线程 | CoW历史 | 原地更新 | 降低 |
|---:|---:|---:|---:|
| 1 | 15.53 | 4.46 | 71.3% |
| 16 | 59.58 | 7.71 | 87.1% |
| 32 | 119.32 | 8.79 | 92.6% |

这直接证明CoW对象生命周期管理是inode slot发布的主要扩展性成本。原地更新后，32线程的
发布延迟只比1线程增加4.33 us，而CoW版本增加103.79 us。

## 已观察到的独立竞态

无插桩和插桩矩阵的首个32线程第3轮都曾返回`ESTALE: native slot residency disappeared`；
重跑均通过，失败后的`e2fsck -fn`也为clean。该错误发生在首次resident检查与取得block共享
准入之间，后台writeback可在窗口内移除residency。它是现有foreground/writeback协调竞态，
不是原地写导致的介质结构损坏，但正式实现前应单独修复。

## 结论

应继续设计inode原地SSU协议：mapping先发布并允许暂时超过EOF，inode size最后发布。性能消融
已经确认值得实施；下一步不能直接保留当前“整条slot record原地覆盖”，而应把inode字段更新
拆成有恢复含义的持久化阶段，并补充每个阶段的崩溃点测试。

原始镜像、fio JSON、QEMU日志和失败现场位于：

```text
/home/zn/asterinas-build-env/rnvpce-inplace-inode-ablation-20261203/
```
