# Strata 环形日志覆盖写修复验证

## 修复内容

1. `fcache` 中的日志地址只在同一日志代内有效，跨代后立即失效。
2. 日志物理区间环绕复用前，完成旧代 digest 并确认起始代与分配代一致。
3. extent 元数据块释放前，从 metadata writeback 队列移除释放范围内的全部
   `buffer_head`，防止旧 extent 节点在物理块复用后覆盖新文件数据。
4. 迁移LRU同时按物理NVM块和`(inode, logical block)`索引，只保留同一逻辑页
   的最新NVM所有者，避免覆盖写产生的旧物理版本耗尽候选队列。
5. 测试适配器按测试点选择NVMe或SATA后端，不再硬编码NVMe路径和容量。

## 验证结果

测试配置为64 MiB shared/data NVM、64 MiB operation-log NVM和NVMe后端。
192 MiB随机覆盖会反复超过两块NVM容量。

| 场景 | 结果 | 关键证据 |
|---|---:|---|
| 4 KiB，1/4/16 jobs smoke | 通过 | 每点32次日志环绕、43次迁移；重启前后校验正确 |
| 4 KiB thread sweep，1--32 jobs，3轮 | 27/27通过 | 1/4/16/32 jobs平均580.96/635.20/548.31/506.13 MiB/s |
| append 4 KiB/128 KiB/1 MiB | 通过 | 637.93/710.17/612.70 MiB/s；93/43/44次迁移 |
| 环绕前不执行drain的消融 | 失败2/10 | 恢复drain后10/10通过 |
| NVMe overwrite 16/256/512 KiB | 通过 | 192 MiB写入、21--27轮迁移，重启前后校验正确 |
| SATA overwrite 4 KiB | 通过 | 192 MiB写入、43轮迁移，重启前后校验正确 |

完整运行日志保存在：

```text
/home/zn/asterinas-build-env/strata-full-e2e-smoke-20261129/results/
```

## 本轮定位结论

- 256/512 KiB失败源于LRU只按NVM物理块索引；同一逻辑页的旧版本反复进入
  候选批次，实际可回收页不足。增加逻辑所有者索引后不再出现零页迁移。
- 8/16 KiB及较慢SATA后端的数据错误源于释放后的extent metadata buffer仍在
  writeback队列中。探针确认正确数据从NVM迁到SSD后，SSD目标块被旧extent
  节点覆盖。把清理下沉到通用`mlfs_free_blocks()`后，NVMe与SATA均通过。

旧失败证据仍保存在`results/failed/`；最终独立验证保存在
`/home/zn/asterinas-build-env/strata-overwrite-final-validation-20261130/`和
`/home/zn/asterinas-build-env/strata-sata-overwrite-smoke-20261130/`。
