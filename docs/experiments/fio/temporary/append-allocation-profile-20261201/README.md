# Achilles 4 KiB append SSD分配延迟实验（2026-12-01）

## 目的与口径

测试1、16和32 jobs下，每个4 KiB首次append的SSD元数据分配延迟及其占前台
`write_rnvpce_all_at()`时间的比例，并区分：

- `no_migration`：3 GiB NVPool、2.25 GiB data limit，计量期`rtio=off`，2 GiB数据
  可全部留在NVM；fio结束后的全局`sync`才执行迁移；
- `background_migration`：128 MiB NVPool、64 MiB data limit、`rtio=on`，后台迁移与
  append并行，但没有出现前台容量等待；
- `capacity_pressure`：128 MiB NVPool、4 MiB data limit、`rtio=on`，前台会等待迁移
  回收NVPage。

三组均使用NVMe、64 vCPU、8 virtqueue、8 IOThread、8 rTIO worker；fio采用4 KiB
sequential append、`psync`、buffered I/O、`iodepth=1`、`fsync=1`。每点总写入2 GiB，
每个jobs坐标重复3轮。

“完整分配路径”按以下非重叠阶段求和：allocation goal + SSD allocate + allocation
record publish + allocation record reclaim。`group reserve`、`block allocate`和
`allocation metadata`是SSD allocate内部明细，不重复计入总和。

## 结果

| 条件 | jobs | fio延迟 | 前台路径 | 完整分配 | 分配占比 | 容量等待 | 等待页比例 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 无迁移 | 1 | 16.00 us | 15.24 us | 5.40 us | 35.4% | 0 | 0 |
| 无迁移 | 16 | 103.37 us | 100.88 us | 29.22 us | 29.0% | 0 | 0 |
| 无迁移 | 32 | 178.72 us | 175.07 us | 49.68 us | 28.4% | 0 | 0 |
| 后台迁移、无容量等待 | 1 | 17.47 us | 16.67 us | 6.10 us | 36.6% | 0 | 0 |
| 后台迁移、无容量等待 | 16 | 105.20 us | 102.77 us | 30.39 us | 29.6% | 0 | 0 |
| 后台迁移、无容量等待 | 32 | 184.33 us | 181.07 us | 53.78 us | 29.7% | 0 | 0 |
| 容量压力 | 1 | 22.26 us | 21.51 us | 5.67 us | 26.4% | 6.34 us/page | 0.10% |
| 容量压力 | 16 | 169.47 us | 166.95 us | 31.06 us | 18.6% | 61.92 us/page | 1.87% |
| 容量压力 | 32 | 306.03 us | 302.56 us | 51.57 us | 17.1% | 127.77 us/page | 3.46% |

线程数增加会显著放大分配路径的绝对延迟。无迁移时从1到16/32 jobs，完整分配分别
从5.40 us增至29.22/49.68 us，但其占前台路径的比例从35.4%降至约29%，说明其他
前台阶段也按相近或更快速度恶化。

后台迁移但不产生容量等待时，分配延迟相对无迁移仅增加约13.0%/4.0%/8.2%。容量
真正满载时，allocator自身仍为5.67/31.06/51.57 us，与无迁移组接近；显著增加的是
独立的容量等待：16和32 jobs分别达到61.92和127.77 us/page。因此容量压力下的主要
问题是等待rTIO释放NVPage，不是SSD block allocator执行时间突然变长。

所有27轮中，`nv_foreground_ssd_allocate.count`都恰好等于写入页数，没有出现
`EBUSY`后等待allocation metadata迁移再重试的情况。容量压力组只有约0.10%、1.87%
和3.46%的页进入容量等待，但每次等待平均约6.51 ms、3.32 ms和3.70 ms，因此摊到
全部页面后形成上述6.34/61.92/127.77 us/page开销。

分配内部增长主要来自NVM allocation metadata及allocation record发布/回收，而不是
查找空闲SSD block本身。无迁移组从1到32 jobs：block allocate从3.65增至6.57 us，
allocation metadata从0.39增至10.21 us，record publish从0.50增至13.33 us，record
reclaim从0.22增至7.85 us。

逐轮数据见`per-run.csv`，三轮均值见`summary.csv`。完整QEMU日志位于
`/home/zn/asterinas-build-env/append-allocation-profile-20261201/`。
