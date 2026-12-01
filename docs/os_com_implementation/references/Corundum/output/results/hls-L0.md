# HLS-L0 — Corundum: Statically-Enforced Persistent Memory Safety

**Venue:** 26th ACM International Conference on Architectural Support for Programming Languages and Operating Systems (ASPLOS 2021), pp. 429–442
**Authors:** Morteza Hoseinzadeh, Steven Swanson（UC San Diego）
**Source:** `research1/related_work/Corundum.pdf` → `output/analysis/full-text.md`（Page 标记保留）
**Date of extraction:** 2026-08-14

> 说明：本文件为 descriptive 分解（仅描述论文内容；判断见 `critical-assessment.md`）。每条核心点附论文原文证据（§节 + Page + 引文）。

---

## 1. Overview（一段话，≤5 句）

Corundum 是一个面向**持久内存（PM）编程**的 Rust 库（crate），提供惯用的 PM 编程接口，并**利用 Rust 类型系统在编译期静态避免大多数常见 PM 编程 bug**（如日志遗漏、跨池指针、指向易失内存的指针、分配错误等）。它提供四个抽象：类型化持久内存池（typed pools）、事务（transactions）、持久智能指针（persistent smart pointers）与原子内存分配（atomic allocation）。Corundum 通过 `PSafe`、`TxInSafe/TxOutSafe` 等 autotrait 与"journal 对象只在事务内可用"等不变量，把 PM 安全属性静态编码进类型系统。实现与评估显示其性能**与 Intel PMDK 相当或更好**（对比 PMDK、HP Atlas、Mnemosyne、go-pmem），且用更少代码行即可为数据结构加入持久性。

- 证据：Abstract (P1) "This paper presents Corundum, a Rust-based library with an idiomatic PM programming interface and leverages Rust's type system to statically avoid most common PM programming bugs… We have implemented Corundum and found its performance to be as good as or better than Intel's widely-used PMDK library, HP's Atlas, Mnemosyne, and go-pmem."

---

## 2. Big Background（广义研究浪潮/趋势）

(1) **持久主内存（PM）进入内存层级**：PM（最典型的是 Intel Optane DIMM）通过 DAX mmap() 映射进应用虚拟地址空间、以 load/store 直接访问，消除了常规路径的系统软件开销；这带来了统一持久/易失编程模型、更高容量与带宽的潜力。
- 证据：§2.1 (P2) "persistent main memory technologies (most notably Intel's Optane DIMMs) bring byte-addressable, persistent memory to modern processors… An application can use a direct access (DAX) mmap() system call to map a file… access the memory directly using load and store instructions, avoiding all operating system overheads in the common case."

(2) **PM 编程的固有难题**：PM 的持久性使内存泄漏、悬垂指针、并发 bug、数据结构损坏等常见错误"永久化"（重启不消散），并引入 PM 特有错误（忘记日志、持久结构指向易失内存、指向已关闭池的指针）。
- 证据：§1 (P1) "Common errors like memory leaks, dangling pointers, concurrency bugs, and data structure corruption have permanent effects (rather than dissipating on restart). New errors are also possible: A programmer might forget to log an update… or create a pointer from a persistent data structure to volatile memory."

(3) **Rust 语言崛起**：Rust 的类型系统 + 借用检查器在编译期静态阻止数据竞争、同步错误与多数内存分配错误，且性能与 C/C++ 相当；其"可自建智能指针/包装器"与"显式可变性控制"能力使 PM 安全属性可用语言设施而非运行时来强制——这构成 Corundum 的基础。
- 证据：§1/§2.2 (P1/P2) "The Rust programming language provides programming language-based mechanisms to avoid a host of common memory and concurrency errors… its borrow checker allows the Rust compiler to statically prevent data races, synchronization errors, and most memory allocation errors… Rust also provides facilities that make it easy (and idiomatic) to create new types of smart pointers."

---

## 3. Small Background（直接延伸的具体前作）

(1) **PMDK（libpmemobj / libpmemobj++）**：最广泛使用的 PM 库，提供事务/对象池，但安全主要靠程序员自律（C 版仅动态检查跨池指针，C++ 版静态强制原子性），非静态全面检查。
- 证据：§5.1 (P11) "Among PM libraries, PMDK is the most widely used. It provides dynamic checks to prevent inter-pool pointers in C and the C++ version provides static enforcement for atomicity, but otherwise the programmer is responsible for enforcing safety."

(2) **NV-Heaps 与 Mnemosyne**：分别依赖 C++ 类型系统与自定义编译器来避免数据竞争、原子性违反与"PM 指向易失内存"的指针；但 C/C++ 类型系统较弱，保证容易被绕过；NV-Heaps 干脆不允许关闭池来规避闭池指针问题。
- 证据：§5.1 (P11) "NV-Heaps and Mnemosyne rely on the C++ type system and a custom compiler, respectively… the weakness of the C/C++ type systems make the guarantees they provide easy to circumvent. NV-heaps addresses the problem of closed pools by not allowing pools to close."

(3) **NVMDirect / Atlas / go-pmem**：NVMDirect 用自定义编译器扩展 C/C++ 精细控制日志，但"像 C 一样危险地灵活"、依赖程序员；Atlas/go-pmem 提供事务/GC 但未静态强制 PM 不变量。
- 证据：§5.1 (P11) "NVMDirect… is, by design, 'dangerously flexible—just like C'… Corundum opts for safety over flexibility"; Table 2 (P9) 对比各系统在设计目标上的 S/D/M 达成情况。

---

## 4. Problems（论文解决的具体问题）

(1) **PM 编程 bug 多且致命**：PM 把常见内存/并发错误永久化（泄漏、悬垂指针、损坏在重启后仍存在），并引入 PM 特有错误（未日志更新 → 恢复失败；持久结构指向易失内存 → 重启后悬垂；跨池指针/指向已关闭池的指针 → 不安全）。
- 证据：§1 (P1) "PM programming is challenging… A misstep in any of these areas can corrupt data, leak resources, or prevent successful recovery after a crash"; §2.1.2 (P2) 三类最关键 PM 特有 bug（logging errors、unsafe inter-pool pointers、pointers into closed pools）。

(2) **现有 PM 库靠程序员"学习并完美应用复杂规则"**：各语言（C/C++/Java/Go）的 PM 库简化部分问题，但仍需程序员掌握并正确执行规则，错误机会多。
- 证据：Abstract/§1 (P1) "they still require the programmer to learn (and flawlessly apply) complex rules to ensure correctness. Opportunities for data-destroying bugs abound."

(3) **既有库的静态保证不足**：多数库依赖动态检查、手动或 GC 来满足不变量，无法在编译期静态阻止违规（Table 2 显示多数为 D/M）。
- 证据：§4.1 (P9) "The table shows that Corundum enforces almost all its invariants at compile time, compared to the relatively few compile-time checks other systems provide."

---

## 5. Root Cause（贯穿所有问题的根本瓶颈）

PM 安全 bug 的根本症结在于**持久性与易失内存的边界无法用运行时/库手段可靠地静态强制**：程序员必须自己保证"哪些类型能持久、指针指向哪里、何时记录日志、何时在事务内修改"，任何遗漏都会在崩溃后造成不可逆损坏。既然 PM 编程的安全不变量（内存分配、同步、指针安全）是普通易失编程的**严格超集**，且 Rust 已为易失编程提供静态保证，Corundum 的洞察是：**把 Rust 的类型系统当作强制 PM 不变量的工具**——用 autotrait（`PSafe`、`TxInSafe/TxOutSafe`）把"可持久类型/可跨事务类型"编码进类型，用"journal 对象只在事务内可得"约束修改时机，用"池类型作类型参数"杜绝跨池指针，从而把"运行时/人工保证"提升为"编译期类型保证"。
- 证据：§2.2 (P3) "Since the memory allocation, synchronization, and safety invariants that PM programming provides are a strict superset of those for conventional volatile programming, we can leverage Rust's safety guarantees to improve the safety of PM programming."; §3 (P3) 六设计目标。

---

## 6. Key Idea（1 句话）

因为 PM 安全不变量是易失编程安全不变量的严格超集，且 Rust 类型系统能静态强制后者，Corundum 用 Rust 的类型系统（autotrait 边界 + 池类型参数 + journal 对象约束）把 PM 安全属性编码进类型，使编译器在编译期静态阻止大多数 PM 编程 bug。

- 证据：Abstract (P1) "leverages Rust's type system to statically avoid most common PM programming bugs"; §3 (P3) "Corundum uses static checking (in almost all cases) to enforce key PM programming invariants."

---

## 7. Design Points（2–5 个技术贡献）

(1) **DP1 — 类型化持久池 + `PSafe` autotrait（Only-Persistent-Objects）**：每个池以"池类型" P 为类型参数绑定到某个 PM 文件；`PSafe` autotrait 声明哪些类型可安全持久（基本算术类型 + 其组成的 struct），引用/裸指针、外部状态类型（如文件句柄）为 `!PSafe`；所有持久智能指针/包装器以 `PSafe` 为类型边界，从而保证池内只有可安全持久对象、杜绝 PM→易失指针。
- 证据：§3.2 (P4) "Corundum identifies each memory pool with a pool type… all persistent types take a pool type as a parameter… Object… must implement the PSafe autotrait… Reference and raw pointers, and types that refer to state external to the program (e.g., file handles) are !PSafe."

(2) **DP2 — 事务与 journal 对象（Tx-Are-Atomic / Mutable-In-Tx-Only）**：所有对池的修改（含分配与根指针修改）都必须发生在 `P::transaction(|j|{...})` 内，事务获得绑定的 `Journal<P>` 对象；`TxInSafe/TxOutSafe` 约束事务可捕获/可返回的类型（易变可变引用/智能指针为 `!TxInSafe`，引用/指针为 `!TxOutSafe`），由此静态强制三个不变量：TX-No-Volatile-Mutability（事务不能改既有易变状态）、TX-Journal-Only（journal 只在事务内）、Mutable-In-Tx-Only（持久数据的可变引用只在事务内）。
- 证据：§3.3/§3.5 (P4-7) "All modifications to a Corundum pool occur within a transaction… Programs create transactions by passing an anonymous function to P::transaction()… The TxInSafe autotrait bounds the types a transaction can capture… This provides our first invariant: Invariant1 (TX-No-Volatile-Mutability)."

(3) **DP3 — 持久智能指针族（Ptrs-Are-Safe）**：提供 `Pbox/Prc/Parc/PWeak/VWeak`（动态分配）与 `PCell/PRefCell/PMutex`（内部可变性），一一对应 Rust 易失智能指针；差异在于：①每个类型以池类型为类型参数（不同池指针类型不同 → 跨池指针不可能）；②构造与可变访问都需 journal 对象（只能在事务内）。`VWeak` 是唯一允许在易失内存保存指向 PM 指针的类型（volatile weak pointer），可配合事务安全升级。
- 证据：§3.4 (P5-6) "With the exception of VWeak, they mirror Rust's volatile smart pointers… First, each type takes a pool type as a type parameter, so pointers that reside in different pools have different types. Second, their constructors and mutating accessors take a journal object as an argument."; Table 1 (P6)。

(4) **DP4 — 原子内存分配 + 引用计数内存管理（No-Acyclic-Leaks）**：分配只能通过 `Pbox/Prc/Parc` 构造（需 journal，故只能在事务内）；分配器（buddy system）原子提交/回滚事务内全部分配；`drop()` 中记录释放、事务提交时才真正回收。`Prc/Parc` 引用计数持久化（pclone 需 journal 并记录日志）；通过"事务原子性 + TX-No-Volatile-Mutability + 指针 !TxOutSafe"三重机制保证无环结构不漏（不能仅靠易失引用存活、不能逃逸事务）。
- 证据：§3.6/§3.7 (P7) "The only way to allocate persistent memory is by creating Pbox, Prc, or Parc instances… Logging occurs in drop()… Corundum extends Rust's reference-counting memory management system to prevent persistent memory leaks (in the absence of cycles) and multiple-frees."

(5) **DP5 — Stranded 类型（跨事务边界封锁）**：若类型同时 `!TxOutSafe`、`!Send`、`!PSafe`，则该类型实例无法逃出事务（事务不能返回它、不能存入池、不能传给另一线程、不能赋给易失变量）——这一"夹生类型"概念是封锁不安全状态跨越事务边界的统一机制。
- 证据：§3.3 (P5) "Corundum also uses the concept of a stranded type: If a type is !TxOutSafe, !Send, and !PSafe, then instances of that type cannot escape a transaction…"

---

## +1 System & Experiment（如何实现与评估）

**实现规模与形态**：Corundum 是一个 Rust crate，使用 Rust Nightly 1.52.0 的一些不稳定特性；提供四个抽象（池、事务、持久智能指针、原子分配）。评估平台：双 24 核 Cascade Lake 工程样片、384GB DRAM、3TB Intel Optane DC DIMM、Fedora 27 + Linux 4.13；对比 PMDK 1.8、Atlas、Mnemosyne（-O2）、go-pmem；Ext4-DAX 挂载 PM；用 clflushopt（未用非时间性存储）。开源（Apache v2.0，GitHub NVSL/Corundum）。
- 证据：§4.3 (P10) "dual 24-core Cascade Lake processors… 384 GB… of DRAM, and 3 TB… of Intel Optane DC DIMMs… We compared Corundum with PMDK 1.8, Atlas, Mnemosyne…"; §A.2 (P12) 开源信息。

**评估三轴**：
- 静态检查（§4.1）：Table 2 显示 Corundum 对六设计目标几乎全部为静态（S），仅 2 项 S/D；其他库多为 D/M/M（如 libpmemobj 多数为 M）。
- 易用性（§4.2）：Table 3 显示为链表/二叉树/HashMap 加持久性，Corundum（Rust）比 PMDK（C++）少很多行：LinkedList +19 (9.9%) vs +45 (30.8%)；Binary tree +12 (4.7%) vs +41 (19.7%)；HashMap +10 (6.1%) vs +42 (30.7%)。
- 性能（§4.4）：微基准（Table 5）——解引用 <1ns；首次写（需日志）~467ns（Optane）；分配 8B ~734ns、4kB ~1685ns；Parc 原子初始化 ~3508ns（比 Prc 慢因需记录计数）。负载（Figure 1）——BST/KVStore/B+Tree 与 PMDK、Atlas、Mnemosyne、go-pmem 相比几乎一样快、有时显著更快。可扩展性（Figure 2）——wordcount（MapReduce 风格）随线程数线性扩展。
- 证据：§4.4.1–4.4.3 (P10-11) 与 Table 4/5、Figure 1/2。

**局限**：不防高层逻辑错误（算法 bug）；部分检查是动态的（如 VWeak 悬垂解引用）；不防死锁；不支持 log-free 编程（许多高性能 PM 数据结构不会编译）；环形引用仍会泄漏（与 Rust Rc 一致）；依赖"不用 unsafe"与底层组件正确。
- 证据：§3.9 (P8) "Corundum does not attempt to protect against higher level errors… Corundum performs dynamic checks… Corundum does not prevent deadlock… Corundum is more restrictive than most existing PM libraries… Cyclic References… can leak memory."

---

## 证据台账速查（本文件引用定位）

| 核心点 | 主要证据定位 |
|---|---|
| Overview | Abstract (P1) |
| Big Background | §1/§2.1/§2.2 (P1-3) |
| Small Background | §5.1 (P11), Table 2 (P9) |
| Problems | §1 (P1), §2.1.2 (P2), §4.1 (P9) |
| Root Cause | §2.2 (P3), §3 (P3) |
| Key Idea | Abstract (P1), §3 (P3) |
| Design Points | §3.2–3.7 (P4-7), Table 1 (P6) |
| System & Experiment | §4.1–4.4 (P9-11), Table 2/3/4/5 (P9-10), Figure 1/2 (P11), §3.9 (P8) |
