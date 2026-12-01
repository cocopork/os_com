---
type: Research
title: "Endurable Transient Inconsistency in Byte-Addressable Persistent B+-Tree"
description: "仅基于摘要与引言的中文速读"
tags: [paper-extract, persistent-memory, B-tree, crash-consistency]
status: draft
level: TLDR
generated: { by: paper-extract, at: "2026-10-20" }
sources:
  - id: src-1
    resource: "E:/GGBoy/HSSL/Project/Ant/AchillesFS/relate_works/FAST&FAIR.pdf"
    title: "Endurable Transient Inconsistency in Byte-Addressable Persistent B+-Tree"
    retrieved: "2026-10-20"
---

# TLDR

**Source:** FAST 2018, pp.187–200。此文件仅依据 Abstract 与 §1（PDF pp.2–3），不引入后续设计或实验细节。

## Overview
(1) 本文让持久内存上的 B+ 树通过 FAST 与 FAIR 执行原地移位和重平衡，避免昂贵的更新日志与整块复制。
(2) 关键在于接受可识别、可容忍的中间状态，让读取在更新未完成时仍能解释树内容。

## Big Background
(1) 字节可寻址 PM 允许使用内存访问方式实现持久数据结构，传统磁盘页面级假设需要重审。
(2) 8-byte 原子写与 cache-line 传输粒度不一致，使多字段树更新可能在崩溃后只保留一部分。

## Small Background
(1) 既有 PM B+ 树使用追加布局、额外元数据，或将内部节点保留在 DRAM 来降低维护成本。
(2) 这些选择分别牺牲有序访问的局部性，或需要重启后重建；作者希望保留 B+ 树本身的访问优势。

## Key Idea
(1) 将“更新期间必须维持完整物理一致性”改为“每一步都保留可由读取正确解释的状态”。
(2) 相邻重复指针提供识别未完成更新的线索，使中间状态的处理进入读协议，而不完全依赖日志恢复。

## Design Points
(1) FAST 将节点内有序数组移位组织成可容忍的状态转换，降低持久化控制开销。
(2) FAIR 将这一思路扩展到原地重平衡，减少结构变化对日志的依赖。
(3) 通过让读者容忍写者的中间状态，支持不等待写者完成的读取；这不是对完整事务隔离的声明。

## Implications
(1) 可持久化数据结构的设计空间不仅包括日志和 COW，也包括对更新顺序与读者解释规则进行共同设计。
(2) 本文摘要报告相对已有持久索引的性能优势，但量化结果与适用条件应查阅 L0 和原文实验部分。
