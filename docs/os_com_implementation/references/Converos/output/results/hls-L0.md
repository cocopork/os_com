---
type: Research
title: "CONVEROS: HLS L0 decomposition"
description: "CONVEROS makes bounded model checking practical for Rust OS concurrency through layered specifications and incremental trace validation."
tags: [paper-extract, operating-systems, rust, model-checking, concurrency, asterinas]
status: draft
level: L0
generated: { by: paper-extract, at: 2026-11-27 }
sources:
  - id: converos-atc25
    resource: /mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild/docs/os_com_implementation/references/Converos.pdf
    title: "CONVEROS: Practical Model Checking for Verifying Rust OS Kernel Concurrency"
    retrieved: 2026-11-27
---

# 1. Overview

CONVEROS是一套面向Rust操作系统并发模块的实用模型检查方法。开发者先以PlusCal/TLA+编写高层设计规格和贴近代码的低层规格，再以不同粒度组合已验证模块与待验证模块，从而控制状态空间。CONVEROS运行被插桩的Asterinas实现、收集执行trace并验证其是否属于规格状态空间，以发现规格与代码的偏差。其缺失事件算法允许模型检查器在不完整日志和时间戳不精确的情况下推断零个或多个中间动作。论文将该方法用于12个Asterinas并发模块，以约四人月工作量发现20个已确认bug。  
**Evidence:** Abstract, p. 1143; §1, pp. 1143-1144; §3, pp. 1146-1147; §6, pp. 1152-1153.

# 2. Big Background

Rust的所有权与借用规则可以阻止safe code中的悬空指针、use-after-free和数据竞争，但操作系统仍需使用`unsafe`实现底层同步、内存和设备功能。此外，内存安全并不能排除deadlock、livelock、starvation、lost wakeup或API语义错误。并发bug依赖罕见线程交错，传统测试和代码审查难以系统覆盖；形式化模型检查能够穷举一个有界模型中的交错并同时验证safety和liveness属性。  
**Evidence:** §1, pp. 1143-1144; §2.1-§2.3, pp. 1144-1146.

# 3. Small Background

TLA+把系统描述为状态变量、初始状态和非确定状态转移，TLC遍历状态空间；PlusCal则以接近命令式语言的procedure、loop和label编写算法并编译为TLA+。已有Remix研究利用多粒度规格控制分布式系统的状态爆炸，已有工作也通过trace validation检查实现trace是否被TLA+规格接受。CONVEROS把这些方法调整到共享内存Rust OS并发：同时使用高低两层规格、细粗多粒度组件，并扩展trace validation以推断缺失事件。  
**Evidence:** §2.2, pp. 1144-1145; §4, pp. 1147-1149; §5, pp. 1149-1152; §8, pp. 1154-1155.

# 4. Problems

1. **直接为复杂内核代码编写单一规格难以扩展。** 过细规格产生状态爆炸，过粗规格会隐藏真实并发bug。  
   **Evidence:** §1, pp. 1143-1144; §4.2, pp. 1148-1149.
2. **规格正确并不等于实现符合规格。** 建模错误、遗漏Rust隐式行为以及代码快速演化都可能让模型检查产生false positive或false negative。  
   **Evidence:** §1, p. 1143; §4.1, pp. 1147-1148; §6.3, p. 1153.
3. **共享内存trace难以准确记录全序。** 原子更新会立即被其他线程观察，而日志时间戳可能把unlock/lock等动作记录成相反顺序；用全局日志锁又会改变程序交错甚至导致死锁。  
   **Evidence:** §5.3, pp. 1150-1151.
4. **完全记录低层规格的每个action成本很高。** 一个模块可能包含数十个label，要求一次性插桩所有事件既繁琐又容易出错。  
   **Evidence:** §5.3-§5.4, pp. 1150-1152.
5. **发现违反路径后仍需确认其对应真实代码bug。** 违反可能来自规格或日志偏差，必须重建测试并复现实际行为。  
   **Evidence:** §5.5, p. 1152; §7, pp. 1153-1154.

# 5. Root Cause

OS并发验证同时存在两条难以直接统一的语义尺度：抽象设计规格足以表达正确性却不足以对应具体代码，逐语句实现模型能够反映bug却导致状态爆炸和高维护成本；与此同时，运行trace既不完整也无法可靠记录共享内存事件的真实全序。因此，实用模型检查的根本问题不是缺少模型检查器，而是如何在规格抽象、代码忠实度、状态空间和观测成本之间建立可增量校验的对应关系。  
**Evidence:** §1, pp. 1143-1144; §4.1-§4.2, pp. 1147-1149; §5.1-§5.4, pp. 1149-1152.

# 6. Key Idea

用高低两层、粗细多粒度规格控制抽象和状态空间，再通过可推断缺失事件的增量trace validation持续校验规格与Rust实现的一致性。  
**Evidence:** §1, pp. 1143-1144; §3, pp. 1146-1147; §4-§5, pp. 1147-1152.

# 7. Design Points

1. **Multi-layered specifications。** 高层规格描述公共API与正确设计，低层规格显式建模代码细节及潜在bug；论文不建立高低层间的形式化refinement mapping，而是在低层规格上直接检查正确性属性。  
   **Evidence:** §4.1, pp. 1147-1148; Figures 2, 8-9.
2. **Multi-grained specifications。** 待验证模块保持fine-grained action，已验证依赖模块仅保留对外互动变量和coarse-grained action；通过interaction-preserving原则逐模块推进验证。共享变量的每次修改通常被视为一个原子action。  
   **Evidence:** §4.2, pp. 1148-1149.
3. **Safety and liveness properties。** 通用属性包括mutual exclusion、deadlock/livelock freedom和starvation freedom；具体模块还定义semaphore count非负、pipe小写原子性等领域属性。  
   **Evidence:** §4.3, p. 1149; Figure 10; Table 1.
4. **Bottom-up trace validation。** 轻量test harness并发执行模块，日志记录action、process ID和部分变量更新；自动生成的trace specification约束TLC只探索可匹配该实现trace的路径。  
   **Evidence:** §3, pp. 1146-1147; §5.1-§5.2, pp. 1149-1150; Figures 6-7, 11.
5. **Missing-event inference and discrepancy diagnosis。** 缺失事件表示一段可能发生零个或多个规格action的时间窗；TLC分支尝试直接匹配下一普通事件或继续执行允许action，并以深度上限和convergence point剪枝。CONVEROS还自动生成最长匹配前缀和失败状态，辅助定位偏差。  
   **Evidence:** §5.3, pp. 1150-1151; Figures 12-13.

# 8. System & Experiment

1. **验证范围。** CONVEROS覆盖SpinLock、Mutex、RwLock、RwMutex、CondVar、Semaphore、PageCursor、Pipe、RangeLock、Flock、Futex和TTY共12个模块、3,965行实现代码。  
   **Evidence:** §6, pp. 1152-1153; Tables 1-2.
2. **缺陷结果。** 发现20个开发者确认的bug，其中9个由模型检查直接发现，11个在建模、trace validation和bug诊断中作为副产品发现；提交时14个已经修复。缺陷包括data race、deadlock、livelock、kernel panic、内存破坏和功能错误。  
   **Evidence:** §1, p. 1144; §6, p. 1152; Table 1.
3. **验证开销。** 12个模块规格共3,032行，spec/code比例为0.3-2.3；规格编写约43.5人日，conformance约21.5人日，总计约四人月。平均每模块约330行代码、3.6人日建模和2人日trace validation。  
   **Evidence:** §6.2, pp. 1152-1153; Table 2.
4. **状态空间与运行时间。** 所有直接发现的bug在2-5个process配置下被找到，并在一台16核、32 GiB、22并行线程的笔记本上于三分钟内检测到。  
   **Evidence:** §6, p. 1152.
5. **案例。** RangeLock规格揭示outdated waitqueue导致lost wakeup，并否定三次不正确修复；Mutex案例发现失败的guard构造触发意外drop/unlock；RwLock案例发现非原子reader更新与downgrade竞争造成livelock/starvation。  
   **Evidence:** §2.3, pp. 1145-1146; §6.1, p. 1152; Figures 3-5, 14-15.
