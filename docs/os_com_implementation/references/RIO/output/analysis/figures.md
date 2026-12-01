# Figures & Tables

### Table 1 (Page 5)

**Caption:** presents reliability measurements for three crashes (1.1%) corrupted any file data, and each of those
systems: a disk-based (write-through) file cache, Rio with- runs corrupted only a few (1-4) files/directories.2
out protection (just warm reboot), and Rio with protection. The middle section of Table 1 shows the reliability of
We conducted 50 tests for each fault category for each of the the Rio file cache without the protection mechanisms
three systems (disk, Rio without protection, Rio with pro- described in Section 2.1. We turn off all reliability-related
tection); this represents 6 machine-months of testing. disk writes (Section 2.3) and use warm reboot (Section 2.2)
Rio's goal is to match the reliability of disk, so we start to recover the files in memory after a crash. These runs thus
by measuring the reliability of a write-through file cache. measure how often files in memory are corrupted during an
We use the functionality and setup of the default Digital operating system crash if no provisions are made to protect
Unix kernel. That is, we do not use warm reboot or protec- them. Out of 650 crashes, ten crashes (1.5%) corrupted any
tion, nor do we turn off reliability-induced disk writes. To file data. As with the disk tests, each corruption affected a
achieve write-through semantics, memTest calls fsync after small number of files/directories, usually just a small por-
every write--without this, many runs would lose asynchro- tion of one file. memTest detected all ten corruptions, and
nously written data that had not yet made it to disk. Only checksums detected five of the ten. Interestingly, the cor-
memTest is used to detect corruption on disk, because data rupted data in the other five corruptions resided on disk
on disk is not subject to direct corruption, so the checksum rather than the file cache. This implies that the system
is guaranteed to be correct. remained running long enough to propagate the corruption
to disk. Copy overruns have a relatively high chance of cor-

---

### Table 1 (Page 5)

**Caption:** shows that corruption is quite infrequent,
rupting the file cache because the injected fault directly
which agrees with our intuition that disks are usually safe
overwrites a portion of memory, and this portion of memory
has a reasonable chance of overlapping with a file cache
buffer.
Rio While slightly less reliable than disks, Rio without
Disk- Rio with
Fault Type without protection is much more reliable than we had expected and
Based Protection
Protection is probably reliable enough for most systems. To illustrate,
consider a system that crashes once every two months (a
kernel text 2 1
somewhat pessimistic estimate for production-quality oper-
kernel heap ating systems). If these crashes were the sole cause of data
kernel stack 1 1 corruption, the MTI'F (mean time to failure) of a disk-based
system would be 15 years, and the MTTF of Rio without
destination reg.
protection would be 11 years. That is, if your system
source reg. 2 crashes once every two months, you can expect to lose a few
delete branch 1 1 1 file blocks about once a decade with Rio, even with no pro-
tection! Thus, warm reboot enables a file cache to be nearly
delete random
1 as reliable as disk, even with no protection.
inst.
These results stand in sharp contrast to the general
initialization 1 feeling among computer scientists (including the authors)
pointer 1 that operating system crashes often corrupt files in memory.
We believe the results are due to the multitude of consis-
allocation
tency checks present in a production operating system,
copy overrun 4 which stop the system very soon after an injected fault is
off-by-one 1 2 1 encountered and thereby limit the amount of damage. In
addition to the standard sanity checks written by program-
synchronization
mers, the virtual memory system implicitly checks each
load/store address to make sure it is a valid address. Particu-
7 of 650 10 of 650 4 of 650
Total larly on a 64-bit machine, most errors are first detected by
(1.1%) (1.5%) (0.6%)
issuing an illegal address Kao93, Lee93.

---

### Table 1 (Page 5)

**Caption:** Companng Disk and Memory Reliability. This
Thus, even without protection, Rio stores files nearly
table shows how often each type of error corrupted data for
as reliably as a write-through file system. However, some
three systems. We conducted 50 tests for each fault type for
applications will require even higher levels of safety. The
each of three systems. The disk-based system uses fsync
rightmost section of Table 1 shows the reliability of the Rio
after every write, achieving write-through reliability. The
file cache with protection turned on. Out of 650 crashes, we
two Rio systems test memory reliability by turning off
reliability writes to disk and using warm reboot to recover
the in-memory data after a crash. Blank entries had no
corruptions. Even without protection, Rio's reliability is 2. We plan to trace how faults propagate to corrupt files
nearly as high as a write-through system. With protection, and crash the system instead of treating the system as a
Rio achieves even higher reliability than a write-through black box. This is extremely challenging, however, and is
system. beyond the scope of this paper Kao93.
78

<!-- PAGE 6 -->
measured only four corruptions (0.6%). Thus Rio with pro- We measure the behavior of two file systems that write
tection provides reliability even higher than a write-through data synchronously to disk. UFS with write-through-on-
file cache while issuing no reliability-induced writes to close makes data permanent upon each file close by calling
disk! We recorded eight crashes where the Rio protection fsync. UFS with write-through-on-write makes data perma-
mechanism was invoked to prevent an illegal write to the file nent upon each file write by mounting all file systems with
cache (six for copy overrun and two for initialization); these the "sync" option and also calling fsync after each close.
indicate cases where the file cache would have been cor- Note that only UFS with write-through-on-write achieves
rupted had the protection mechanism been off. Rio's protec- the same reliability as Rio.
tion mechanism provides higher reliability than a write- The Memory File System, which is completely mem-
through file cache because it halts the system when it ory-resident and does no disk I/O, is shown to illustrate
detects an attempted illegal access to the file cache. Write- optimal performance McKusick90. AdvFS is a journalling
through file caches, in contrast, may continue to run and file system that reduces the penalty of metadata updates by
later propagate the corrupted memory data to disk. writing metadata sequentially to a log.
4 Performance We run three workloads, cp+rm, Sdet, and Andrew.
cp+rm recursively copies then recursively removes the Digi-
The main benefit of Rio discussed so far is reliability:
tal Unix source tree (40 MB). Sdet is one of SPEC's SDM
all writes to the file cache are immediately as permanent and
benchmarks and models a multi-user software development
safe as files on disk. In this section, we show that Rio also
environment SPE91. Andrew also models software devel-
improves performance by eliminating all reliability-induced
opment but is dominated by CPU°intensive compilation
writes to disk. Table 2 compares the performance of Rio
Howard88. All results represent an average of at least 5
with different Unix file systems, each providing different
guarantees on when data is made permanent. runs.
The last two rows of Table 2 show that Rio's protec-
UFS is the default Digital Unix file system. It writes
tion mechanism adds almost no performance penalty, even
data asynchronously to disk when 64 KB of data has been
on very I/O intensive workloads such as cp+rm. Since Sec-
collected, when the user writes non-sequentially, or when
tion 3.3 shows that Rio's protection mechanism enables
the update daemon flushes dirty file data (once every 30 sec-
memory to be even safer than a write-through file system,
onds). UFS writes metadata synchronously to disk to
we recommend that protection be turned on.
enforce ordering constraints Ganger94.

---

### Table 2 (Page 6)

**Caption:** shows that Rio performs as fast as a memory
UFS's poor performance is due in large part to its syn-
file system and significantly faster than all other file sys-
chronous metadata updates. To eliminate this bottleneck, we
tems. As expected, Rio's performance improvement is larg-
enhanced UFS to delay all data and metadata until the next
est over systems that provide similar reliability
time update runs; this is the optimal "no-order" system in
guarantees--Rio performs 4-22 times as fast as UFS write-
Ganger94. This improves performance significantly over
through-on-write and write-through-on-close.
the default UFS; however, the optimization risks losing 30
seconds of both data and metadata.
Data Permanent cp+rm Sdet (5 scripts) Andrew
(seconds) (seconds) (seconds)
Memory File System never 21 (15+6) 43 13
UFS with delayed data and metadata after 0-30 seconds, asynchronous 81 (76+5) 47 13
AdvFS (log metadata updates) after 0-30 seconds, asynchronous 125 (110+15) 132 16
data after 64 KB, asynchronous
UFS 332 (245+87) 401 23
metadata synchronous
UFS with write-through after each close after close, synchronous 394 (274+120) 699 49
UFS with write-through after each write after write, synchronous 539 (419+120) 910 178
Rio without protection after write, synchronous 24 (18+6) 42 12
Rio with protection after write, synchronous 25 (18+7) 42 13

---

