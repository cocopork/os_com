# TLDR — Soft Updates: A Solution to the Metadata Update Problem in File Systems

**Authors:** Gregory R. Ganger, Marshall Kirk McKusick, Craig A. N. Soules, Yale N. Patt
**Venue:** ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000

## Overview
(1) Metadata updates in file systems suffer from a fundamental tension: integrity requires ordered writes, but synchronous writes proceed at disk speeds rather than processor/memory speeds, creating severe performance bottlenecks.
(2) The paper presents soft updates, a technique that tracks metadata update dependencies at per-field/per-pointer granularity, allowing dirty blocks to be written in any order by temporarily rolling back still-dependent updates before each write and restoring them afterward.
(3) The technique achieves performance within 5% of an ideal file system with no update ordering, while providing stronger integrity guarantees and reducing crash recovery time from minutes to under one second.

## Big Background
(1) The growing disparity between CPU performance and disk access times, combined with increasing main memory sizes, compels modern file systems to use aggressive write-back caching to avoid disk accesses.
(2) Metadata updates exhibit strong spatial and temporal locality and small sizes relative to disk access units, making them ideal candidates for write-back caching — if the integrity problem can be solved.
(3) The technology inflection point is that memory sizes have grown large enough to cache substantial amounts of dirty metadata, but the software mechanisms to safely defer metadata writes without expensive synchronous I/O had not been solved.

## Small Background
(1) Synchronous writes — used by most UNIX file systems including FFS, VMS, and DOS — sequence metadata updates by forcing each dependent write to disk before proceeding; the performance penalty is so severe that implementations routinely skip certain ordering constraints, sacrificing integrity.
(2) Write-ahead logging and shadow-paging group dependent updates into atomic operations by recording changes to a separate log or copy-on-write structure; they add 4–19% I/O overhead and require changes to on-disk formats.
(3) Block-level dependency tracking between cache buffers fails because cyclic dependencies form almost immediately in normal operation (e.g., creating file A in a directory requires inode→directory ordering while deleting file B requires the reverse), forcing fallback to synchronous writes.

## Problems
(1) Metadata operations (file creation, deletion, block allocation) forced to run at disk speeds rather than memory speeds due to synchronous write requirements.
(2) The performance cost drives implementers to deliberately violate integrity rules — not initializing newly allocated blocks (leaking old data), not protecting free space maps — compromising both security and correctness.
(3) Post-crash recovery via fsck requires minutes to hours of offline checking, growing proportionally with disk capacity.

## Root Cause
(1) Metadata blocks contain multiple independent structures (several inodes or directory entries), each with its own dependency chains.
(2) Tracking dependencies at the block level conflates independent update sequences into false cycles, making it impossible to safely write blocks in any order without synchronous writes.
(3) The constraint that must be relaxed is the granularity of dependency tracking: dependencies must be tracked per-field/per-pointer rather than per-block.

## Key Idea
(1) Track dependencies at the level of individual pointers and fields, not blocks, and use undo/redo — before writing a dirty block to disk, temporarily roll back any still-dependent updates in that block, then restore them after the write completes.
(2) This differs fundamentally from prior approaches which either accepted the block as the unit of ordering (leading to cycles) or added heavyweight atomicity mechanisms (logs, shadows) that rewrite the on-disk format.
(3) Because independent sequences remain independent and blocks can be written in any order, cyclic dependencies are eliminated as a concept, enabling safe and aggressive write-back caching.

## Design Points
(1) Per-field dependency tracking: maintain before/after values and dependency lists for each individual metadata update (e.g., setting a block pointer, adding a directory entry), indexed for efficient lookup by block and cross-referenced for dependent updates.
(2) Undo/redo on write: when flushing a dirty metadata block, nullify any pointer fields with pending dependencies (making the block consistent with current on-disk state), write it, then restore the nullified fields — all while holding a lock to prevent applications from seeing the intermediate state.
(3) Deferred resource deallocation: when removing a file or freeing blocks, immediately nullify the in-memory pointer but defer marking the resource as free until after the nullifying block write completes; recently allocated resources whose pointers haven't reached disk can be immediately freed.
(4) Background processing split: simple dependency cleanup runs in the disk I/O completion interrupt handler; work that might block (requiring locks or uncached disk reads) is deferred to the syncer daemon.
(5) Dependency-aware write-back scheduling: flush non-dependent blocks (bitmaps, data) first, then metadata blocks that previously had dependencies, reducing "useless" writes (blocks written with pending dependencies that get immediately redirtied) by over 75%.

## System & Experiment
(1) Implemented in ~1800 lines of C for the SVR4 research prototype, later production-hardened in FreeBSD/NetBSD/OpenBSD/BSDi 4.4BSD FFS with no on-disk format changes.
(2) Evaluated on 300MHz Pentium II with 128MB RAM against three baselines: No Order (async everything, upper bound), Conventional (synchronous metadata writes), and Logging-FFS (write-ahead logging), using microbenchmarks (create/read/delete 2KB–4MB files), Postmark, Sdet, and real mail server data.
(3) Postmark: 3.7× faster than Conventional (170 vs 45 tx/sec); Sdet: 6–8× faster; mail server: 70% fewer disk writes; recovery time: 0.35s vs 150s for fsck; 4–19% better than write-ahead logging.
