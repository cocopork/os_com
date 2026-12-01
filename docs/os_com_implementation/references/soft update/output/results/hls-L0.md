# HLS-L0: Core Points Decomposition — Soft Updates

**Paper:** Soft Updates: A Solution to the Metadata Update Problem in File Systems
**Authors:** Gregory R. Ganger, Marshall Kirk McKusick, Craig A. N. Soules, Yale N. Patt
**Venue:** ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000, Pages 127–153

---

## 1. Overview

The paper presents **soft updates**, an implementation technique for low-cost sequencing of fine-grained updates to write-back cache blocks in file systems. Soft updates tracks dependencies among metadata updates at a per-field/per-pointer granularity and enforces these dependencies, via update sequencing, as dirty metadata blocks are written back to disk. When a dirty block is to be written, any still-dependent updates within it are temporarily rolled back before the write and rolled forward afterward, ensuring the on-disk image is always internally consistent. The technique has been incorporated into the 4.4BSD fast file system (FFS) used in FreeBSD, NetBSD, OpenBSD, and BSDI. It enables disk-based file systems to achieve memory-based file system performance while providing stronger integrity and security guarantees (e.g., guaranteed block initialization) and higher availability (crash recovery in less than one second).

**Evidence:** Abstract (P1 L10–14): "Soft updates is an implementation technique for low-cost sequencing of fine-grained updates to write-back cache blocks... a file system can safely use delayed writes for almost all file operations." Introduction (P3 L42–46): "With soft updates, the cost of maintaining integrity is low, and disk-based file system performance can be within a few percent of a memory-based file system's performance."

---

## 2. Big Background

The growing disparity between processor performance and disk access times, combined with increasing main memory sizes, compels high-performance file systems to aggressively employ caching techniques to avoid disk accesses and hide disk latencies. Metadata updates are characterized by strong spatial and temporal locality and by small sizes relative to the units of disk access, making write-back caching the ideal strategy: it combines multiple updates into a much smaller quantity of background disk writes. However, the integrity requirements of metadata — no dangling pointers to uninitialized space, no ambiguous resource ownership, no leaked resources — traditionally force synchronous writes that proceed at disk speeds rather than processor/memory speeds, creating a fundamental tension between performance and correctness.

**Evidence:** Introduction (P2 L33–34): "From a performance standpoint, recent and predicted future technology trends result in a growing disparity between processing performance and disk access times. This disparity, combined with increasing main memory sizes, dictates that high-performance file systems aggressively employ caching techniques." Introduction (P2 L31–32): "To be useful for persistent storage, a file system must maintain the integrity of its metadata in the face of unpredictable system crashes."

---

## 3. Small Background

Prior solutions to the metadata update problem each have significant limitations:

- **Synchronous writes** (used by VMS, DOS, and most UNIX file systems): metadata updates proceed at disk speeds, creating a severe performance penalty. Many implementations choose to ignore certain update dependencies (e.g., block initialization, free map consistency) to reduce this penalty, sacrificing integrity and security. (P4 L67–68)

- **Nonvolatile RAM (NVRAM)**: eliminates the need for update ordering by ensuring the in-memory state survives crashes. However, it requires special hardware (cost), is only available on equipped systems, incurs data movement overheads, and complicates disaster recovery since both NVRAM and disk are needed. (P4–5 L69–75)

- **Atomic updates via write-ahead logging or shadow-paging**: groups dependent updates into atomic operations by augmenting on-disk state with recovery information. These approaches change on-disk structures (problematic for systems with a large installed base) and incur 4–19% performance degradation from extra log I/O. (P5 L76–77)

- **Scheduler-enforced ordering**: passes sequencing restrictions to the disk scheduler but cannot handle delayed writes (requests not yet visible to the scheduler) or prevent dependency cycles among pending requests. (P5 L78–79)

- **Interbuffer dependency tracking**: tracks dependencies at the buffer/block level but suffers from frequent cyclic dependencies (e.g., creating file A requires inode→directory ordering, while deleting file B requires the opposite), forcing fallback to synchronous writes. (P6 L83–84)

**Evidence:** Section 2.1 (P4–6 L67–84): full discussion of each prior approach and its limitations.

---

## 4. Problems

1. **Performance**: Synchronous metadata writes proceed at disk speeds, not processor/memory speeds, creating a severe bottleneck for metadata-intensive workloads (e.g., file creation/deletion). (P4 L67–68)

2. **Integrity and Security**: The performance penalty of synchronous writes is so high that many real-world implementations deliberately ignore certain update dependencies — for example, not initializing newly allocated disk blocks before attaching them to a file (exposing previously deleted file data), and not protecting free block/inode map consistency (relying on fsck to reconstruct them after crashes). (P4 L68)

3. **Availability**: Crash recovery via fsck requires lengthy offline checking. As disk capacities grow, fsck times increase proportionally, leading to extended downtime after system failures. (P4 L68)

**Evidence:** Introduction (P1 L10–11): "Metadata updates... have consistently been identified as a source of performance, integrity, security, and availability problems for file systems."

---

## 5. Root Cause

The fundamental bottleneck is **the granularity mismatch between dependency tracking and metadata block structure**. When dependencies are tracked at the block level, cyclic dependencies form almost immediately because each metadata block (e.g., an inode block or directory block) contains multiple independent structures with different dependency requirements. For instance, creating file A (which allocates an inode) requires the inode block to be written before the directory block, while deleting file B (which frees an inode) in the same directory requires the directory block to be written before the inode block — creating a cycle when tracked at the block level. This granularity problem forces systems to either (a) use synchronous writes to break cycles, (b) ignore dependencies entirely, or (c) use heavyweight atomic update mechanisms that add I/O overhead. The root cause is not that update ordering is inherently expensive, but that **coarse-grained tracking conflates independent update sequences into false dependency cycles**.

**Evidence:** Section 3.1 (P7 L107): "Like false sharing in multiprocessor caches, these difficulties relate to the granularity of the dependency information. The blocks that are read from and written to disk often contain multiple structures... each of which generally contains multiple dependency-causing components." Figure 1 (P8) explicitly demonstrates how create+delete in the same directory creates a cyclic dependency at the block level.

---

## 6. Key Idea

Track metadata update dependencies at the granularity of **individual fields and pointers** rather than blocks, and use a **temporary undo/redo mechanism**: when writing a dirty metadata block to disk, first roll back any still-dependent updates within that block (making it consistent with the current on-disk state), perform the write, then restore the rolled-back updates — so the disk always sees a consistent image, applications always see the most current copies, and dependency cycles are eliminated because independent sequences remain independent.

**Evidence:** Introduction (P2–3 L35–41): "The soft updates mechanism tracks dependencies among updates to cached copies of metadata and enforces these dependencies... on a per-pointer basis and allows blocks to be written in any order. Any still-dependent updates in a metadata block are rolled-back before the block is written and rolled-forward afterward. Thus, dependency cycles are eliminated as an issue."

---

## 7. Design Points

1. **Per-field dependency tracking with before/after versions**: For each metadata update (e.g., setting a block pointer, adding a directory entry), maintain "before" and "after" values together with a list of updates on which this update depends. This is an in-memory log of update dependencies indexed and cross-referenced for efficiency. (P7–8 L108–109, P8 L115–116)

2. **Undo/redo on block write**: Before writing a dirty metadata block to disk, temporarily undo any updates within it that have unsatisfied dependencies (e.g., nullify an unsafe block pointer). Lock the block during the write so applications cannot see the rolled-back state. After the write completes, restore the undone updates before unlocking. (P7–8 L108–109)

3. **Deferred updates for resource deallocation**: When freeing resources (blocks, inodes), immediately nullify the in-memory pointers but defer marking the resource as free until after the nullified pointer reaches stable storage. This avoids the risk of reusing a resource whose old pointer is still on disk. For recently allocated resources whose pointers haven't reached disk yet, immediate deallocation is safe. (P10 L191–192, P11 L195–198)

4. **Background processing for non-ISR-safe work**: Simple dependency maintenance (e.g., updating dependency lists) is done in the disk I/O completion interrupt service routine. Tasks that could block (require locks or uncached disk reads) are deferred to the syncer daemon, which processes them when it next awakens. (P10 L170–171)

5. **Dependency-aware write-back prioritization**: To reduce "useless" writes (blocks written with pending dependencies that are immediately redirtied by the roll-back), the syncer daemon prioritizes flushing non-dependent blocks (bitmaps, data blocks) first, waiting for them to complete before flushing metadata blocks that previously had pending dependencies. The cache reclamation code avoids selecting blocks with pending dependencies for eviction. (P15 L256–259)

**Evidence:** Section 3.1–3.5 (P7–16) provides detailed descriptions of each design point.

---

## +1. System & Experiment

**Implementation**: Originally 1800 lines of commented C code as a research prototype (SVR4), later transitioned to production-quality code in 4.4BSD FFS (FreeBSD, NetBSD, OpenBSD, BSDI). No changes to on-disk metadata structures required. (P13 L229–231, P3 L45–46)

**Experimental setup**: 300MHz Pentium II, 128MB RAM, two 4.5GB Quantum Viking disks (Fast SCSI-2, 7200 RPM). FreeBSD 4.0. Three configurations compared: (1) No Order (upper bound — async writes for all metadata, ignores ordering), (2) Conventional (default FFS — synchronous writes for metadata ordering), (3) Soft Updates. Also compared against Logging-FFS (write-ahead logging). (P16–17 L290–291)

**Key results**:
- Create microbenchmark: Soft Updates within 5% of No Order, >2× better than Conventional (P18)
- Delete microbenchmark: Soft Updates dramatically outperforms both, as it pushes actual deallocation to background (P18)
- Postmark: Soft Updates 170 transactions/sec vs. Conventional 45.4 (3.7× improvement), within 3% of No Order at 165 (P20–21)
- Sdet: Soft Updates 6–8× better than Conventional, within 3% of No Order (P20–21)
- Central mail server: 70% fewer disk writes, 1:8 sync-to-async ratio vs. 1:1 for Conventional (P22)
- Recovery time: 0.35 seconds regardless of file system fullness vs. 150 seconds (76% full) for Conventional fsck (P22)
- vs. Logging: Soft Updates outperforms Logging-FFS by 4–19% on Sdet and 9% on Postmark (P23–24)

**Evidence:** Section 4 (P16–24): full experimental evaluation.
