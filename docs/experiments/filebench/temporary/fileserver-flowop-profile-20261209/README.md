# Fileserver 扩大计时范围快速诊断

## 目的与方法

本实验用于定位 Achilles 与 NVLog 在 Filebench `fileserver` 中的延迟差距，不作为正式性能结果。
两者使用同一份 Filebench 1.5-alpha3 源码及相同插桩，新增三个口径：

- `inner`：Filebench 原有的 flowop 主体延迟；
- `outer`：从进入 `fo_func` 前到函数返回后的完整 flowop 延迟；
- `gap-before`：上一 flowop 返回后到当前 flowop 开始前的框架、调度及记账间隙。

配置为 NVMe、16 个 Filebench 线程、2 GiB 文件集、256 MiB NVM，单轮运行 20 秒。
短运行只用于比较阶段延迟；停止阶段的长尾会明显影响汇总吞吐量，因此不能替代正式 60 秒多轮结果。

原始日志：

- `asterinas/nvme-rnvpce-fileserver-r1/qemu.log`
- `nvlog/nvme-nvlog-fileserver-r1/qemu.log`

## 结果

| operation | Achilles outer (ms/op) | NVLog outer (ms/op) | Achilles 额外延迟 (ms/op) | 占六项延迟差 |
|---|---:|---:|---:|---:|
| open | 0.042 | 0.017 | 0.025 | 1.4% |
| read whole file | 4.914 | 4.318 | 0.596 | 33.9% |
| first random append | 0.977 | 0.041 | 0.936 | 53.3% |
| second random append | 0.170 | 0.032 | 0.138 | 7.9% |
| close | 0.044 | 0.005 | 0.039 | 2.2% |
| stat | 0.043 | 0.021 | 0.022 | 1.3% |
| **sum per cycle** | **6.190** | **4.434** | **1.756** | **100%** |

`gap-before` 除 NVLog 第一次 append 的 0.001 ms 外均低于 0.001 ms。`outer-inner` 也很小：
扩大计时范围没有发现 Filebench 文件选择、I/O 缓冲准备、operation 间调度或全局统计记账形成主要差距。

## 结论

1. **首个 append 是首要差距。** 它贡献了已解释差距的 53.3%，而紧随其后的第二个 append
   明显更快。两次操作使用相同的 `appendfilerand`，因此差别不是请求类型，而是 Achilles 第一次修改
   该 inode 时建立 NVM 写入状态的冷路径：写计划、NVPage/redirect 发布和 inode slot 更新；第二次 append
   可以复用已经驻留的 inode 元数据和 redirect extent。
2. **整文件读取是第二个差距。** Achilles 每轮比 NVLog 多 0.596 ms，占 33.9%。该轮读取的是
   预先创建于 SSD 的文件；Achilles 即使走 SSD-latest 快路径，仍需逐页确认没有 NVM 最新副本、预留缓存
   并执行 PageCache 预取。下一步若继续优化，应分解 `read_rnvpce_at` 的 SSD-latest 判断、缓存容量预留、
   `prefetch_range` 和实际拷贝，而不是先优化 `stat`。
3. `open`、`close` 和 `stat` 合计只解释 4.9%，不是当前优先级。

本轮短测汇总为 Achilles 12,295 ops/s、NVLog 21,590 ops/s。这个吞吐量只作一致性检查：Achilles
停止时出现最长约 1.06 秒的在途 read，20 秒短窗会放大收尾长尾；阶段平均值比短窗吞吐量更适合本次定位。
