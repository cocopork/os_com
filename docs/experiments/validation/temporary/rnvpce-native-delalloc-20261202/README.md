# rNVPCe 原生元数据与持久 delayed allocation 正确性验证

本目录验证 028 与 029 合并后的最终格式。验证对象只有一条生产路径：前台写入持久化
NVPage、mapping-free redirect 与原生 inode image；rTIO 在迁移时保留 SSD 空间，异步提交
data BIO，并在 NVM 中发布原生 EXT4 bitmap/GDT/extent image。

## 验证门槛

- 旧 pool version 在修改介质前被拒绝；
- redirect 不保存 SSD 物理块号；
- append 前台不分配 SSD block；
- data BIO 与 metadata branch 均完成后才能进入 durability flush；
- BIO 完成后的覆盖写使旧迁移尝试失效，NVM 保持 latest copy；
- inode `i_size` 未发布时，恢复只保留 EOF 以内的 redirect 前缀；
- sync/unmount 先排空 mapping-free redirect，再导出原生元数据；
- rNVPC WAL 回归继续通过。

运行 `scripts/run-ktests.sh`。脚本逐项运行计划中九个聚合测试，并在任一项失败时停止。
当前环境若只显示 UEFI handoff 而没有 guest test summary，应保留 OSDK 返回码和串口日志，
不能把“成功生成 ISO”误写成 guest 测试通过。
