# fio full e2e 正式复测（2026-11-26）

本目录按 [`protocol.md`](protocol.md) 的新规范测试 Asterinas EXT4 writeback、
Linux EXT4、AchillesFS rNVPCe-SU 和 Linux NVLog。正式矩阵包含 bs sweep 与
修订后的 thread sweep。后续新增独立的fsync interval sweep；其规范见
[`protocol.md`的2.5节](protocol.md#25-fsync-间隔扫描)。

## 固定配置

- NVMe：8 virtqueue、8 IOThread、Achilles 8 rTIO worker；
- SATA：1 virtqueue、1 IOThread、Achilles 1 rTIO worker；
- VM：64 vCPU、8 GiB；QEMU后端`cache=none,aio=threads`；
- 写入：Asterinas EXT4 writeback `fsync=0`；Linux EXT4、AchillesFS和NVLog
  `fsync=1`；
- 每个坐标独立重复3次；每点重新格式化，结束后执行sync、卸载和`e2fsck -fn`；
- `plots/`保留bs/thread两张主对比总图和两张加入Strata的临时总图。
- 曲线绘制三轮平均值，不显示单轮重复值的`x`散点。

## fsync interval sweep（待执行）

该扫描固定4 KiB、8 jobs，测试`fsync=1/4/16/64`下的append和overwrite性能。
对比对象为Linux EXT4、Strata、NVLog和Achilles，覆盖NVMe与SATA，每点重复3轮，
共192轮。每个job独占1 GiB文件；append从空文件开始，overwrite先预建低碎片文件。

本实验只包含写负载。Strata不再参与mixed read/write矩阵，因为当前迁移后的随机读路径
会返回`pread EIO`。同时，Strata现有shim把`fsync()`实现为no-op；在正式采集前必须
确认其原生写已经提供对应同步持久化语义，或补充真实的同步接口。未经语义核验的
Strata no-op fsync数据不得放入四系统对比图。

首次快速采集使用`BEST_EFFORT=1`。单点失败时，runner将证据移到
`raw/<system>/failed/`并追加`failures.tsv`，随后继续测试；失败点不进入CSV和绘图。
正式完整性结论仍以补齐失败点后的矩阵为准。

修复后Asterinas镜像冻结于：

```text
/home/zn/asterinas-build-env/full-e2e-formal-20261127/source
```

```text
32d87d9f9bb01e90ca8e57c26ff5580eb72633fba6de6c69c58ef1d8aa670463  selected.iso
e458f983d1565ab08710ee3030c0d3d50fcd379f4157faaf2b78cd7d6c8dcef8  ext2.img
7bc88244039f0409bad103316881407768cdc6faf44837963f27a8cc68ea10d8  exfat.img
```

逐点原始结果位于`raw/asterinas/`、`raw/linux-ext4-sync/`和`raw/nvlog/`。
`scripts/`保存运行与结果整合脚本。

## Linux EXT4同步写

Linux EXT4完成NVMe和SATA上的bs/thread sweep，共324次运行、108个坐标，全部
通过。append和overwrite对每个fio block执行`fsync()`，cold-randread不执行
`fsync()`。逐点结果位于`raw/linux-ext4-sync/`，规范化数据为
`linux-ext4-sync-results.csv`。

图例使用`EXT4`表示Linux EXT4同步写，使用虚线`EXT4-writeback`表示Asterinas
EXT4异步writeback。`Achilles`和`NVLog`均为同步写配置。

## NVLog数据复用

NVLog block-size sweep复用自`full-e2e-20261123`，写负载为`fsync=1`。本次另外
核验并归档了完整的同步写thread sweep：append和overwrite、
NVMe和SATA、9个线程数、3次重复，共108次运行；每次`fio_fsync_blocks=1`，且均观测
到NVLog页面被使用。该组采用每job固定1 GiB，与本目录EXT4/Achilles的thread sweep
工作量一致。原始结果位于`raw/nvlog-sync-thread/`，规范化数据为
`nvlog-thread-results.csv`。

2026-12-04的Achilles复测已补齐旧结果中缺失的32 jobs append轮次。当前仅
`e2e-nvme-rnvpce-append-write-threads-reconfigured-28-r3`缺失；该点连续两次出现
迁移状态错误并导致卸载和e2fsck失败，因此28 jobs append使用其余两轮有效结果计算
均值，未沿用旧代码数据。

## NVLog数据合并后的结果

下表取三轮平均带宽，单位为MiB/s。bs sweep的数据规模和I/O配置一致，可以直接
比较；EXT4使用异步writeback，Achilles和NVLog每个fio block后执行`fsync()`。

| 设备 | 负载 | 块大小 | EXT4-writeback | Achilles | NVLog |
|---|---|---:|---:|---:|---:|
| NVMe | append | 4 KiB | 831.0 | 273.5 | 10.2 |
| NVMe | append | 128 KiB | 1196.7 | 2076.6 | 102.6 |
| NVMe | overwrite | 4 KiB | 265.2 | 267.1 | 26.1 |
| NVMe | overwrite | 128 KiB | 1246.7 | 2436.5 | 256.9 |
| SATA | append | 4 KiB | 321.6 | 262.5 | 8.4 |
| SATA | append | 128 KiB | 367.0 | 419.3 | 70.9 |
| SATA | overwrite | 4 KiB | 201.2 | 226.5 | 15.7 |
| SATA | overwrite | 128 KiB | 363.2 | 407.2 | 111.6 |

Achilles同步写在NVMe bs sweep中的几何平均带宽，append为NVLog的19.95倍，
overwrite为8.28倍；相对EXT4异步writeback分别为1.08倍和1.48倍。SATA上对应值
为NVLog的9.69倍和5.53倍，相对EXT4为1.15倍和1.16倍。Achilles的主要弱点仍是
4 KiB append：NVMe达到EXT4的32.9%，SATA达到81.6%。

## Achilles跨redirect entry extent合并后复测（2026-12-04）

本轮仅重测Achilles，EXT4、EXT4-writeback、NVLog和Strata数据保持不变。测试镜像
SHA-256为：

```text
1694d18fe9f3973d203246d48c81b7a30f9fa80aeeec329d708ef88d3757780d  selected.iso
```

原始证据位于：

```text
/home/zn/asterinas-build-env/full-e2e-achilles-extent-coalesce-20261204/results
```

新Achilles结果共323轮：bs sweep 162/162轮，thread sweep 161/162轮。旧结果备份为
`results-pre-cross-entry-extent-coalesce-20261204.csv`，新Achilles独立数据为
`achilles-results-cross-entry-extent-coalesce-20261204.csv`，逐坐标新旧对比为
`achilles-cross-entry-extent-coalesce-comparison-20261204.csv`。

thread sweep中append是主要受益路径：

| 设备 | jobs | 合并前 | 合并后 | 变化 |
|---|---:|---:|---:|---:|
| NVMe | 1 | 247.09 MiB/s | 282.54 MiB/s | +14.35% |
| NVMe | 4 | 407.54 MiB/s | 735.09 MiB/s | +80.37% |
| NVMe | 16 | 486.85 MiB/s | 1234.96 MiB/s | +153.66% |
| NVMe | 32 | 999.12 MiB/s | 1128.11 MiB/s | +12.91% |
| SATA | 1 | 245.68 MiB/s | 278.96 MiB/s | +13.55% |
| SATA | 4 | 135.06 MiB/s | 332.56 MiB/s | +146.23% |
| SATA | 16 | 152.28 MiB/s | 316.01 MiB/s | +107.52% |
| SATA | 32 | 251.68 MiB/s | 410.46 MiB/s | +63.09% |

九个thread坐标的几何平均变化为：NVMe append +67.68%，SATA append +95.73%；
NVMe overwrite +1.41%，SATA overwrite -4.47%；NVMe/SATA cold-read分别为-2.01%
和-2.33%。这表明跨entry extent安装合并主要消除了append迁移路径中的重复extent
tree更新，没有普遍改变overwrite和read线程曲线。

bs sweep中，NVMe append几何平均提升3.86%，SATA append下降3.54%；NVMe overwrite
和cold-read分别下降23.49%和13.56%，SATA overwrite和cold-read分别变化-0.38%和
-8.88%。这些回退不属于跨entry append合并的直接受益路径，应作为当前代码相对旧正式
镜像的独立性能变化继续调查。

NVMe append 28 jobs第3轮连续两次失败。错误链为
`migration dirty page accounting changed`（`ESTALE`），随后SSD目标被标记为
`ambiguous migration target requires recovery`，fio返回28、卸载失败；e2fsck发现根目录
`data`项引用unused inode 12。该失败轮未进入CSV和绘图。

## Strata NVM满载写入

Strata在NVMe和SATA上完成append、overwrite的bs/thread sweep，共216次运行。
每点使用64MiB shared/root NVM和64MiB kernel/operation-log NVM；append写入约
768MiB，overwrite在预分配后计量192MiB。所有点均发生migration，因此结果覆盖
NVM满载后的持续迁移阶段。migration现在会在整批目标写入后执行一次`fdatasync()`，
成功后才回收源NVM映射，避免把宿主页缓存吸收速度误记为后端设备带宽。原始结果位于
`raw/strata/`，汇总为`strata-results.csv`和`strata-aggregate.csv`。

| 设备 | 负载 | sweep | 坐标 | 三轮平均带宽（MiB/s） |
|---|---|---|---|---:|
| NVMe | append | bs | 4/32/128/1024 KiB | 499.2 / 561.3 / 541.3 / 514.7 |
| NVMe | append | thread | 1/4/16/32 jobs | 486.1 / 419.4 / 418.5 / 423.3 |
| NVMe | overwrite | bs | 4/32/128/1024 KiB | 512.0 / 727.8 / 711.0 / 719.5 |
| NVMe | overwrite | thread | 1/4/16/32 jobs | 515.0 / 497.5 / 471.4 / 480.7 |
| SATA | append | bs | 4/32/128/1024 KiB | 304.1 / 315.7 / 302.2 / 315.6 |
| SATA | append | thread | 1/4/16/32 jobs | 304.3 / 278.5 / 249.3 / 277.5 |
| SATA | overwrite | bs | 4/32/128/1024 KiB | 210.2 / 337.8 / 369.4 / 363.6 |
| SATA | overwrite | thread | 1/4/16/32 jobs | 214.0 / 209.7 / 172.4 / 206.6 |

SATA全部坐标的三轮均值不超过设备约400MiB/s的持续带宽范围。NVMe append的
thread sweep从1到4 jobs下降后稳定在约419--423MiB/s；overwrite稳定在约471--515
MiB/s，说明当前Strata migration路径仍没有从更多前台线程获得明显扩展收益。

由于旧版Strata syscall-intercept shim无法运行当前stock fio，本组使用Strata原生
同步`iotest sw`适配器。它可用于观察Strata自身的块大小和并发趋势，但不能当作与
fio结果完全等价的正式横向比较。
