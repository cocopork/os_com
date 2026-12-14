# D1、D2 异步 drain 验证，2026-12-13

C 沿用 drain-bc-20261213 最终镜像。D 为 D1 + D2 及 extent 分裂修复。两版各 12 个有效样本，原始输出在 raw，逐轮数据见 rounds.csv。before-tree-fix 只留作调试记录，不计入结果。

## 方法与结果

KVM 64 vCPU、8 GiB，独立 8 GiB 文件后端、单 virtqueue，模拟 NV 数据区 768 MiB，4 个 drain worker。原生 EXT4 预写共 2 GiB，每线程独立文件。4 KiB 随机覆盖共 64 MiB，psync、direct=0、fsync=0。normal 使用完整文件范围，hot 每文件在 1 MiB 内有放回随机写。每个点取三轮算术平均。含 sync 列按每轮 64 MiB 除以 fio write.runtime 与额外 sync 时间之和再取平均。sync 使用 /proc/uptime 计时，分辨率约 10 ms。该估计不包括 fio 启停、卸载。

|范围|线程|fio MiB/s C → D|平均写延迟 µs C → D|含 sync MiB/s C → D|
|---|---:|---:|---:|---:|
|完整|4|1630.37 → 1426.35|7.89 → 8.09|687.45 → 650.77|
|完整|16|1375.35 → 1850.96|23.55 → 24.59|448.51 → 734.24|
|热点|4|261.10 → 986.34|49.76 → 12.05|173.84 → 470.88|
|热点|16|1565.99 → 1754.89|20.15 → 21.49|539.68 → 367.21|

4 线程热点写三轮均有改善。其余点短且波动大，完整范围 16 线程 D 的一次 sync 计为 0 ms，明显影响含 sync 平均值。最终 D 在修复后集中重测，C 取本轮此前复测值。没有单独计时 drain，没有拆分 D1、D2 的独立收益，不能据此判断稳态 SSD 吞吐或长期可扩展性。

## 实现与边界

- drain 按页偏移查 NV redirect。对新页直接接管暂存槽，保留保守的 SSD 空间预留，rTIO 解析迁移范围的原生映射并结算预留。已有 written 块复用，空洞分配，unwritten 复用后转换。当前 map_blocks 走原生树查找，没有增加 ESTree。SSD 接近满盘时，保守预留可能使本可复用旧块的写入报 ENOSPC，未做满盘测试。
- 对已有 dirty redirect 每条获取一次写保护，拷贝暂存数据至原 NVPage，批内共用 fence。纯覆盖写跳过忙页先处理其余页。涉及 EOF 的批次保持顺序，仍使用 native inode slot 持久化。旧写函数保留，drain 不再调用。未实现完整 op-log checkpoint、目录重放或断电验证。
- 混合空洞测试暴露原生树分裂后旧节点的短镜像没有立即参与下一次查找，产生重复索引键和校验和错误。现在延迟发布的短镜像也参与缓存读取、后续修改和校验和更新；根发布后才提交旧节点。

## 正确性与复现

24 次性能测试均校验写入字节数、fio 状态、卸载、e2fsck。另用 32 MiB NV 数据区和 scripts/probe.patch 验证四个 64 MiB 写入点。verification/mixed 与 verification/probe 为修复后的混合测试和独立探针，verification/shared 是分裂修复前通过的 16 线程同文件读回。verify.c 先创建间隔分配的文件，填洞并追加非整页尾部，再连续 8 次局部改写前 128 页，每轮比对，最后 fsync 并重挂载原生 EXT4 逐字节校验和 e2fsck。探针记录 513 页新映射、8 批各 128 页复用，日志中的 DRAIN_D12 为诊断输出。

脚本沿用相邻 ramfs-achilles-20261213/scripts。设置 D 为工作目录，镜像置于 D/d12/C/selected.iso 和 D/d12/final/selected.iso。SOURCE_ART 提供 ext2.img 和 exfat.img。运行 bash scripts/run.sh C 1 或 bash scripts/run.sh final 1，轮号 1 到 3，归档时将 final 标记为 D。使用 python3 scripts/summary.py raw 重新汇总。verify.c 静态编译为 /ext2/check_d12，verify.sh 用作 guest 脚本，仅使用独立虚拟盘 /dev/vdc。
