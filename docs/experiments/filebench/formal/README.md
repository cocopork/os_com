# Filebench 正式测试规范

本文件定义后续 Filebench 正式实验的统一配置。带日期的三级目录保存一次具体
实验的代码版本、镜像哈希、原始数据和结果；除非实验明确声明变量，否则不得偏离
本规范。

## 对比对象

| 对象 | 文件系统与持久性机制 | 数据缓存配置 |
| --- | --- | --- |
| Asterinas EXT4 | EXT4 journal、buffered writeback | 128 MiB DRAM PageCache |
| AchillesFS | EXT4 nojournal、rNVPCe Soft Update、rTIO | 64 MiB DRAM PageCache + 512 MiB NVPage 数据池 |
| Linux NVLog | Linux EXT4 + NVLog；使用 NVLog 同步持久化路径 | 64 MiB DRAM 文件缓存 + 512 MiB NVLog 数据区 |

AchillesFS 的NVM池总量为1 GiB，其中512 MiB保留给元数据，512 MiB作为NVPage
数据区。NVLog使用1 GiB NVDIMM设备，并通过`nvpc_sz=131072`将数据区限制为
512 MiB。NVLog实验必须记录限制
DRAM文件缓存的方法和实际 `memory.current`/`memory.stat`，并确认测试期间NVLog
已使用NVM数据区。若某次实验没有包含NVLog，应在该实验README中明确列出实际
对比对象。

## 设备与虚拟机

| 项目 | NVMe | SATA |
| --- | ---: | ---: |
| 目标分区 | `/dev/nvme1n1p2` | `/dev/sda4` |
| virtqueue | 8 | 1 |
| QEMU IOThread | 8 | 1 |
| Achilles rTIO worker | 8 | 1 |
| IOThread宿主CPU | 56--63 | 63 |

- 虚拟机使用64 vCPU、8 GiB内存。
- QEMU后端使用`cache=none,aio=threads`。
- virtqueue `i`映射到IOThread `i`；Achilles worker `i`使用提交队列`i`。
- 通用Achilles镜像不写死`rtio_workers`，由代码按
  `min(8, submission_queue_count)`选择8或1。
- 每轮必须保存QMP队列映射、IOThread亲和性和guest内核命令行。

## 文件集

由于当前Asterinas和Linux测试镜像中的Filebench都未安装`cvar-gamma`模块，三套
系统统一使用固定文件大小，不使用Gamma分布。每个workload的数据集为1.25 GiB，
是NVM总容量的1.25倍、NVM数据区的2.5倍，因而会触发后台迁移。采用较大的固定
文件降低inode/extent数量，避免测试首先耗尽尚不能迁移的NVM元数据。

| workload | 文件数 | 固定文件大小 | 数据集 |
| --- | ---: | ---: | ---: |
| `fileserver` | 1,280 | 1 MiB | 1.25 GiB |
| `varmail` | 2,560 | 512 KiB | 1.25 GiB |
| `webserver-10r1w` | 2,560 | 512 KiB | 1.25 GiB |
| `webserver-1r1w` | 2,560 | 512 KiB | 1.25 GiB |

Filebench在计时前创建并预分配文件集。文件准备时间不计入吞吐量。
本配置用于比较缓存和迁移性能，不代表大规模小文件容量测试。Achilles完成027
inode/extent元数据权威导出与NVM slot回收后，应另建大规模小文件正式矩阵。

Achilles镜像必须使用以下容量参数构建；runner不能在启动时覆盖ISO中的内核命令行：

```text
rnvpc_size=1G rnvpc_meta_reserve=512M rnvpc_data_limit=512M
```

## Workload

所有用例使用Filebench 1.5-alpha3、一个process、16个thread，每个thread的
`memsize=10m`。读取I/O参数为1 MiB，写入I/O参数为16 KiB。

| workload | 每线程每轮操作 |
| --- | --- |
| `fileserver` | 打开、整文件读取、两次随机追加、关闭、`stat` |
| `varmail` | 打开、整文件读取、整文件重写、`fsync`、关闭、`stat` |
| `webserver-10r1w` | 打开、十次整文件读取、一次随机追加、关闭 |
| `webserver-1r1w` | 打开、一次整文件读取、一次随机追加、关闭 |

表中的读写比是flowop次数比，不是字节比。

## 执行与汇总

- 每个测试点运行60秒，独立重复3次。
- 每个测试点重新格式化目标分区；EXT4启用journal，Achilles关闭journal。
- 测试结束后依次执行guest `sync`、卸载和宿主只读`e2fsck -fn`。
- 任一步失败，该轮不得进入正式汇总。
- 保存每轮`ops/s`、`MB/s`和平均延迟；正式表和图使用3轮中位数。
- 正式实验目录必须包含README、复现脚本、机器可读原始结果、汇总表和最终总图。
- 不得把旧配置结果与本规范下的新结果画在同一组柱线中；历史结果应明确标记。

当前实现基线位于
[`filebench-paper-20261118/`](filebench-paper-20261118/)。该目录中的旧结果使用
4个NVMe队列，后续重测使用本规范的8队列配置。
