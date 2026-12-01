# ASTERINAS: A Linux ABI-Compatible, Rust-Based Framekernel OS with a Small and Sound TCB — TL;DR

**Venue:** 2025 USENIX Annual Technical Conference (ATC 2025)
**Authors:** Yuke Peng、Hongliang Tian（co-first）、Junyang Zhang、Ruihan Li、Chengjun Chen、Jianfeng Jiang、Jinyi Xian、Xiaolin Wang、Chenren Xu、Diyu Zhou、Yingwei Luo、Shoumeng Yan、Yinqian Zhang（南科大/蚂蚁集团/北大/中关村实验室）
**范围：** 仅 Abstract + §1 Introduction（hls-L0 为全文分解）

---

## 一句话 TL;DR

ASTERINAS 是 Linux ABI 兼容、基于 Rust 的框架内核（framekernel）OS——用语言级特权分离把低层 unsafe 集中封装进最小特权框架（OSTD，TCB），其余全部功能（含驱动）用纯 safe Rust 编写，以仅约 14.0% 的 TCB 实现内存安全的健全性与最小性，性能与 Linux 相当。

---

## Abstract 分解

(1) 问题：如何构建一个功能丰富、通用、基于 Rust、且内存安全 TCB 最小且健全的 OS？既有 Rust 基 OS 因在内核开发中不当使用 unsafe Rust 而不足（Table 1 显示 unsafe 广泛用于 Linux/Tock/RedLeaf/Theseus 的 crates）。
- 原文线索："How can one build a feature-rich, general-purpose, Rust-based operating system (OS) with a minimal and sound Trusted Computing Base (TCB) for memory safety? Existing Rust-based OSes fall short due to their improper use of unsafe Rust in kernel development."

(2) 方案：提出新颖 OS 架构"框架内核（framekernel）"，实现 Rust 的全部潜力以达成内核内特权分离（intra-kernel privilege separation），确保 TCB 最小性与健全性。提出 OSTD——精简的 safe Rust OS 开发框架；以及 ASTERINAS——用 OSTD 完全以 safe Rust 实现的 Linux ABI 兼容框架内核 OS。
- 原文线索："we propose a novel OS architecture called framekernel that realizes Rust's full potential to achieve intra-kernel privilege separation, ensuring TCB minimality and soundness. We present OSTD, a streamlined framework for safe Rust OS development, and ASTERINAS, a Linux ABI-compatible framekernel OS implemented entirely in safe Rust using OSTD."

(3) 结果：支持 210+ Linux 系统调用，性能与 Linux 相当，内存安全 TCB 仅约 14.0% 的代码库——这些结果凸显框架内核架构在构建安全高效 OS 上的实用性与益处。
- 原文线索："Supporting over 210 Linux system calls, ASTERINAS delivers performance on par with Linux, while maintaining a minimized, memory-safety TCB of only about 14.0% of the codebase. These results underscore the practicality and benefits of the framekernel architecture in building safe and efficient OSes."

---

## Introduction 分解（为何需要 ASTERINAS）

(1) C 内存安全困境与 Rust 兴起：三十年防御 C 内存安全 bug 仍未达真正内存安全（CrowdStrike 事故中数百万 PC 因驱动越界访问崩溃；C 系统软件 60–70% 漏洞源于内存安全）。Rust 通过所有权/借用/生命周期提供内存安全（免 GC），被视为 C/C++ 潜在继任者；Linux 官方采纳 Rust 为第二语言（RFL），Tock/RedLeaf/Theseus 等从零构建的 Rust 内核展示其潜力。但采纳 Rust 不足以保证安全——Rust OS 必须包含 unsafe 代码，因为内核所需的低层控制无法被编译器静态验证。
- 原文线索："Despite three decades of research… achieving true memory safety remains elusive… Rust offers memory safety guarantees through innovative language features… Many now see Rust as a potential successor to C and C++… While adopting Rust is a significant step… this is insufficient on its own since Rust-based OSes must include unsafe Rust code."

(2) unsafe 滥用与挑战：尽管 Rust 团队出书讲解"unsafe Rust 的暗黑艺术"，开发者仍易误用（RustSec 数据库记录数百个 unsafe 误用 bug）。两个公认最佳实践是"少用 unsafe"与"把 unsafe 封装进安全抽象"，但既有 Rust OS 内核常不达标——unsafe-utilizing crates 占 Linux/Tock/RedLeaf/Theseus 全部 crates 的 55%/93%/62%/32%（Table 1）。作者质疑 unsafe（尤其在设备驱动中，占成熟 OS 代码库 70%）是否真有必要，提出：能否构建几乎完全用 safe Rust 的通用 Rust OS 内核？
- 原文线索："developers are still prone to misusing it, and the RustSec Advisory Database has recorded hundreds of bugs stemming from unsafe misuse… we have found that existing Rust-based OS kernels often fall short of these standards… we challenge the necessity of unsafe in device drivers… we pose the question: is it possible to build a feature-rich, general-purpose, Rust-based OS kernel almost entirely in safe Rust?"

(3) 框架内核与三贡献：引入 framekernel（§3）——整个 OS 在单一地址空间（如单体内核）用 Rust 实现，逻辑分为特权 OS 框架（类似微内核、唯一允许 unsafe、封装全部低层硬件操作）与去特权 OS 服务（必须纯 safe Rust，含驱动）；框架最小化 TCB 且无硬件隔离额外开销，故"结合单体内核与微内核之利"。通过系统化识别"敏感 OS 资源"（可被误编程/误用以危及内存安全、即使 safe Rust 也如此）强制语言级特权分离：敏感资源留框架（健全性）、不敏感资源移出去特权服务（最小性）。三贡献：提出 framekernel 架构；开发 OSTD 框架；开发 ASTERINAS（Linux ABI 兼容、高度优化）。评估（§6）三维度：性能、TCB 大小、健全性——LMbench 归一化 1.08、Nginx/Redis/SQLite 归一化 1.17/1.31/0.85；TCB 14.0% vs Tock 43.8%/Theseus 62.4%/RedLeaf 66.1%；开发 KERNMIRI 系统检测 OSTD 安全问题的健全性工具。
- 原文线索："We introduce framekernel… a novel OS architecture designed to achieve a minimal and sound TCB… Only the privileged framework is allowed to use unsafe, while the de-privileged services must be written in safe Rust completely… a framekernel combines the benefits of both a monolithic kernel and a microkernel… We enforcethis language-based, intra-kernel privilege separation by systematically identifying sensitive OS resources… Contributions: We propose framekernel… We develop OSTD… We develop ASTERINAS… We conduct extensive evaluations."

---

## 结论性定位（与后文关系的预告，不展开）

ASTERINAS 的核心是"框架内核 = 语言级特权分离"：把 unsafe 集中到最小特权框架（OSTD），其余用纯 safe Rust。正文将先讲背景与动机（§2：Rust 安全机制、RFL 教训、净室 Rust OS 局限），再讲框架内核架构（§3：资源敏感/不敏感划分）、OSTD（§4：安全抽象、untyped memory、十条不变量、安全策略注入）、ASTERINAS（§5：实现与优化），最后评估（§6：性能/TCB/健全性）。
