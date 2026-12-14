# 2026-12-14 文档清理记录

[当前开发入口](../os_com_implementation/README.md) · [保留专题](../os_com_implementation/os_com_refactor_plan/README.md) · [实验结论](../experiments/temporary-findings.md)

- 旧 EXT4、设备和恢复文档归入 [EXT4](EXT4.md)、[virtio-blk](virtio-blk.md)、[工程经验](engineering-lessons.md)和[仓库恢复](repository-recovery.md)。保留恢复来源清单和验证程序。
- 旧 Achilles 与两套 Superpowers 文档的设计取舍、回归条件归入 [rNVPC 与 rTIO](rNVPC-rTIO.md)、[并发回收](rtio-scalability.md)和[元数据回归](metadata-regression.md)。保留 020、027–033 及 011 的原始资料。
- [135 个临时实验处理明细](temporary-review.csv)记录清理前后的文件占用。历史报告表格另存 CSV，按需查阅。原始受版本控制的 Markdown 可从提交 `f60654faa` 追溯。
- [重复镜像校验清单](duplicate-images.csv)列出移除的副本及其可用来源。保留正式实验、跨目录脚本依赖、仅存于本地的独立报告和未重复的失败现场。
