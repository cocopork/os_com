# HLS-L0 — Chipmunk 7+1 Core Points（反向 HLS 分解）

**Paper:** Chipmunk: Investigating Crash-Consistency in Persistent-Memory File Systems（EuroSys 2023）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Hayley LeBlanc, Shankara Pailoor, Om Saran K R E, Isil Dillig, James Bornholt, Vijay Chidambaram（UT Austin / VMware Research）

> 本文件为描述性（非评价性）分解。每条要点：claim → evidence（引文/章节）→ `[MISSING]`。

---

## 1. Overview（一段话，≤5 句）

Chipmunk 是一个**记录-重放（record-and-replay）框架**，用于在 PM（持久内存）文件系统中查找崩溃一致性 bug。它用**函数级灰盒拦截**（Kprobes/Uprobes 拦截集中式持久化函数，而非逐条指令）记录 PM 写；根据文件系统的崩溃一致性语义选择崩溃点（强保证系统在系统调用中间+store fence 后注入崩溃，弱保证系统只在 fsync 相关调用后注入），用 in-flight writes 子集重放构造崩溃状态；用 oracle-based 一致性检查器（原子性+同步性）检验每个崩溃状态。结合 ACE（系统性小工作负载）与 Syzkaller（灰盒内核模糊器）生成工作负载，Chipmunk 在 5 个 PM 文件系统中发现 **23 个新 bug**（多数已被开发者确认/修复，含使文件系统无法挂载、破坏 rename 原子性等严重后果）。论文详述 bug 并提炼 PM 文件系统设计与测试的教训。

---

## 2. Big Background（广义研究浪潮/趋势）

- **趋势 1：PM 成为新的存储级内存技术。** PM 提供极低延迟持久存储、内存总线上细粒度访问；已被 Intel 商用化（Optane DC），催生大量应用、库、工具与文件系统。证据：§1（P1）"Persistent memory (PM) is a new storage-class memory technology that offers extremely low-latency persistent storage and fine-grained access to storage over the memory bus... has been commercialized by Intel [6]"。
- **趋势 2：PM 文件系统用新崩溃一致性规范与架构。** in-kernel（PMFS/NOVA/NOVA-Fortis/WineFS）、kernel-bypass（Strata/Assise/SplitFS）、hybrid；多数更新绕过页缓存直接写 PM、用 load/store 直访、无需 fsync 即同步原子。证据：§1（P1）"most updates to persistent data bypass the page cache and write directly to underlying storage media... access PM directly using memory loads and stores. Most PM file systems... guarantee atomic, synchronous operations without requiring fsync"。
- **趋势 3：崩溃一致性是文件系统核心职责，且普遍发生掉电。** 文件系统应在掉电/内核 bug 崩溃后恢复到一致状态、不丢用户期望持久的数据；意外掉电即使在专业管理的数据中心也频繁发生。证据：§2（P3）"A file system is crash consistent if it maintains a set of guarantees about its data and metadata after a crash due to a power loss or a kernel bug"；"Unexpected power loss occurs even in professionally-managed data centers [46–51]"。

---

## 3. Small Background（直接延伸的具体前作）

- **磁盘文件系统崩溃一致性测试工具（无法直接用于 PM）：** CrashMonkey [28]、Hydra [29] 依赖内核块层记录写（黑盒）、只在 fsync 相关调用后注入崩溃——PM 文件系统不用块层、不需 fsync，故不兼容。证据：§2（P3-4）"CrashMonkey [28] and Hydra [29]... rely on the kernel block layer to record disk I/O. Since PM file systems do not use the block layer, these tools are incapable of intercepting writes"。
- **PM 文件系统测试工具（不具扩展性/不查高层属性）：** Yat [41]（hypervisor 记录个体内存 store，1200 调用需 5 年以上）、PMTest [33]（跟踪 flush/fence 找 PM 编程错误）、Vinter [54]（PANDA 动态二进制插桩高开销）；这些聚焦底层 PM 编程错误而非高层崩溃一致性逻辑。证据：§2/§6（P3-4/P13）"Yat... would take over five years to fully check one of their three test workloads"。
- **崩溃一致性理论基础（同组/相关）：** 内存一致性模型、CrashMonkey 的 ACE 假设（小工作负载+新文件系统有效找 bug）、CrashConsistency 论文 [27]（FERRITE/crash-consistency models）。证据：§1/§3.4（P2/P6）"The ACE workload generator is based on a hypothesis from the CrashMonkey work [28] that testing small workloads on a newly-created file system is effective at finding crash-consistency bugs"。
- **PM 编程错误检测工具（不覆盖逻辑 bug）：** PMTest [33]、XFDetector [34]、PMFuzz [36]、Agamotto [38]、Witcher [39] 等检测缺 flush/fence、持久性原子性违规等，但需要注解/硬编码检查，无法测高层崩溃一致性。证据：§2/§6.3（P4/P14）"these tools focus on PM programming errors... We are interested in checking higher-level crash consistency guarantees without requiring specifications from developers"。

---

## 4. Problems（论文解决的具体问题）

1. **PM 文件系统崩溃一致性测试不可行：** 黑盒方法无法记录 PM 写（直接 load/store，逐条 store 插桩成本过高）；块层不可用。证据：§1/§3.2（P2/P4）"A black-box approach to intercepting these writes would require instrumenting and recording all individual memory stores to PM, which is prohibitively expensive"。
2. **崩溃点选择失效：** 先验工具只在 fsync 相关调用后注入崩溃；但 PM 文件系统多数系统调用同步且无需 fsync，效果在调用返回时已持久——中间崩溃状态才暴露 bug（11/23 bug 需系统调用中崩溃）。证据：§1/§5.1.2（P2/P12）"many PM file systems perform updates to durable storage synchronously and do not mandate fsync... 11 of the 23 bugs in Table 1 require a crash to occur during a system call"。
3. **崩溃状态数量爆炸：** PM 细粒度写（1KB 写产生 128 个 8 字节写）使崩溃状态组合爆炸（2^128）。证据：§1/§3.2（P2/P5）"a 1KB write to a file causes 128 8-byte writes... which would result in 2^128 crash states to test"。
4. **现有 PM 工具不查高层崩溃一致性逻辑：** PMTest/Yat 等只查 PM 编程错误（缺 flush/fence），无法发现逻辑/设计 bug。证据：§2（P4）"prior work on testing general PM applications cannot test high-level crash-consistency properties of file systems"。

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

**根因：** PM 文件系统的"同步 + 强保证"崩溃一致性模型与磁盘文件系统的"异步 + 页缓存 + fsync"模型根本不同，且其持久化通过细粒度 load/store 直接落媒体——导致既有测试工具的两个关键假设（可在块层拦截写、只在 fsync 后崩溃）全部失效，而 PM 语义的细粒度又使穷举崩溃状态不可行。证据：§2（P3）"PM file systems... synchronously write some (if not all) updates directly to storage media... perform I/O directly using memory loads and stores without an extra software layer... most PM file systems do not require use of fsync-related system calls"。§3.2（P5）"PM file systems with strong crash consistency make fine-grained writes to storage media in the critical path of system calls... the number of possible crash states to check will explode to an intractable number"。

---

## 6. Key Idea（1 句话）

**利用"PM 文件系统都使用集中式持久化函数（centralized persistence functions）写 PM"这一工程事实，做函数级灰盒拦截（而非逐指令）来高效记录写，配合"元数据操作在途写很少（平均 3、最多 10）+ 只需重放小子集即可暴露 bug"的实证观察，在系统调用中间构造并检查少量高价值崩溃状态，从而在可扩展成本内发现崩溃一致性 bug。**

---

## 7. Design Points（2–5 个技术贡献）

1. **函数级灰盒拦截（function-level interception）：** 用 Kprobes/Uprobes 在运行时拦截集中式持久化函数（non-temporal memcpy/memset、cacheline flush、store fence），记录整个文件系统级写而非个体 store——大幅降低开销、无需改文件系统源码、可移植到新 PM 架构。证据：§1/§3.2（P2/P4）"Intercepting writes at the function level rather than the instruction level greatly reduces overhead... This gray-box instrumentation uses minimal information about the source code"。
2. **面向强保证系统的新崩溃点策略：** 强保证系统在**每次 store fence 后**注入崩溃（而非仅 fsync 后），系统调用中间+之间都可崩溃；用 in-flight vector + 子集重放构造崩溃状态（n 个在途写 → 2^n−1 状态）。证据：§3.2/3.3（P5/P6）"crash points are injected after each store fence invoked by the file system"。
3. **写入合并（write coalescing）启发式控制状态爆炸：** 把同一文件数据写相关的非临时 store/flush 合并为单个写；观察元数据操作在途写平均 3 个/最多 10 个（可穷举），文件数据写合并为小子集；可配置 cap（实践中 cap=2 即够）。证据：§3.2/§5.1.2（P5/P12）"Chipmunk coalesces data associated with the same file data update into a single write"。
4. **oracle-based 一致性检查器：** oracle 在干净文件系统上并行重放工作负载，记录每个系统调用前后各文件的合法状态版本；崩溃状态挂载后与 oracle 版本比对——检查原子性（多文件须同版本）与同步性（调用后状态=当前 oracle），以及"不应被修改的文件须匹配"。证据：§3.3（P6）"the oracle runs the original workload on a fresh file system instance in parallel with log replay"。
5. **双工作负载生成（ACE + Syzkaller）：** 修改 CrashMonkey 的 ACE（seq-1/2/3 系统性小负载）与 Syzkaller（灰盒模糊，长复杂随机负载 + 去重 triage），互补——ACE 快速找前 19 个 bug（<3 CPU 小时），Syzkaller 额外找 4 个 ACE 无法触发的 bug。证据：§3.4/§4.4（P7/P9）"ACE finds the first 19 out of 23 bugs in less than three CPU hours total, but is unable to find the final four bugs"。

---

## +1 System & Experiment（如何实现与评估）

- **实现：** 基于 CrashMonkey 框架改造（用户态工具 + 新内核模块），核心测试基础设施 ~9000 行 C++，5 个系统特定 logger 模块各 ~1000 行 C，~1000 行 Go 集成 Syzkaller；Kprobes/Uprobes 动态插桩集中式持久化函数，虚拟地址转物理地址以重放。证据：§3.3/3.5（P6/P7-8）。
- **被测文件系统（7 个）：** NOVA、NOVA-Fortis、PMFS、WineFS、SplitFS（强保证，in-kernel + hybrid）、ext4-DAX、XFS-DAX（弱保证）；Strata/Assise 因 artifact 不支持任意崩溃恢复而排除。证据：§4.1（P8）。
- **系统调用：** creat、mkdir、fallocate、write、link、unlink、remove、rename、truncate、rmdir（+setxattr/removexattr for DAX）；未测 mmap。证据：§4.1（P8）。
- **测试平台：** QEMU/KVM VM（Debian，1 CPU / 8GB RAM，2×128MB 模拟 PM）；ACE 在 EC2 m5d.metal（96 vCPU）；Syzkaller 在 7 个 Chameleon baremetal（15 VM/host，270 CPU 小时，检查 >4000 万崩溃状态）。证据：§4.2（P8-9）。
- **结果（23 个新 bug）：** NOVA 8、SplitFS 5、NOVA-Fortis 4、PMFS 2、WineFS 2、PMFS+WineFS 共享 2；3 个致文件系统无法挂载、3 个破坏 rename 原子性；19/23 为逻辑 bug（非 PM 编程错误）；in-place update 优化 6 个、重建 volatile state 代码 9 个；4 个 bug 只能由 Syzkaller 找到。证据：§4.4/§5（P9-12）、Table 1-2。
- **一致性检查：** 强保证系统检查原子性+同步性；弱保证系统只检查 fsync 后状态；bug 报告含复现所需细节；8 个非崩溃一致性 bug（KASAN/segfault）额外发现。证据：§3.3/§4.4（P6/P9-10）。

---

## 证据台账速查（本文件引用定位）

| 要点 | 主要证据位置 |
|---|---|
| Overview | Abstract（P1）+ §1（P1-2） |
| Big Background | §1（P1）+ §2（P3） |
| Small Background | §2（P3-4）+ §6（P13-14） |
| Problems | §1/§2（P2-4）+ §3.2（P4-5） |
| Root Cause | §2（P3）+ §3.2（P5） |
| Key Idea | §1（P2）+ §3（P4） |
| Design Points | §3（P4-7）+ §5（P10-12） |
| System & Experiment | §4（P8-9）+ §5（P10-12）+ Table 1-2 |
