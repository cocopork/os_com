# EXT4 开发基线与回归重点

本页归纳早期 001–004、007–009 中的 EXT4 工作和 011 对照实验。原始设计见提交 `f60654faa`。当前行为以 [EXT4 源码](../../kernel/src/fs/fs_impls/ext4/)为准。

## 缓存与写回

PageCache 以文件逻辑页定位内容，脏页索引用来选择待写回范围。内存 extent status tree 缓存逻辑块的映射状态。修改映射、截断及回收时需要同步处理失效。常见插入、删除和拆分应只访问相关路径，整树展开重建需单独计量。

延迟分配在前台为尚未映射的范围预留容量。后台按范围分配实际块并提交写回。覆盖已有块时应避免重复预留和无条件查询分配目标。短写、截断、分配失败或部分提交后要分别结算已使用、仍待分配及可取消的预留。

缓存容量、脏页和在飞页分别记账。容量不足时释放写回所需的锁再等候。完成时检查写回期间是否重新变脏，出错保留重试状态。清洁页可以继续提供热读。仅在回收确实释放空间后通知容量等待者。

## 分配和持久化

组级锁保护块组的位图和内存空闲空间索引。预留计数避免过量承诺。释放流程必须先阻止旧块过早复用，再更新可分配状态。组内索引、组描述符与全局剩余容量要能在错误路径上重新对齐。

2026-10-17 的 003 验证记录了 593 项内核测试、12 个 fio 样本、重新挂载校验和 15 次 e2fsck 检查。组锁改造没有建立稳定的吞吐收益。测试数量不能用作单一分配器的覆盖率。

journal 和 nojournal 需要分别检验数据完成、元数据提交与设备持久化。011 对照只用于分析元数据写入形态，[原脚本与数据](../os_com_implementation/os_com_refactor_plan/011-nojournal-vs-journal-writeback/archive/)保留供追溯。统计 fsync 往返时区分文件数据、日志提交和设备 flush，合并前核实同步边界。

## 原生 EXT4 设计记录

以下记录来自早期 EXT4 实现。外部电源保护模式的假设仅适用于该版本。

### VFS 接入与 EXT4 盘面对象

挂载阶段，系统读取 superblock、特性位、块大小和块组描述符，并建立块设备与 journal 的运行时对象。随后 `Ext4FileSystem`、`Ext4Inode` 与文件操作实现将 Asterinas VFS 的路径解析、创建、查找、读写、重命名、截断、同步和统计请求映射为 EXT4 的 inode、目录项、位图与 Extent 更新。

盘面层覆盖 superblock、block group、inode、目录项、块与 inode 位图、Extent、journal 等对象。所有会修改 inode、位图、目录项或 ExtentTree 的操作都要进入 journal 事务。数据页的传输则按 Buffered I/O、mmap 或 O_DIRECT 路径执行。这样既保留标准 EXT4 格式可被 Linux 工具识别的能力，也将内核 VFS 语义和块设备持久化连接起来。

### ExtentManager 与空间管理

三条文件访问路径最终都通过 ExtentManager 取得逻辑块到物理块的映射。它负责查找、插入、删除、分裂和合并 Extent，并协调块分配、缓存更新与 journal 元数据修改。对空洞写入或预分配，系统先分配 unwritten Extent。数据 BIO 成功完成后，再在对应事务中将其转换为 written，避免崩溃后把其他文件释放块中的旧内容暴露给应用。

ExtentTree 记录逻辑块到物理块的映射。EsCache 只缓存已经证实的区间状态。`AllWritten` 表示区间被 written Extent 完整覆盖，`AllMapped` 表示存在完整映射但可能含 unwritten 区间，`Unknown` 则要求重新遍历 ExtentTree。NodeCache 缓存热点外部节点，减少树遍历的块读，但不作为映射真值。该划分保证缓存失效最多退化为慢路径，而不会把不确定映射当成正确结果。

![ExtentManager、缓存与块设备交互](../image/extent-manager-design.png)

### Buffered I/O、mmap 与 PageCache

普通 `read`/`write` 走 VFS、PageCache、ExtentManager 与 BIO。Buffered read 对空洞和 unwritten Extent 返回零。Buffered write 对已有稳定映射可直接更新缓存页并标记为 dirty。若写入引起文件扩展、空洞填充或块分配，系统先在事务内完成 Extent 与 inode 元数据更新，再将数据写入 PageCache。连续写回区间可合并为批量 BIO，减少逐页映射查询和设备提交开销。

mmap 通过 VMO 与同一套 PageCache 基础设施共享页面，因此 mmap 写、普通写、读取和 `fsync` 需看到一致的文件内容。`fsync`/`fdatasync` 推进与本次文件变化有关的 journal 事务。创建 inode、目录项、写入、truncate 或 Extent 变化均需要等待对应事务。纯属性变化由 `fsync` 覆盖而不强制 `fdatasync` 等待。同步完成后只清除脏状态，按一致性边界失效必要页面，而不是清空整个文件缓存，避免高频同步负载反复从设备读取仍有效的 clean 页。

### O_DIRECT 与缓存一致性协议

O_DIRECT 根据 Extent 映射直接构造 IoBatch/BIO，不传输 PageCache 中的数据，但“绕过缓存”不意味着可以忽略缓存状态。所有 O_DIRECT 请求先校验文件偏移和长度的文件系统块对齐，不满足时返回 `EINVAL`。随后在 inode 写锁保护的顺序下完成缓存协调、映射更新和数据 I/O。

对于 direct read，若重叠范围仍有脏页，先执行 `flush_range` 将脏页写回，再从块设备读取，避免 direct read 得到落后于缓存的新数据。对于 direct write，先写回重叠脏页，再通过 `invalidate_range` 逐页排空并失效重叠缓存页，防止后续 Buffered read 继续读取旧副本。空洞 direct write 先分配 unwritten Extent，连续物理区间合并为 IoBatch，待全部数据 BIO 成功后才将相应区间转为 written 并记录 inode after-image。事务提交前的 barrier 由此形成 O_DIRECT 下的 ordered-data 约束。

### JBD2 事务、提交与检查点

每个元数据操作经 `Ext4::begin_op(credits)` 申请 credits 并取得 `OpHandle`，再纳入当前 `Transaction`。credits 是本次操作可能修改的元数据块数的保守预留。预留不足、日志空间不可恢复或设备 I/O 失败时，文件系统会中止 journal 并拒绝后续写操作，而非带着静默丢失元数据的状态继续运行。文件创建、Extent 分配、位图修改和 inode 更新等跨块变更因此拥有共同事务边界。

JBD2 事务经历 Running、Commit、Checkpoint 与 Recovery 四个阶段。Running 阶段由 Handle 在 credits 范围内捕获元数据 after-image，并登记 ordered 数据写回。Commit 阶段由 group commit 汇集运行事务，依次写入 descriptor、metadata payload、revoke 记录和带校验和的 commit block。Checkpoint 阶段以 lazy checkpoint 的方式按事务顺序将已提交元数据写回 home blocks，淘汰已不再需要的 after-image 并释放日志空间。

![EXT4 与 JBD2 事务提交流程](../image/jbd2-commit-flow.png)

| 日志记录 | 作用 | 恢复语义 |
| --- | --- | --- |
| Descriptor | 记录 transaction 序号与一个或多个目标 home block tag | 指定后续 payload 的归属，不代表事务提交 |
| Metadata payload | 保存 inode、位图、块组描述符、目录项或 Extent 节点的 after-image | 仅在同事务存在有效 commit block 时进入重放候选 |
| Revoke | 标识被释放或复用的元数据块及其事务序号 | `PASS_REVOKE` 收集后，抑制较旧事务对该块的重放 |
| Commit block | 记录 transaction 序号、提交时间和校验和 | 校验通过才建立提交边界，不完整事务被忽略 |
| Journal superblock | 保存环形日志起点、序号和特性信息 | 定位扫描窗口，checkpoint 推进后更新可回收起点 |

### 挂载恢复、并发与外部电源保护

系统采用 JBD2 ordered 模式。关联数据先完成写回，再写入日志记录。只有 commit block 经 barrier 持久化后，事务才获得可恢复资格。挂载恢复严格执行 `PASS_SCAN`、`PASS_REVOKE` 和 `PASS_REPLAY`。先识别完整提交事务，再收集 revoke 集合，最后只重放未被 revoke 覆盖的 after-image。日志校验和不匹配、journal 结构无效、空间预留错误或设备 I/O 失败时，系统进入 abort/只读降级路径，不继续接受可能破坏盘面的新写操作。

![EXT4 与 JBD2 挂载恢复流程](../image/jbd2-recovery-flow.png)

运行时锁分别保护 inode 状态、目录命名空间、ExtentTree、block group 和 journal state。多 inode 操作按 inode 号固定顺序加锁，Journal state 作为叶锁最后获取。EsCache 和 NodeCache 的临界区不跨设备 I/O 或日志调用。这样避免 rename、link 等跨 inode 操作形成 ABBA 死锁，也避免提交与前台 I/O 相互等待。

外部电源保护模式面向可靠 UPS 或备用电源场景。运行期间优先完成文件数据写回，日志和部分元数据保留在内存。收到掉电通知后关闭操作入口、停止提交线程、回滚不完整事务，并在备用电源窗口内统一写回可信的数据和元数据。该模式默认关闭，只有掉电通知可靠送达、备用供电足以完成回滚和写回时才能启用。

![外部电源保护模式的内存事务与数据路径](../image/power-protected-memory-mode.png)
