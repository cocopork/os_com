# rNVPCe SATA Step 5延迟分解（2026-12-04）

## 配置

- SATA `/dev/sda4`，单rTIO worker；
- 4 KiB append，`psync`、buffered I/O、`fsync=1`；
- 1/4/32 jobs，每job写1 GiB；
- rNVPC总池128 MiB，数据上限64 MiB；
- pipeline probe开启，每个点执行一轮。

镜像SHA-256：

```text
1a91e52c028d057f69aa2e9651117b76691ccd194f265671a662756630b11ffc
```

原始证据：

```text
/home/zn/asterinas-build-env/rnvpce-sata-step5-profile-20261204/results
```

## 结果

| jobs | Step 5/批 | updates/批 | 页/update | 清单构建 | 分配元数据发布 | inode extent安装 | redirect提交 |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 3.70 ms | 32.39 | 31.62 | 0.006 ms | 0.500 ms | 3.151 ms | 0.044 ms |
| 4 | 25.27 ms | 901.92 | 1.14 | 0.064 ms | 0.381 ms | 24.270 ms | 0.538 ms |
| 32 | 11.71 ms | 374.84 | 2.81 | 0.044 ms | 0.140 ms | 11.242 ms | 0.267 ms |

四个子阶段覆盖Step 5总时间的99.9%。4 jobs中，inode extent安装占Step 5的
96.0%，是25.27 ms延迟的直接来源。

## 结论

BIO合并粒度不能代表redirect entry粒度。三组每批都迁移约1024页，并产生约2 MiB
BIO，但4 jobs每批需要安装约902个mapping updates；32 jobs约375个，1 job仅约32个。
对应的平均redirect entry长度分别约1.14、2.81和31.62页。

4 jobs的extent安装成本为26.91 us/update，低于32 jobs的29.99 us/update。因此问题
不是4 jobs下单个entry处理异常变慢，而是4 jobs生成并提交了更多短小redirect entries。
候选合并和BIO合并只改善数据I/O形态，没有合并持久化redirect entry，也没有减少需要
安装到EXT4 extent树中的mapping update数量。
