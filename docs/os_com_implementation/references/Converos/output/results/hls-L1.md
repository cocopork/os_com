---
type: Research
title: "CONVEROS: section-flow architecture"
description: "Argument flow, section dependencies, and figure placement for CONVEROS."
tags: [paper-extract, operating-systems, rust, model-checking, concurrency, asterinas]
status: draft
level: L1
generated: { by: paper-extract, at: 2026-11-27 }
sources:
  - id: converos-atc25
    resource: /mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild/docs/os_com_implementation/references/Converos.pdf
    title: "CONVEROS: Practical Model Checking for Verifying Rust OS Kernel Concurrency"
    retrieved: 2026-11-27
---

## Section Dependency Graph

```mermaid
graph TD
    A["§1 Introduction: practical-verification problem"] --> B["§2 Background and motivating RangeLock bug"]
    B --> C["§3 CONVEROS workflow"]
    C --> D["§4 Layered and multi-grained specifications"]
    C --> E["§5 Trace validation and missing events"]
    D --> E
    D --> F["§6 Evaluation and bug studies"]
    E --> F
    F --> G["§7 Assurance and limitations"]
    G --> H["§8 Related work"]
    H --> I["§9 Conclusion"]
```

## Section-by-Section Flow

### §1 Introduction

- **Purpose:** 说明Rust内存安全并未消除OS并发bug，并把实用模型检查的难点归结为规格可扩展性与规格-代码一致性。
- **A→B→C Chain:**
  - **A:** Asterinas是快速演进的Rust通用OS，unsafe和同步协议仍可能产生data race、deadlock与功能错误。
  - **B:** 直接模型检查复杂实现受规格编写、状态爆炸及spec-code discrepancy阻碍。
  - **C:** CONVEROS提出规格、trace conformance、model checking三步增量流程，并报告12模块、20 bug、四人月结果。
- **Figure refs:** [Figure 1](../analysis/figures/fig-01.png)，Rust ownership和Mutex示例。
- **Dependencies:** 建立全文问题与贡献。

### §2 Background and Motivation

- **Purpose:** 介绍Asterinas、TLA+/PlusCal基础，并以RangeLock lost wakeup展示模型检查对复杂修复交错的价值。
- **A→B→C Chain:**
  - **A:** Rust保证safe code的所有权和借用纪律，但unsafe和错误同步设计仍然存在。
  - **B:** PlusCal用命令式过程与label定义并发算法，编译到TLA+后检查safety、liveness和fairness。
  - **C:** RangeLock案例中，过期waitqueue导致永久等待，模型检查连续否定三个错误修复并指导dedicated waiter/waker方案。
- **Figure refs:** [Figure 1](../analysis/figures/fig-01.png)，Rust示例；[Figure 2](../analysis/figures/fig-02.png)，抽象锁规格；[Figure 3](../analysis/figures/fig-03.png)，buggy RangeLock；[Figure 4](../analysis/figures/fig-04.png)，lost-wakeup trace。
- **Dependencies:** 为§3的工作流提供语言和案例背景。

### §3 CONVEROS Overview

- **Purpose:** 定义从代码到规格、trace validation、model checking、测试确认和修复回归的闭环。
- **A→B→C Chain:**
  - **A:** 开发者从代码和设计编写PlusCal规格，并为公共API构造并发test harness与日志。
  - **B:** 自动框架生成code trace和trace specification，TLC检查实现trace能否被规格接受。
  - **C:** 修复discrepancy后执行完整model checking，将违反trace转为测试；确认后同步修改规格和代码并重新验证。
- **Figure refs:** [Figure 6](../analysis/figures/fig-06.png)，总体流程；[Figure 7](../analysis/figures/fig-07.png)，Mutex test harness。
- **Dependencies:** 串联§4规格方法与§5 conformance方法。

### §4 Formal Specification

- **Purpose:** 用分层和多粒度规格同时控制建模成本、实现忠实度和状态空间。
- **A→B→C Chain:**
  - **A:** 高层规格表达正确API设计，低层规格模拟Rust实现细节，包括隐式`drop`和展开的closure。
  - **B:** 对待验证模块保留共享状态修改的fine-grained action，对已验证依赖仅保留外部交互并合成为coarse action。
  - **C:** 在低层规格上检查mutual exclusion、dead/livelock freedom、starvation freedom及模块特有功能属性。
- **Figure refs:** [Figure 8](../analysis/figures/fig-08.png)，低层Mutex PlusCal；[Figure 9](../analysis/figures/fig-09.png)，对应Rust代码；[Figure 10](../analysis/figures/fig-10.png)，通用属性。
- **Dependencies:** 为§5提供不同抽象层级的可执行规格。

### §5 Conformance Checking

- **Purpose:** 检查实现执行是否落在规格允许的行为集合内，并降低共享内存trace的观测与插桩成本。
- **A→B→C Chain:**
  - **A:** bottom-up trace validation把action、process和部分变量更新编码进trace specification，约束TLC状态转移。
  - **B:** missing-event时间窗允许执行零个或多个未记录action，以容忍时间戳误序和增量插桩；深度限制与convergence point控制搜索。
  - **C:** 自动生成trace specification、最长匹配前缀与失败trace，并从公共API日志逐步细化到内部label。
- **Figure refs:** [Figure 11](../analysis/figures/fig-11.png)，trace与trace specification；Figure 12，missing-event算法；Figure 13，missing-event插桩。
- **Dependencies:** 建立低层规格与实际Rust执行之间的经验conformance证据。

### §6 Evaluation

- **Purpose:** 衡量bug发现能力、规格和conformance成本，以及trace validation发现建模偏差的效果。
- **A→B→C Chain:**
  - **A:** 对12个同步、IPC、文件锁、pipe、页表和TTY模块建模，共3,965行代码。
  - **B:** 在2-5 process的小模型中直接发现9个bug，诊断过程又发现11个副产品bug；所有问题均被开发者确认。
  - **C:** 3,032行规格、43.5人日规格工作和21.5人日conformance工作说明该方法对所选模块具有可接受成本。
- **Figure refs:** [Figure 14](../analysis/figures/fig-14.png)，Mutex bug；[Figure 15](../analysis/figures/fig-15.png)，RwLock bug；[Figure 16](../analysis/figures/fig-16.png)，RwMutex规格偏差；Tables 1-2，bug与工作量。
- **Dependencies:** 验证§4-§5的可用性和效果。

### §7 Discussions

- **Purpose:** 精确定义CONVEROS提供的保证、false positive/negative来源和跨领域推广边界。
- **A→B→C Chain:**
  - **A:** 保证仅覆盖已探索状态空间，并假设代码符合低层规格；trace validation提高但不证明该假设。
  - **B:** 不正确日志和剪枝可能造成false positive，未建模组件与不完整搜索可能造成false negative；event coverage用于降低遗漏风险。
  - **C:** 方法可迁移到文件系统crash safety和分布式容错，但领域规格、插桩与test harness必须重新开发。
- **Figure refs:** [Figure 16](../analysis/figures/fig-16.png)，trace validation纠正规格建模错误。
- **Dependencies:** 解释§6结果能支持和不能支持的结论。

### §8 Related Work

- **Purpose:** 对比TLA+ conformance、OS model checking、deductive verification和并发测试。
- **A→B→C Chain:**
  - **A:** 相对Remix、CCF和MBTC，CONVEROS增加高低两层规格、共享内存missing-event推断和自动discrepancy trace。
  - **B:** 相对CertiKOS、seL4、Verus等演绎验证，它避免完整人工proof，但提供更弱的有界保证。
  - **C:** 相对CMC、EXPLODE、VSync及schedule testing，它先检查规格再以trace和测试连接实现，从而降低直接探索完整内核的成本。
- **Figure refs:** 无。
- **Dependencies:** 建立方法定位。

### §9 Conclusion

- **Purpose:** 汇总规格分解、trace validation和Asterinas实证结果。
- **A→B→C Chain:**
  - **A:** OS并发模型检查的主要实践障碍是规格规模与实现conformance。
  - **B:** CONVEROS用多层、多粒度规格和增强trace validation使工作增量化。
  - **C:** 四人月完成12模块验证并发现20 bug，表明该流程具有现实效用。
- **Figure refs:** 无。
- **Dependencies:** 综合全文。
