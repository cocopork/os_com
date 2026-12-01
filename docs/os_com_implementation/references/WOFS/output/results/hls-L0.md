# HLS-L0 — Fast and Synchronous Crash Consistency with Metadata Write-Once File System (WOFS)

**Venue:** 19th USENIX Symposium on Operating Systems Design and Implementation (OSDI 2025), pp. 859–874
**Authors:** Yanqi Pan, Wen Xia (corresponding), Yifeng Zhang, Xiangyu Zou, Hao Huang（哈工大深圳）; Zhenhua Li（清华）; Chentao Wu（上海交大）
**Source:** `research1/related_work/WOFS.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-18

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

WOFS 提出一种新的文件系统模型——**元数据写一次文件系统（metadata write-once file system）**，目标是实现快速且同步的崩溃一致性。核心思想是：把每个文件操作对应的特定元数据生成为一个**带校验和保护的包（package）**，用**单一排序点（即一次同步 I/O、一个 PCOMMIT）写一次**，之后通过包翻译层（PTL）把包解析为兼容的 inode/dentry 等元数据对象，无需额外写。WOFS 用一组技术处理包的生成、组织、回收与恢复：CRUD 原子包抽象、复合包前向指针、非日志布局+重用式回收、粗粒度持久化（coarse persistence）快速恢复。原型 WOLVES 在 Linux 内核实现（12000+ 行 C），实验表明其在多个写密集型基准下达到 PM I/O 带宽的 97.3%–99.1%，在真实 RocksDB 上比现有 PM 文件系统快 1.20–6.73×，并可靠地从崩溃中恢复。

- 证据：Abstract (P2) "We propose a new file system model called metadata write-once file system (WOFS) to achieve fast and synchronous crash consistency. The key idea is to generate specific metadata for each file operation as a checksum-protected package and write it once with a single ordering point… We implement WOLVES as a WOFS prototype in Linux kernel. Experiments… suggest that WOLVES can recover from crashes, improve operation throughput, and potentially reach PM I/O bandwidth limits."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **持久内存（PM）的兴起与快速同步 I/O**：3D-XPoint、CXL-SSD 等 PM 技术可经内存总线、以 CPU load/store 直接访问（不经块设备层），具备字节可寻址性与持久缓冲（如 Intel PM 的 XPBuffer）——I/O 到达 PM 接口即立即持久。这使得 PM 文件系统只需一个 PCOMMIT（clwb+sfence，50–300ns）即可等待 I/O 到达持久缓冲，实现**快速同步 I/O**，与块设备文件系统跨多层等待传输（数十微秒）形成鲜明对比。
- 证据：§2.1 (P3) "PM offers performance comparable to DRAM and data persistence similar to storage… PM file systems only require issuing a PCOMMIT… to wait for the I/O to reach the persistent buffer (e.g., 50–300ns). In contrast, traditional block-based file systems require waiting for data transfer across multiple layers to the media… which is time-consuming (e.g., tens of microseconds)."

(2) **同步崩溃一致性成为 PM 文件系统追求的目标**：快速同步 I/O 鼓励 PM 文件系统追求同步崩溃一致性——每个文件操作返回后即持久、无需显式同步（如 fsync）；这可简化应用崩溃一致性负担（如受 fsync 错误影响的数据库、每操作都 fsync 的严格 NFS 协议）。
- 证据：§2.2 (P3) "With its fast synchronous I/Os, PM file systems pursue synchronous crash consistency: each file operation is durable after its return without synchronization… Achieving synchronous crash consistency is important and charming as it can simplify application crash consistency efforts."

(3) **现有 PM 文件系统的两类方法论都受元数据 I/O 拖累**：第一类主张额外写（journaling，如 PMFS），第二类精心排序 I/O 序列（LFS 如 NOVA、同步软更新 SSU 如 SquirrelFS）；但二者都产生大量小、随机、有序的元数据 I/O，阻碍 PM 性能。动机实验显示三类代表性 PM 文件系统在崩溃一致性上的元数据 I/O 占**总 I/O 时间的 70% 以上**，造成严重的 PM 带宽浪费。
- 证据：§1/§3 (P2/P4) "existing crash consistency approaches… incur many small, random, and ordered metadata I/Os, failing to exploit PM I/O potential… Our motivational experiments… show that these metadata I/Os (for crash consistency) dominate more than 70% of the total I/O time, causing a severe PM bandwidth waste."

---

## 3. Small Background（直接延伸的具体前作）

(1) **日志文件系统（JFS，如 PMFS）与事务校验和（CK，如 SplitFS）**：JFS 保留连续 PM 区作日志，按 D→J_M→J_C→M 顺序写（3 个排序点、>3 次元数据 I/O），崩溃后重放事务恢复；CK（事务校验和）让 J_M|J_C 无排序并发写（2 排序点、>2 I/O），SplitFS 是代表。二者都用"额外写"（冗余日志写）。
- 证据：§2.2/Table 1 (P3) "JFS first writes data blocks (D), then wraps metadata updates as a transaction… writes it to a journal area (J_M). Afterward, JFS writes a commit flag (J_C)… Finally, JFS conducts orderless metadata updates in place (M). This entails an I/O order of D→J_M→J_C→M… CK writes J_M, J_C, and their checksum together without ordering (i.e., J_M|J_C)."

(2) **日志结构文件系统（LFS，如 NOVA）与同步软更新（SSU，如 SquirrelFS）**：LFS 把文件/目录元数据追加为日志条目 m_e 并维护日志尾 m_t（D→(GC)→m_e→m_t），靠复制式 GC 压实日志；SSU（SquirrelFS）通过三条规则（初始化前不指向、重用前清空旧指针、新指针就位前不复位旧指针）对不同元数据对象做有序更新（D→m_1→m_2···m_N），免额外写但产生 N 个排序点与 N 次小随机有序元数据 I/O。
- 证据：§2.2/Table 1 (P3-4) "LFS conducts metadata writes in an append manner… LFS leverages the copy-based garbage collection (GC) to compact the valid log entries…"; "SSU… performs ordered updates on multiple different metadata objects (e.g., inode, m_2, dentry, m_N, etc.) to satisfy three basic rules… These rules form an I/O order as D→m_1→m_2···m_N."

(3) **相关工作谱系**：OptFS（乐观校验和，针对慢盘）、BarrierFS（多层协作保序）、NoFS（回指针免排序）、HTMFS（硬件事务内存，限 eADR 平台）、BPFS（影子页 COW）、SplitFS/OdinFS/ArckFS/MadFS 等 PM 文件系统；软更新家族（SquirrelFS 同步、SoupFS/HUNTER 异步）。
- 证据：§8 (P15) "OptFS… introduces data checksum to eliminate the ordering between data and transactions for slow HDD… BarrierFS redesigns the block I/O stack… HTM-based crash consistency is currently only applicable on the eADR platform… BPFS… employs shadow paging that uses a COW scheme for metadata updates…"

---

## 4. Problems（论文解决的具体问题）

(1) **同步崩溃一致性场景下元数据 I/O 成为瓶颈**：PMFS/SplitFS/NOVA 分别在六个负载上把 22.9%–76.5%、63.8%–97.4%、11.3%–75.5% 的总 I/O 时间花在元数据上；SW 负载下现有 PM 文件系统只能达到 PM 写带宽（约 2.26GiB/s）的不到 50%。崩溃一致性的元数据 I/O 主导总 I/O 时间（>70%），严重浪费 PM 带宽。
- 证据：§3.2/§3.2 Significance (P5) "PMFS, SplitFS, and NOVA spend 22.9%–76.5%, 63.8%–97.4%, and 11.3%–75.5% of the total I/O time on metadata in the six evaluated workloads… existing PM file systems achieve less than 50% of PM write bandwidth… many small, random, and ordered metadata I/Os lead to severe overheads."

(2) **三类元数据开销根源**：①随机元数据 I/O 导致持久缓冲未命中、造成 I/O 放大（PMFS 在 SW 下元数据 I/O 从理论 ~2.9GiB 放大到实测 ~8.0GiB，2.8×；另一负载 ~4.2→11.1GiB）；②有序元数据 I/O 导致等待先前数据传输、限制 PM I/O 并发（PMFS 在事务写+提交上花 6.73%–49.2% 元数据时间）；③元数据 I/O 数量增加进一步加剧开销（NOVA 平均每块 I/O 约 13 次元数据访问、GC 开销 ~38.0%）。
- 证据：§3.2 (P5) "Random metadata I/Os lead to persistent buffer hit misses, which causes I/O amplifications… metadata I/Os of PMFS are increased from a theoretical ~2.9GiB to a measured ~8.0GiB, leading to 2.8× amplifications… Ordered metadata I/Os lead to waiting for previous data transfer and limit PM I/O concurrency… For NOVA, the GC exacerbates metadata I/O numbers, causing an average of ~13 metadata accesses per block I/O."

(3) **现有技术无法同时最小化元数据 I/O 与排序点**：CK 达成一次 J_M|J_C 事务写但无法消除多个随机无序元数据更新；LFS 用有序日志条目+尾提交消除冗余日志写但无法消除复制式 GC；SSU 免 GC 但仍受小随机有序元数据 I/O 拖累（约 30% 退化）。所有技术都试图"编排跨多个元数据对象（inode、日志条目/尾等）的 I/O"，这与"最小化元数据 I/O 与排序点"的目标错位。
- 证据：§3.3 (P5) "transactional checksum achieves one J_M|J_C transaction write, but it fails to eliminate multiple, random, orderless metadata updates… LFS successfully eliminates redundant journal writes via ordered log entry writes… However, further attempts to eliminate GC are failed… although SSU does not have to trigger GC, it still suffers from small, random, and ordered metadata I/Os… We note that existing crash consistency techniques struggle to orchestrate and optimize I/Os across a range of metadata objects."

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

根本症结在于**传统文件系统把元数据拆分为多个对象（inode、dentry、bitmap、日志条目等）分别管理、分散编排其 I/O**——这继承了旧文件系统设计智慧（用于简化崩溃一致性、清晰抽象、避免 flash 游走树），但在追求快速同步 PM I/O 时成为瓶颈：每个文件操作要跨多个元数据对象产生多次小、随机、有序的 I/O 与多个排序点，拖累 PM 高带宽。要突破，必须**重新思考元数据本身**：把一次文件操作所需的全部元数据聚合为一个整体（类似 J_M），加校验和头（类似 J_C），一次写出——即 m_op = J_M|J_C，单排序点 D→J_M|J_C。这就把"多个对象跨次编排"变为"单个包一次写"，从根源上消除多余元数据 I/O 与排序点。
- 证据：§3.3/§4 (P5/P5) "we are motivated to rethink file system metadata itself. Intuitively, by designing specific metadata for each file operation (similar to J_M) and attaching a checksum header to protect it (similar to J_C), the file system can write the metadata (i.e., m_op = J_M|J_C) once with a single ordering point: D→J_M|J_C."; §7 (P14) "Separating filesystem metadata with different responsibilities, such as inode, bitmap, and dentry, inherits the old wisdom of file system designs… However, it meets limitations for exploiting fast synchronous PM I/Os."

---

## 6. Key Idea（1 句话）

WOFS 的核心洞察是：**把每个文件操作所需的元数据聚合为一个带校验和头的包（m_op = J_M|J_C），用单一 PCOMMIT 写一次（单排序点），从而把传统"跨多个元数据对象多次编排 I/O"变为"单个包一次写出"，从根源上消除多余元数据 I/O 与排序点，实现快速同步崩溃一致性**。

- 证据：Abstract/§4 (P2/P5) "The key idea is to generate specific metadata for each file operation as a checksum-protected package and write it once with a single ordering point…"; "the file system can write the metadata (i.e., m_op = J_M|J_C) once with a single ordering point: D→J_M|J_C."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — 原子包设计与 CRUD 抽象（包生成）**：把 15+ 种 Linux 文件操作抽象为四类 CRUD 原子包：Create pkg（256B，含 64B 静态属性+128B 父/链接 inode 与 name 条目+64B 父 inode 属性与包头）、Write pkg（64B，用 extent 索引连续数据块+记录 inode 时间/大小变化）、Attr pkg（64B，属性修改）、Unlink pkg（64B，父与解除链接 inode 的属性变化）。每个包含头部（magic、type、时间戳、CRC32 校验和），用事务校验和方案以单排序点持久（Listing 1：PCOMMIT(pkg)）。
- 证据：§4.2 (P6) "We observe that file system operations can be categorized into CRUD: create, read, update, and delete… we abstract the following four packages as the atomic package: Create pkg (256 bytes)… Write pkg (64 bytes)… Attr pkg (64 bytes)… Unlink pkg (64 bytes)."

(2) **DP2 — 复合包（compound package）与前向指针（复杂操作组合）**：用多个原子子包表示复杂文件操作（如 rename = link+unlink、symlink = create+write）；为保复合包崩溃一致性，在包头预留前向指针链接子包，并给子包加复合操作类型（如 CREATE|RENAME）；子包可无排序点并发写（P_1|P_2|...|P_N），恢复时按前向指针验证完整性（如 P_create 部分写→跟随前向指针丢弃 rename；P_unlink 部分写→检测有 rename 类型 P_unlink 但无指向它的 P_create）。
- 证据：§4.2 (P6-7) "We use multiple atomic sub-packages to represent complex file operations, e.g., rename (=link+unlink). To ensure the crash consistency of compound packages, we reserve a forward-pointer in the package header to link sub-packages… We assign sub-packages an extra compound operation type to distinguish them from normal ones… WOLVES can write sub-packages without ordering points, i.e., P_1|P_2|...|P_N."

(3) **DP3 — 包翻译层（PTL，兼容元数据对象）**：由于包取代传统元数据对象，PTL 负责解析包以提供兼容的文件/目录抽象。基本管理单元是 pkg-node（含解析数据+包地址）；由 pkg-node 组合成 inode 表（create+attr pkg 合成静态/动态属性）、低级文件抽象（W-node 列表按 extent 组织数据块）、低级目录抽象（C-node 的 dentry 列表）。每个 CPU 以 per-core 方式部署 PTL（多核扩展性），高层的 file/dir 结构经 inode 锁保护，包效果在高层结构原子更新前不可见。
- 证据：§4.3/§5.1 (P7/P8) "We introduce package translation layer (PTL) to achieve this goal. The basic management unit in PTL is pkg-node… These nodes are organized to form the compatible metadata objects… PTL is deployed in a per-coremanner… The effects of written packages remain invisible until these high-level structures are atomically updated to reference the pkg-nodes via locking."

(4) **DP4 — 非日志布局与重用式回收（空间组织）**：WOFS 采用非日志布局，像 malloc 一样跨 PM 分配块/包，有两点好处：①任意分配利用 PM 快速随机 I/O 与免擦除特性；②通过重用（而非复制式 GC）回收空间——按关键路径上操作因果顺序判断失效：create pkg 被 unlink pkg 失效、write pkg 被 truncate/覆盖失效、attr pkg 被新 attr pkg 失效、unlink pkg 在其指向的 create pkg 被重分配覆盖前不可回收（用 PTL 中的 ordermap 追踪）；复合包须等所有原子包失效才可回收。
- 证据：§4.4 (P7) "WOFS introduces a non-log layout that allocates blocks/packages across PM similar to malloc… reclaim space via reusing (instead of heavy copy-based GC)… Create pkg. The deletion of a file (by writing an unlink pkg) invalidates its create pkg… the unlink pkg cannot be reclaimed until its pointing create pkg is reallocated and overwritten."

(5) **DP5 — 粗粒度持久化（coarse persistence，快速恢复）**：非日志布局使包分散全 PM，恢复需快速定位包。WOFS 用粗粒度持久化（CP）：分配一个粗粒度 pkg-group（4KiB）容纳多个包，包组地址一旦分配就及时持久化到位图（一位一组）；恢复时扫描位图定位 pkg-group、探测校验合法包、重建 PTL。位图更新与包 I/O 无需排序（P|m_cp 安全：m_cp 持久则 P 可经位图发现并校验；否则 P 不可达、直接丢弃）。
- 证据：§4.5 (P8) "We propose Coarse Persistence (CP), which allocates a coarse pkg-group (e.g., 4KiB) to hold multiple packages and timely persists the address of pkg-group into the bitmap once it is allocated (i.e., a bit for a group)… WOFScans the bitmap to locate the pkg-group, then probe to check valid packages, and finally rebuild PTL… this ordering is unnecessary (i.e., P|m_cp)."

---

## +1 System & Experiment（如何实现与评估）

**实现**：WOLVES 在 Linux 内核 5.1.0 实现（12000+ 行 C）。数据布局：4KiB 块粒度，前两块为 superblock+冗余，随后若干块为持久化 pkg-group 地址的位图（4 类原子包各一位组，占 ~0.012% PM 空间），其余存数据块与包；每 CPU 用两级分配器（tl-allocator，红黑树管理空闲块），按地址除法确定回收归属；PTL 用全局哈希表+细粒度桶锁构建 inode 表，datalist/dentlist 按 per-CPU 组织；采用因果排序并发协议（独立包可并行持久、因果相关包串行化）。15 种典型文件操作实现见 Table 3（create/mkdir/mknod→Create pkg、read→None、write/fallocate→Write pkg、unlink/rmdir/rm→Unlink pkg、link→Create pkg、chmod/chown/truncate→Attr pkg、rename→Create+Unlink、symlink→Create+Write）。额外优化：巨大分配（HA，append 写用 2MiB 大块，提高缓冲命中）、预读（RA，按 256B XPLine 步长预取）。
- 证据：§5/§5.1/§5.2/Table 3 (P8-9) "We built WOLVES as a WOFS prototype in Linux kernel 5.1.0 with 12,000+ lines of C code… WOLVES manages PM at a 4KiB block granularity… The implementations of 15 typical file system operations with packages are shown in Table 3."

**评估平台**：16 核 Intel Xeon Gold 5218、128GiB DRAM、2×256GiB Intel Optane PM（non-interleaved 模式）、Linux 5.1.0；对比 PMFS、NOVA、NOVA-RELAX、SplitFS、MadFS、EXT4-DAX、XFS-DAX，以及软更新家族（SoupFS/HUNTER 异步、SquirrelFS 同步）。每测试至少 5 次取平均（标准差 <5%）。
- 证据：§6.1 (P10) "The experiments are conducted on a server with a 16-core Intel Xeon Gold 5218 CPU, 128GiB DRAM, and 2×256GiB Intel Optane PM configured in non-interleaved mode, running atop Linux Kernel 5.1.0."

**评估五轴**：
- 崩溃一致性（§6.2）：用形式逻辑模型证明 + 三个负载（append、create_delete、rename_root_to_sub）各 1000 随机崩溃点测试，WOLVES 始终恢复到崩溃前最新一致状态。
- I/O 性能（§6.3，Figure 6/7）：SW 下 4KiB/次 I/O 时显著优于对手（包写一次）；集成 vmovntdq（WOLVES-AVX）后 SW 吞吐稳定在 2.20–2.24GiB/s，达原始 PM 带宽 97.3%–99.1%；RW 因无法受益于 HA 仍比其他快 1.65–9.44×；SR/RR 读性能因 RA 甚至超过用户态 SplitFS；1–8 线程并发领先、≥9 线程受 PM 硬件竞争影响（用 >3000ns 延迟采样插值缓解）。
- 元数据操作与宏基准（§6.4–6.5，Figure 8/9/10）：FxMark 多数元数据操作吞吐最高；Filebench 四负载全面领先（Fileserver/Varmail/Webserver/Webproxy 相对 MadFS 分别 14.4×/61.4×/9.14×/35.8×，Table 5）；文件创建/删除延迟最低；CP 开销 <0.5%。
- 性能分解（§6.6，Figure 11/12）：WO 使 SW/RW 提升 1.01–1.66× 与 72%–1.30×；HA 再提升 SW 20.2%；RA 提升 SR/RR 22%–27%；每操作元数据 I/O 比 PMFS/NOVA 减 70%–17.3×（ipmctl 验证）。
- 真实应用、老化、恢复与资源（§6.7–6.10）：LevelDB 写密集负载提升显著（RA 助读）；RocksDB 上 WOLVES 达对手 1.20–6.73×；老化（Agrawal 80% 占用）后 SW 1.85–1.95GiB/s、极端碎片仍 1.70–1.82GiB/s；恢复时间（Table 6）FIO-32G 仅 2.61s vs NOVA 24.2s，最坏场景 ~21.6s（扫描 ~10.9% PM）；内存 3.8–5.12MiB 用于 PTL（文件全关时也有）；空间开销 0.0015%–0.7%。
- 软更新对比与一般性（§6.11–6.12，Figure 15/16）：WOLVES 在含偶发 fsync 负载比 ASU 快 21%–52%、SSU 遭受重开销；移植到三星 MS-SSD（内存语义 SSD，io_uring 仿真 PM 接口）仅加几行代码，写吞吐仍最高。
- 证据：§6.2–6.12 (P11-14) 与 Figure 6/7/8/9/10/11/12/13/14/15/16、Table 4/5/6。

**局限与未来工作**：不用数据校验和（CRC32 逆加 ~40.1%、xxHash ~32.3% 写路径开销；且无数据校验和已达 PM 带宽上限）；不用 checkpoint 加速恢复（干扰前台、元数据占比小、PM 扫描快，<30s 最坏恢复）；PTL 内存开销可用 PM-DRAM 混合降低（RW 最多 12.5% 退化）；复合包最复杂操作（rename）仅两个包、开销与单包相当。
- 证据：§7 (P15) "using CRC32 and faster xxHash as data checksum inversely adds ~40.1% and ~32.3% overheads in the write path… we do not intend to use it [checkpoint] for three reasons… it is feasible to use a PM-DRAM hybrid approach for PTL."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P2) |
| Big Background | §2.1 (P3), §2.2 (P3), §1/§3 (P2/P4) |
| Small Background | §2.2/Table 1 (P3), §2.2/Table 1 (P3-4), §8 (P15) |
| Problems | §3.2/§3.2 Significance (P5), §3.2 (P5), §3.3 (P5) |
| Root Cause | §3.3/§4 (P5/P5), §7 (P14) |
| Key Idea | Abstract/§4 (P2/P5) |
| Design Points | §4.2 (P6), §4.2 (P6-7), §4.3/§5.1 (P7/P8), §4.4 (P7), §4.5 (P8) |
| System & Experiment | §5/§5.1/§5.2/Table 3 (P8-9), §6.1 (P10), §6.2–6.12 (P11-14), Figure 6-16, Table 4/5/6, §7 (P15) |
