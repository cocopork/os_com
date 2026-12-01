---
type: Research
title: "HUNTER: condensed summary"
description: "HUNTER removes PM metadata persistence from foreground operations and relies on background synchronization plus flush-on-fail recovery."
tags: [paper-extract, file-systems, persistent-memory, crash-consistency, flush-on-fail]
status: draft
level: TLDR
generated: { by: paper-extract, at: 2026-11-27 }
sources:
  - id: hunter-tcad24
    resource: /mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild/docs/os_com_implementation/references/Hunter.pdf
    title: "Delaying Crash Consistency for Building a High-Performance Persistent Memory File System"
    retrieved: 2026-11-27
---

# TLDR - Delaying Crash Consistency for Building a High-Performance Persistent Memory File System

**Authors:** Yanqi Pan, Hao Huang, Yifeng Zhang, Wen Xia, Xiangyu Zou, and Cai Deng  
**Venue:** IEEE TCAD, 2024

## Overview

(1) HUNTER addresses the PM bandwidth lost to small, random metadata writes required by strict crash consistency.

(2) It keeps an up-to-date DRAM view and a persistent PM view, decouples their resource management, and advances PM state asynchronously through per-file operation queues.

(3) Flush-on-fail hardware supplies a residual energy window for draining pending metadata during power failure; the paper reports 1.35-7.51x throughput over existing PM file systems.

## Big Background

(1) Persistent memory combines byte addressability, non-volatility, and near-memory latency, allowing file systems to bypass the conventional block stack.

(2) PM exposes a memory interface but retains coarse internal storage and buffering, so small random writes use its bandwidth inefficiently.

(3) As raw I/O becomes faster, metadata ordering, logging, allocation, and software synchronization dominate end-to-end performance.

## Small Background

(1) NOVA reduces journal double writes through metadata-only logging but retains ordered log updates and garbage-collection costs.

(2) SplitFS and HTMFS relax persistence ordering through checksums or special hardware, but retain synchronization or platform constraints.

(3) SoupFS simplifies soft updates through latest and consistent views, yet shared indexes and resources can still couple background persistence to foreground access.

## Problems

(1) Immediate metadata persistence wastes PM bandwidth and extends every foreground operation.

(2) Simply moving updates to background threads leaves spatial and temporal dependencies between the latest and consistent views.

(3) Explicit synchronization and failure-time flushing must process all pending state fast enough to preserve strict integrity within a bounded energy window.

## Root Cause

(1) Existing PM file systems equate operation completion with immediate synchronization of current metadata into the persistent view.

(2) Their shared allocators, indexes, and reclamation state prevent the current and persistent views from advancing independently.

(3) Delayed consistency becomes useful only if resource ownership is separated and pending metadata can be aggregated into PM-friendly writes.

## Key Idea

(1) Decouple resource management across current and persistent views, then delay metadata consistency until background checkpoints, `fsync()`, or a flush-on-fail event.

(2) Unlike a shared dual-view design, foreground allocation and indexing do not wait for persistent deallocation and index maintenance.

(3) This converts per-operation random metadata persistence into asynchronous, locality-aware batches while preserving a path to strict integrity.

## Design Points

(1) Manage inode numbers, PM data space, and file indexes per core in DRAM; allocate in the latest view and defer deallocation to the consistent view.

(2) Represent file-system mutations as operation nodes in per-file queues processed by assigned background workers.

(3) Use collaborated synchronization to include routing context in operation nodes and minimize random persistent-list updates.

## System & Experiment

(1) HUNTER is implemented in Linux 5.1.0 as a POSIX-compliant PM file system.

(2) The study uses microbenchmarks, application workloads, and real traces, comparing against PMFS, NOVA, SplitFS, SoupFS, and DAX file systems.

(3) HUNTER reaches 62%-93% of measured PM bandwidth, and its tested failure flushes complete in under 500 ms versus the assumed 1-second FoF window.
