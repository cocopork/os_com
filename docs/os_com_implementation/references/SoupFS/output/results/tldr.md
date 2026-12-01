---
type: Research
title: "SoupFS: condensed summary"
description: "SoupFS replaces synchronous metadata flushing with semantic soft updates over pointer-based latest and consistent NVM views."
tags: [paper-extract, file-systems, persistent-memory, soft-updates]
status: draft
level: TLDR
generated: { by: paper-extract, at: 2026-11-27 }
sources:
  - id: soupfs-atc17
    resource: /mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild/docs/os_com_implementation/references/SoupFS.pdf
    title: "Soft Updates Made Simple and Fast on Non-volatile Memory"
    retrieved: 2026-11-27
---

# TLDR - Soft Updates Made Simple and Fast on Non-volatile Memory

**Authors:** Mingkai Dong and Haibo Chen  
**Venue:** USENIX ATC 2017

## Overview

(1) SoupFS addresses the high critical-path cost of preserving NVM file-system metadata consistency with synchronous cache-line flushes.

(2) It keeps an up-to-date latest view and an always-persistent consistent view, tracks changes as semantic file-system operations, and advances the consistent view asynchronously.

(3) Its Linux implementation reports up to 80% lower system-call latency, up to 89% higher Filebench throughput, and 50% higher Postmark throughput than the evaluated NVM file systems.

## Big Background

(1) Byte-addressable NVM offers persistence with near-memory access latency and lets file systems bypass the conventional page-cache and block-I/O path.

(2) The persistence boundary moves to the CPU cache: cache-line eviction is hardware controlled, and ordering memory visibility does not by itself guarantee that data reached NVM.

(3) As NVM approaches memory speed, cache flushes, fences, and software metadata bookkeeping become dominant rather than storage-device latency.

## Small Background

(1) Traditional soft updates reduce synchronous disk writes by tracking dependencies among delayed metadata updates, but block sharing creates cycles and complex rollback/forward logic.

(2) Existing NVM file systems preserve ordering by eagerly flushing critical cache lines, which increases system-call latency.

(3) SoupFS revisits soft updates at pointer granularity, where NVM can represent individual objects and references without forcing dependencies through opaque disk blocks.

## Problems

(1) A file system cannot rely on CPU-cache residency, so unexpected eviction can persist a new reference before its target is initialized.

(2) Block-oriented directory organization creates false dependencies and cycles among otherwise independent entries.

(3) Delayed writes force dependency tracking in the file system to coordinate with content-oblivious enforcement in the page cache.

## Root Cause

(1) File-system consistency dependencies are semantic and pointer-granular, while conventional persistence and delayed-write mechanisms operate on blocks or pages.

(2) Existing systems either retain the resulting dependency machinery or force updates synchronously to NVM.

(3) Exploiting byte-addressable NVM requires separating the view used by current operations from the view guaranteed to survive a crash.

## Key Idea

(1) Share persistent objects between a latest and a consistent view, but use different routing pointers so asynchronous persistence cannot corrupt the crash-safe view.

(2) This replaces block-level rollback and generic dependency records with object-level semantic operations.

(3) System calls can update the latest view without waiting for NVM persistence, while background work advances the consistent view in dependency order.

## Design Points

(1) Organize directories and allocation metadata in NVM-native structures that expose pointer-level dependencies.

(2) Use pointer-based dual views that share initialized objects while separating volatile latest pointers from persistent consistent pointers.

(3) Track and enforce four semantic operation classes: directory insertion, directory removal, file-size change, and attribute change.

## System & Experiment

(1) SoupFS is implemented as a POSIX-compliant Linux file system for NVM.

(2) The paper compares it with PMFS and NOVA using system-call microbenchmarks and Filebench/Postmark macrobenchmarks under multiple NVM-latency configurations.

(3) The headline result is up to 80% lower file-system system-call latency, with throughput improvements of up to 89% in Filebench and 50% in Postmark.
