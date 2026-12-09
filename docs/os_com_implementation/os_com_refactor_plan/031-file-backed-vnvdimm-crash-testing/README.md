# 031：文件后端vNVDIMM崩溃测试

日期：2026-12-06。状态：**设计完成，待实现。**

## 1. 定位

本方案为rNVPC/rTIO提供跨QEMU重启的崩溃测试环境。QEMU将一个宿主文件映射为vNVDIMM；星绽在
指定协议阶段通过`pvpanic`通知QEMU暂停全部vCPU；宿主测试程序终止QEMU并使用同一个vNVDIMM文件
重新启动星绽，随后执行rNVPC恢复和文件系统校验。

文件后端只服务崩溃正确性测试。日常功能测试、延迟分解和性能实验继续使用现有
`DramNvBackend`，不得把文件后端测量结果写入正式性能数据。

## 2. 故障模型

本测试覆盖星绽软件崩溃：

- 星绽的全部vCPU在故障点停止；
- QEMU与宿主机在vCPU暂停后仍可保存测试现场；
- vNVDIMM宿主文件及已经完成的SSD BIO保留；
- DRAM中的索引、锁、队列、在途请求状态和CPU寄存器状态丢失；
- 恢复实例只能使用vNVDIMM、SSD和确定的测试操作记录重建文件系统状态。

本测试不覆盖宿主机掉电、宿主页缓存丢失、真实NVDIMM介质故障或SSD不满足测试所声明的完成语义。
测试不得使用QEMU VM snapshot恢复CPU或DRAM状态。

## 3. 双后端运行策略

```text
默认性能路径
    DramNvBackend
    → Rnvpc::format()
    → 现有fio/filebench性能实验

崩溃测试路径
    PmemNvBackend(file-backed vNVDIMM)
    → 首次运行Rnvpc::format()
    → 故障注入并停止星绽
    → 新QEMU实例Rnvpc::recover()
```

新增启动参数：

```text
rnvpc_backend=dram|pmem
rnvpc_start=format|recover
rnvpc_pmem_base=<guest physical address>
rnvpc_pmem_size=<bytes>
rnvpc_crash_point=<name|off>
rnvpc_crash_hit=<positive integer>
```

默认值保持`rnvpc_backend=dram`。性能测试脚本不得设置`pmem`。崩溃测试必须显式指定`pmem`以及
`format`或`recover`；恢复失败时禁止自动格式化vNVDIMM文件。

## 4. QEMU配置

崩溃测试为每个测试用例创建独立vNVDIMM镜像：

```bash
truncate -s 2G "$case_dir/rnvpc-nvdimm.img"
```

QEMU参数：

```text
-machine q35,nvdimm=on
-m 8G,slots=1,maxmem=10G
-object memory-backend-file,id=rnvpc_mem,size=2G,
        mem-path=<case>/rnvpc-nvdimm.img,share=on,discard-data=off
-device nvdimm,id=rnvpc_nvdimm,memdev=rnvpc_mem,addr=<fixed GPA>
-device pvpanic,ioport=0x505
-action panic=pause
-qmp unix:<case>/qmp.sock,server=on,wait=off
```

SSD测试设备继续使用现有真实分区或显式指定的块设备镜像。测试脚本必须记录QEMU完整参数、SSD目标、
vNVDIMM镜像校验值和星绽内核commit。不同测试用例不得共享可写的vNVDIMM镜像。

## 5. `PmemNvBackend`

在`kernel/src/fs/rnvpc/pmem.rs`新增`PmemNvBackend`并实现`NvMemoryBackend`。该backend从启动参数指定的
固定guest物理地址范围构造数据区和控制区访问，不调用普通frame allocator，也不拥有或释放该物理范围。
OSTD启动内存图必须将这段范围标为保留内存，防止普通页面分配器使用。

`PmemNvBackend`必须实现：

- page和control区域的范围校验及读写；
- 对齐的64位control字段读写；
- `persist`、`persist_control`和`fence`；
- 从vNVDIMM数据页构造块设备DMA可访问段；
- 镜像头、容量和布局版本校验。

`Rnvpc::format()`和`Rnvpc::recover()`继续使用同一个`NvMemoryBackend`接口。`rnvpc::init()`按
`rnvpc_backend`选择backend，按`rnvpc_start`选择格式化或恢复。不得通过探测失败后自动格式化的方式
处理恢复错误。

## 6. 精确故障注入

以源码中的命名故障点作为主要测试方式。每个故障点维护命中计数；仅当名称与`rnvpc_crash_point`相同且
计数等于`rnvpc_crash_hit`时触发。

首批故障点：

```text
metadata_wal_prepared
metadata_wal_target_fragment_written
metadata_wal_target_persisted
metadata_wal_committed
nvpage_persisted
redirect_published
inode_published
migration_claimed
data_bio_submitted
data_bio_completed
ssd_mapping_installed
latest_copy_switched
nvpage_unlinked
```

触发函数向`pvpanic` ISA端口`0x505`写入bit 0，然后只执行`halt`循环。该路径不执行析构、sync、卸载、
锁释放或常规panic恢复。QEMU配置`panic=pause`，收到事件后暂停全部vCPU并向QMP发送
`GUEST_PANICKED`。

随机时间暂停只作为补充压力测试。它不能替代命名故障点，因为无法确定被覆盖的持久化协议阶段。

## 7. 宿主测试控制器

新增`docs/experiments/crash-consistency/file-backed-vnvdimm/scripts/run-case.py`，每个用例执行：

1. 创建空vNVDIMM镜像和测试结果目录；
2. 以`rnvpc_start=format`启动QEMU并执行确定性负载；
3. 监听QMP的`GUEST_PANICKED`事件，并查询运行状态为`paused`；
4. 对QEMU进程发送`SIGSTOP`，随后发送`SIGKILL`，不使用QMP `quit`；
5. 复制vNVDIMM镜像、QEMU日志、测试操作记录和SSD状态说明；
6. 使用同一个vNVDIMM镜像和`rnvpc_start=recover`启动新QEMU实例；
7. 运行恢复校验，正常关机；
8. 再执行一次恢复，验证恢复过程幂等。

QMP事件是故障已暂停的唯一成功判据。超时、QEMU提前退出或未命中故障点均判定为测试失败。

## 8. 工作负载与通过条件

首轮矩阵采用：

- 4 KiB append：覆盖NVPage、redirect、inode size和延迟SSD分配；
- 4 KiB overwrite：覆盖前台覆盖与在途迁移交织；
- 128 KiB append：覆盖跨redirect entry合并迁移；
- 单线程运行全部命名故障点；
- 16线程只运行迁移、覆盖写和旧completion隔离相关故障点。

每次写入使用由`test_id`、`operation_id`和逻辑偏移生成的确定性数据模式。用户程序在独立宿主日志中记录
已经成功返回的同步写序号。

恢复实例必须满足：

1. `Rnvpc::recover()`和EXT4挂载成功；
2. 所有已返回同步写都能读到完整数据；
3. 未返回写可以保留或丢失，但不能产生混合映射或损坏文件系统结构；
4. 不存在悬空redirect、重复NVPage分配或错误的SSD block重用；
5. 旧迁移completion不能覆盖较新的NVM副本或回收其NVPage；
6. 恢复后可以继续append、overwrite和rTIO迁移；
7. 第二次恢复不改变可见数据和资源状态；
8. 最终sync和卸载成功，原生EXT4检查通过。

## 9. 实施任务

### Task 1：固定vNVDIMM物理范围

**修改：**`tools/qemu_args.sh`、OSTD x86内存图解析和相应ktest。

- [ ] 增加只由崩溃测试环境变量启用的QEMU vNVDIMM、pvpanic和QMP参数；默认参数不变。
- [ ] 将固定GPA范围保留给rNVPC，验证普通frame allocator不会返回该范围。
- [ ] 添加启动检查：guest参数与QEMU提供的范围、大小和页对齐必须一致。

### Task 2：实现`PmemNvBackend`

**创建：**`kernel/src/fs/rnvpc/pmem.rs`。
**修改：**`kernel/src/fs/rnvpc/mod.rs`、`config.rs`、`backend.rs`。

- [ ] 先为范围检查、control读写、跨重启内容保留和DMA段构造编写失败测试。
- [ ] 实现`PmemNvBackend`和后端选择参数。
- [ ] 验证`DramNvBackend`仍为默认值，现有性能启动参数和镜像构建结果不变。

### Task 3：接入显式format/recover

**修改：**`kernel/src/fs/rnvpc/mod.rs`、`recover.rs`及持久化测试。

- [ ] 添加`format`后使用同一backend执行`recover`的测试。
- [ ] 添加无效镜像、布局版本错误和容量不匹配时恢复失败且不改写镜像的测试。
- [ ] 实现显式`rnvpc_start`分派；禁止恢复失败后自动格式化。

### Task 4：接入pvpanic故障点

**创建：**`kernel/src/fs/rnvpc/crash_injection.rs`。
**修改：**metadata WAL、前台发布和rTIO迁移路径。

- [ ] 测试故障点名称、命中次数和未配置时零开销分支。
- [ ] 实现x86 ISA pvpanic通知和永久停止路径。
- [ ] 在第6节列出的协议边界插入故障点，不改变各操作原有持久化顺序。

### Task 5：实现宿主控制器与首轮矩阵

**创建：**`docs/experiments/crash-consistency/file-backed-vnvdimm/`下的协议、脚本和报告模板。

- [ ] 编写QMP暂停事件、超时和QEMU异常退出的脚本测试。
- [ ] 实现format、注入、现场保存、recover、二次recover和最终检查流程。
- [ ] 运行4 KiB append的metadata WAL与前台发布故障点。
- [ ] 运行overwrite和128 KiB append的rTIO故障点。
- [ ] 报告每个故障点的命中次数、恢复结果、数据检查、资源检查和二次恢复结果。

## 10. 验收边界

- 默认构建和性能脚本不创建vNVDIMM文件，不加载`PmemNvBackend`，也不启用故障点。
- 文件后端测试结果只能用于崩溃一致性验证，不用于比较吞吐、延迟或CPU开销。
- 测试报告必须明确故障模型是“guest停止、host存活”。
- 在`PmemNvBackend`完成前，现有`DramNvImage::simulate_crash()`测试继续作为协议级故障测试，不能标记为
  真实QEMU重启恢复实验。
