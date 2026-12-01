# Corundum: Statically-Enforced Persistent Memory Safety — TL;DR

**Venue:** ASPLOS 2021 · **Authors:** Morteza Hoseinzadeh, Steven Swanson (UC San Diego)
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

Corundum 是一个 Rust 库（crate），利用 Rust 类型系统在编译期**静态**阻止大多数持久内存（PM）编程 bug，使程序员可以用惯用 Rust 构造安全地开发持久数据结构，且性能与 Intel PMDK、HP Atlas、Mnemosyne、go-pmem 相当或更好。

---

## Abstract 分解

(1) PM 编程挑战：PM 让复杂数据结构可在系统故障后存活，但也把内存管理、锁、指针安全等常见问题与 PM 特有 bug（日志、恢复）叠加在一起，任何失误都会损坏数据、泄漏资源或阻止崩溃恢复；现有 C/C++/Java/Go 的 PM 库要求程序员学会并完美应用复杂规则，产生数据破坏性 bug 的机会很多。
- 原文线索："Programming for PM is challenging… A misstep in any of these areas can corrupt data, leak resources, or prevent successful recovery after a crash."

(2) Corundum 方案：一个基于 Rust 的库，提供惯用的 PM 编程接口，**利用 Rust 的类型系统静态避免大多数常见 PM 编程 bug**；让程序员用熟悉的 Rust 构造开发持久数据结构并确信其无此类 bug。
- 原文线索："leverages Rust's type system to statically avoid most common PM programming bugs."

(3) 性能结论：已实现 Corundum，性能与 Intel 广泛使用的 PMDK、HP 的 Atlas、Mnemosyne、go-pmem 相当或更好。
- 原文线索："its performance to be as good as or better than Intel's widely-used PMDK library, HP's Atlas, Mnemosyne, and go-pmem."

---

## Introduction 分解（为何需要 Corundum）

(1) PM 的潜力与代价：PM 是自 1970 年代初 DRAM 以来内存层级首个新内存技术，带来更大容量、更低延迟、更高带宽与统一的持久/易失编程模型；但它需要内存控制器/ISA 支持、新操作系统设施，并把大量新负担压在程序员身上——常见错误（内存泄漏、悬垂指针、并发 bug、结构损坏）在 PM 上是**永久性**的（重启不消散），还引入新错误（忘记记录日志、持久结构创建指向易失内存的指针），前者在恢复时显现、后者本身不安全（重启后悬垂）。
- 原文线索："Common errors like memory leaks, dangling pointers, concurrency bugs, and data structure corruption have permanent effects (rather than dissipating on restart)."

(2) Rust 作为答案的由来：Rust 的类型系统、标准库与借用检查器让编译器静态阻止数据竞争、同步错误与多数内存分配错误，且生成代码性能与 C/C++ 相当；Rust 还易于以惯用方式自建与语言无缝集成的智能指针，并使数据修改显式、可控——因此合理采用"最有效的内存与并发错误规避机制"来应对 PM 编程。
- 原文线索："The Rust programming language provides programming language-based mechanisms to avoid a host of common memory and concurrency errors… performance of the resulting machine code is comparable with that of compiled C or C++."

(3) Corundum 的独特主张：Corundum 提供基本 PM 编程设施（打开/映射持久内存池）与持久软件事务内存接口（原子更新），**独特之处在于几乎全部用静态检查强制关键 PM 编程不变量**：①阻止跨非易失内存区域（池）的不安全指针及从池指向易失内存的指针；②确保程序只在事务内修改持久内存并记录日志；③在多个独立池存在时阻止多数持久内存分配错误（悬垂指针、重复释放）。作者强调强类型系统对 PM 编程的好处，并通过与现有库的定量/定性对比发现 Corundum 提供更强保证且不慢于多数库，还指出若干可让 Corundum 更强大的 Rust 改进。
- 原文线索："Uniquely, Corundum uses static checking (in almost all cases) to enforce key PM programming invariants:… Corundum prevents the creation of unsafe pointers between non-volatile memory regions (or 'pools') and pointers from those pools into volatile memory… ensures that programs only modify persistent memory within transactions and that they log all updates to persistent state… prevents most persistent memory allocation errors…"

---

## 结论性定位（与后文关系的预告，不展开）

Corundum 的核心主张是"静态、编译期、由类型系统强制"的 PM 安全，这使其区别于依赖动态检查/手动/GC 的既有库（PMDK、NV-Heaps、Mnemosyne、Atlas、go-pmem 等）；论文正文将用六设计目标、四个抽象（池/事务/持久智能指针/原子分配）与三轴评估（静态检查、易用性、性能）来支撑这一主张。
