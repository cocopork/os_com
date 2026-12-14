# rNVPCe SATA 跨 redirect entry extent 安装合并（2026-12-04）

## 改动

Step 5 在按 inode 收集 `RnvpceSsdMapping` 后，将逻辑地址和 SSD 物理地址同时连续的
映射合并为一个 native EXT4 extent 安装请求。持久化 redirect entry 的边界、租约、
SSD target 记录及完成后的逐 entry 提交和回收均保持不变。物理地址不连续或逻辑地址
不连续时仍建立不同的 extent。

## 配置

- SATA `/dev/sda4`，单 virtqueue、单 IOThread、单 rTIO worker；
- 4 KiB append，buffered I/O、`psync`、`fsync=1`；
- 1/4/32 jobs，每 job 写 1 GiB；
- rNVPC 总池 128 MiB，其中数据上限 64 MiB；
- 正式轮关闭 pipeline probe，诊断轮开启 probe；每点各执行一轮；
- 对照为此前已实现连续分配和跨 entry BIO 合并、但 Step 5 仍逐 entry 安装 extent 的版本。

正式镜像 SHA-256：

```text
1694d18fe9f3973d203246d48c81b7a30f9fa80aeeec329d708ef88d3757780d
```

诊断镜像 SHA-256：

```text
29dc9f3212e591f8507a1c8c5825e0a487bcd8e271c72bfc7f351684444b5dc1
```

外部原始证据：

```text
/home/zn/asterinas-build-env/rnvpce-sata-extent-install-coalesce-20261204/results
/home/zn/asterinas-build-env/rnvpce-sata-extent-install-coalesce-20261204/profile-results
```

## 端到端结果

| jobs | 合并前 | 合并后 | 变化 | 合并后平均 write 延迟 | 合并后 P99 |
|---:|---:|---:|---:|---:|---:|
| 1 | 286.83 MiB/s | 273.94 MiB/s | -4.49% | 13.36 us | 20.35 us |
| 4 | 141.91 MiB/s | 324.67 MiB/s | +128.79% | 46.83 us | 33.02 us |
| 32 | 321.87 MiB/s | 415.94 MiB/s | +29.23% | 264.21 us | 7.50 ms |

每点只有一轮。1 job 的小幅下降可能包含测试波动；4 和 32 jobs 的变化与下面的
Step 5 延迟下降一致。

## Step 5 分解

| jobs | 合并前 Step 5/批 | 合并后 Step 5/批 | 合并前 extent 安装/批 | 合并后 extent 安装/批 | redirect entries/批 | 实际 extent runs/批 |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 3.705 ms | 2.014 ms | 3.151 ms | 1.376 ms | 37.06 | 1.05 |
| 4 | 25.275 ms | 1.645 ms | 24.270 ms | 0.701 ms | 774.76 | 2.07 |
| 32 | 11.707 ms | 1.345 ms | 11.242 ms | 0.829 ms | 399.32 | 3.26 |

`redirect entries/批`来自逐 entry commit 数；`extent runs/批`是合并后实际传给 EXT4
extent tree 的安装范围数。4 jobs 每批仍处理约 775 个 redirect entries，但只需安装
约 2.1 个连续 extent，extent 安装时间下降 97.11%，Step 5 总时间下降 93.49%。32 jobs
的对应降幅为 92.63% 和 88.51%。

## 结论

原瓶颈不是 SSD 连续分配或 BIO 合并缺失，而是已经连续的映射在 Step 5 被重新拆成
数百次 extent tree 操作。保留 redirect entry 的持久化粒度、只合并 native EXT4
mapping 安装范围即可消除该放大。4 jobs 的正式带宽从 141.91 提升到 324.67 MiB/s，
验证该阶段是此前 4 jobs 异常低带宽的主要原因。

