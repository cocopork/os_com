# 030：可扩展的EXT4 inode放置

日期：2026-12-03。状态：**已实现并完成首轮验证。**

## 1. 问题

当前星绽EXT4从父目录所在block group开始搜索，并在组内取得inode bitmap的最低空闲位。同一目录
连续创建的文件因此得到连续inode。256 B inode使一个4 KiB inode-table block容纳16个inode；多线程
持续更新这些文件时，多个独立inode slot会集中竞争同一个原生元数据块的共享准入状态，并与rTIO的
block级冻结交织。

inode放置是EXT4分配策略。EXT4选择block group、inode-table block和slot，并修改inode bitmap、
group descriptor与inode table；rNVPC只持久化EXT4产生的原生元数据镜像，rTIO只迁移和回收镜像。

## 2. 三级分配策略

每次分配从一个单调轮转的allocation lane得到目标inode-table block，按以下顺序搜索：

1. **组内分散：**在父目录block group内，从目标inode-table block开始环形扫描各table block；每个
   table block只在自身inode范围内寻找空闲slot，避免重新退化为最低位优先。
2. **flex group内分散：**父组无空闲inode后，搜索同一flex group内的其他block group；各组仍执行
   table-block级分散。未启用`flex_bg`时，该层只有父组。
3. **全局回退：**当前flex group耗尽后，环形搜索其他block group，保证空间利用率与`ENOSPC`语义。

allocation lane不永久绑定CPU。这样即使文件由单个控制线程预创建，也能形成分散布局；线程迁移也不会
改变已经选择的磁盘放置。每个block group继续使用自己的inode bitmap锁，不增加全局分配锁。

## 3. 约束

- 保留父目录局部性：有空间时不跨父组；只有父组耗尽才进入flex group和全局回退。
- 不修改数据块分配器；现有per-CPU block-group selector继续只服务数据块。
- 不把inode策略放入rNVPC或rTIO，也不让持久层反向决定EXT4布局。
- 保留目录计数、inode bitmap、GDT、superblock计数和journal/nojournal发布语义。
- 分散布局允许触及更多inode-table block；该成本必须与共享块竞争下降一起测量。

## 4. 验证

- ktest：同一目录的前四次分配落在不同inode-table block；
- ktest：父组耗尽后仍能进入后续block group，释放后计数恢复，`ENOSPC`行为不变；
- NVMe：4 KiB append，1/16/32线程端到端测试；
- 延迟分解：比较inode-slot发布、块级共享准入及其尾延迟；
- 布局：记录inode-table block分布，确认热点是否由原来的三个块得到分散。

首轮结果见
[`rnvpce-inode-placement-20261203`](../../../experiments/fio/temporary/rnvpce-inode-placement-20261203/README.md)。
32文件已由原来的3个inode-table block分散到32个block，共享准入均值从10.40 µs降至
2.87 µs；但32线程端到端均值没有继续提升，新的主要成本转移到了slot image加载和持久记录发布。
