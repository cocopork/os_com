# rNVPCe inode slot 发布细分实验（2026-12-03）

## 目的

继续分解`NativeMetadataBlockIndex`更新后32线程下仍需51.70 µs/write的原生inode-slot发布，
区分block-entry定位、块级共享准入、slot读取、CoW持久发布、索引安装、generation推进和guard
释放的开销，并观察延迟分布。

## 配置

- 设备：`/dev/nvme1n1p2`，每轮重新格式化为nojournal EXT4；
- 负载：4 KiB buffered `psync`顺序append，每线程独立文件，每线程128次写；
- 并发：1和32线程，各3轮；
- rNVPCe：128 MiB NVM区域、64 MiB metadata reserve、64 MiB data limit、fast persist；
- VM：64 vCPU、8 GiB、8个NVMe virtqueue；
- 诊断ISO SHA-256：`1288801e6b4481a97a21671e1f3491efd978c4b184277b67c3e09b596770f2cf`；
- 每个阶段使用48桶的幂次直方图，p50/p95/p99为所在桶的上界，不是插值结果。

六轮fio和`e2fsck -fn`均成功。生产源码在构建诊断镜像后恢复
`pipeline_profile::ENABLED = false`。

## 插桩影响

新增11组细粒度计时后，32线程外层inode-slot发布由上一轮轻插桩镜像的51.70 µs膨胀到
137.10 µs。因此本实验不能用绝对总时间或fio带宽评价生产性能，只能用叶子阶段、相同镜像内
的相对大小和延迟分布定位瓶颈。

插桩开销可以直接从嵌套阶段差值观察到：

| 嵌套范围（32线程） | 外层均值 | 叶子阶段之和 | 未覆盖时间 |
|---|---:|---:|---:|
| slot load | 23.55 µs | 11.61 µs | 11.94 µs |
| slot persist | 34.27 µs | 19.23 µs | 15.04 µs |
| native slot函数总计 | 131.03 µs | 98.42 µs | 32.61 µs |

slot load恰好新增3次直方图记录，slot persist新增4次，总函数包含约10次阶段记录。三组差值
分别约为每个记录3.3–4.0 µs，说明此前“外层减子阶段”得到的未解释时间主要是计时、分CPU原子
统计和直方图更新本身，而不是隐藏的文件系统操作。

## 32线程叶子阶段分布

单位为µs/4 KiB write，三轮共12,288次写。

| 阶段 | 均值 | p50上界 | p95上界 | p99上界 |
|---|---:|---:|---:|---:|
| block/slot key与block-entry定位 | 2.97 | 4.10 | 16.38 | 16.38 |
| residency检查 | 2.90 | 2.05 | 16.38 | 16.38 |
| **取得块级共享准入** | **17.41** | **4.10** | **131.07** | **524.29** |
| 取得slot范围锁 | 3.38 | 4.10 | 16.38 | 16.38 |
| 读取residency record | 3.59 | 4.10 | 16.38 | 16.38 |
| 查询slot索引 | 3.02 | 4.10 | 16.38 | 16.38 |
| 读取并复制旧slot record | 5.00 | 4.10 | 16.38 | 32.77 |
| 修改原生inode字节 | 3.23 | 4.10 | 16.38 | 16.38 |
| 构造新slot record | 4.09 | 4.10 | 16.38 | 16.38 |
| **CoW持久替换slot record** | **9.04** | **8.19** | **32.77** | **32.77** |
| 安装DRAM slot索引 | 3.10 | 4.10 | 16.38 | 16.38 |
| 推进block generation | 3.00 | 2.05 | 16.38 | 16.38 |
| 回收旧slot record | 3.77 | 4.10 | 16.38 | 16.38 |
| 释放slot范围锁 | 3.34 | 4.10 | 16.38 | 16.38 |
| 释放块级共享准入 | 3.59 | 4.10 | 16.38 | 32.77 |

## 瓶颈判断

### 1. 块级共享准入是首要并发瓶颈

共享准入均值17.41 µs，明显高于约3 µs的32线程叶子探针底噪；p50只有4.10 µs，但p95和
p99分别进入131.07和524.29 µs桶，说明平均值由少量长等待拉高。准入实现每次读取都要修改
同一个`NativeMetadataAdmissionState.readers`，因此即使多个前台操作最终都持有“共享”准入，
进入和退出仍会竞争该原生块的一把state mutex；等待中的后台独占者还会阻止后来读者进入。

磁盘布局进一步支持这一解释：32个文件使用inode 13–44，inode大小为256 B，一个4 KiB
inode-table块容纳16个inode，因此这些前台线程按4/16/12分布在三个inode-table块上。最热的
一个块仍有16个线程反复竞争同一个准入状态。该轮同时发生8个rTIO flush round和56次原生
metadata residency移除，说明前台共享准入确实与后台块冻结交织，而不是纯前台空载测试。

### 2. CoW持久替换slot record是第二大确定开销

`replace_latest_metadata()`平均9.04 µs，p95/p99均落入32.77 µs桶。该路径会验证当前持久对象
身份、重新读取旧记录，然后分配并提交新的metadata frame，最后生成新的持久引用。它是
slot-persist内部最大的实际叶子操作，也是下一步最值得继续分解的持久化路径。

### 3. 旧slot record读取是第三位，但不是主瓶颈

旧slot读取、身份校验和字节复制平均5.00 µs，p99为32.77 µs。其余slot索引、generation、
范围锁和guard释放都接近共同的32线程探针底噪，没有证据表明BTree索引、slot范围锁或guard
析构是当前主要瓶颈。特别是此前怀疑的slot/shared guard释放分别只有3.34/3.59 µs，假设未获
数据支持。

## 结论

inode-slot发布剩余开销不是一个未发现的大段复制操作，而是两类成本：

1. **共享inode-table块的准入状态仍形成串行入口，并在后台freeze时产生长尾；**
2. **每次4 KiB append都对slot持久记录执行一次CoW替换。**

若继续优化，应优先降低前台共享准入的集中计数竞争并区分“state mutex竞争”和“后台writer
阻塞”；随后再细分`replace_latest_metadata()`中的旧记录验证、metadata frame分配、内容持久化
和对象表发布。当前数据不支持优先改BTree slot索引、slot范围锁或guard释放。

原始QEMU日志、fio JSON、文件系统检查和匹配ELF位于：

```text
/home/zn/asterinas-build-env/rnvpce-native-slot-profile-20261203/
```

聚合数据见[`summary.csv`](summary.csv)，单轮数据见[`per-run.csv`](per-run.csv)。
