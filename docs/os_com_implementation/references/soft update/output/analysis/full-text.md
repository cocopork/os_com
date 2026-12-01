# Extracted Text

<!-- PAGE 1 -->
Soft Updates: A Solution to the Metadata
Update Problem in File Systems
GREGORY R. GANGER
Carnegie Mellon UniversityMARSHALL KIRK M
CKUSICK
McKusick.comCRAIG A. N. SOULESCarnegie Mellon UniversityandYALE N. PATTUniversity of Texas, Austin
Metadata updates, such as file creation and block allocation, have consistently been identified
as a source of performance, integrity, security, and availability problems for file systems. Soft
updates is an implementation technique for low-cost sequencing of fine-grained updates to
write-back cache blocks. Using soft updates to track and enforce metadata update dependen-cies, a file system can safely use delayed writes for almost all file operations. This articledescribes soft updates, their incorporation into the 4.4BSD fast file system, and the resultingeffects on the system. We show that a disk-based file system using soft updates achievesmemory-based file system performance while providing stronger integrity and security guar-antees than most disk-based file systems. For workloads that frequently perform updates onmetadata (such as creating and deleting files), this improves performance by more than afactor of two and up to a factor of 20 when compared to the conventional synchronous writeapproach and by 4–19% when compared to an aggressive write-ahead logging approach. Inaddition, soft updates can improve file system availability by relegating crash-recoveryassistance (e.g., the fsck utility) to an optional and background role, reducing file system
recovery time to less than one second.
Categories and Subject Descriptors: C.4 [ Computer Systems Organization ]: Performance of
Systems— Design studies ;Reliability, availability, and serviceability ; C.5.5 [ Computer Sys-
tem Implementation ]: Servers; D.4.2 [ Operating Systems ]: Storage Management; D.4.3
[Operating Systems ]: File Systems Management; E.5 [ Data ]: Files; H.3.2 [ Information
Storage and Retrieval ]: Information Storage
Authors’ addresses: G. R. Ganger, Department of ECE, Carnegie Mellon University, Pitts-
burgh, PA 15217; email: greg.ganger@cmu.edu; M. K. McKusick, McKusick.com, 1614 OxfordStreet, Berkeley, CA 94709-1608; email: mckusick@mckusick.com; C. A. N. Soules, CarnegieMellon University, Pittsburgh, PA 15217; email: soules 1@andrew.cmu.edu; Y. N. Patt, Uni-
versity of Texas, Austin, Austin, TX; email: patt@ece.utexas.edu..Permission to make digital/hard copy of part or all of this work for personal or classroom useis granted without fee provided that the copies are not made or distributed for profit orcommercial advantage, the copyright notice, the title of the publication, and its date appear,and notice is given that copying is by permission of the ACM, Inc. To copy otherwise, torepublish, to post on servers, or to redistribute to lists, requires prior specific permissionand/or a fee.© 2000 ACM 0734-2071/00/0500–0127 $5.00
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000, Pages 127–153.

<!-- PAGE 2 -->
General Terms: Performance, Reliability, Design, Experimentation, Measurement, Security
Additional Key Words and Phrases: File systems, metadata, integrity, failure recovery, disk
caches, write-back caching, delayed writes

## 1. INTRODUCTION
In file systems, metadata (e.g., directories, inodes, and free block maps)
gives structure to raw storage capacity. Metadata consists of pointers anddescriptions for linking multiple disk sectors into files and identifyingthose files. To be useful for persistent storage, a file system must maintainthe integrity of its metadata in the face of unpredictable system crashes,such as power interruptions and operating system failures. Because suchcrashes usually result in the loss of all information in volatile mainmemory, the information in nonvolatile storage (i.e., disk) must always beconsistent enough to deterministically reconstruct a coherent file systemstate. Specifically, the on-disk image of the file system must have nodangling pointers to uninitialized space, no ambiguous resource ownershipcaused by multiple pointers, and no live resources to which there are nopointers. Maintaining these invariants generally requires sequencing (oratomic grouping) of updates to small on-disk metadata objects.
From a performance standpoint, recent and predicted future technology
trends result in a growing disparity between processing performance anddisk access times. This disparity, combined with increasing main memorysizes, dictates that high-performance file systems aggressively employcaching techniques to avoid disk accesses and hide disk latencies. Formetadata updates, which are characterized by strong spatial and temporallocality and by small sizes relative to the units of disk access, this meanswrite-back caching. Write-back caching can substantially improve meta-data update performance by combining multiple updates into a muchsmaller quantity of background disk writes. The savings come from twosources: multiples updates to a single metadata component (e.g., removal ofa recently added directory entry) and multiple independent updates to asingle block of metadata (e.g., several entries added to a directory block).
This article describes soft updates , an implementation technique for
low-cost sequencing of fine-grained updates to write-back cache blocks[Ganger and Patt 1994]. The soft updates mechanism tracks dependenciesamong updates to cached (i.e., in-memory) copies of metadata and enforcesthese dependencies, via update sequencing, as the dirty metadata blocksare written back to nonvolatile storage. Because most metadata blockscontain many pointers, cyclic dependencies occur frequently when depen-dencies are recorded only at the block level. Therefore, soft updates tracksdependencies on a per-pointer basis and allows blocks to be written in anyorder. Any still-dependent updates in a metadata block are rolled-backbefore the block is written and rolled-forward afterward. Thus, dependencycycles are eliminated as an issue. With soft updates, applications always128 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 3 -->
see the most current copies of metadata blocks, and the disk always sees
copies that are consistent with its other contents.
With soft updates, the cost of maintaining integrity is low, and disk-
based file system performance can be within a few percent of a memory-based file system’s performance. For workloads that frequently performupdates on metadata, this improves performance by more than a factor oftwo (and up to a factor of 20) when compared to the conventional approachand by 4–19% when compared to an aggressive write-ahead logging ap-proach. Also, additional update sequencing can be realized with littleperformance loss. So, integrity and security can be improved relative tomany current implementations. Further, the on-disk state can be main-tained such that the file system can be safely mounted and used immedi-ately (without preuse consistency checking, such as the fsck utility [McKu-
sick and Kowalski 1994]) after any system failure other than mediacorruption. This reduces file system recovery times by more than twoorders of magnitude (to less than one second) when compared to fsck-likeapproaches.
Initially proposed and evaluated by Ganger and Patt [1994], soft updates
has now been incorporated into the 4.4BSD fast file system (FFS) used inthe NetBSD, OpenBSD, FreeBSD, and BSDI operating systems [McKusickand Ganger 1999]. This article briefly describes the incorporation. In doingso, it discusses experiences and lessons learned, including some not antici-pated in the original research paper, and shows that achieved performancematches expectations. Specifically, using soft updates in BSD FFS elimi-nates most synchronous writes by allowing safe use of delayed writes formetadata updates. This results in significant performance increases, and,in most cases, the soft updates implementation is within 5% of ideal (i.e.,the same file system with no update ordering). Further, soft updates allowsBSD FFS to provide cleaner semantics, stronger integrity and securityguarantees, and immediate crash recovery at the same time.
The remainder of this article is organized as follows. Section 2 describes
the metadata update problem in more detail, discusses previous solutions,and outlines the characteristics of an ideal solution. Section 3 describes softupdates in general, the implementation of soft updates in the 4.4BSD FFS,some lessons learned from two implementations (the original researchprototype and the production-quality 4.4BSD module), and the effects ofsoft updates on file system availability, semantics, and complexity. Then,Section 4 evaluates the soft updates implementation, comparing it to thedefault 4.4BSD FFS, a version that uses delayed writes for all updates, anda version that uses write-ahead logging. Section 5 summarizes the article’scontributions.
2. THE METADATA UPDATE PROBLEM
Several important file system operations consist of a series of related
modifications to separate metadata structures. To ensure recoverability inthe presence of unpredictable failures, the modifications often must beSoft Updates: A Solution to the Metadata Update Problem in File Systems • 129
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 4 -->
propagated to stable storage in a specific order. For example, when creating
a new file, the file system allocates an inode, initializes it, and constructs adirectory entry that points to it. If the system goes down after the newdirectory entry has been written to disk but before the initialized inode iswritten, consistency may be compromised, since the contents of the on-diskinode are unknown. To ensure metadata consistency, the initialized inodemust reach stable storage before the new directory entry. We refer to thisrequirement as an update dependency , because safely writing the direc-
tory entry depends on first writing the inode. The ordering constraints maponto three simple rules:
(1) Never point to a structure before it has been initialized (e.g., an inode
must be initialized before a directory entry references it).
(2) Never reuse a resource before nullifying all previous pointers to it (e.g.,
an inode’s pointer to a data block must be nullified before that diskblock may be reallocated for a new inode).
(3) Never reset the last pointer to a live resource before a new pointer has
been set (e.g., when renaming a file, do not remove the old name for aninode until after the new name has been written).
The metadata update problem can be addressed with several mecha-
nisms. The remainder of this section discusses previous approaches and thecharacteristics of an ideal solution.
2.1 Previous Solutions
Synchronous Writes. Synchronous writes are used for metadata update
sequencing by many file systems, including the VMS file system [McCoy1990], the DOS file system [Duncan 1986], and most variants of the UNIXfile systems [Ritchie and Thompson 1978; McKusick et al. 1984]. As aresult, metadata updates in these file systems proceed at disk speedsrather than processor/memory speeds [Ousterhout 1990; McVoy andKleiman 1991; Seltzer et al. 1993]. The performance degradation can be sodramatic that many implementations choose to ignore certain updatedependencies, thereby reducing integrity, security, and availability. Forexample, many file systems do not initialize a newly allocated disk blockbefore attaching it to a file, which can reduce both integrity and security,since an uninitialized block often contains previously deleted file data.Also, many file systems do not protect the consistency of the on-disk freeblock/inode maps, electing to reconstruct them after a system failure (e.g.,with the fsck utility [McKusick and Kowalski 1994]).
Nonvolatile RAM (NVRAM). To eliminate the need to keep the on-disk
state consistent, one can employ NVRAM technologies, such as an uninter-ruptable power supply for the entire system or a distinct Flash RAM device[Wu and Zwaenepoel 1994]. With this approach, only updates to theNVRAM need to be kept consistent, and updates can propagate to disk inany order and whenever it is convenient. The performance of this approach130 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 5 -->
far exceeds that of synchronous writes, since ordering updates to RAM is
much less time-consuming. In fact, in addition to eliminating the need forupdate ordering, NVRAM eliminates the need for periodic syncer daemonactivity; write-backs are only required when space needs to be reclaimed.There is a concern that failing operating systems may destroy some of thecontents of the NVRAM cache, but this problem can be prevented with areasonable amount of effort and overhead [Chen et al. 1996]. The maindrawbacks, of course, are the cost of NVRAM and the fact that it is only asolution for systems that are actually equipped with it. In addition, filesystems that rely on distinct NVRAM devices incur additional overheadsfor moving data to and from them. Finally, file system recovery after asystem crash requires both the NVRAM and the disk contents, whichmeans that it is not possible to just move one component or the other froma broken system to a working one. With soft updates, NVRAM-like perfor-mance can be achieved without the extra hardware expenses.
Atomic Updates. Although update sequencing will maintain file system
integrity, an alternative approach is to group each set of dependentupdates as an atomic operation. Most implementations of storage updateatomicity entail some form of write-ahead logging [Hagmann 1987; Chutaniet al. 1992; NCR 1992] or shadow-paging [Chamberlin et. al. 1981; Stone-braker 1987; Chao et al. 1992; Rosenblum and Ousterhout 1992]. Generallyspeaking, these approaches augment the on-disk state with additionalinformation that can be used to reconstruct the committed metadata valuesafter any system failure other than media corruption. Many modern filesystems successfully employ write-ahead logging to improve performancecompared to the synchronous write approach. However, there is still valuein exploring implementations that do not require changes to the on-diskstructures (which may have a large installed base) and may offer higherperformance with lower complexity. In particular, this article and Gangerand Patt [1994] both show that a file system augmented with soft updatesrequires minimal changes to the file system proper and can deliver perfor-mance almost equivalent to having no update ordering at all. The same hasnot been shown for approaches based on update atomicity, and Section 4.5indicates that logging can involve a 4–19% performance degradation.
Scheduler-Enforced Ordering. With appropriate support in disk request
schedulers, a file system can use asynchronous writes for metadata andpass any sequencing restrictions to the disk scheduler with each request[Ganger and Patt 1994]. This approach has been shown to outperform theconventional synchronous write implementation by more than 30% forworkloads that frequently do updates on metadata. However, with suchscheduler-enforced ordering, delayed writes cannot safely be used whensequencing is required, since a disk request scheduler cannot enforce anordering on or prevent dependency cycles among requests not yet visible toit. Also, all disk schedulers, which are generally located in disk devicedrivers or disk drives, must support the modified interface and the corre-sponding sequencing rules.Soft Updates: A Solution to the Metadata Update Problem in File Systems • 131
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 6 -->
Interbuffer Dependencies. Another approach is to use delayed writes for
all updates and have the cache write-back code enforce an ordering on diskwrites. Tracking dependencies among buffers is straightforward, but thisapproach provides only a marginal reduction in the number of synchronouswrites. The lack of improvement occurs because the system must avoid thecreation of circular dependencies. Whenever a circular dependency is aboutto be created, the system must prevent the circularity (e.g., by doing asynchronous write). Unfortunately, circular dependencies quickly arise inthe normal course of file system operation. For example, consider a filecreation and a file deletion performed in the same directory. The filecreation requires that the inode block be written before the directory. Thefile deletion requires that the directory be written before the inode block.For correct operation, this scenario must revert to the use of synchronouswrites or some other update ordering mechanism.
2.2 Characteristics of an Ideal Solution
An ideal solution to the metadata update problem would provide immediate
stability and consistency of all metadata updates with no restrictions onon-disk data organization, no performance overhead, and no special hard-ware support. Unfortunately, to our knowledge, no such solution exists.One must therefore choose to relax the constraints in one or more of theseareas. For general-purpose file systems, we believe that consistency is notnegotiable and that requirements for special hardware support should beavoided. In many environments, users are willing to compromise immedi-ate stability and live with a small window of vulnerability for new data(e.g., 30 seconds) in order to achieve much higher performance. With theseassumptions, we wish to find a software-only implementation of consistentmetadata updates with the smallest possible performance penalty given asmall write-back window. In approximate order of importance, the perfor-mance-related characteristics of an ideal solution are:
(1) Applications should never wait for disk writes unless they explicitly
choose to do so for application-specific purposes.
(2) The system should propagate modified metadata to disk using the
minimum possible number of disk writes, given the allowed window ofvulnerability. Specifically, this requires aggressive write-back cachingof metadata structures to absorb and coalesce writes.
(3) The solution should minimize the amount of main memory needed to
cache dirty metadata and related auxiliary information. This willmaximize the availability of memory for other purposes.
(4) The cache write-back code and the disk request scheduler should not be
constrained in choosing what blocks to write to disk when, beyond theminimal restrictions necessary to guarantee consistency. This flexibil-ity is important for scheduling algorithms that reduce mechanicalpositioning delays [Denning 1967; Worthington et al. 1994].132 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 7 -->
Soft updates provides a reasonable approximation of this ideal.
3. SOFT UPDATES
This section describes the soft updates mechanism. It consists of an
overview of the approach, a description of an implementation of softupdates in a UNIX file system, and discussion of the impact of soft updateson availability, semantics, and complexity.
3.1 Overview
The soft updates mechanism allows safe use of write-back caching for
metadata blocks. As discussed earlier, this improves performance by com-bining multiple metadata updates into a much smaller quantity of back-ground disk writes. However, to maintain integrity in the face of unpredict-able failures, sequencing constraints must be upheld as dirty blocks arepropagated to stable storage. To address this requirement, the soft updatesmechanism maintains dependency information, associated with any dirtyin-memory copies of metadata, to keep track of sequencing requirements.When performing a metadata update, the in-memory copy of the relevantblock is modified normally, and the corresponding dependency informationis updated appropriately. The dependency information is then consultedwhen dirty blocks are flushed to disk.
When we began this work, we envisioned a dynamically managed DAG
(Directed, Acyclic Graph) of dirty blocks for which disk writes are issuedonly after all writes on which they depend complete. In practice, we foundthis to be a very difficult model to maintain, being susceptible to cyclicdependencies and aging problems (e.g., blocks could consistently havedependencies and never be written to stable storage). Like false sharing inmultiprocessor caches, these difficulties relate to the granularity of thedependency information. The blocks that are read from and written to diskoften contain multiple structures (e.g., inodes or directory fragments), eachof which generally contains multiple dependency-causing components (e.g.,block pointers and directory entries). As a result, originally independentchanges can easily cause dependency cycles (see Figure 1) and excessiveaging. Detecting and handling these problems increases implementationcomplexity and reduces performance.
With soft updates, dependency information is maintained at a very fine
granularity: per field or pointer. “Before” and “after” versions are kept foreach individual update (e.g., the addition of a directory entry or the settingof a block pointer) together with a list of updates on which it depends. Adirty block can be written to disk at any time, as long as any updateswithin the in-memory block that have pending dependencies are firsttemporarily “undone” (rolled back). This guarantees that every block writ-ten to disk is consistent with respect to the current on-disk state. Duringthe disk write, the block is locked to prevent applications from seeing therolled-back state. When a disk write completes, any undone updates in thesource memory block are restored before the block is unlocked. So, forSoft Updates: A Solution to the Metadata Update Problem in File Systems • 133
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 8 -->
example, the two metadata blocks in Figure 1(c) can be safely transferred
to disk with three writes (see Figure 2). With this approach, dependencycycles do not occur because independent sequences of dependent updatesremain independent and no single sequence is cyclic. Aging problems do notoccur because new dependencies are not added to existing update se-quences.
3.1.1 Design Issues . Prior to each update for which sequencing will be
required, dependency information must be set up. While soft updates, inessence, employs an in-memory log of update dependencies, efficiencyrequires more aggressive indexing (e.g., to identify the associated block)and cross-referencing (e.g., to identify dependent updates) of dependencystructures. The modules that flush dirty cache blocks must also be modifiedto check and enforce dependencies appropriately. Many dependenciesshould be handled by the undo/redo approach described above. Others canbe more efficiently handled by postponing in-memory updates until afterthe updates on which they depend reach stable storage. This deferredupdate approach is only safe when freeing file system resources, sinceapplications can not be shown out-of-date data. In a sense, deferredupdates are undone until the disk writes on which they depend complete.Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< --,#0 >
< C,#7 >< B,#5 >Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< A,#4 >
< C,#7 >< B,#5 >
Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< A,#4 >
< C,#7 >< --,#0 >(a) Original Organization (b) Create File A
(c) Remove File B
Fig. 1. A Cyclic Dependency. (a), (b), and (c) each show the same pair of in-memory metadata
blocks. The shaded metadata structures are unowned and available for allocation. The arrowsindicate dependencies. (a) shows the blocks before any updates. (b) shows the blocks aftercreating file A. When creating a new file, the newly initialized inode must be written to diskbefore the new directory entry. (c) shows the blocks after removing file B. When removing afile, the reset directory entry must be written before the reinitialized inode. Viewed at a blocklevel, the two metadata blocks in (c) depend on each other. Viewed at a finer granularity, thereare two independent update sequences.134 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 9 -->
Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< --,#0 >
< C,#7 >< B,#5 >Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< A,#4 >
< C,#7 >< --,#0 >
(a) After Metadata UpdatesMain Memory Disk
Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< --,#0 >
< C,#7 >< --,#0 >Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< A,#4 >
< C,#7 >< --,#0 >
(b) Safe Version of Directory Block Written
Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< --,#0 >
< C,#7 >< --,#0 >Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< A,#4 >
< C,#7 >< --,#0 >
(c) Inode Block Written
Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< A,#4 >
< C,#7 >< --,#0 >Inode #4
Inode #5Inode #6Inode #7Inode Block Directory Block
< A,#4 >
< C,#7 >< --,#0 >
(d) Directory Block Written
Fig. 2. Undo/redo operations in soft updates. (a) shows the in-memory and on-disk copies of
the two modified metadata blocks from Figure 1(c). (b), (c), and (d) show the same blocks aftereach of three disk writes. For the duration of each disk write, the in-memory copy matches theresulting on-disk copy, and locks prevent any application from observing out-of-date informa-tion. As desired, the application-visible copies of metadata are always fully up-to-date, and theon-disk copy of the file system is always internally consistent.Soft Updates: A Solution to the Metadata Update Problem in File Systems • 135
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 10 -->
When a disk write completes, there is often some processing needed to
update/remove dependency information, restore undone changes, and dealwith deferred work. An implementation of soft updates requires somemethod of performing these tasks in the background. Very simple changescan be made during the disk I/O completion interrupt service routine (ISR),which generally calls a predefined procedure in the higher-level module(e.g., a file system) that issued the request. However, any task that canblock and wait for a resource (e.g., a lock or, worse yet, an uncached diskblock) cannot be handled in this way. Such tasks must be handled outsideof the ISR, preferably by a background process that executes in the nearfuture (e.g., within a few seconds).
3.2 Soft Updates in the 4.4BSD Fast File System
Soft updates has been implemented in the 4.4BSD FFS [McKusick et al.
1984] used in the NetBSD, OpenBSD, FreeBSD, and BSDI operatingsystems. The basic operation of the 4.4BSD implementation of soft updatesis based on and similar to the SVR4 implementation [Ganger and Patt1994], but it is more complete, robust, and clean. This section overviews theoperation of soft updates in these two systems; much more detaileddescriptions are provided by Ganger and Patt [1995] and McKusick andGanger [1999].
In both implementations, almost all of the synchronous and asynchro-
nous metadata updates have been replaced with delayed writes. The mainexceptions are: (1) when the user explicitly requests synchronous updates,as with the fsync() system call or the O_SYNC modifier to the open() system
call, and (2) when mounting or unmounting a file system. Dependency-setup code has been added before each update that requires sequencing.The disk write routines have been modified to perform the appropriateundo/redo actions on source memory blocks. Background processing thatcannot be handled during the ISR is performed by the syncer daemon whenit next awakens.
In FFS-based file systems, there are four main structural changes that
require sequenced metadata updates: (1) block allocation, (2) block deallo-cation, (3) link addition (e.g., file creation), and (4) link removal. Thedependencies associated with each are described below together with abrief description of how they are handled in both implementations.
Block Allocation. When a new block or fragment is allocated for a file,
the new block pointer (whether in the inode or an indirect block) should notbe written to stable storage until after the block has been initialized.
1Also,
if the on-disk free space maps are being protected (See Section 3.3), the free
1Most file systems do not actually guarantee that newly allocated blocks are initialized on
disk. Because it is expensive with synchronous writes (e.g., factor of two reduction in createperformance [Ganger and Patt 1994]), no traditional FFS implementation with which we arefamiliar supports it. Because it is inexpensive with soft updates (e.g., around 2% overhead,with a maximum of 8% observed), guaranteeing initialization of new allocations is the defaultin our implementation. All of our experiments utilize this default.136 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 11 -->
space map from which the block or fragment is allocated must be written to
disk before the new pointer. These two dependencies are independent ofeach other and apply to allocation of both file blocks and indirect blocks. Inour implementations, both dependencies are enforced by undo/redo on theblock pointer and the file size. So, for example, when an inode with anunsafe block pointer (i.e., one for which there are unsatisfied dependencies)is written to disk, the in-memory copy is first modified such that thepointer is nullified, and, if appropriate, the file size is reduced. After thedisk write completes, the undone modifications are replayed so that the filesize and block pointer are restored to their most current in-memory values.
Block Deallocation. A deallocated disk block must not be reused before
the previous on-disk pointer to it has been reset. In our implementations,we satisfy this requirement by not deallocating a block (i.e., setting the bitsin the in-memory free space map) until after the reset block pointer reachesstable storage. When block deallocation is requested, the appropriatein-memory pointers are nullified, and control returns to the caller. Onlyafter the modified metadata block has propagated to disk are the blocksactually deallocated and made available for reuse. Of course, recentlyallocated blocks to which pointers have not yet been written to disk can beimmediately deallocated.
Link Addition. When adding a directory entry, the (possibly new) inode,
with its incremented link count, must be written to disk before the newdirectory entry’s pointer to it. Also, if the inode is new and the on-disk freemaps are being protected, the free inode map from which the inode isallocated must be written to disk before the new pointer. These twodependencies are independent of each other. In our implementations, bothdependencies are enforced by undo/redo on the inode pointer field of thedirectory entry, since nullifying this field is sufficient to identify the entryas invalid after a system failure.
Link Removal. When removing a directory entry, the on-disk directory
entry’s inode pointer must be nullified before the corresponding on-diskinode’s link count is decremented (possibly freeing the inode for reuse).
2In
our implementations, we achieve this by not decrementing the in-memoryinode’s link count until after the reset pointer reaches stable storage. So,when link removal is requested, the in-memory directory entry is nullified.Also, if the directory entry was recently added and not yet written to disk,the inode’s link count is immediately decremented. (In this case, the linkaddition and removal are serviced with no disk writes.) Otherwise, controlis returned to the caller, and the inode’s link count is not decremented untilafter the dirty directory block is written to stable storage.
2The actual requirement is that the on-disk inode should not be reinitialized or pointed to by
the free inode map (if the on-disk map is to be trusted after failure) before all previous on-diskdirectory entry pointers to it have been nullified. Our more stringent requirement simplifiesthe implementation and protects on-disk link counts for safe postcrash file system use.Soft Updates: A Solution to the Metadata Update Problem in File Systems • 137
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 12 -->
3.3 File System Recovery
Most file system implementations minimize update sequencing in order to
reduce the performance degradation caused by synchronous writes. As aresult, they require time-consuming, off-line assistance (e.g., the fsck
utility) before a file system can be safely used after any system failure.Because update sequencing costs so little with soft updates, our enhancedfile systems extend the set of protected updates to guarantee that theon-disk metadata can always be used safely (except when media corruptiondestroys live metadata), eliminating the need for premount crash-recoveryassistance. So, with our soft updates implementation, a file system can besafely mounted and used immediately after a system failure. However, itmay contain several minor inconsistencies:
—Unused blocks may not appear in the free space maps.—Unreferenced inodes may not appear in the free inode maps.—Inode link counts may exceed the actual number of associated directory
entries, which can lead to unclaimed blocks and inodes over time.
One can run the fsck utility on the file system, when it is convenient to
have file system downtime, to reclaim unreferenced resources, and correctlink counts. In the latest versions of most 4.4BSD-based OSes, a back-ground version of fsck can be used to reclaim these resources while the file
system is actively being used [McKusick and Ganger 1999].
Maintaining the dependencies described in Section 3.2 is sufficient to
guarantee that the on-disk copies of inodes, directories, indirect blocks, andfree space/inode bitmaps are always safe for immediate use after a systemfailure. However, FFS maintains a number of free block/inode counts inaddition to the bitmaps. These counts are used to improve efficiency duringallocation and therefore must be consistent with the bitmaps for safeoperation. Because we know of no convenient way to guarantee postcrashconsistency of these counts via update sequencing, we simply recomputethem from the bitmaps when mounting a file system after a crash. By notrequiring that the fsck utility be run on the file system after a crash, soft
updates reduces file system recovery time by more than two orders ofmagnitude (see Section 4.4).
3.4 File System Semantics
The use of synchronous writes to sequence metadata updates does not
imply synchronous file system semantics. In most implementations, thelast write in a sequence of metadata updates is asynchronous or delayed.Therefore, when a file system call returns control to the caller, there is noguarantee that the change is permanent. For link addition (e.g., filecreation) and block allocation, the last update adds the new name andpointer to the directory block, inode, or indirect block. As a result, such138 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 13 -->
changes are not permanent when control returns to the caller.3For link
removal and block deallocation, on the other hand, the last update modifiesthe free space/inode maps. When control returns to the caller, the link ispermanently removed, and/or the blocks have been deallocated and areavailable for reuse. With soft updates, neither is true. In particular,deallocated resources do not become available for reuse until after thereinitialized inode or indirect block reaches stable storage.
Some system calls have a flag telling the file system to guarantee that
changes are permanent before returning. It may be useful to augmentadditional file system calls (e.g., link addition) with such a flag in order tosupport certain applications (e.g., those that require lock files).
It is important to note that soft updates does not significantly increase
the amount of data that can be lost when the system crashes. Rather, usingsoft updates allows a file system to employ the same write-back strategiesfor metadata as it uses for file data. When file systems employ soft updates,users will continue to face the same persistence dangers that they alreadychoose to accept with any given system (e.g., potential for loss of 30 secondsworth of information in most UNIX-derived systems).
3.5 Implementation Complexity and Lessons Learned
The original soft updates implementation consisted of 1800 lines of com-
mented C code and only required (minor) changes to the file system andbuffer cache modules. The implementation was largely straightforward,containing many procedures with similar code for dependency structureinitialization, scanning, and deallocation. No changes to the on-disk meta-data structures were required. Having learned key lessons from an initialimplementation, a single graduate student completed a partial soft updatesimplementation (described by Ganger and Patt [1994]) in three weeks.Update sequencing for fragment extension and the free space/inode mapstook an additional two weeks to add and debug.
The transition of soft updates from research prototype to product-quality
software (for 4.4BSD) came with several lessons and problems that weremore complex than was suggested in the original research papers. Some ofthese issues were known shortcomings of the research prototype, and somewere simply the result of differences in the host operating systems. Others,however, only became evident as we gained operational experience withsoft updates. The remainder of this section describes the most significant ofthese issues.
The “fsync“ System Call. The “fsync” system call requests that a specific
file be completely committed to stable storage and that the system call notreturn until all associated writes have completed. The task of completingan “fsync” requires more than simply writing all the file’s dirty data blocksto disk. It also requires that any unwritten directory entries that referencethe file also be written, as well as any unwritten directories between the
3Software locking schemes that use lock files may encounter surprises because of this.Soft Updates: A Solution to the Metadata Update Problem in File Systems • 139
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 14 -->
file and the root of the file system. Simply getting the data blocks to disk
can be a major task. First, the system must check to see if the bitmap forthe inode has been written, finding the bitmap and writing it if necessary.It must then check for, find, and write the bitmaps for any new blocks inthe file. Next, any unwritten data blocks must go to disk. Following thedata blocks, any first-level indirect blocks that have newly allocated blocksin them are written, followed by any double indirect blocks, then tripleindirect blocks. Finally, the inode can be written, which will ensure thatthe contents of the file are on stable store. Ensuring that all names for thefile are also on stable storage requires data structures that can determinewhether there are any uncommitted names and, if so, in which directoriesthey occur. For each directory containing an uncommitted name, the softupdates code must go through the same set of flush operations that it hasjust done on the file itself.
Although the “fsync” system call must ultimately be done synchronously,
this does not mean that the flushing operations must each be donesynchronously. Instead, whole sets of bitmaps or data blocks are pushedinto the disk queue, and the soft updates code then waits for all the writesto complete. This approach is more efficient because it allows the disksubsystem to sort all the write requests into the most efficient order forwriting. Still, the “fsync” part of the soft updates code generates most of theremaining synchronous writes in the file system.
Unmounting File Systems. Unmounting a file system requires finding
and flushing all the dirty blocks that are associated with the file system.Flushing these blocks may lead to the generation of background activitysuch as removing files whose reference count drops to zero as a result oftheir nullified directory entries being written. Thus, the system must beable to find all background activity requests and process them. Even on aquiescent file system, several iterations of file flushes followed by back-ground activity may be required.
Memory Used for Dependency Structures. One concern with soft updates
is the amount of memory consumed by the dependency structures. Thisproblem was attacked on two fronts: memory efficiency and usage bound-ing.
The prototype implementation generally used multiple structures for
each update dependency: one for the “depender” and one for each “de-pendee.” For example, each time a block was allocated, new dependencystructures were associated with the disk block, the bitmap, and the inode(the “depender” in this case). The 4.4BSD soft updates code instead uses asingle dependency structure to describe a block allocation. This one depen-dency structure is linked into multiple lists: one for the allocated block, onefor the bitmap, and one for the inode. By constructing lists rather thanusing separate structures, the demand on memory was reduced by about40%.
In actual operation, we have found that the additional dynamic memory
used for soft updates structures is roughly equal to the amount of memory140 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 15 -->
used by vnodes plus inodes; for a system with 1000 vnodes, the additional
peak memory used is about 300KB. The one exception to this guidelineoccurs when large directory trees are removed. In this case, the file systemcode can get arbitrarily far ahead of the on-disk state, causing the amountof memory dedicated to dependency structures to grow without bound. The4.4BSD soft updates code monitors the memory load for this case andprevents it from growing past a tunable upper bound. When the bound isreached, new dependency structures can only be created at the rate atwhich old ones are retired. This reduces the sustained rate of file removalto disk speeds, but does so 20 times more efficiently than the traditionalsynchronous write file system. In steady-state, the soft updates removealgorithm requires about one disk write for each ten files removed, whilethe traditional file system requires at least two writes for every fileremoved.
Useless Write-Backs. While soft updates allows blocks to be written
back in any order, blocks with pending dependencies will remain dirty aftera disk write. When we instrumented the initial BSD soft updates code, wefound that 10–20% of all disk writes had pending dependencies and wereimmediately redirtied by the required roll-back. Many of these “useless”writes occurred because the default syncer daemon algorithm producednearly worst-case ordering of disk writes. Specifically, it initiated all diskwrites associated with particular files in a burst, which meant that all ofthem were initiated before any of them completed. By modifying the flushroutines to roughly prioritize block write-backs based on dependency infor-mation, we eliminated over 50% of these “useless” write-backs. The revisedsyncer daemon initiates and waits for writes for bitmap blocks, data blocks,and other nondependent blocks. Only after these all complete does thesyncer move on to metadata blocks that previously had pending dependen-cies—at that point, many no longer will.
Having found success with this simple technique, we set out to eliminate
other causes of roll-back triggered I/O. A second place where we foundsuccess was in the cache reclamation code. By replacing the default LRUscheme with a scheme that avoids selecting a block with pending dependen-cies, we further reduced the number of roll-back triggered disk writes byabout half (to less than one quarter of its original value). The eventuallyselected block is also generally much more efficient to reclaim and lesslikely to be reused than a dirty, dependent metadata block.
The fsck Utility. In a conventional file system implementation, file
removal happens within a few milliseconds. Thus, there is a short period oftime between the directory entry being removed and the inode beingdeallocated. If the system crashes during a bulk tree removal operation,there are often no inodes lacking references from directory entries, thoughin rare instances there may be one or two. By contrast, in a system runningwith soft updates, many seconds may elapse between the time that thedirectory entry is deleted and the time that the inode is deallocated. If thesystem crashes during a bulk tree removal operation, there are usuallySoft Updates: A Solution to the Metadata Update Problem in File Systems • 141
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 16 -->
tens to hundreds of inodes lacking references from directory entries.
Historically, fsck placed any unreferenced inodes into the lost 1found
directory. This action is reasonable if the file system has been damaged bya media failure that results in the loss of one or more directories. However,it often stuffs the lost 1found directory with partially deleted files when
running with soft updates. Thus, the fsck program must be modified to
check that a file system is running with soft updates and clear out ratherthan saving unreferenced inodes, unless it has determined that unexpecteddamage has occurred to the file system in which case the files are saved inlost 1found .
A peripheral benefit of soft updates is that fsck can trust the allocation
information in the bitmaps. Thus, it only needs to check the subset ofinodes in the file system that the bitmaps indicate are in use. Althoughsome of the inodes marked “in use“ may be free, none of those marked freewill ever be in use.
4. PERFORMANCE EVALUATION
In this section, we compare soft updates to its upper bound and show that a
file system using soft updates can achieve full metadata integrity at littlecost in performance or availability. We further show that this upper boundrepresents a substantial increase in performance and availability whencompared to the conventional synchronous write approach. We also showthat soft updates compares favorably to write-ahead logging in BSD FFS.
The results of several comparisons are provided, each highlighting a
different aspect of soft updates performance. Microbenchmarks are used tofocus on particular activities and set expectations for more completeworkloads. Macrobenchmark workloads show the impact of soft updates inmultiprogramming and news/mail server environments; rough data from areal system using soft updates in the field confirm the benchmark results.Measurements of postcrash recovery time show that soft updates canimprove availability significantly. Finally, comparisons with write-aheadlogging indicate that soft updates provides similar or better performancefor BSD FFS.
4.1 Experimental Setup
Most of our experiments compare the performance of three instances of
FreeBSD’s FFS file system, referred to in the article as No Order ,Conven-
tional , and Soft Updates .No Order corresponds to FreeBSD FFS mounted
with the O_ASYNC option, which causes the file system to ignore orderingconstraints and use delayed writes for all metadata updates. This baselinehas the same performance and lack of reliability as the delayed mountoption described in Ohta and Tezuka [1990]. It is also very similar to thememory-based file system described in McKusick et al. [1990]. No Order
represents an upper bound on the FreeBSD FFS performance that can beachieved by changing only the mechanisms used to deal with metadata142 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 17 -->
integrity.4Conventional corresponds to the default FreeBSD FFS imple-
mentation, which uses synchronous writes to sequence metadata updates.Soft Updates corresponds to the same FreeBSD FFS modified to use soft
updates. Section 4.5 compares Soft Updates to a write-ahead logging
version of FreeBSD FFS; details are provided in that section.
With one exception, all experiments are performed on commodity PC
systems equipped with a 300MHz Pentium II processor, 128MB of mainmemory, and two 4.5GB Quantum Viking disk drives (Fast SCSI-2, 7200RPM, 8ms average seek for reads). One disk drive holds the root, home, andswap partitions, and the second drive is used for the file system under test.The operating system is FreeBSD 4.0, and all experiments are run with noother nonessential activity in the system. All of the file system instancesbenefit from the general FFS enhancements included in FreeBSD 4.0,including block reallocation [Smith and Seltzer 1996] and extent-likeclustering [McVoy and Kleiman 1991]. Each experimental result is anaverage of numerous measurements, and metrics of variation are providedwith the data.
4.2 Microbenchmark Performance Analysis of Soft Updates
This subsection uses microbenchmarks taken from Seltzer et al. [1995] to
illustrate the basic performance characteristics of BSD FFS using softupdates. Specifically, the microbenchmarks measure the speed with whicha system can create, read, and delete 32MB of data for files that range insize from 2KB to 4MB. The files are spread across directories, with no morethan 50 files per directory, to prevent excessive name lookup overheads.Before each measurement, the file cache is emptied by unmounting andthen remounting the file system under test. Intuitively, we expect to findthat No Order and Soft Updates perform similarly and that they both
outperform Conventional for the create and delete experiments. For the
read experiments, which involve no metadata update ordering, we expectall three to perform identically.
Figure 3 shows the results of the create microbenchmark, which do
match overall expectations: No Order and Soft Updates are similar in
performance and both outperform Conventional . For all three, throughput
improves with file size up to 64KB, since, up to this size, a contiguouslyallocated file can be written in a single disk operation. The performancedrops after 64KB, because files larger than 64KB involve at least twocontiguous data segments. Files beyond 104KB in size additionally requirean indirect block. Beyond 104KB, bandwidth increases with file size again,as the cost of the indirect block is amortized over more and more data. Thesmall drop at 1024KB for No Order and Soft Updates occurs because the
file system cannot fit all 32MB of data in one cylinder group, which thebenchmark and allocation routines try to do for these two cases (32 and 8
4Better performance could be achieved by disabling the syncer daemon, which would also
eliminate the guarantee that new data blocks are written to disk soon after creation (e.g.,within 30 seconds).Soft Updates: A Solution to the Metadata Update Problem in File Systems • 143
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 18 -->
files, respectively); as a result, the last file created is split between two
cylinder groups, which causes a performance drop mainly because thesecond bitmap must be read from disk. The three implementations con-verge as the file size increases, because the cost of writing the data beginsto dominate the cost of the two synchronous writes required by Conven-
tional for file creation.
Figure 4 shows the results of the delete microbenchmark. As expected,
Soft Updates and No Order dramatically outperform Conventional .I n
addition, Soft Updates outperforms No Order , because No Order is actually
removing the files as it goes whereas soft updates is simply generatingwork orders for the background process to do the removals. The largeperformance drop at 104KB results from the per-file disk read required byall schemes to fetch the indirect block. (Recall that each experiment starts024681012
1 4 16 64 256 1024 4096Throughput (in MB/sec)
File Size (in KB)No Order
Soft-Updates
Conventional
Fig. 3. Create throughput, in megabytes/second, as a function of file size. The values are
averages of 25 runs, and all coefficients of variation are below 0.07.
05001000150020002500300035004000
1 4 16 64 256 1024 4096Throughput (in files/sec)
File Size (in KB)No Order
Soft-Updates
Conventional
Fig. 4. Delete throughput, in files/second, as a function of file size. The values are averages of
25 runs, and most coefficients of variation are below 0.1. The one exception is the 4096KB datapoint for Soft Updates , for which the coefficient of variation is 0.13.144 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 19 -->
with a cold cache.) Above 104KB, No Order is approximately 3 times faster
than Conventional , because both are limited by synchronous disk I/O (one
disk read per file versus one disk read and two disk writes per file). Again,by pushing actual removal to the background, Soft Updates avoids most of
this performance drop. For all schemes, file deletion throughput tends todecrease with file size, because the work involved with each file’s deletionincreases.
Figure 5 shows the results of the read microbenchmark. As before,
performance increases with file size but drops significantly when the filesize requires an indirect block and thus an extra noncontiguous read. Asexpected, there are no significant differences in performance between No
Order andConventional , since there are no update dependencies associated
with reading a file. The surprising difference between these and Soft
Updates for files larger than 96KB is a microbenchmark artifact related to
BSD FFS’s reallocation scheme (for achieving maximum contiguity) and theuse of delayed deallocation in Soft Updates ; by delaying deallocation, Soft
Updates prevents BSD FFS from placing indirect blocks in undesirable disk
locations for this microbenchmark. Though all of the results reported inthis article include BSD FFS’s default reallocation schemes, we haveverified that this read microbenchmark behavior does not recur in any ofthe other experiments; with reallocation disabled, read microbenchmarkperformance is identical for the three implementations, and the otherbenchmarks have the same relative performance as reported.
Figure 6 shows the total number of disk writes initiated during the
create microbenchmark. As expected, the number of disk writes for Soft
Updates is close to the number for No Order and significantly smaller than
the number for Conventional . For 2KB thru 64KB files, Conventional
involves approximately 3.1 disk writes per file, which includes 2 synchro-nous disk writes to create the file, 1 asynchronous disk write of the data,and a partial disk write for coalesced updates to bitmap blocks and1234567891011
1 4 16 64 256 1024 4096Throughput (in MB/sec)
File Size (in KB)No Order
Soft-Updates
Conventional
Fig. 5. Read throughput, in megabytes/second, as a function of file size. The values are
averages of 25 runs, and all coefficients of variation are below 0.04.Soft Updates: A Solution to the Metadata Update Problem in File Systems • 145
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 20 -->
directory inodes. For these same file sizes, Soft Updates and No Order
involve approximately 1.1 disk writes per file, corresponding to 1 asynchro-nous disk write of the data and a partial disk write for coalesced updates tobitmap, inode, and directory blocks. Thus, Soft Updates both eliminates
synchronous writes and reduces the number of disk writes, coalescingmany metadata updates into a much smaller number of disk writes. Above64KB, the gap between implementations closes as the file size grows, andthe data block writes become a larger fraction of the total. The lines driftdown between 2KB and 64KB, because the number of files created de-creases as the file size gets larger.
4.3 Overall System Performance with Soft Updates
To illustrate how soft updates can be expected to perform in normal
operation, we present measurements from two system benchmarks (Sdetand Postmark) and one system in real use.
Sdet. Figure 7 compares the three implementations using the depre-
cated Sdet benchmark from SPEC. This benchmark concurrently executesone or more scripts of user commands designed to emulate a typical
software-development environment (e.g., editing, compiling, and variousUNIX utilities). The scripts are generated from a predetermined mix ofcommands [Gaede 1981; 1982]. The reported metric is scripts/hour as afunction of the script concurrency. As expected, the overall results are thatSoft Updates is very close in performance to No Order (always within 3%)
and that both significantly outperform Conventional (by 6X with no script
concurrency and by more than 8X with script concurrency). Throughputdecreases with concurrency for Conventional because of locality-ruining
competition for its bottleneck resource, the disk. For No Order and Soft
Updates , on the other hand, throughput increases with the addition of
concurrency, because the portion of CPU unused by a lone script during its020000400006000080000100000120000
1 4 16 64 256 1024 4096Number of Writes
File Size (in KB)No Order
Soft-Updates
Conventional
Fig. 6. Total number of disk writes for the create microbenchmark, as a function of file size.
The values are averages of 25 runs, and all coefficients of variation are below 0.13.146 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 21 -->
few synchronous disk requests (mainly reads) can be used by concurrent
scripts. As script concurrency increases (e.g., 10 and beyond), contextswitching and memory pressure slowly reduce performance for all threeschemes.
Postmark. Table I compares the three implementations using a file
system benchmark called Postmark [Katcher 1997]. Postmark was de-signed to measure file system performance for the ephemeral small-fileworkloads seen in environments such as electronic mail, netnews, andWeb-based commerce. Postmark creates a pool of random text files ofvarying sizes, and then measures the time required to execute a specifiednumber of transactions . Each transaction, randomly selected, consists of
two of four actions: create a file of a random length (within bounds), deletea file, read a file in its entirety, or append data to an existing file.Comparative results from the benchmark reportedly match the experiencesof Internet Service Providers [Katcher 1997]. Our experiments use thedefault benchmark settings: 30,000 transactions, equal bias across actions,file sizes between 512 bytes and 16KB, initial pool of 1000 files and 10directories. The overall results again match expectations: Soft Updates
performance is within 3% of No Order , and both outperform Conventional
by 3.7X. Soft Updates outperforms No Order by 3% because it pushes
deletion activity to the background.0500100015002000
0 5 10 15 20Throughput (in Scripts/Hour)
Number of Concurrent ScriptsNo Order
Soft-Updates
Conventional
Fig. 7. Sdet results, in scripts per hour, for three script concurrency values. Each value is an
average of 5 runs, and the coefficients of variation are all below 0.085.
Table I. Postmark Results, in File System “Transactions per Second.” The values are
averages of 5 runs, and the standard deviations are given in parentheses.
File System Transactions
Configuration per Second
No Order 165 (2.4)
Soft Updates 170 (3.0)
Conventional 45.4 (1.1)Soft Updates: A Solution to the Metadata Update Problem in File Systems • 147
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 22 -->
Central Mail Service. To show that the benchmark results correlate well
with reality, we compare the performance of a machine running as thecentral mail server for Berkeley Software Design, Inc. run with andwithout soft updates (i.e., Conventional and Soft Updates ). The administra-
tor was obviously unwilling to run it in No Order mode, since this is a
production machine and because people will not tolerate loss of their mail.The hardware is roughly equivalent to our experimental system except thatthe mail spool is striped across three disks. Statistics were gathered for 30days of nonweekend operation in each mode. Table II compares the averagenumber of disk writes for a nonweekend 24-hour period.
The normal file system averaged over 40 writes per second with a ratio of
synchronous to asynchronous writes of 1:1. With soft updates, the writerate dropped to 12 per second, and the ratio of synchronous to asynchro-nous writes dropped to 1:8. For this real-world application, soft updatesrequires 70% fewer writes, which triples the mail handling capacity of themachine. While we do not have data on the relative email loads of the mailserver during the two measurement periods, we were told by the systemadministrators that going back to Conventional after the month with Soft
Updates was not an option—the email load had grown over the experimen-
tal period to a point where the server could not keep up without softupdates. In addition, these data were collected before the write-back tuningdescribed in Section 3.5, which could be expected to further reduce thewrite activity.
4.4 File System Recovery Time
Table III compares the file system recovery times of Soft Updates and
Conventional for empty and 76% full file systems. No Order uses the same
recovery mechanism ( fsck)a s Conventional , but often cannot fully recover
to a consistent state.
For FreeBSD’s default FFS on our experimental platform, the fsck utility
executes in 5 seconds for an empty file system and requires 2.5 minutes ormore for a file system that is 76% full. With soft updates, on the otherhand, the same file systems can be mounted after a system failure in 0.35seconds, regardless of how full they are. This includes the time necessary toread and modify the superblock, read all cylinder group blocks, recomputethe auxiliary free space/inode counts, and initialize the various in-memorystructures. Only the recomputation step is unique to the soft updatesimplementation.Table II. Average Number of Disk Writes Observed for a Nonweekend 24-Hour Period on a
Central Mail Server
File System
ConfigurationDisk Writes
Sync Async
Conventional 1,877,794 1,613,465
Soft Updates 118,102 946,519148 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 23 -->
To verify that soft updates correctly protects metadata integrity, we
simulated unpredictable system failures by hitting the “halt button” atrandom points during benchmark execution. In 25 trials, we found noinconsistencies other than unclaimed free space. While not conclusive,these results give us some confidence in the implementation. For compari-son purposes, we repeated this experiment for the other two implementa-tions. For both Conventional and No Order , the on-disk file system state
required off-line assistance before it could be safely used after 96% of ourtrials. In addition, after 30% of our trials with No Order , there were
unresolvable inconsistencies (e.g., disk blocks pointed to by more than onefile). This last datum demonstrates the need for update sequencing.
4.5 Soft Updates versus Write-Ahead Logging
While we have shown that soft updates can sequence metadata updates
with near-zero impact on performance, it remains unknown how write-ahead logging compares to the performance bound of No Order . Here, we
provide a partial answer to this question by evaluating a version ofFreeBSD FFS modified to use prototype write-ahead logging software. Theresults indicate that the extra disk I/O required for write-ahead loggingdegrades end-to-end performance by 4–19% for the Sdet and Postmarkbenchmarks. A more complete evaluation of logging implementations (e.g.,synchronous versus asynchronous logging, same disk versus separate disklogging) and their performance relative to soft updates can be found inSeltzer et al. [2000].
Logging-FFS augments FreeBSD FFS with support for write-ahead log-
ging by linking logging code into the same hooks used for the soft updatesintegration. Most of these hooks call back into the logging code to describe ametadata update, which is then recorded in the log. The log is stored in apreallocated file that is maintained as a circular buffer and is about 1% ofthe file system size. To track dependencies between log entries and filesystem blocks, each cached block’s buffer header identifies the first and lastlog entries that describe updates to the corresponding block. Logging-FFS
uses the former value to incrementally reclaim log space as file systemblocks are written to the disk; checkpoints are only explicitly performedwhen this mechanism does not provide free space, which is rare. Logging-
FFS uses the latter value to ensure that relevant log entries are written to
disk before dependent file system blocks. Logging-FFS aggressively uses a
delayed group commit approach to improve performance, but always cor-rectly writes log entries to disk before the file system updates that theyTable III. File System Recovery Times after System Failures for Two Levels of Capacity
Utilization
File System
ConfigurationRecovery Time
Empty 76% Full
Conventional 5 seconds 150 seconds
Soft Updates 0.35 seconds 0.35 secondsSoft Updates: A Solution to the Metadata Update Problem in File Systems • 149
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 24 -->
describe. Details of Logging-FFS ’s implementation can be found in Seltzer
et al. [2000].
Sdet. Figure 8 compares the write-ahead logging implementation to the
previous three implementations using the Sdet benchmark. Because of itsaggressive use of delayed writes for both log and metadata updates,Logging-FFS follows the same basic trends as No Order and Soft Updates ,
including outperforming Conventional by 5.9–7.8X. However, the extra
disk I/O required for disk-based logging results in 4–19% performancedegradation relative to No Order and Soft Updates . The performance of
Logging-FFS drops with high script concurrencies (15 and 20), as the log
writes increasingly compete with foreground disk activity.
Postmark. Table IV compares the write-ahead logging implementation
to the previous three implementations using the Postmark benchmark. Theoverall results again match expectations: Logging-FFS performance is 6%
lower than No Order , 9% lower than Soft Updates , and 3.4X that of
Conventional .
5. CONCLUSIONS
The use of synchronous writes and off-line crash-recovery assistance (e.g.,
the fsck utility) to protect metadata has been identified as a source of
performance, integrity, security, and availability problems for file systems[Ousterhout 1990; McVoy and Kleiman 1991; Seltzer et al. 1993]. We havedeveloped a new mechanism, soft updates, that can be used to achievememory-based file system performance while providing stronger integrityand security guarantees (e.g., allocation initialization) and higher avail-ability (via shorter recovery times) than most disk-based file systems. Inour microbenchmark and system-level experiments, this translates intoperformance improvements of 100–2000% for metadata-update-intensivebenchmarks and recovery time improvements of more than two orders of0500100015002000
0 5 10 15 20Throughput (in Scripts/Hour)
Number of Concurrent ScriptsNo Order
Soft-Updates
Conventional
Logging-FFS
Fig. 8. Sdet results, in scripts per hour, for three script concurrency values. Each value is an
average of 5 runs, and the coefficients of variation are all below 0.085.150 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 25 -->
magnitude. It also represents 4–19% higher system performance than
write-ahead logging.
While our experiments were performed in the context of UNIX systems,
the results are applicable to a much wider range of operating environ-ments. Every file system, regardless of the operating system, must addressthe issue of integrity maintenance. Some (e.g., MPE-XL, CMS, WindowsNT) use database techniques such as logging or shadow-paging. Others(e.g., OS/2, VMS) rely on carefully ordered synchronous writes and coulddirectly use our results.
A number of issues arose as soft updates moved from the research lab
into the product-quality 4.4BSD operating system. As is often the case,nonfocal operations like “fsync,” fsck , and unmount required some re-
thinking and resulted in additional code complexity. Despite these unex-pected difficulties, our performance measurements do verify the results ofthe early research. The original soft updates code is available in Gangerand Patt [1995]. The 4.4BSD soft updates code is now available forcommercial use in Berkeley Software Design Inc.’s BSD/OS 4.0 and latersystems. It is available for noncommercial use in the freely available BSDs:FreeBSD, NetBSD, and OpenBSD.
ACKNOWLEDGMENTS
We thank Wilson Hsieh, Frans Kaashoek, Jay Lepreau, John Wilkes, BruceWorthington, and the anonymous reviewers for directly helping to improvethe quality of this article. We thank BSD, Inc. for providing the mail serverdata reported in Section 4.3. The original work at the University ofMichigan was enabled by generous donations of funding, OS sources, andhardware from NCR (AT&T/GIS).

## REFERENCES
CHAMBERLIN ,D .D . ,A STRAHAN ,M .M . ,B LASGEN ,M .W . ,G RAY,J .N . ,K ING,W .F . ,L INDSAY ,B .G . ,
LORIE, R., M EHL,J .W . ,P RICE,T .G . ,P UTZOLU , F., S ELINGER ,P .G . ,S CHKOLNICK , M., S LUTZ ,D .
R., T RAIGER ,I .L . ,W ADE,B .W . , AND YOST, R. A. 1981. A history and evaluation of system
R.Commun. ACM 24 , 10, 632–646.
CHAO, C., E NGLISH , R., J ACOBSON , D., S TEPANOV , A., AND WILKES , J. 1992. Mime: A
high-performance parallel storage device with strong recovery guarantees. Tech. Rep.HPL-CSP-92-9 rev 1 (Nov.). Hewlett-Packard, Fort Collins, CO.
C
HEN, P., N G, W., C HANDRA , S., A YCOCK , C., R AJAMANI , G., AND LOWELL , D. 1996. The RIO file
cache: Surviving operating system crashes. In Proceedings of the 7th International Confer-Table IV. Postmark Results, in File System “Transactions per Second.” The values are
averages of 5 runs, and the standard deviations are given in parentheses.
File System Transactions
Configuration per Second
No Order 165 (2.4)
Soft Updates 170 (3.0)
Conventional 45.4 (1.1)
Logging-FFS 155 (2.4)Soft Updates: A Solution to the Metadata Update Problem in File Systems • 151
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 26 -->
ence on Architectural Support for Programming Languages and Operating Systems (AS-
PLOS-VII, Cambridge, MA, Oct. 1–5, 1996), B. Dally and S. Eggets, Eds. ACM Press, NewYork, NY, 74–83.
C
HUTANI , S., A NDERSON , O., K AZAR , M., L EVERETT , B., M ASON , W., AND SIDEBOTHAM , R. 1992.
The episode file system. In Proceedings on Winter 1992 USENIX Conference , USENIX
Assoc., Berkeley, CA, 43–60.
DENNING , P. J. 1967. Effects of scheduling on file memory operations. In Proceedings on
AFIPS Spring Joint Computer Conference (Reston, Va., Apr. 1967), AFIPS Press, Arlington,
VA, 9–21.
DUNCAN , R. 1986. Advanced MSDOS Programming . Microsoft Press, Redmond, WA.
GAEDE , S. 1981. Tools for research in computer workload characterization. In Experimental
Computer Performance and Evaluation
GAEDE , S. 1982. A scaling technique for comparing interactive system capacities. In
Proceedings of the 13th International Conference on Management and Performance Evalua-tion of Computer Systems , 62–67.
G
ANGER ,G . AND PATT, Y. 1994. Metadata update performance in file systems. In Proceedings
of the 1st USENIX Symposium on Operating Systems Design and Implementation (OSDI ’94,
Monterey, CA, Nov.), USENIX Assoc., Berkeley, CA, 49–60.
GANGER ,G . AND PATT, Y. 1995. Soft updates: A solution to the metadata update problem in
file systems. Tech. Rep. CSE-TR-254-95 (Aug.). University of Michigan, Ann Arbor, MI.
HAGMANN , R. 1987. Reimplementing the cedar file system using logging and group
commit. In Proc. of the Eleventh ACM Symposium on Operating systems principles (Austin,
TX, Nov. 8-11, 1987), L. Belady, Ed. ACM Press, New York, NY, 155–162.
KATCHER , J. 1997. Postmark: A new file system benchmark. Tech. Rep. TR3022
(Oct.). Network Appliance.
MCCOY, K. 1990. VMS file system internals . Digital Press, Newton, MA.
MCKUSICK ,M . AND GANGER , G. 1999. Soft updates: A technique for eliminating most
synchronous writes in the fast filesystem. In Proceedings of the USENIX 1999 Annual
Technical Conference (Monterey, CA, June), USENIX Assoc., Berkeley, CA, 1–17.
MCKUSICK ,M . AND KOWALSKI , T. 1994. Fsck—The UNIX file system check program. In 4.4
BSD System Manager’s Manual O’Reilly & Associates, Inc., Sebastopol, CA, 3–21.
MCKUSICK ,M .K . ,J OY,W .N . ,L EFFLER ,S .J . , AND FABRY , R. S. 1984. A fast file system for
UNIX. ACM Trans. Comput. Syst. 2 , 3 (Aug. 1984), 181–197.
MCKUSICK , M., K ARELS , M., AND BOSTIC , K. 1990. A pageable memory-based filesystem. In
Proceedings of the Summer USENIX Conference (June), USENIX Assoc., Berkeley, CA,
137–144.
MCVOY,L . AND KLEIMAN , S. 1991. Extent-like performance from a unix file system. In
Proceedings on 1991 Winter USENIX Conference (Jan. 1991), USENIX Assoc., Berkeley, CA,
1–11.
NCR. 1992. Journaling file system administrator guide, release 2.00. NCR Doc. D1-2724-A
(Apr.). NCR Knowledge Lab, National Cash Register Co., London, UK.
OHTA,M . ANDTEZUKA , H. 1990. A fast /tmp file system by delay mount option. In Proceedings
of the Summer USENIX Conference (June), USENIX Assoc., Berkeley, CA, 145–150.
OUSTERHOUT , J. 1990. Why aren’t operating systems getting faster as fast as hardware?. In
Proceedings of the Summer USENIX Conference (June), USENIX Assoc., Berkeley, CA,
247–256.
RITCHIE ,D . AND THOMPSON , K. 1978. The unix time-sharing system. Bell Syst. Tech. J. 57 ,6
(Jul/Aug), 1905–1930.
ROSENBLUM ,M . AND OUSTERHOUT , J. K. 1992. The design and implementation of a log-
structured file system. ACM Trans. Comput. Syst. 10 , 1 (Feb. 1992), 26–52.
SELTZER , M., B OSTIC , K., M CKUSICK , M., AND STAELIN , C. 1993. An implementation of a
log-structured file system for unix. In Proceedings of the Winter Usenix Conference
(Jan.), USENIX Assoc., Berkeley, CA, 201–220.
SELTZER , M., G ANGER , G., M CKUSICK , M., S MITH , K., S OULES , C., AND STEIN, C. 2000. Logging
versus soft updates: Asynchronous meta-data protection in file systems. In Proceedings of
the USENIX Technical Conference (June), USENIX Assoc., Berkeley, CA.152 • G. R. Ganger et al.
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.

<!-- PAGE 27 -->
SELTZER , M., S MITH , K., B ALAKRISHNAN , H., C HANG , J., M CMAINS, S., AND PADMANABHAN ,V .
1995. File system logging versus clustering: A performance comparison. In Proceedings of
the 1995 Winter USENIX Conference (Jan.), USENIX Assoc., Berkeley, CA, 249–264.
SMITH ,K . AND SELTZER , M. 1996. A comparison of ffs disk allocation algorithms. In
Proceedings of the on 1996 USENIX Technical Conference (San Diego, CA, Jan.), USENIX
Assoc., Berkeley, CA, 15–25.
STONEBRAKER , M. 1987. The design of the Postgres storage system. In Proceedings of the 13th
Confererence on Very Large Data Bases (Brighton, England, Sept., 1987), VLDB Endow-
ment, Berkeley, CA, 289–300.
WORTHINGTON , B., G ANGER , G., AND PATT, Y. 1994. Scheduling algorithms for modern disk
drives. In Proceedings of the 1994 conference on Measurement and modeling of computer
systems (SIGMETRICS ’94, Vanderbilt Univ., Nashville, TN, May 16–20, 1994), L. Dowdy,
R. Bunt, and B. D. Gaither, Eds. ACM Press, New York, NY, 241–251.
WU,M . AND ZWAENEPOEL , W. 1994. Envy: A non-volatile, main memory storage system. In
Proceedings of the 6th International Conference on Architectural Support for ProgrammingLanguages and Operating Systems (ASPLOS VI, San Jose, CA, Oct. 4–7), F. Baskett and D.
Clark, Eds. ACM Press, New York, NY, 86–97.
Received: August 1999; revised: February 2000; accepted: February 2000Soft Updates: A Solution to the Metadata Update Problem in File Systems • 153
ACM Transactions on Computer Systems, Vol. 18, No. 2, May 2000.