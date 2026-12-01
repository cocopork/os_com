# HLS-L1 — Corundum Section Flow Chain Reconstruction

**Paper:** Corundum: Statically-Enforced Persistent Memory Safety（ASPLOS 2021）
**Source:** `output/analysis/full-text.md`（Page 标记 + §节）
**Authors:** Morteza Hoseinzadeh, Steven Swanson（UC San Diego）

> 每个 Section 记录：名称 / 目的 / A→B→C 流链 / 图表引用（→ `../analysis/figures/`）/ 依赖。

---

## §1 Introduction（P1）— 目的：建立问题、核心洞察与贡献清单

- **A** PM 是内存层级的新技术，带来容量/延迟/带宽与统一编程模型优势；但 PM 编程把常见错误"永久化"（重启不消散）并引入 PM 特有错误（忘日志、持久→易失指针、跨池/闭池指针）。
- **B** 现有各语言 PM 库要求程序员学会并完美应用复杂规则，数据破坏性 bug 机会多；既然 Rust 的类型系统已能静态阻止常见内存/并发错误且性能等同 C/C++，很自然地采用"最强且可靠的机制"来规避 PM 错误。
- **C** 洞察：PM 安全不变量是易失编程安全不变量的严格超集 → 可用 Rust 类型系统静态强制 → 提出 Corundum（Rust crate，四抽象：池、事务、持久智能指针、原子分配），并预告评估结论（静态检查更全、代码更少、性能不差）与论文组织。
- **图表**：无。
- **依赖**：→ §2（背景）；→ §3（设计）。

## §2 Background（P2–3）— 目的：铺垫 PM 编程、PM bug 与 Rust 关键特性

- **§2.1 Persistent Memory Programming（P2）**
  - **A** PM 经 DAX mmap() 直接进入虚拟地址空间，load/store 访问、无系统软件开销；库须提供多独立池、每池原子分配器、类型约束（可持久类型）与事务接口。
  - **B** PM 特有 bug 三类最关键：logging errors（忘日志 → 崩溃损坏）、unsafe inter-pool pointers（重启后必不安全）、pointers into closed pools（闭池后悬垂）；另有池内分配/释放/竞态等通用错误。
  - **C** 结论：PM 库必须同时解决"通用内存/并发错误"与"PM 特有错误"。
- **§2.2 Rust（P2–3）**
  - **A** Rust 类型系统 + 借用检查器静态阻止数据竞争、同步错误、多数分配错误，性能近 C/C++；关键设施：可变性不变量（互斥/共享引用）、智能指针与包装器（Box/Rc/RefCell/Mutex）、Option、traits/autotrait（Send 等，可负实现 !Send）、panic、unsafe Rust。
  - **B** 洞察：PM 编程安全不变量是易失编程的严格超集，且 Rust 很多保证由标准库实现 → 可用同样的语言机制以惯用方式强制新的（PM）保证。
  - **C** 结论：Rust 是构建 PM 安全库的合适基础。
- **图表**：无。
- **依赖**：← §1；→ §3（设计基于这些机制）。

## §3 Corundum Design I：总体、假设、池与对象、事务基础（P3–5）— 目的：给出设计目标与两个核心抽象

- **§3.0 概览与六设计目标（P3）**：Only-Persistent-Objects / Ptrs-Are-Safe / Tx-Are-Atomic / No-Races / Tx-Are-Isolated / No-Acyclic-Leaks；把执行切分为事务与非事务代码，事务改持久、非事务改易失。
- **§3.1 Assumptions（P4）**：程序不使用 unsafe；底层分配器/日志/恢复/引用计数正确；不讨论 Cell/Weak 等（有持久对应）。
- **§3.2 Pools and Objects（P4）**：**A** 池驻留 PM 文件，含元数据、根指针、分配器、内存区；**B** 每池以池类型 P 为类型参数，P::open<T>() 绑定池文件、返回根指针不可变引用、保证同一 P 仅一个打开池；pool!() 宏在编译期固定池类型数；**C** PSafe autotrait（声明基本类型可持久；引用/裸指针/外部状态类型 !PSafe；含 !PSafe 字段使类型 !PSafe）→ 池内只有可安全持久对象。
- **§3.3 Transactions: The Basics（P4–5）**：**A** 所有池修改（含分配、根指针修改）须在事务内；P::transaction(|j|{...}) 传闭包，j 为绑定池 P 的 Journal<P>；**B** TxInSafe 约束事务可捕获类型（易变可变引用/智能指针/内部可变类型 !TxInSafe）→ 不变量1 TX-No-Volatile-Mutability（事务不能改既有易变状态）；TxOutSafe 约束可返回类型（引用/指针 !TxOutSafe → 只能按值返回）→ 不变量2 TX-Journal-Only（journal 仅事务内，其构造 unsafe 且 Journal 是 stranded）；**C** stranded 类型（!TxOutSafe ∧ !Send ∧ !PSafe）无法逃出事务。
- **图表**：Listing 1（P4，链表 append 示例）；Listing 2（P5，编译报错示例）；Listing 3（P5，仅 PSafe 对象可入池）。
- **依赖**：← §2；→ 下一节（指针与内存管理补全其余不变量）。

## §3 Corundum Design II：持久指针、隔离与内存管理（P5–8）— 目的：补全指针安全、隔离与内存管理

- **§3.4 Pointers to Persistent Data（P5–6）**
  - **A** 指针类型在池内安全（依赖 Rust）；跨池指针因不同池类型不同而**不可能**；池→易失指针因 !PSafe 被禁。
  - **B** 易失→池指针只有 VWeak（不计数），promote() 需 journal 且仅在事务内 → 池关闭后无法安全提升；闭池指针防三招：P::transaction 在池关闭时 panic、借用检查器链保证根指针存活、VWeak 需事务。
  - **C** 表 1 列出持久智能指针族（Pbox/Prc/Parc/PWeak/VWeak + PCell/PRefCell/PMutex），接口差异：池类型参数 + 构造/可变访问需 journal。
- **§3.5 Transactions: Mutability and Isolation（P6–7）**
  - **A** 持久数据修改只能经内部可变性（PMutex/PRefCell）且在事务内；borrow_mut()/lock() 需 journal。
  - **B** 可变引用对象（PRefMut/PMutexGuard）是 stranded → 不变量3 Mutable-In-Tx-Only（持久数据可变引用只在事务内）→ 事务外无新增可变引用。
  - **C** 原子性（设计目标3）：依赖分配器原子性与全量日志（引用对象首次解引用时执行 undo 日志）；回滚/panic 时分配撤销。隔离（设计目标5）：持锁才能读写共享持久状态、锁只在事务内、提交才释放 → 其他线程隔离。
- **§3.6–3.7 Memory Management & Allocation（P7）**
  - **A** 分配仅能经 Pbox/Prc/Parc 构造（需 journal → 只能在事务内）；采用 Rust 引用计数；引用计数持久化，pclone() 需 journal 并记日志；释放经 drop() 记录、提交时执行。
  - **B** 无环不漏（设计目标6）三重机制：事务分配原子性（防孤儿数据）、TX-No-Volatile-Mutability（防仅被易失引用存活）、指针 !TxOutSafe（防经返回值逃逸）。
  - **C** 例外：thread::spawn 泄漏 → Pbox/Parc 标 !Send 阻止逃逸到线程，VWeak 仍 Send 可跨线程传持久状态。
- **图表**：Table 1（P5-6，持久智能指针）；Listing 4（P7，跨池引用被类型系统拒绝）。
- **依赖**：← §3 Design I；→ §3.8 示例收束设计。

## §3 Corundum Design III：示例、局限与"何为本质"（P8–9）— 目的：以示例整合、说明局限与开放性

- **§3.8 Example（P8）**：**A** Listing 1 的 append() 分解（PRefCell<Option<Pbox<Node,P>>> 可畏但典型；borrow_mut 得可变引用、match 处理 None/Some）；**B** go() 打开池 → 事务 → 递归 append；**C** 要点：head/n 不可变需内部可变性；j 必须层层传入；多处 borrow_mut 只日志最后一处；更完整实现应让 P 为泛型参数。
- **§3.9 Limitations and Potential Improvements to Rust（P8）**：不防高层逻辑错误；部分动态检查（VWeak 悬垂解引用，若增强 Rust 生命周期可静态化）；事务内 spawn 线程受限（Parc !Send 笨重，若允许绑定"事务可捕获类型含函数"可使 thread::spawn !TxInSafe）；不防死锁；非 log-free（高性能 log-free 结构不会编译，理想加入 unsafe 便捷设施）；环形引用仍会泄漏。
- **§3.10 What is Essential and What is Rust?（P9）**：**A** 最大开放问题：哪些设计是 Rust 的副产品、哪些是 PM 安全的本质；**B** 独特点——分离改持久与改易失的代码——是否本质上有益仍未知；**C** 用 C++ 复刻需先复刻 Rust 内存安全保证，颇具挑战；更富有启发性的是用惯用 C++ 达成同样目标。
- **图表**：Listing 1（P8，再次引用）；无独立图。
- **依赖**：← §3 Design I/II；→ §4 评估（验证三轴）。

## §4 Evaluation（P9–11）— 目的：沿"静态检查、易用性、性能"三轴验证

- **§4.1 Static Checking（P9）**：**A** 用 Table 2 对比六设计目标上的 S/D/M（Corundum 几乎全 S，仅 2 项 S/D；其他库多为 D/M/M）；**B** 有些差异是设计权衡（NVMDirect 支持 unlogged store；四库允许非同步访问以换速度）；**C** Corundum 可在 unsafe 块中采用类似技巧提性能。
- **§4.2 Ease of Use（P9–10）**：**A** 定性——一旦编译通过即可靠工作；编译可能耗时；**B** 定量——Table 3：加持久性所需行数 Corundum（Rust）远少于 PMDK（C++）：LinkedList +19 (9.9%) vs +45 (30.8%)；Binary tree +12 (4.7%) vs +41 (19.7%)；HashMap +10 (6.1%) vs +42 (30.7%)。
- **§4.3 Platform（P10）**：双 24 核 Cascade Lake、384GB DRAM、3TB Optane DC、Fedora 27 + Linux 4.13、Rust Nightly 1.52.0；对比 PMDK 1.8/Atlas/Mnemosyne(-O2)/go-pmem；Ext4-DAX 挂载 PM；均用 clflushopt。
- **§4.4 Performance（P10–11）**：**A** 微基准（Table 5，Optane/DRAM 双测）：解引用 <1ns；首次写（日志）~467ns/235ns；分配 8B ~734/241ns、4kB ~1685/1907ns；Parc 原子初始化 ~3508/2304ns（比 Prc 慢因计原子计数）；**B** 工作负载（Table 4：BST/KVStore/B+Tree/wordcount）+ Figure 1：与 PMDK/Atlas/Mnemosyne/go-pmem 几乎同速、有时更快；**C** Figure 2：wordcount 随线程数线性扩展（每线程独立分配器+journal）。
- **图表**：Table 2（P9，S/D/M 对比）；Table 3（P10，代码行）；Table 4（P9，负载）；Table 5（P10，微基准延迟）；Figure 1（P11，性能对比，文本内联）；**Figure 2（P11，可扩展性）→ `figures/fig-02.png`**。
- **依赖**：← §3；→ §5（相关工作定位）、§6（结论）。

## §5 Related Work & §6 Conclusion（P11–12）— 目的：定位与收束

- **§5.1 PM Programming Libraries（P11）**：**A** PMDK 最广泛但依赖程序员；NV-Heaps/Mnemosyne 靠 C++ 类型系统/自定义编译器、易被绕过，NV-Heaps 干脆不允许闭池；NVMDirect "像 C 一样灵活"、靠程序员；Atlas/go-pmem 事务+GC 但无静态强制。**B** Table 2 已概括各库检查级别；测试/调试工具（pmemcheck 等）提供不了保证、依赖程序员。**C** Corundum 选安全而非灵活、不需编译器支持。
- **§5.2 Orthogonal Persistence（P11–12）**：**A** 正交持久原则（persistence independence / data type orthogonality / persistence identification）看似诱人；**B** 但三条均遇实际问题：持久操作需不同慢指令（性能）、某些类型天生瞬时（socket/文件句柄）、无类型信息则难以静态防跨池指针；**C** Corundum 放弃正交持久，用类型系统显式表达持久性。
- **§6 Conclusion（P12）**：**A** 用静态检查强制 PM 安全 → 消除内存管理/指针安全/日志 bug，省去相关测试调试修复成本；**B** 用 Rust 类型系统控制"何时可改持久/易失状态、持久状态可变引用可存在何处"；**C** 易用且性能可比或更优。
- **图表**：Table 2（P9，重引用）。
- **依赖**：← §4；→ 结束。附录 A（P12–13）为工件/复现附录（架构依赖、安装、复现流程）。

---

## 依赖图（dot）

```dot
digraph Corundum_Flow {
  rankdir=LR;
  node [shape=box, style="rounded,filled", fillcolor="#eef3fb"];

  s1 [label="§1 Introduction\n(问题+洞察+贡献)"];
  s2 [label="§2 Background\n(PM编程&Rust机制)"];
  s3a [label="§3 Design I\n总体/池/事务基础"];
  s3b [label="§3 Design II\n指针/隔离/内存管理"];
  s3c [label="§3 Design III\n示例/局限/本质"];
  s4 [label="§4 Evaluation\n(静态检查/易用/性能)"];
  s5 [label="§5 Related Work\n(库对比/正交持久)"];
  s6 [label="§6 Conclusion"];
  sA [label="Appendix A\n工件复现", style="dashed"];

  s1 -> s2 -> s3a -> s3b -> s3c -> s4 -> s5 -> s6;
  s3c -> s3b [style="dotted", label="迭代参考"];   // 设计闭环
  s4 -> s5;
  s6 -> sA [style="dashed"];
}
```

---

## 图表索引（E0 提取）

| 编号 | 内容 | 位置 | 提取文件 |
|---|---|---|---|
| Figure 1 | Corundum vs PMDK/Atlas/Mnemosyne/go-pmem 性能对比（BST/KVStore/B+Tree） | P11 | 文本内联（未提取 PNG） |
| **Figure 2** | wordcount 多线程可扩展性（producers:consumers 1:1→15:1） | P11 | `figures/fig-02.png` ✅ |
| Table 1 | Corundum 持久智能指针与类型包装器 | P5–6 | 文本 |
| Table 2 | 各 PM 库对六设计目标的 S/D/M/GC/RC 对比 | P9 | 文本 |
| Table 3 | 加持久性所需代码行数（Corundum vs PMDK） | P10 | 文本 |
| Table 4 | 微基准负载（BST/KVStore/B+Tree/wordcount） | P9 | 文本 |
| Table 5 | 基本操作延迟（Optane DC vs DRAM，50K 次） | P10 | 文本 |
| Listing 1/2/3/4 | 链表 append 示例 / 编译报错 / 仅 PSafe / 跨池拒绝 | P4–7 | 文本（代码） |
