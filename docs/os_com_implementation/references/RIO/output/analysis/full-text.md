# Extracted Text

<!-- PAGE 1 -->
The Rio File Cache: Surviving Operating System Crashes
Peter M. Chen, Wee Teck Ng, Subhachandra Chandra, Christopher Aycock, Gurushankar Rajamani, David Lowell
Computer Science and Engineering Division
Department of Electrical Engineering and Computer Science
University of Michigan
rio@eecs.umich.edu
Abstract: One of the fundamental limits to high-perfor- disk in the event of a power outage [APC96], or one can use
mance, high-reliability file systems is memory's vulnerabil- non-volatile memory such as Flash RAM [Wu94]. We do
ity to system crashes. Because memory is viewed as unsafe, not consider power outages further in this paper.
systems periodically write data back to disk. The extra disk Memory's vulnerability to OS crashes is more chal-
traffic lowers performance, and the delay period before data lenging. Most people would feel nervous if their system
is safe lowers reliability. The goal of the Rio (RAM I/O) file crashed while the sole copy of important data was in mem-
cache is to make ordinary main memory safe for persistent ory, even if the power stayed on [Tanenbaum95,
storage by enabling memory to survive operating system Silberschatz94, Hennessy90]. Consequently, file systems
crashes. Reliable memory enables a system to achieve the periodically write data to disk, and transaction processing
best of both worlds: reliability equivalent to a write-through applications view transactions as committed only when data
file cache, where every write is instantly safe, and perfor- is written to disk, The goal of the Rio file cache is to enable
mance equivalent to a pure write-back cache, with no reli- memory to survive operating system crashes without writ-
ability-induced writes to disk. To achieve reliability, we ing data to disk.
protect memory during a crash and restore it during a reboot
Memory's perceived unreliability forces a tradeoff
(a "warm" reboot). Extensive crash tests show that even
between performance and reliability. Applications requiring
without protection, warm reboot enables memory to achieve
high reliability, such as transaction processing, write data
reliability close to that of a write-through file system. Add-
synchronously through to disk, but this limits throughput to
ing protection makes memory even safer than a write-
that of disk. While optimizations such as logging and group
through file system while adding essentially no overhead.
commit can increase effective disk throughput
By eliminating reliability-induced disk writes, Rio performs
[Rosenblum92, Hagmann87, DeWitt84], disk throughput is
4-22 times as fast as a write-through file system, 2-14 times
still far slower than memory throughput.
as fast as a standard Unix file system, and 1-3 times as fast
Most Unix file systems mitigate the performance lost
as an optimized system that risks losing 30 seconds of data
in synchronous, reliability-induced writes by asynchro-
and metadata.
nously writing data to disk. This allows a greater degree of
1 Introduction overlap between CPU time and I/O time. Unfortunately,
asynchronous writes make no firm guarantees about when
A modem storage hierarchy combines random-access
the data is safe on disk; the exact moment depends on the
memory, magnetic disk, and possibly optical disk or mag-
disk queue length and disk speed. Users have learned to live
netic tape to try to keep pace with rapid advances in proces-
with the fact that their data may not be safe on disk when a
sor performance. I/O devices such as disks and tapes are
write or close finishes, and applications that require more
considered reliable places to store long-term data such as
safety, such as editors, explicitly flush the file to disk with
files. However, random-access memory is viewed as an
unreliable place to store permanent data (files) because it is an fsync call.
vulnerable to power outages and operating system crashes. Some file systems improve performance further by
delaying some writes to disk in the hopes of the data being
Memory's vulnerability to power outages is easy to
deleted or overwritten [Ousterhout85]. This delay is often
understand and fix. A $119 uninterruptible power supply
set to 30 seconds, which risks the loss of data written within
can keep a system running long enough to dump memory to
30 seconds of a crash. Unfortunately, 1/3 to 2/3 of newly
written data lives longer than 30 seconds [Baker91,
This research was supported in part by NSF grant MIP-
Hartman93], so a large fraction of writes must eventually be
9521386, Digital Equipment Corporation, and the University of
written through to disk under this policy. File systems differ
Michigan. Peter Chen was also supported by an NSF CAREER
in how much data is delayed. For example, BSD 4.4 only
and Research Initiation Award (MIP-9624869 and MIP-
delays partially written blocks, and then only until the file is
9409229).
closed. Systems that delay more types of data and have
longer delay periods are better able to decrease disk traffic
Permission to make digital/hard copy of pad or all of this work for personal
or classroom use is granted without fee provided that copies are not made but risk losing more data.
or distributed for profit or commercial advantage, the copyright notice, the
Applications that desire maximum performance use a
title of the publication and its date appear, and notice is given that
copying is by permission of ACM, Inc. To copy otherwise, to republish, to pure write-back scheme where data is written to disk only
post on servers, or to redistribute to lists, requires prior specific permission when the memory is full. This can only be done by applica-
and/or a fee.
tions for which reliability is not an issue, such as compilers
ASPLOS VII 10/96 MA, USA that write temporary files.
© 1996 ACM 0-89791-767-7/96/0010...$3.50
74

<!-- PAGE 2 -->
The goal of the Rio (RAM I/O) file cache is to achieve essentially making the file cache a protected module within
the performance of main memory with the reliability of disk: the monolithic kernel. To accomplish this, we use ideas
write-back performance with write-through reliability. We from existing protection techniques such as virtual memory
achieve memory performance by eliminating all reliability- Sullivan91a and sandboxing Wahbe93.
induced writes to disk McKusick90, Ohta90. We achieve At first glance, the virtual memory protection of a sys-
write-through reliability by protecting memory during a tem seems ideally suited to protect the file cache from unau-
crash and restoring it during a reboot (a "warm" reboot). thorized stores Copeland89, Sullivan91a. By turning off
Extensive crash tests show that even without protection, the write-permission bits in the page table for file cache
warm reboot enables memory to achieve reliability close to pages, the system will cause most unauthorized stores to
that of a write-through file system. Adding protection makes encounter a protection violation. File cache procedures must
memory even safer than a write-through file system while enable the write-permission bit in the page table before
adding essentially no overhead. By eliminating reliability- writing a page and disable writes afterwards. The only time
induced writes to disk, Rio performs 4-22 times as fast as a a file cache page is vulnerable to an unauthorized store is
write-through file system, 2-14 times as fast as a standard, while it is being written, and disks have the same vulnera-
delayed-write file system, and 1-3 times as fast as an opti- bility, because a disk sector being written during a system
mized system that risks losing 30 seconds of data and meta- crash can be corrupted. File cache procedures can check for
data. corruption during this window by verifying the data after
the write. Or the file cache procedures can create a shadow
2 Design and Implementation of a Reliable File
copy in memory and implement atomic writes.
Cache
Unfortunately, many systems allow certain kernel
This section describes how we modify an existing
accesses to bypass the virtual memory protection mecha-
operating system to enable the files in memory (the file
nism and directly access physical memory Kane92,
cache) to survive crashes.
Sites92. For example, addresses in the DEC Alpha proces-
We use DEC Alpha workstations (DEC 3000/600) sor with the two most significant bits equal to 2 0 bypass the
running Digital Unix V3.0 (OSF/1), a monolithic kernel TLB; these are called KSEG addresses. This is especially
based on Mach 2.5. Digital Unix stores file data in two dis- significant on the DEC Alpha because the bulk of the file
tinct buffers in memory. Directories, symbolic links, inodes, cache (the UBC) is accessed using physical addresses. We
and superblocks are stored in the traditional Unix buffer have implemented two different methods to protect against
cache Leffler89, while regular files are stored in the Uni-
these physical addresses.
fied Buffer Cache (UBC). The buffer cache is stored in
Our current method disables the ability of the proces-
wired virtual memory and is usually only a few megabytes.
sor to bypass the TLB, that is, all addresses are mapped
To conserve TLB slots, the UBC is not mapped into the ker-
through the TLB. This can be done on the Alpha 21064,
nel's virtual address space; instead it is accessed using phys-
Intel x86, Sparc, PowerPC, and possibly other CPUs. On the
ical addresses. The virtual memory system and UBC
Alpha 21064, a bit in the ABOX CPU control register can
dynamically trade off pages depending on system workload.
be set to map all KSEG addresses through the TLB. The
For the I/O-intensive workloads we use in this paper, the
page tables must be expanded to map these KSEG addresses
UBC uses 80 MB of the 128 MB on each computer.
to their corresponding physical address so the kernel can
2.1 Protection still access data such as page tables and the UBC. While
The first step in enabling the file cache to survive a issuing a KSEG address accesses the same memory location
as before, this method enables the system to write-protect
crash is to ensure that the system does not accidentally over-
write the file cache while it is crashing. The reason most file cache pages. Disabling KSEG addresses in this manner
adds essentially no overhead (Section 4).
people view battery-backed memory as vulnerable during a
crash yet view disk as protected is the interface used to A second method called code patching can be used for
access the two storage media. The interface used to access processors that cannot prevent physical addresses from
disks is explicit and complex. Writing to disk uses device bypassing the TLB. Code patching modifies the kernel
drivers that form I/O control blocks and write to I/O regis- object code by inserting a check before every kernel store
ters. Calls to the device driver are checked for errors, and Wahbe93. If the address is a physical address, the inserted
procedures that do not use the device driver are unlikely to code checks to make sure the address is not in the file cache,
accidentally mimic the complex actions performed by the or that the file cache has explicitly registered the address as
device driver. In contrast, the interface used to access mem- writable. Even after a number of optimizations to reduce the
ory is simple--any store instruction by any kernel proce- number of checks, the performance of code patching is 20-
dure can easily change any data in memory simply by using 50% slower than with our current protection method
the wrong address. It is hence relatively easy for many sim- Chen96. Hence code patching should be used only when
ple software errors (such as de-referencing an uninitialized the processor cannot be configured to map all addresses
pointer) to accidentally corrupt the contents of memory through the TLB.
Baker92a. Kernels that use memory-mapping to cache files must
The main issue in protection is how to control accesses be modified to map the file read-only. Kernel procedures
to the file cache. We want to make it unlikely that non-file- that write to the memory-mapped file must be modified as
cache procedures will accidentally corrupt the file cache, above to first enable writes to memory. Digital Unix does
75

<!-- PAGE 3 -->
not use memory-mapping in the kernel. User memory- tunable parameters to turn off reliability writes for the UBC.
mapped files require no changes to the kernel because these We disable buffer cache writes as in Ohta90 by turning
files are not mapped into the kernel address space and hence most bwrite and bawrite calls to bdwrite; we modify sync
the kernel cannot corrupt them. and fsync calls tO return immediatelyl; and we modify the
This scheme protects memory solely from kernel panic procedure to avoid writing dirty data back to disk
crashes. Naturally, a faulty user program can still corrupt before a crash. With these changes, writes to disk occur only
any file to which it has write access. when the UBC or buffer cache overflows, so dirty blocks
can remain in memory indefinitely. Less extreme
2.2 Warm Reboot approaches such as writing to disk during idle periods may
The second step in enabling the file cache to survive a improve system responsiveness, and we plan to experiment
crash is to do a warm reboot. When the system is rebooted, with this in the future. The focus of this paper is reliability,
it must read the file cache contents that were present in hence we take the extreme approach of delaying writes to
physical memory before the crash and update the file system disk as long as possible.
with this data. Because system crashes are infrequent, our
Second, metadata updates in the buffer cache must be
first priority in designing the warm reboot is ease of imple-
as carefully ordered as those to disk, because buffer cache
mentation, rather than reboot speed.
data is now permanent.
Two issues arise when doing a warm reboot: 1) what
Third, memory's high throughput makes it feasible to
additional data the system maintains during normal opera-
guarantee atomicity when updating critical metadata infor-
tion, and 2) when in the reboot process the system restores
mation. When the system wants to write to metadata in the
the file cache contents.
buffer cache, it first copies the contents to a shadow page
Maintaining additional data during normal operation and changes the registry entry to point to the shadow. When
makes it easier to find, identify, and restore the file cache it finishes writing, it atomically points the registry entry
contents in memory during the warm reboot. Without addi- back to the original buffer.
tional data, the system would need to analyze a series of
3 Reliability
data structures, such as internal file cache lists and page
tables, and all these intermediate data structures would need The key to Rio is reliability: can files in memory truly
to be protected. Instead of understanding and protecting all be made as safe from system crashes as files on disk? To
intermediate data structures, we keep and protect a separate answer this, we measure how often crashes corrupt data on
area of memory, which we call the registry, that contains all disk and in memory. For each run, we inject faults to crash a
information needed to find, identify, and restore files in running system, reboot, then examine the file data and mea-
memory. For each buffer in the file cache, the registry con- sure the amount of corruption.
tains the physical memory address, file id (device number
3.1 Fault Models
and inode number), file offset, and size. Registry informa-
This section describes the types of faults we inject.
tion changes relatively infrequently during normal opera-
Our primary goal in designing these faults is to generate a
tion, so the overhead of maintaining it is low. It is also quite
wide variety of system crashes. Our models are derived
small; only 40 bytes of information are needed for each 8
from studies of commercial operating systems Sullivan9 lb,
KB file cache page.
Lee93 and from prior models used in fault-injection studies
The second issue is when to restore the dirty file cache
Barton90, Kao93, Kanawati95. The faults we inject range
contents during reboot. To minimize the changes needed to
from low-level hardware faults such as flipping bits in mem-
the VM and file system initialization procedures, we per-
ory to high-level software faults such as memory allocation
form the warm reboot in two steps. Before the VM and file
errors. We classify injected faults into three categories: bit
system are initialized, we dump all of physical memory to
flips, low-level software faults, and high-level software
the swap partition. This saves the contents of the file cache
faults. Unless otherwise stated, we inject 20 faults for each
and registry from before the crash and is similar to perform-
run to increase the chances that a fault will be triggered.
ing a crash dump as the system is going down. While a stan-
Most crashes occurred within 15 seconds after the fault was
dard crash dump often fails, however, this dump is
injected. If a fault does not crash the machine after ten min-
performed on a healthy, booting system and will always
utes, we discard the run and reboot the system; this happens
work. We also restore the metadata to disk during this step,
about half the time. Note that faults that leave the system
using the disk address stored in the registry, so that the file
running will propagate data to disk and hence not change
system is intact before being checked for consistency by
the relative reliability between memory and disk.
fsck.
The first category of faults flips random bits in the ker-
After the system is completely booted, a user-level
nel's address space Barton90, Kanawati95. We target three
process analyzes the memory dump and restores the UBC
areas of the kernel's address space: the kernel text, heap,
using normal system calls such as open and write.
and stack. These faults are easy to inject, and they cause a
2.3 Effects on File System Design
The presence of a reliable file cache changes some
aspects of the file system. First, reliability-induced writes to 1. We do provide a way for a system administrator to easily
disk are no longer needed, because files in memory are as enable and disable reliability disk writes for machine main-
permanent and safe as files on disk. Digital Unix includes tenance or extended power outages.
76

<!-- PAGE 4 -->
variety of different crashes. They are the least realistic of up long enough to propagate the bad memory data to disk.
our bugs, however. It is difficult to relate a bit flip with a In indirect corruption, a series of events eventually causes a
specific error in programming, and most hardware bit flips procedure to call an I/O procedure with the wrong parame-
would be caught by parity on the data or address bus. ters. The I/O procedure obediently carries out the request
The second category of fault changes individual and corrupts the file cache. Disks and memory are both vul-
instructions in the kernel text. These faults are intended to nerable to indirect corruption.
approximate the assembly-level manifestation of real C- We are interested primarily in protecting memory from
level programming errors Kao93. We corrupt assignment direct corruption, because this is the weak point of random-
statements by changing the source or destination register. access memories. Note that the mechanisms described in
We corrupt conditional constructs by deleting branches. We Section 2.1 protect only against direct corruption; indirect
also delete random instructions (both branch and non- corruption will circumvent our protection mechanism.
branch). We use two strategies to detect file corruption: check-
The last and most extensive category of faults imitate sums detect direct corruption, and a synthetic workload
specific programming errors in the kernel Sullivan91b. called memTest detects direct and indirect corruption.
These are more targeted at specific programming errors than The first method to detect corruption maintains a
the previous fault category. We inject an initialization fault checksum of each memory block in the file cache
by deleting instructions responsible for initializing a vari- Baker92b. We update the checksum in all procedures that
able at the start of a procedure Kao93, Lee93. We inject write the file cache; unintentional changes to file cache buff-
pointer corruption by 1) finding a register that is used as a ers result in an inconsistent checksum. We identify blocks
base register of a load or store and 2) deleting the most that were being modified while the crash occurred by mark-
recent instruction before the load/store that modifies that ing a block as changing before writing to the block; these
register Sullivan91b, Lee93. We do not corrupt the stack blocks cannot be identified as corrupt or intact by the check-
pointer register, as this is used to access local variables sum mechanism. Files mapped into a user's address space
instead of as a pointer variable. We inject an allocation for writing are also marked changing as long as they are in
management fault by modifying the kernel malloc proce- memory, though this does not occur with the workloads we
dure to occasionally start a thread that sleeps 0-256 ms, then use.
prematurely frees the newly allocated block of memory.
Catching indirect corruption requires an application-
Malloc is set to inject this error every 1000-4000 times it is
level check, so we create a special workload called memTest
called; this occurs approximately every 15 seconds. We
whose actions and data are repeatable and can be checked
inject a copy overrun fault by modifying the kernel's bcopy
after a system crash. Checksums and memTest complement
procedure to occasionally increase the number of bytes it
each other. The checksum mechanism provides a means for
copies. The length of the overrun was distributed as follows:
detecting direct corruption for any arbitrary workload;
50% corrupt one byte; 44% corrupt 2-1024 bytes; 6% cor-
memTest provides a higher-level check on certain data by
rupt 2-4 KB. This distribution was chosen by starting with
knowing its correct value at every instant.
the data gathered in Sullivan91b and modifying it some-
memTest generates a repeatable stream of file and
what according to our specific platform and experience.
directory creations, deletions, reads, and writes, reaching a
bcopy is set to inject this error every 1000-4000 times it is
maximum file set size of 100 MB. Actions and data in
called; this occurs approximately every 15 seconds. We
memTest are controlled by a pseudo-random number gener-
inject off-by-one errors by changing conditions such as > to
ator. After each step, memTest records its progress in a sta-
>=, < to <=, and so on. We mimic common synchronization
tus file across the network. After the system crashes, we
errors by randomly causing the procedures that acquire/free
reboot the system and run memTest until it reaches the point
a lock to return without acquiring/freeing the lock.
when the system crashed. This reconstructs the correct con-
Fault injection cannot mimic the exact behavior of all
tents of the test directory at the time of the crash, and we
real-world operating system crashes. However, the wide
then compare the reconstructed contents with the file cache
variety of faults we inject (13 types), the random nature of
image in memory (restored during the warm reboot).
the faults, the large number of ways the system crashed in
As a final check for corruption, we keep two copies of
our experiments (e.g. 74 unique error messages, including
all files that are not modified by our workload and check
59 different kernel consistency error messages), and the
that the two copies are equal. These files were not corrupted
sheer number of crashes we performed (1950) give us confi-
in our tests.
dence that our experiments cover a wide range of real-world
crashes. In addition to memTest, we run four copies of the
Andrew benchmark Howard88, a general-purpose file-sys-
3.2 Detecting Corruption tem workload. Andrew creates and copies a source hierar-
File corruption can occur in two ways. In direct cor- chy; examines the hierarchy using find, Is, du, grep, and wc;
ruption, a series of events eventually causes a procedure and compiles the source hierarchy. As with all file activity
(usually a non-I/O procedure) to accidentally write to file besides memTest, the correctness of Andrew's files is
data. Memory is more vulnerable than disks to direct cor- checked only with the checksum mechanism.
ruption, because it is nearly impossible for a non-disk pro-
cedure to directly overwrite the disk drive. However, direct
memory corruption can affect disk data if the system stays
77

<!-- PAGE 5 -->
3.3 Reliability Results from operating system crashes. Of 650 crashes, only seven
Table 1 presents reliability measurements for three crashes (1.1%) corrupted any file data, and each of those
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
Table 1 shows that corruption is quite infrequent,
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
Table 1: Companng Disk and Memory Reliability. This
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
Table 2 shows that Rio performs as fast as a memory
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
Table 2: Performance Comparison. This table compares the running time of Rio with different Unix file systems, each
providing different guarantees on when data is made permanent, cp+rm recursively copies then recursively removes the
Digital Unix source tree (40 MB); Sdet is one of SPEC's SDM benchmarks and models a multi-user software development
environment; Andrew also models software development but is dominated by CPU-intensive compilation. Rio achieves
performance comparable to a memory-resident file system while providing the reliability of a write-through file system.
Rio's protection mechanism adds essentially no overhead, yet enables Rio to surpass the reliability of a write-through file
system. Rio is 2-14 times as fast as the default Unix file system. Delaying metadata writes by 30 seconds enables UFS to
match Rio's speed on some workloads, but Rio is still 3 times as fast on cp+rm. Rio is 4-22 times as fast as systems that
guarantee data permanence after each file write or close.
79

<!-- PAGE 7 -->
Other file systems can shrink the gap in performance memory [Gait90]. Phoenix keeps two versions of an in-
by sacrificing reliability. Rio is 2-14 times as fast as the memory file system. One of these versions is kept write-pro-
standard UFS file system, yet Rio provides synchronous tected; the other version is unprotected and evolves from the
data updates. Rio is 1-3 times as fast as UFS with delayed write-protected one via copy-on-write. At periodic check-
data and metadata. Yet while the optimized UFS system points, the system write-protects the unprotected version
risks losing 30 seconds of data and metadata on a crash, Rio and deletes obsolete pages in the original version. Rio dif-
loses no data or metadata. fers from Phoenix in two major ways: 1) Phoenix does not
ensure the reliability of every write; instead, writes are only
5 Architectural Support for Reliable File
made permanent at periodic checkpoints; 2) Phoenix keeps
Caches multiple copies of modified pages, while Rio keeps only one
We have shown that memory can safely store perma- copy.
nent data in the presence of operating system crashes. This Harp protects a log of recent modifications by replicat-
has several implications for computer architects. First, ing it in volatile, battery-backed memory across several
designers of memory-management hardware should con- server nodes [Liskov91]. Harp designers considered using
tinue to provide the ability to force all accesses through the warm reboot to protect against software bugs that crash both
TLB, as is done in most microprocessors today. Without this nodes. Unfortunately, the MicroVax's used to run Harp
ability, the processor can bypass the TLB at any time, and overwrote memory during a reboot, making warm reboot
code patching must be used to protect the file cache from impossible [Baker94].
corruption.
The Recovery Box stores system state used in recovery
Second, since memory contains long-term data, the in a region of memory [Baker92b]. Recovery box memory
system should treat memory like a peripheral that can be is preserved across crashes and used during the reboot of file
removed from the rest of the system. If the system board servers. Similar to results found in Rio, Baker and Sullivan
fails, it should be possible to move the memory board to a expect few crashes to corrupt the contents of the Recovery
different system without losing power or data [Moran90, Box and so rely primarily on checksums to verify that data
Baker92a]. Similarly, the system should be able to be reset is intact. They lower the chance of corruption by 1) writing
and rebooted without erasing the contents of memory or to the Recovery Box through a careful interface that checks
CPU caches containing memory data. DEC Alphas allow a for errors and 2) Storing the Recovery Box within the kernel
reset and boot without erasing memory or the CPU caches text segment, where it is less likely to be corrupted by ran-
[DEC94]; the PCs we have tested do not. dom pointer errors. If checksums indicate that the Recovery
Storing permanent data both on disk and in memory Box is corrupted despite these precautions, the system dis-
makes data more vulnerable to hardware failures than sim- cards the data and performs a full recovery.
ply storing data on disk. Being able to remove the memory Rio differs from Recovery Box in the degree to which
system without losing data can reduce but not eliminate the the system depends on memory being intact, as well as the
increased vulnerability. Because software crashes are the use and size of the data. Data in the Recovery Box is seen
dominant cause of failure today [Gray90], we do not con- strictly as a hint; if the data is wrong, the system can recover
sider the increased vulnerability to hardware failures a seri- all information. In contrast, Rio sees memory as reliable
ous limitation of Rio. However, if memory or CPU failures enough to store the sole copy of data. This allows Rio to
becomes the most common cause of system failure, extra store a wider range and larger amount of data. In particular,
redundancy may need to be added to compensate for the Rio stores file data and can thus improve file system perfor-
larger number of components holding permanent data. mance under normal operation.
6 Related Work Rio's protection mechanism is similar to the scheme in
[Baker94] and the "expose page" scheme in [Sullivan91a],
Several researchers have proposed ways to protect
but Rio additionally protects against physical addresses that
memory from software failures [Copeland89], though to our
would otherwise bypass the TLB. Sullivan and Stonebraker
knowledge none have evaluated how effectively memory
measure the overhead of "expose page" to be 7% on a
withstood these failures.
debit/credit benchmark. The overhead of Rio's protection
Many commercial I/O devices contain memory. This
mechanism, which is negligible, is lower for two reasons.
memory is assumed to be reliable because of the I/O inter-
First, Rio is implemented in the kernel and needs no system
face used to access it. These devices include solid-state
call to change a page's protection. Second, data in the file
disks, non-volatile disk caches, and write-buffers such as
cache is written in larger blocks than in debit/credit; this
Prestoserve [Moran90]. While these can improve perfor-
amortizes the cost of changing protection over more bytes.
mance over disks, their performance is limited by the low
Banatre, et. al. implement stable transactional mem-
bandwidth and high overhead of the I/O bus and device
ory, which protects memory contents with dual memory
interface. Being able to use ordinary main memory to store
banks, a special memory controller, and explicit calls to
files reliably would be much better: systems already have a
allow write access to specified memory blocks [Banatre91].
relatively large amount of main memory and can access it
In contrast, Rio makes all files in memory reliable without
very quickly. Further, main memory is random-access,
special-purpose hardware or replication.
unlike special-purpose devices.
A variety of general-purpose hardware-and software
Phoenix is the only file system we are aware of that
mechanisms may be used to help protect memory from soft-
attempts to make all permanent files reliable while in main
80

<!-- PAGE 8 -->
ware faults. Papers by Johnson and Wahbe suggest various tion and with reliability-induced writes to disk turned off.
hardware mechanisms to trap updates to certain memory Among other things, this file server stores our kernel source
locations Johnson82, Wahbe92. Hive uses the Flash fire- tree, this paper, and the authors' mail. We plan to redo this
wall to protect memory against wild writes by other proces- study on a different operating system and to perform a simi-
sors in a multiprocessor Chapin95. Hive preemptively lar fault-injection experiment on a database system. We
discards pages that are writable by failed processors, an believe these will show that our conclusions about mem-
option not available when storing permanent data in mem- ory's resistance to software crashes apply to other large soft-
ory. Object code modification has been suggested as a way ware systems.
to provide data breakpoints Kessler90, Wahbe92 and fault The Rio file cache provides a new storage component
isolation between software modules Wahbe93. for system design: one that is as fast, large, common, and
Other projects seek to improve the reliability of mem- cheap as main memory, yet as reliable and stable as disk.
ory against hardware faults such as power outages and We look forward to seeing how system designers use this
board failures, eNVy implements a memory board based on new storage component.
non-volatile, flash RAM Wu94. eNVy uses copy-on-write,
8 Acknowledgments
page remapping, and a small, battery-backed, SRAM buffer
We would like to thank Mary Baker, Greg Ganger,
to hide flash RAM's slow writes and bulk erases. The Dura-
ble Memory RS/6000 uses batteries, replicated processors, Peter Honeyman, Trevor Mudge, Margo Seltzer, and the
memory ECC, and alternate paths to tolerate a wide variety anonymous reviewers for helping improve the quality of this
of hardware failures Abbott94. These schemes comple- work.
ment Rio, which protects memory from operating system 9 References
crashes.
Abbott94 M. Abbott, D. Har, L. Herger,
7 Conclusions
M. Kauffmann, K. Mak, J. Murdock,
We have made a case for reliable file caches: main C. Schulz, T.B. Smith, B. Tremaine,
memory that can survive operating system crashes and be as D. Yeh, and L. Wong. Durable Memory
safe and permanent as disk. Our reliability experiments
RS/6000 System Design. In Proceedings of
show that, even without protection, warm reboot enables
the 1994 International Symposium on
memory to achieve reliability close to that of a write-
Fault-Tolerant Computing, pages 414--423,
through file system. Adding protection makes memory even
1994.
safer than a write-through file system while adding essen-
tially no overhead. Eliminating all reliability-induced writes
APC96 The Power Protection Handbook. Technical
to disk enables Rio to run 4-22 times as fast as systems that
report, American Power Conversion, 1996.
give comparable reliability guarantees, 2-14 times as fast as
a standard, delayed-write file system, and 1-3 times as fast Baker91 Mary G. Baker, John H. Hartman,
as an optimized system that risks losing 30 seconds of data Michael D. Kupfer, Ken W. Shirriff, and
and metadata. John K. Ousterhout. Measurements of a
Reliable file caches have striking implications for Distributed File System. In Proceedings of
future system designers: the 13th ACM Symposium on Operating
• Write-backs to disk are no longer needed except when Systems Principles, pages 198-212, Octo-
the file cache fills up. This changes the assumptions ber 1991.
about the dominance of write traffic underlying some file
system research such as LFS Rosenblum92, Baker91. Baker92a Mary Baker, Satoshi Asami, Etienne Deprit,
Delaying writes to disk until the file cache fills up John Ousterhout, and Margo Seltzer. Non-
enables the largest possible number of files to die in Volatile Memory for Fast Reliable File Sys-
memory and enables remaining files to be written out tems. In Fifth International Conference on
more efficiently. Thus Rio improves performance over Architectural Support for Programming
existing delayed-write systems. Languages and Operating Systems (ASP-
• All writes are synchronously and instantly permanent, LOS-V), pages 10-22, October 1992.
improving reliability over current systems. Fast, syn-
chronous writes improve performance by an order of Baker92b Mary Baker and Mark Sullivan. The Recov-
magnitude for applications that require synchronous ery Box: Using Fast Recovery to Provide
semantics. Applications that do not require synchronous High Availability in the UNIX Environ-
semantics for reliability may become simpler because ment. In Proceedings USENIX Summer
synchronous events are easier to deal with than asyn- Conference, June 1992.
chronous events. For example, the order that synchro-
nous writes become permanent matches the order in Baker94 Mary Louise Gray Baker. Fast Crash Re-
which writes are issued. covery in Distributed File Systems. PhD the-
To further test and prove our ideas, we have installed a sis, University of California at Berkeley,
departmental file server using the Rio file cache with protec- January 1994.
81

<!-- PAGE 9 -->
[Banatre91 ] Michel Banatre, Gilles Muller, Bruno Roch- [Hagmann87] Robert B. Hagmann. Reimplementing the
at, and Patrick Sanchez. Design decisions Cedar File System Using Logging and
for the FTM: a general purpose fault tolerant Group Commit. In Proceedings of the 1987
machine. In Proceedings of the 1991 Inter- Symposium on Operating Systems Princi-
national Symposium on Fault-Tolerant ples, pages 155-162, November 1987.
Computing, pages 71-78, June 1991.
[Hartrnan93] John H. Hartman and John K. Ousterhout.
[Barton90] James H. Barton, Edward W. Czeck, Letter to the Editor. Operating Systems Re-
Zary Z. Segall, and Daniel P. Siewiorek. view, 27(1):7-9, January 1993.
Fault injection experiments using FIAT.
[Hennessy90] John. L. Hennessy and David A. Patterson.
IEEE Transactions on Computers,
Computer Architecture: A Quantitative Ap-
39(4):575-582, April 1990.
proach, 2nd Edition. Morgan Kaufmann
[Chapin95] John Chapin, Mendel Rosenblum, Scott De- Publishers, Inc., 1990. page 493.
vine, Tirthankar Lahiri, Dan Teodosiu, and
[Howard88] John H. Howard, Michael L. Kazar,
Anoop Gupta. Hive: Fault Containment for
Sherri G. Menees, David A. Nichols,
Shared-Memory Multiprocessors. In Pro-
M. Satyanarayanan, Robert N. Sidebotham,
ceedings of the 1995 Symposium on Operat-
and Michael J. West. Scale and Perfor-
ing Systems Principles, December 1995.
mance in a Distributed File System. ACM
[Chen96] Peter M. Chen, Wee Teck Ng, Gurushankar Transactions on Computer Systems,
Rajamani, and Christopher M. Aycock. The 6(1):51-81, February 1988.
Rio File Cache: Surviving Operating Sys-
[Johnson82] Mark Scott Johnson. Some Requirements
tem Crashes. Technical Report CSE-TR-
for Architectural Support of Software De-
286-96, University of Michigan, March
bugging. In Proceedings of the 1982 Inter-
1996.
national Conference on Architectural
[Copeland89] George Copeland, Tom Keller, Ravi Krish- Support for Programming Languages and
namurthy, and Marc Smith. The Case for Operating Systems (ASPLOS), pages 140-
Safe RAM. In Proceedings of the Fifteenth 148, April 1982.
International Conference on Very Large
[Kanawati95] Ghani A. Kanawati, Nasser A. Kanawati,
Data Bases, pages 327-335, August 1989.
and Jacob A. Abraham. FERRARI: A Flex-
[DEC94] DEC 3000 300140015001600/70018001900 ible Software-Based Fault and Error Injec-
AXP Models System Programmer's Manu- tion System. IEEE Transactions on
al. Technical report, Digital Equipment Cor- Computers, 44(2):248-260, February 1995.
poration, July 1994.
[Kane92] Gerry Kane and Joe Heinrich. MIPS RISC
[DeWitt84] D.J. DeWitt, R.H. Katz, F. Olken, L.D. Architecture. Prentice Hall, 1992.
Shapiro, M. R. Stonebraker, and D. Wood.
[Kao93] Wei-Lun Kao, Ravishankar K. Iyer, and
Implementation Techniques for Main Mem-
Dong Tang. FINE: A Fault Injection and
ory Database Systems. In Proceedings of
Monitoring Environment for Tracing the
the 1984 ACM SIGMOD International Con-
UNIX System Behavior under Faults. IEEE
ference on Management of Data, pages 1-8,
Transactions on Software Engineering,
June 1984.
19(11): 1105-1118, November 1993.
[Gait90] Jason Gait. Phoenix: A Safe In-Memory
[Kessler90] Peter B. Kessler. Fast breakpoints: Design
File System. Communications of the ACM,
and implementation. In Proceedings of the
33(1):81-86, January 1990.
1990 Conference on Programming Lan-
[Ganger94] Gregory R. Ganger and Yale N. Patt. Meta- guage Design and Implementation (PLDI),
data Update Performance in File Systems. pages 78-84, June 1990.
1994 Operating Systems Design and Imple-
[Lee93] Inhwan Lee and RavishankarK. Iyer.
mentation ( OSDI), November 1994.
Faults, Symptoms, and Software Fault Tol-
[Gray90] Jim Gray. A Census of Tandem System erance in the Tandem GUARDIAN Operat-
Availability between 1985 and 1990. IEEE ing System. In International Symposium on
Transactions on Reliability, 39(4), October Fault-Tolerant Computing (FTCS), pages
1990. 20-29, 1993.
82

<!-- PAGE 10 -->
Leffler89 Samuel J. Leffler, Marshall Kirk McKu- Defects and Their Impact on System Avail-
sick, Michael J. Karels, and John S. Quar- ability-A Study of Field Failures in Operat-
terman. The Design and Implementation of ing Systems. In Proceedings of the 1991
the 4.3BSD Unix Operating System. Addi- International Symposium on Fault-Tolerant
son-Wesley Publishing Company, 1989. Computing, June 1991.
Liskov91 Barbara Liskov, Sanjay Ghemawat, Robert Tanenbaum95 Andrew S. Tanenbaum. Distributed Oper-
Gruber, Paul Johnson, Liuba Shrira, and ating Systems. Prentice-Hall, 1995. page
Michael Williams. Replication in the Harp 146.
File System. In Proceedings of the 1991
Wahbe92 Robert Wahbe. Efficient Data Breakpoints.
Symposium on Operating System Princi-
In Proceedings of the 1992 International
ples, pages 226-238, October 1991.
Conference on Architectural Support for
McKusick90 Marshall Kirk McKusick, Michael J. Programming Languages and Operating
Karels, and Keith Bostic. A Pageable Mem- Systems (ASPLOS), October 1992.
ory Based Filesystem. In Proceedings US-
Wahbe93 Robert Wahbe, Steven Lucco, Thomas E.
ENIX Summer Conference, June 1990.
Anderson, and Susan L. Graham. Efficient
Moran90 J. Moran, Russel Sandberg, D. Coleman, Software-Based Fault Isolation. In Proceed-
J. Kepecs, and Bob Lyon. Breaking ings of the 14th ACM Symposium on Oper-
Through the NFS Performance Barrier. In ating Systems Principles, pages 203-216,
Proceedings of EUUG Spring 1990, April December 1993.
1990.
Wu94 Michael Wu and Willy Zwaenepoel. eNVy:
Ohta90 Masataka Ohta and Hiroshi Tezuka. A Fast A Non-Volatile, Main Memory Storage
/tmp File System by Delay Mount Option. System. In Proceedings of the 1994 Interna-
In Proceedings USENIX Summer Confer- tional Conference on Architectural Support
ence, pages 145-150, June 1990. for Programming Languages and Operat-
ing Systems (ASPLOS), October 1994.
Ousterhout85 John K. Ousterhout, Herve Da Costa, et al.
A Trace-Driven Analysis of the UNIX 4.2
BSD File System. In Proceedings of the
1985 Symposium on Operating System Prin-
ciples, pages 15-24, December 1985.
Rosenblum92 Mendel Rosenblum and John K. Ouster-
hout. The Design and Implementation of a
Log-Structured File System. ACM Transac-
tions on Computer Systems, 10(1):26-52,
February 1992.
Silberschatz94 Abraham Silberschatz and Peter B. Galvin.
Operating System Concepts. Addison-Wes-
ley, 1994. page 200.
Sites92 Richard L. Sites, editor. Alpha Architecture
Reference Manual. Digital Press, 1992.
SPE91 SPEC SDM Release 1.0 Technical Fact
Sheet. Technical report, Franson and Hag-
gerty Associates, 1991.
Sullivan91a M. Sullivan and M. Stonebraker. Using
write protected data structures to improve
software fault tolerance in highly available
database management systems. In Proceed-
ings of the 1991 International Conference
on Very Large Data Bases (VLDB), pages
171-180, September 1991.
Sullivan91b Mark Sullivan and R. Chillarege. Software
83