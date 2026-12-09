# 032：rTIO运行时分离验证报告

日期：2026-12-09。

## 1. 实现结果

- `RtioManager<Ext4RtioOps>`显式绑定一个rNVPC pool和`fs_id`，持有worker触发状态、完成队列、
  durability、回收队列、在途计数、失败状态和profile。
- `Ext4`不再直接持有上述rTIO运行时字段，只保存set-once manager句柄。
- `Ext4RtioOps`以`Weak<Ext4>`实现SSD目标准备、mapping安装与提交、数据BIO提交和设备flush；卸载后返回
  `ESHUTDOWN`，不会由worker反向保活文件系统。
- allocation metadata pager仍由EXT4管理，数据回收队列移入通用rTIO目录。
- 生产迁移路径使用manager绑定的pool；通用rTIO目录不引用EXT4类型。
- 候选选择、批次大小、跨entry BIO合并、durability epoch、redirect发布和失败恢复顺序未修改。
- 迁移状态机的编排仍保留在EXT4 migration模块；manager完成运行时状态所有权和通用接口分离，未在本次
  结构重构中重写已经验证的热路径算法。

实现提交：

- `020f91b0e Separate rTIO runtime state from EXT4`
- `fa34a0bec Move reclaim accounting into rTIO core`
- `79a61ef11 Route rTIO migration through EXT4 adapter`

## 2. 静态与内核测试

以下检查通过：

```text
verify-boundary.sh
cargo osdk check --ktests --package aster-kernel
cargo osdk test rnvpce_rtio_manager_binds_pool_and_fs
cargo osdk test rnvpce_rtio_ops_rejects_dropped_ext4
cargo osdk test rnvpce
git diff --check
```

`rnvpce`过滤测试覆盖现有rNVPCe写入、迁移、跨队列完成、flush失败、混合BIO错误、回收及原生元数据
回归。编译仍有仓库既有warning，本次未引入编译错误。

最终审查发现原生EXT4没有创建manager，而sync、clean unmount、forced shutdown和`Drop`曾无条件调用
`rtio_ref()`。最终代码已令这些生命周期路径只在启用rTIO时执行迁移操作。随后用原生EXT4完成1 GiB
append、sync、卸载和e2fsck，得到595.35 MiB/s；同一修复镜像的rNVPCe样本为236.00 MiB/s。

## 3. fio端到端回归

硬件为`/dev/nvme1n1p2`，配置为128 MiB NVM pool、64 MiB metadata reserve、64 MiB data limit、
8个rTIO worker。负载为4 KiB同步append，每job独占1 GiB文件。

为了隔离环境波动，使用相同构建环境分别编译重构前提交`a397db2f6`和当前代码，并各运行同一组样本。

| jobs | 重构前 MiB/s | 重构后 MiB/s | 变化 | 重构后平均延迟 |
|---:|---:|---:|---:|---:|
| 1 | 218.66 | 233.20 | +6.7% | 15.88 us |
| 16 | 1238.12 | 1212.55 | -2.1% | 42.97 us |
| 32 | 1033.69 | 1134.47 | +9.7% | 82.23 us |

当前代码的1-job额外两轮为238.03和232.99 MiB/s。16-job的2.1%差异处于现有实验波动范围，未观察到
结构性吞吐回退；32-job反而高于同环境基线。

当前正式镜像SHA-256：

```text
475ff8a3dc012bb13068af50aa1a44714b543f01f7309549c32d48c6f00f341e  selected.iso
```

原始验证产物保存在：

```text
/home/zn/asterinas-build-env/rtio-manager-separation-20261209/
```

## 4. Filebench冒烟回归

在NVMe上使用16个Filebench线程、128个文件、10秒计量运行，fileserver和varmail均完成fio-style
挂载、持续迁移、sync、卸载和e2fsck检查，没有出现迁移目标歧义、fail-stop或清理卡住。

| workload | ops/s | MB/s | 平均延迟 |
|---|---:|---:|---:|
| fileserver | 4666.96 | 1363.8 | 2.379 ms |
| varmail | 2823.48 | 8247.5 | 5.568 ms |

fileserver三轮结果波动较大，当前代码为3393.91--4841.03 ops/s，重构前同配置为
3402.98--6941.68 ops/s，因此短时Filebench数据只用于完整路径通过性检查，不据此宣称性能变化。
fio固定数据量结果作为本次无明显性能损失的主要证据。

## 5. 结论

运行时状态所有权边界已经收敛：rTIO状态不再嵌入`Ext4`，文件系统相关操作通过`Ext4RtioOps`进入原有
EXT4实现；迁移策略编排暂留EXT4模块以保持行为不变。内核测试、原生EXT4生命周期、三个rNVPCe fio
并发点和两个Filebench用例均通过；没有发现迁移策略、崩溃一致性状态机或稳定性能发生非预期变化。
