---
type: Research
title: "CONVEROS: condensed summary"
description: "A practical workflow for finding Rust OS concurrency bugs with layered TLA+ specifications and implementation trace validation."
tags: [paper-extract, operating-systems, rust, model-checking, concurrency, asterinas]
status: draft
level: TLDR
generated: { by: paper-extract, at: 2026-11-27 }
sources:
  - id: converos-atc25
    resource: /mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild/docs/os_com_implementation/references/Converos.pdf
    title: "CONVEROS: Practical Model Checking for Verifying Rust OS Kernel Concurrency"
    retrieved: 2026-11-27
---

# TLDR - CONVEROS: Practical Model Checking for Verifying Rust OS Kernel Concurrency

**Authors:** Ruize Tang, Minghua Wang, Xudong Sun, Lin Huang, Yu Huang, and Xiaoxing Ma  
**Venue:** USENIX ATC 2025

## Overview

(1) CONVEROS is a practical model-checking methodology for synchronization primitives and thread-safety-critical modules in the Rust-based Asterinas OS.

(2) It combines layered and mixed-granularity PlusCal/TLA+ specifications with incremental validation of execution traces collected from real Rust code.

(3) Applied to 12 modules, it found 20 confirmed bugs with approximately four person-months of engineering and specification effort.

## Big Background

(1) Rust ownership prevents many memory-safety errors and data races in safe code, but an OS still requires unsafe code and remains vulnerable to concurrency design errors.

(2) Deadlocks, livelocks, starvation, lost wakeups, and functional violations depend on rare interleavings that testing cannot reliably exclude.

(3) Model checking can systematically explore bounded concurrent state spaces, but applying it directly to a rapidly evolving OS implementation is expensive and error-prone.

## Small Background

(1) TLA+ expresses concurrent systems as state machines and checks safety and liveness properties; PlusCal provides a more familiar imperative syntax.

(2) Multi-grained specifications reduce state explosion by combining detailed target modules with abstracted verified dependencies.

(3) Trace validation checks whether implementation executions are permitted by a specification, but conventional approaches expect accurate ordering and sufficiently complete logs.

## Problems

(1) Fine-grained implementation specifications are faithful but do not scale, while coarse specifications can omit the interleavings that contain bugs.

(2) Specification mistakes and code evolution can invalidate model-checking conclusions unless conformance is repeatedly checked.

(3) Shared-memory event ordering is difficult to log accurately, and instrumenting every low-level action imposes substantial effort and can perturb execution.

## Root Cause

(1) Design intent, implementation behavior, and runtime observations exist at different abstraction levels and granularities.

(2) A single specification cannot simultaneously remain small, faithful to low-level Rust behavior, and easy to keep synchronized with changing code.

(3) Practical verification therefore requires an incremental bridge among abstract properties, detailed models, and incomplete implementation traces.

## Key Idea

(1) Verify OS concurrency incrementally with high/low-level and fine/coarse-grained specifications, while continuously validating implementation traces against those specifications.

(2) Missing-event inference allows the model checker to reconstruct unlogged or ambiguously ordered actions instead of requiring complete synchronized logging.

(3) Counterexamples are converted into executable tests to distinguish genuine code bugs from specification or instrumentation discrepancies.

## Design Points

(1) Write high-level specifications for intended API behavior and low-level specifications that preserve implementation details and potential bugs.

(2) Compose fine-grained target modules with coarse-grained verified dependencies under an interaction-preserving rule.

(3) Automate trace-specification generation, infer missing events, diagnose unmatched trace prefixes, and align instrumentation granularity incrementally.

## System & Experiment

(1) CONVEROS verified 3,965 lines across 12 Asterinas concurrency modules with 3,032 lines of specification.

(2) The evaluated modules include locks, futexes, semaphores, file locks, a lock-free pipe, page-table locking, and TTY lock usage.

(3) Nine bugs were directly exposed by model checking and eleven more arose during diagnosis; all were confirmed, with fourteen fixed at publication time.
