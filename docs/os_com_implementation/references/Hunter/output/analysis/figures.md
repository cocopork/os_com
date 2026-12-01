# Figures & Tables

### Figure 1 (Page 3) ![fig-01](figures/fig-01.png)

**Caption:** shows, many PM file systems cannot even
B. PM File Systems and Consistency Assumptions
utilize half of PM’s write performance. In particular, PMFS,
Today’sPMfilesystemsspendmostoftheireffortsreducing NOVA, and two production file systems, EXT4-DAX and
software overheads. These techniques include 1) DAX [8], XFS-DAX, waste 53%–97% of PM write bandwidth. SplitFS,
[11], [34], [35] that bypasses page caches and avoids double one novel file system using user-space access, can only
data copy issues; 2) hardware indexing [12] that maintains achieve 36%–63% of PM’s write performance. However, fake
page table structures in PM and leverages memory manage- (not shown in the figure) can achieve as high as 2236 and
mentunit(MMU)toperformfastdataindex;and3)user-space 3246 MiB/s in two configurations, which is 97.3%–99.0%
accessing [13], [15], [31] that directly manipulates PM in the close to the raw PM bandwidth, indicating that the VFS
user space through the mmap interface and reduces kernel layer is not the bottleneck under common single-threaded I/O
traps.Meanwhile,severalPMfilesystemsalsoaimtoleverage scenarios.
PM I/O characteristics to improve I/O performance further, Bottleneck:Fig. 2selectswidelyusedPMFSandNOVAfor
which is achieved by reducing metadata I/O (e.g., using log an in-depth breakdown performance study. Since either con-
structure instead of journaling [8]) and relaxing I/O ordering figurations show similar performance trends, we only report
(e.g., reducing fence using checksum [13]). noninterleaved mode. The results show that software designs
Nevertheless, the above techniques are based on the (e.g.,allocateandupdate-dram)arelightweightandcanhardly
assumption that PM file systems [8], [11], [12] should always bethebottleneck.However,thesetwofilesystemssufferfrom
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 4 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2623
asynchronizes metadata I/O only and thus prevents double-
copy issue [11]. In short, delaying crash consistency has been
supportedbyrelaxedworkloadsandmaturePOSIXsemantics.
PM With FoF Hardware: FoF hardware [20], [21], such as
(a) (b)
uninterruptedpowersupplies(UPSs),battery-backedmemory,
and ultracapacitor, provides a residual energy window during
power failures and triggers an interrupt to enable operating
systems to flush critical and volatile data to the persistent
storage. This article focuses on the recent ultracapacitor
since it is cheap and reliable [20]. As reported in [20], the
ultracapacitor can provide around a 20 s residual window
(c) (d)
when the power fails. Considering fast PM write bandwidth
(e.g., 2–10 GiB/s [5]), 40–200-GiB volatile data can be

<details>
<summary>Surrounding context</summary>

<!-- PAGE 3 -->
2622 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
I/O and improved locality, thus improving sync performance. maintainconsistencybetweenthelatestviewandtheconsistent
Further, together with a carefully designed checkpoint mech- view.Underthisassumption,thesemanticsofawriteoperation
anism, HUNTER can now be fully compatible with the FoF. havethesamestrongsemanticswithwrite+fsyncoperations,
We implement HUNTER on Linux kernel 5.1.0 and leadingtoinevitablesmallrandommetadataI/Ointhecritical
evaluate it using various microbenchmarks, emulated applica- path(forsynchronizingtheconsistentviewwiththelatestview
tions, and real-world traces. Experimental results suggest that in the critical path). We argue that such a strong consistency
HUNTER consistently outperforms other state-of-the-art PM assumption is reasonable since the PM has much lower
file systems and can achieve 62% (under strict workloads) to latencythantraditionalHDDs/SSDs,andthus,today’sPMfile
93% (under nonstrict workloads) of the PM I/O bandwidth. systems should afford such strict data integrity. However, our
Synchronization of the consistent view during power failure observation and analysis in the next section show that this
consumes less than 500 ms under evaluated workloads, which assumption can bring significant performance penalties due to
isfarlessthantheresidualenergywindow(i.e.,20s)provided PM’s poor small random I/O performance [5], [33].
by ult

</details>

---

### Figure 1 (Page 4) ![fig-01](figures/fig-01.png)

**Caption:** Writebandwidthofstate-of-the-artPMfilesystems.HUNTERisour
proposedfilesysteminthisarticle,whichstrengthenstheasynchronousI/O persisted in PM. Note that this is the ideal case since we
engineandaddressesthesynchronizationoverheadsofHUNTER-naive[26]. omit the energy consumption of the flushing progress (e.g.,
Notethatthey-axisisthenormalizedthroughputrelativetotherawPMwrite
CPU, DRAM, and iMC energy consumption). Nevertheless,
bandwidth,i.e.,2259and3336MiB/sfor(non)interleavedmode.(a)Nonstrict
we claim it has the potential for delaying crash consistency
SW.(b)StrictSW.(c)NonstrictSW-inter.(d)StrictSW-inter.
since it only flushes metadata. Assuming maintaining a 4 KiB
block requires 64 byte metadata, 4–16-GiB metadata should
be flushed in the 256-GiB–1-TiB PM [5], which is far less
than the ideal residual window. In short, with FoF, delaying
crash consistency can achieve both efficient I/O performance
and the same strict data integrity as prior works at the cost of
deploying several cheap ultracapacitors.
E. Delaying Crash Consistency—Non-Challenges and

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2623
asynchronizes metadata I/O only and thus prevents double-
copy issue [11]. In short, delaying crash consistency has been
supportedbyrelaxedworkloadsandmaturePOSIXsemantics.
PM With FoF Hardware: FoF hardware [20], [21], such as
(a) (b)
uninterruptedpowersupplies(UPSs),battery-backedmemory,
and ultracapacitor, provides a residual energy window during
power failures and triggers an interrupt to enable operating
systems to flush critical and volatile data to the persistent
storage. This article focuses on the recent ultracapacitor
since it is cheap and reliable [20]. As reported in [20], the
ultracapacitor can provide around a 20 s residual window
(c) (d)
when the power fails. Considering fast PM write bandwidth
(e.g., 2–10 GiB/s [5]), 40–200-GiB volatile data can be
Fig.1. Writebandwidthofstate-of-the-artPMfilesystems.HUNTERisour
proposedfilesysteminthisarticle,whichstrengthenstheasynchronousI/O persisted in PM. Note that this is the ideal case since we
engineandaddressesthesynchronizationoverheadsofHUNTER-naive[26]. omit the energy consumption of the flushing progress (e.g.,
Notethatthey-axisisthenormalizedthroughputrelativetotherawPMwrite
CPU, DRAM, and iMC energy consumption). Nevertheless,
bandwidth,i.e.,2259and3336MiB/sfor(non)interleavedmode.(a)Nonstrict
we claim it has the potential for delaying crash consistency
SW.(b)StrictSW.(c)NonstrictSW-inter.(d)StrictSW-inter.
since it o

</details>

---

### Figure 2 (Page 4) ![fig-02](figures/fig-02.png)

**Caption:** Performance breakdown of PMFS, NOVA, and HUNTER-naive Challenges
(NAIVE) using a 64-GiB sequential write workload under a single thread.
NOGC denotes NOVA that performs 1-GiB writes to avoid GC overheads. Achieving delaying crash consistency is a nonchallenge
NOVA-RELAX (RELX) is a variant of NOVA without the data consistency as we find that soft update is an inspired approach that
guarantee(i.e.,in-placewrite).FSYNCisHUNTER-naivewithfsyncenabled.
delays metadata I/O by dependency tracking [22], [23], [24].
SoupFS [25] shows that soft update can be simplified by
21%–60% in-PM metadata update overheads (relative to the tracking operations instead of pointers thanks to PM’s byte-
total operation time), suggesting that such strong consistency addressability. However, we argue that two challenges hinder
assumptions result in small random PM I/O and degrade performanceandstrictdataintegrityevenwithsoftupdateand
the overall I/O performance significantly. NOVA performs FoF hardware.
much worse when the total I/O size grows because it suffers The first challenge is related to performance. Soft update is
pointer-chasing-basedGCoverheadsinthecriticalpathoflog not a silver bullet due to the unexpected dependency between
extension (i.e., FastGC [8]). latestviewandconsistentview.Suchdependencymanifestsin
two folds.
1) Spatial Dependency: Many existing PM file systems
D. Opportunities for Delaying Crash Consistency in PM
manage resources in the latest view by consulting the
The above observations motivate us to delay crash con- resourcesintheconsistentview.Forexample,inNOVA,
sistency for PM file systems to mitigate heavy synchronous space allocation in DRAM (i.e., latest view) depends on
metadata overheads. However, this decision leads to a critical the log tail in PM (i.e., consistent view); while PMFS
question: Is it worth relaxing data integrity (data loss) for merges two views for simplification.
high-I/OperformanceinPMfilesystems?Fortunately,wefind 2) Temporal Dependency: Resource allocation should only
three opportunities that allow delaying crash consistency to happen after all the deallocation requests are synchro-
benefit from its high efficiency and even achieve strict data nized; otherwise, a stale resource handle might be
integrity. assigned to a new allocation.
Relaxed Workloads and POSIX Semantics: POSIX seman- Asaresult,inconsistencyhappens.SoupFS[25]addressesthe
tics allows file systems to delay PM writes while using fsync temporal dependency but fails to avoid spatial dependency.
to ensure that data are persisted synchronously, which is One example is data index sharing: it forces the foreground
implemented by many mainstreaming file systems [9], [10]. workers to wait until the background workers complete the
Therefore, many real-world workloads/applications without indexpersistenceandreleasethefilelock.AsFig. 1(a)and(c)
strict data integrity demands, such as personal laptop usage, show,thisleadsto45%–57%overheadscomparedtotheideal
Kernel-make,andLASR[19],canbenefitfromefficientasyn- and thus hinders soft update efficiency (which is expected to
chronous I/O through POSIX interfaces. However, compared reach the maximal bandwidth due to asynchronous metadata
to traditional POSIX usage that focuses on hiding data I/O I/O). We address this challenge through the resource separa-
latencyduetoslowstoragemedia(e.g.,HDDs/SSDs),POSIX tion management scheme, which carefully separates resources
usageindelayingcrashconsistencyfocusesoneliminatingthe and their management into two views, thus eliminating the
bottleneck caused by crash consistency maintenance, which dependency between them.
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 5 -->
2624 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
Another challenge is related to the performance and guar- thusallowingtheinstantaneousresponseofuserrequestswith
antees of strict data integrity. Achieving high-performance fastin-DRAMoperations,whileasynchronouslypersistingthe
synchronization is critical for relaxed workloads mixed with metadata without blocking/affecting the foreground I/O.
strict/nonstrict operations and matching the restricted energy Delaying Crash Consistency Engine: Persisting metadata
windowofFoF.SimplyfollowingthemetadataI/Oschemeof of an operation in PM guarantees the crash consistency of
prior works [8], [11], [13] is not feasible due to their heavy this operation. For example, after a write operation, the
overheads. As shown in Figs. 1(b) and (d) and 10, HUNTER- location of the written data, the file size, and the ctime are
naive [26], our first implemented file system using soft all critical to reflect the completion of this write operation.
update(forwrite)withsimilarmetadataupdatemechanismsas Therefore, these metadata should be persisted. In HUNTER,
PMFS and NOVA, can suffer extremely low-synchronization themetadataforafilesystemoperationareencapsulatedinan
performance under whether synthetic workloads (50% sync operationnode,senttoaper-fileoperationqueue,anddigested
ratio) or real-world traces (less than 5% sync ratio), which orderly in a periodic checkpoint by op-workers2 through
becomes the bottleneck and hides the performance benefits of a collaborated synchronization technique. Hence, HUNTER
softupdate.Weaddressthischallengethroughacollaboration achievesdelayingcrashconsistencythroughasoftupdatelike
synchronizationtechnique,whichminimizesmetadataI/Osize approach [25] and eliminates the metadata I/O overheads in
andimproveslocality,thusmitigatingrandomPMI/Oimpact. the critical path.
Scalable Asynchronous Framework: Under such an asyn-
chronous architecture, we attempt to maximize the scalability
III. DESIGNANDIMPLEMENTATION
and minimize the software overheads. First, most file system
Based on the previous motivations, we present HUNTER, resources (e.g., inode number and PM space) are managed in
the pioneer PM file system combining delaying crash con- a per-core manner. Second, we allocate each file a dedicated
sistency with FoF compatibility to achieve efficient I/O operation queue instead of maintaining a global hash-based
performanceandstrictdataintegrityatthesametime.Overall, one [26] to avoid contention. Third, each op-worker is
HUNTER achieves the following design goals. responsible for digesting the queues of a set of files instead
1) POSIX-Compliant Semantics (Section III-A): HUNTER of digesting one file queue with many workers, preventing
aims to follow POSIX semantics but with a metadata frequent lock/unlock overheads in a single queue.
asynchronous I/O scheme. Strict data integrity is guar-
anteedbythefsync(),whichsynchronizestheconsistent
B. Data Layout
view with the latest view.
2) Maximizing Nonstrict Operation Performance (see The file system’s data layout is responsible for data and
Sections III-B–III-D): Instead of focusing only on the metadata persistence, which provides a crash-tolerant consis-
write operation [13], [26], HUNTER aims to accelerate tent view. As Fig. 3 shows, the whole PM space is divided
thecommonfilesystemoperationsthroughasoftupdate into several parts for holding the consistent view.
like approach [25] and several lightweight software 1) Superblock (SB) maintains the basic partition
designs. information and several important fields for recovery,
3) FoF-Compatible Flush and Crash Consistency (see such as the valid-unmount flag and resource allocator
Sections III-E and III-F): HUNTER aims to match states.Theformerisinitializedinformattimeandnever
with FoF hardware [20], [21] to guarantee strict data changed,whilethelatterisdumpedwhenthefilesystem
integrity, meaning that it should provide a reasonable shuts down.
checkpointintervaltoensurethattheconsistentviewcan 2) File table (FT) is a preallocated array used to store the
besynchronizedwithintheresidualenergywindow[20]. allocatedfiles(i.e.,inode),andeachfileinodeisaligned
Besides, HUNTER aims to provide crash consistency to128bytes.Tolocateafile,HUNTERregardstheinode
whether the FoF is available or not. number as the index of the array to achieve constant
4) Minimizing Synchronization Overheads (Section III-G): time. To facilitate file recovery, each inode maintains a
HUNTERaimstooptimizefrequentandcommonmeta- double-linked list header to fast index its data blocks
dataI/Opaths(e.g.,metadataI/Ointhewriteoperation) [see Fig. 4(a)].
with both software (e.g., minimizing contention over- 3) Fileattributionlogsarea(FALA)isacollectionofsmall
heads) and hardware (e.g., maximizing PM buffers and fix-size circular logs. Each log is associated with
usage) considerations. a file, guaranteeing the atomicity of attribute updates.
5) In-Kernel Implementation (Section III-H): HUNTER Currently, HUNTER supports two log entries [8]:
aims to leverage the VFS layer to provide efficient, a) attr-entry for size/time/mode/owner changes (e.g.,
POSIX-compatible PM access interfaces for high-level write/chown) and b) link-entry for link changes (e.g.,
applications. mkdir/rename).
4) File data summary area (FDSA) is a one-to-one map-
pingofthedatablocksinthedataarea(DA)(introduced
A. Architecture and Overview
later). Each entry, referred to as file data summary
Architecture: As Fig. 3 shows, HUNTER stores data and (FDS), contains important fields that summarize the
metadata in PM with locality awareness (as the consistent information of the corresponding data block, such as its
view) and maintains representations of them in DRAM with belonging file, modified time stamp, offset in the file,
lightweight data structures (as the latest view). File system
resourcesaremanagedseparatelywiththeresourceseparation 2Notably, op-queues/workers are similar to op-list/persisters in [25] for
manager to decouple the consistent view from the latest view, simplifyingsoftupdatebytrackingoperationdependencyinsteadofpointers.
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 6 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2625

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2623
asynchronizes metadata I/O only and thus prevents double-
copy issue [11]. In short, delaying crash consistency has been
supportedbyrelaxedworkloadsandmaturePOSIXsemantics.
PM With FoF Hardware: FoF hardware [20], [21], such as
(a) (b)
uninterruptedpowersupplies(UPSs),battery-backedmemory,
and ultracapacitor, provides a residual energy window during
power failures and triggers an interrupt to enable operating
systems to flush critical and volatile data to the persistent
storage. This article focuses on the recent ultracapacitor
since it is cheap and reliable [20]. As reported in [20], the
ultracapacitor can provide around a 20 s residual window
(c) (d)
when the power fails. Considering fast PM write bandwidth
(e.g., 2–10 GiB/s [5]), 40–200-GiB volatile data can be
Fig.1. Writebandwidthofstate-of-the-artPMfilesystems.HUNTERisour
proposedfilesysteminthisarticle,whichstrengthenstheasynchronousI/O persisted in PM. Note that this is the ideal case since we
engineandaddressesthesynchronizationoverheadsofHUNTER-naive[26]. omit the energy consumption of the flushing progress (e.g.,
Notethatthey-axisisthenormalizedthroughputrelativetotherawPMwrite
CPU, DRAM, and iMC energy consumption). Nevertheless,
bandwidth,i.e.,2259and3336MiB/sfor(non)interleavedmode.(a)Nonstrict
we claim it has the potential for delaying crash consistency
SW.(b)StrictSW.(c)NonstrictSW-inter.(d)StrictSW-inter.
since it o

</details>

---

### Figure 3 (Page 6) ![fig-03](figures/fig-03.png)

**Caption:** HUNTERoverview.Toachievedelayingcrashconsistency,HUNTERfollowsSoupFS[25]butdecouplesthelatestviewfromtheconsistentview
with per-file operation queues and the resource separation manager. Under this separation, HUNTER can eliminate metadata I/O from the critical path of
file system operations without affecting foreground workers. The synchronization overheads are further mitigated through a collaborated synchronization
technique, which minimizes metadata I/O and maximizes I/O locality. w , c , and d indicate the in-flight operation nodes for write, create, and delete
operations.
validflag,etc.AsFig. 4(a)shows,FDSsofthesamefile and FDSA for file/directory organization. Note that the
are linked together to form a double-linked list. We use retrieval of these in-PM areas only happens when initializing
thedouble-linkedlistinsteadofthesingle-linkedonefor the latest view (e.g., system mount or file reopen). Otherwise,
itsfastdeletionwiththeprevFDSpointer.Notethatthe HUNTER guarantees there are no shared recourses between
usage of the double-linked list introduces deficiencies, theconsistentviewandthelatestview.Weintroducethedetails
we leave the discussion to our proposed collaborated of the latest view maintenance as follows.
synchronization technique (Section III-G). 1) Inode Number Management: HUNTER maintains per-
5) Operation transactions (OTX) is a set of undo transac- core free trees in DRAM to manage unallocated inode
tionsdeployedatpercore,whichissimilartoNOVA[8] numbers. These numbers are evenly distributed in each
andsupportstheatomicityoftheoperationsthatinvolve tree, and each node in the tree represents a range of
multifile, such as the create and rename operations. free inode numbers. To allocate a new inode number,
6) DA: The remaining space is used for storing file data, HUNTER consults the first node of the current-core
such as directory entries, file contents, and symbolic free tree and pops the left range value if it is not
links.HUNTERmanagesthisareaina4KiBgranularity empty; otherwise, HUNTER repeats the same process
the same as prior works [8], [11], [13]. To provide in a round-robin manner. To release the inode number,
high scalability, DA is divided into per-core data logs, HUNTERinsertsitbackintothecorrespondingfreetree
and data blocks are sequentially allocated in each log. through a simple modular calculation.
The reason for using log-structured layout is not for 2) PM Space Management: HUNTER maintains per-core
the performance (since the PM has efficient random allocators in DRAM for managing the data log in DA.
4 KiB I/O performance) but for simplifying the data Each allocator maintains a tail pointer to the last allo-
allocation, which requires only one tail pointer for- cated block in the corresponding data log. Maintaining
warding. Meanwhile, this further reduces the memory the tail pointer in DRAM instead of PM is to prevent
footprintforallocatorswhenthelogblocksareavailable. spatial dependency. In this way, data block allocation
However, we do not expect copy-based GC to maintain can be performed simply by forwarding the tail pointer
alog-structuredlayout.HUNTERborrowsthethreaded- through a fast in-memory addition. To prevent heavy
logging idea from F2FS [10] to address the issue. copy-basedGCoverheads,eachallocatoralsomaintains
the position of invalidated data blocks (e.g., logically
overwritten by other data or truncated by users) using
C. Resource Separation Management thefreetree.Thus,HUNTERcanefficientlyfallbackto
HUNTER constitutes the latest view by maintaining the in- allocate blocks from the free tree in a threaded-logging
PM resource representations in DRAM, which is responsible manner [10] when all the tails reach the end.
forresponding tousers’requests instantaneously. Todecouple 3) File/Directory Organization: HUNTER allocates a
thelatestviewfromtheconsistentview,HUNTERfirstensures dynamic array for each inode to index its allocated
thesetwoviewssharenocriticalresourcestoeliminatespatial data blocks, where the logical block number (LBN) is
dependencyandthendelegatestheresource(de)allocationinto the key and the physical block number (PBN) is the
two views to eliminate temporal dependency. value. Compared to traditional tree-based indexes, such
ResourceSeparation:InDRAM,HUNTERretrievesFTfor as radix tree [8] and B-tree [11], the dynamic array is
inode number management, DA for PM space management, moreefficientregardingaverageaccesslatencyduetoits
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 7 -->
2626 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
constant access time [37]. However, the dynamic array
is inefficient in supporting sparse files, which might
result in a large unused memory footprint. Therefore,
HUNTER disables sparse files currently, and we leave
file index optimizations as the future work. For the
directory inode, specifically, HUNTER maintains an (a)
extra 128-slot hash table for fast name lookup.
Resource Management: To eliminate temporal dependency,
HUNTERdelegatestheresource(de)allocationintotwoviews.
On the one hand, resource allocation is delegated to the latest
viewtorespondtousers’requestsinstantaneously.Ontheother
hand, resource deallocation is delegated to the consistent view
to avoid allocating stale resources. Such delegation is based
(b)
on two observations related to the latest view.
1) User-Aware Consistency: Generally, we find that users
are less aware of how file system resources (e.g., inode
number or PM space) are (de)allocated; instead, they
care about the consistency of file contents, directory
hierarchies, and their attributes (e.g., when issuing a
write operation, users expect that file contents will be
changed accordingly). Therefore, maintaining a consis-
(c)
tent file/directory view is sufficient for the latest view.
This can be achieved by timely changing the structures

<details>
<summary>Surrounding context</summary>

<!-- PAGE 5 -->
2624 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
Another challenge is related to the performance and guar- thusallowingtheinstantaneousresponseofuserrequestswith
antees of strict data integrity. Achieving high-performance fastin-DRAMoperations,whileasynchronouslypersistingthe
synchronization is critical for relaxed workloads mixed with metadata without blocking/affecting the foreground I/O.
strict/nonstrict operations and matching the restricted energy Delaying Crash Consistency Engine: Persisting metadata
windowofFoF.SimplyfollowingthemetadataI/Oschemeof of an operation in PM guarantees the crash consistency of
prior works [8], [11], [13] is not feasible due to their heavy this operation. For example, after a write operation, the
overheads. As shown in Figs. 1(b) and (d) and 10, HUNTER- location of the written data, the file size, and the ctime are
naive [26], our first implemented file system using soft all critical to reflect the completion of this write operation.
update(forwrite)withsimilarmetadataupdatemechanismsas Therefore, these metadata should be persisted. In HUNTER,
PMFS and NOVA, can suffer extremely low-synchronization themetadataforafilesystemoperationareencapsulatedinan
performance under whether synthetic workloads (50% sync operationnode,senttoaper-fileoperationqueue,anddigested
ratio) or real-world traces (less than 5% sync ratio), which orderly in a periodic checkpoint by op-workers2 through

</details>

---

### Figure 4 (Page 7) ![fig-04](figures/fig-04.png)

**Caption:** Collaborated synchronization techniques. The dashed-dotted and
of files/directories in DRAM. solid lines traverse the FDS list. The red line indicates DRAM/PM I/O.
2) User-AwareResourceManagement:Resourceallocation (a)HUNTER-naive:InsertinganFDS4requiresonePMI/OfortheFDS4,
is crucial for maintaining structures of files/directories, onefortheheadinsertionandonefortheupdatesofprevpointerinFDS3.
(b) HUNTER-vheader: Delegating the maintenance of the list header to the
while deallocation is not. Particularly, the write opera-
latestviewandthusreducingonerandomPMI/O.(c)HUNTER-collaborate:
tion requires the file system to allocate data blocks for FDSsareorderedalongwiththefileindex.Thus,theprevFDScanbeobtained
indexingimmediately.Incontrast,thetruncateoperation throughtheindexwithoutprevpointerinPM.
does not require the immediate release of data blocks
but only wipes the indexes and modifies other related
2) Write Operation: HUNTER follows the steps described
attributes (e.g., size, disk usage, etc.). Therefore, it
in Section II-C unless it wraps the metadata-related
is feasible to delay resource deallocation to prevent
information, such as the location of allocated data
allocating a to-be-deleted resource handle.
blocks, the size/time after the write, and a global time
Inconsistency Handling: One inconsistent case might occur
stamp,intoawriteopnodeandsendsittothequeue.To
when the latest view shows there are still available resources
respond to users (i.e., update-dram), HUNTER updates
while the consistent view reports none. This happens because
the corresponding dynamic array slot and modifies
of too many un-deallocated resources in the consistent view.
memory inode attributes with O(1) time.
To address such inconsistency, HUNTER forces an explicit
3) Read operation can be fast since HUNTER first calcu-
synchronization. The synchronization can be fast, thanks to
latesthearrayslotsaccordingtotherequestedoffsetand
our collaborated synchronization technique (Section III-G).
size, and it uses DAX-read to copy the data in PM to
user space.
4) Fsync operation stops new enqueue requests and forces
D. File System Operations
the current thread to digest the operation queue. In our
We walk through a common workflow that includes typical example, if the background op-worker is not waked up,
I/O and file operations to demonstrate how soft update works fsync will digest create and write op nodes orderly.
inHUNTER.Assumingtheworkflow:1)creatingafile“/test;” 5) OpenOperation:Toreopen“/test,”HUNTERfirstforces
2) writing data “HUNTER” to it; 3) reading the data out; a synchronization on the “/test” operation queue to
4) synchronizing the file with fsync; 5) closing and reopening ensuretherelatedconsistentviewisflushed(Thankfully,
the file; and 6) finally deleting the file. the previous fsync operation has flushed them). Then,
1) Create Operation: HUNTER first allocates a new data it locates the inode in FT through its inode number.
block for the root inode (“/”) and appends an invalid Followingthedouble-linkedlistinthisinode,HUNTER
directory entry (i.e., dirent) for “test”; the dirent is then can quickly rebuild its memory structures without scan-
indexed by the hash table of the root inode. Then, ning the whole FDSA.
it allocates a new inode through the inode allocator. 6) Delete Operation: To delete “/test,” HUNTER should
This inode is also tagged with invalid. Next, the Linux releaseallitsresources,includingitsmemorystructures
inode structure is constructed, with an operation queue (e.g., the dynamic array), dirent, data blocks, and inode
established. After that, HUNTER wraps the location of number. HUNTER first removes “/test” from the hash
thenewdirentandinodeintoacreateopnodeandsends tableof“/”;thus,userscannotaccessitthroughdirectory
the node to the queue. Note that dirent and inode will hierarchies. Next, HUNTER generates a delete op node
be validated during the checkpoint later (Section III-F). for releasing the remaining resources. Resource release
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 8 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2627
Atomicity: The atomicity of digesting these op nodes is
guaranteed by either checksum-based ordering for a single-
inode update or transactions for multi-inode updates. We
introduce two representative processing flows as follows.
1) Write Operation for the Single-Inode Atomicity: Op-
worker locates the FDS of the data block and updates
its fields according to the write op node. The FDS is
validated by calculating the checksum and issuing a

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
2626 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
constant access time [37]. However, the dynamic array
is inefficient in supporting sparse files, which might
result in a large unused memory footprint. Therefore,
HUNTER disables sparse files currently, and we leave
file index optimizations as the future work. For the
directory inode, specifically, HUNTER maintains an (a)
extra 128-slot hash table for fast name lookup.
Resource Management: To eliminate temporal dependency,
HUNTERdelegatestheresource(de)allocationintotwoviews.
On the one hand, resource allocation is delegated to the latest
viewtorespondtousers’requestsinstantaneously.Ontheother
hand, resource deallocation is delegated to the consistent view
to avoid allocating stale resources. Such delegation is based
(b)
on two observations related to the latest view.
1) User-Aware Consistency: Generally, we find that users
are less aware of how file system resources (e.g., inode
number or PM space) are (de)allocated; instead, they
care about the consistency of file contents, directory
hierarchies, and their attributes (e.g., when issuing a
write operation, users expect that file contents will be
changed accordingly). Therefore, maintaining a consis-
(c)
tent file/directory view is sufficient for the latest view.
This can be achieved by timely changing the structures
Fig. 4. Collaborated synchronization techniques. The dashed-dotted and
of files/directories in D

</details>

---

### Figure 5 (Page 8) ![fig-05](figures/fig-05.png)

**Caption:** Illustrationofdatapersistence,checkpoint,andcrashpoint.Theflush single pair of flush + fence [13]. Note that HUNTER
ofoperationnodesshouldberestrictedinacheckpointinterval.
inserts this FDS into the list header in FT for fast file
recovery (Section III-B). During the insertion process,
is delayed until the next checkpoint when op-workers
HUNTER does not provide atomicity guarantees since
synchronizetheconsistentviewforeliminatingtemporal
the list can be reconstructed by scanning the FDSA
dependency (Section III-C).
during the recovery (as we will introduce later).
2) Create Operation for the Multiinode Atomicity: Op-
E. Data Integrity and Checkpoint worker creates a new create transaction in OTX area,
The background op-workers in HUNTER digest a batch appends the location of dirent, inode, and the parent
of operation nodes in operation queues periodically for data inode to the transaction (recorded in the create op
integrity. We refer to this digestion process as checkpoint. node), and then validates the dirent and inode (which
It is a concern how to determine the number of each batch arevalidatedwheninitialization,seeSectionIII-D).The
N and the checkpoint interval T. Compared to HUNTER- attribute changes of the parent inode are parsed as an
naive that follows the checkpoint scheme of mainstreaming attr-entryandappendedintotheFALAarea,andfinally,
file systems [26], our design principle is to match the residual op-worker commits the transaction.
energywindowprovidedbyFoFwhilemaximizingthecheck- System Shutdown and Flush: During the system shutdown
pointintervaltoachievetheminimalbackgroundinterferences. or when receiving the FoF interrupt, HUNTER flushes the in-
Notations: As Fig. 5 shows, T denotes the duration of the flight operation nodes to PM for crash consistency. To further
w
residual energy window; N and N denote the number of accelerate the flush process, HUNTER invokes multiple flush
d m
data blocks persisted before checkpoint and operation nodes workers (e.g., 32 workers in our evaluation) to flush different
flushed during the checkpoint; t and t denote the average operation queues concurrently. When the flush of op nodes
d m
time to persist a data block and flush an operation node. is done, HUNTER further flushes the time stamp, the inode
Finally, N denotes the number of un-checkpoint data blocks number, and space allocators into a reserved file. Finally,
c
when the crash happens. Thus, T =N ×t and N =N . To HUNTER stores a magic number in the SB to indicate the
d d m
match with the FoF, HUNTER must guarantee the remaining normalshutdown.Notethatthefailureduringtheflushcanbe
operationnodescanbeflushedwithintheenergywindow,that detected by consulting the magic number and HUNTER can
is to satisfy the inequality below: 1) N ×t ≤T . recover the system by fixing the inconsistency (as below).
c m w
Assumptions: We assume t <t since the I/O for flushing Recovery:Foranormalrecovery,HUNTERsimplyrestores
m d
an operation node (e.g., 64–256 bytes) is much smaller than the time stamp, inode number, and space allocators stored in
that of persisting a data block (i.e., 4 KiB). Further, assuming the reserved file. Otherwise, HUNTER executes the failure
N = N , then N × t < N × t . This assumption recovery, which includes four steps.
m d m m d d
suggests that all the operation nodes corresponding to the 1) HUNTER first undoes all the transactions in the OTX
persisted data blocks before the checkpoint can be flushed area, which guarantees metadata consistency.
withinacheckpointinterval.Therefore,itiseasytoshowthat 2) Then,ittraversestheFALAareatoobtainthevaliddata
N <2N . In this case, our next steps are to derive N and blocks in the DA. During this process, HUNTER maps
c d d
then we can obtain T and N accordingly. the inode number with a dynamic array that indexes
Derivation of T and N: In order to satisfy inequality (1), the valid data blocks. This step prepares for further
we just need to satisfy N ×t < 2N ×t ≤ T , that is consistency checks.
c m d m w
N ≤T /2t . We set N =T /2t , and thus T =N ×t = 3) HUNTER traverses the mapping and compares each
d w m d w m d d
T /2t ×t andN =N =N .Inthisarticle,weassumeT as mapping with the corresponding inode attributes to
w m d m d w
1s(SectionIV-A),t as2 −19 s(=4KiB/2GiB/s).Further,our check whether the mapping is valid or their size and
d
experiment(SectionIV-E)estimatesthatt isaround4.5/16× time stamp are consistent. If not, HUNTER regards the
m
2 −20 s (Note that t for HUNTER-naive is around 1.3 × t inode metadata as the true source of information and
m d
due to its deficient synchronization). Thus, T = 32/9 s and releases stale resources.
N = 16/9×220. We further regulate T as 3 s while N as 221. 4) Finally, it restores the global time stamp and alloca-
Underthisconfiguration,HUNTERcheckpointsevery3 sand tors according to the previous processing results. And
digests at most 221 operation nodes in each checkpoint, and HUNTERisrecoveredandreadytoacceptthenextuser
it can match with a 1 s FoF residual energy window. requests.
F. Crash Consistency and Recovery G. Collaborated Synchronization
This section introduces how operation nodes are digested The previous sections have introduced how HUNTER
by op-workers with crash consistency guarantees and how decouples the consistent view from the latest view and thus
HUNTER recovers from normal shutdowns or crashes. eliminatesmetadataI/Ooverheadsfromthecriticalpathoffile
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 9 -->
2628 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
system operations. This helps accelerate nonstrict operations. ownership of per-file operation queues to HUNTER instead
However, the synchronization of the consistent view is still of the Linux inode and manage these queues through per-core
under-optimized and can be a bottleneck for the workloads red-black trees to support the asynchronized file close.
with mixed strict and nonstrict operations (see Section IV-D). Collaborated Synchronization: Collaborated synchroniza-
Considering PM has coarse underlying I/O granularity (see tion adds spatial dependency between the latest view and
Section II-A), the key idea for reducing synchronization the consistent view (i.e., consistent view maintenance requires
overheads is to minimize the number of metadata I/O and index information in latest view). To eliminate such depen-
maximize I/O locality. This is achieved by collaborating with dency, for each operation node that requires collaboration,
the consistent view and the latest view, namely, collaborated HUNTER dumps the critical latest view information into the
synchronization, which delegates more states or structures operation node, and the op-worker can safely update the
maintenance from the consistent view to the latest view to consistent view based on them. Currently, we only implement
reduce PMI/Ooverheads. Thissectionmakesacasestudyon collaboration for write op node to demonstrate its feasibility
using the collaborated synchronization technique to optimize andefficiency:HUNTERdumpsthelocationofprevFDSand
the common write operation to demonstrate its feasibility. next FDS into write op node by checking the file index in
HUNTER-vheader: As described in Section III-F, syn- the latest view, and the op-worker can update the in-PM list
chronization of a write operation requires multiple small based on the provided information. For the append-like write,
random PM I/O for the in-PM double-linked list maintenance prev FDS is the tail pointer maintained in DRAM and thus
[see Fig. 4(a)]. Thus, our first attempt is to delegate the only requires one update of current FDS, minimizing the I/O
maintenance of the link header of the inode in FT to the overheads.
latest view and flush the changes during the file close, as Improvements on PM Space Management: To achieve the
shown in Fig. 4(b); we refer to this approach as HUNTER- GC-free data log, HUNTER-naive lazily builds the gap tree
vheader. HUNTER-vheader can execute synchronization 75% by scanning the FDSA when all the data logs reach the
fasterthanHUNTER-naive.However,wefindthatthereisstill end. However, the scanning process can be a bottleneck. To
room for reducing the number of PM I/Os: linking FDSs is address the problem, HUNTER synchronously maintains the
unfriendlytoPMduetoitsrandompointerchangingcausedby gap tree for each layout (i.e., immediate insertion after the
prev FDS maintenance. Using the single-linked list with head data block is invalidated). The extra memory overheads are
insertion can eliminate such random I/O but leaves how to similartoNOVA’sblockallocator[8],butHUNTERcandelay
remove an FDS from the link quickly without the prev pointer the allocation of invalidated blocks until the log reaches its
a challenge. end. We adjust the recovery process by first initializing the
HUNTER-Collaborate (HUNTER): To address the above gap tree, then scanning FDSA to obtain the invalidated data
challenge, our further step is to fully exploit the structures in blocks, and finally, inserting these data blocks into the gap
the latest view. As shown in Fig. 4(c), HUNTER constructs tree.
an in-PM single-linked list while leveraging the file index to
provide the prev FDS functionalities. The order of the in-PM
IV. EVALUATION
lististhesameasthatofthefileindex,andthusthefileindex
can function as the prev FDS pointer. In this way, HUNTER In this section, we seek to answer the following questions.
delegatesthemaintenanceoftheprevFDSpointertothelatest 1) Can HUNTER fully release PM’s write performance
view. For the append-like workloads (i.e., the write operation compared to existing PM file systems? (Section IV-B)
with offset equals file size), we can achieve the optimal one 2) What workloads are most favored by HUNTER?
FDS persistence. Note that maintaining order can bring at (Section IV-C).
most two random pointer changes (e.g., the FDS insertion for 3) How does HUNTER perform against other PM file
overwrite),butitisstillmoreefficientthanHUNTER-vheader systems under real-world traces? (Section IV-D).
onaverage.WerefertothisapproachasHUNTER-collaborate. 4) How does the collaborated asynchronization technique
HUNTER takes this approach as the default. improve HUNTER’s synchronization performance?
(Section IV-E).
5) How expensive does HUNTER flush during a failure?
H. Implementation
Can it match the FoF hardware? (Section IV-F).
We implement HUNTER in Linux 5.1.0 with the relink
6) How expensive is HUNTER recovery? (Section IV-G).
supported [13]. The implementation is based on HUNTER-
naive [26] by strengthening the asynchronous engine to
A. Experimental Setup
supportaview-decoupledsoftupdate,optimizingthesynchro-
nization performance, improving layout management, etc. Testbed: The experiments are conducted on a server run-
Strengthening the Asynchronous Engine: First, HUNTER ning on CentOS Stream (Linux kernel 5.1.0 modified by
introduces the operation nodes to extend HUNTER-naive to SplitFS [38]) with an Intel Xeon Gold 5218 CPU 2.3 GHz
support the asynchronization of common file system opera- with 16 cores (32 hyperthreading), 128-GiB DDR4 DRAM,
tions instead of the write operation only. For each operation and512-GiBIntelOptaneDCPMmodule(PMM).Weevalu-
node, HUNTER implements corresponding process functions atebothinterleaved(e.g.,512-GiBPMMs)andnoninterleaved
todigestit.Second,HUNTERbuildsper-fileoperationqueues (e.g., one 256-GiB PMM) configurations but only report
instead of global hash-table-based queues to avoid contention interleaved performance for multithreaded benchmarks due to
and accelerate synchronization since the operation nodes that the similarity in single-thread performance under both config-
belong to a file can be quickly located through the per- urations and space constraints. In all experiments, the suffix
file queue without scanning the hash table. We handle the “-I” signifies the experiment is carried with the interleaved
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 10 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2629

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2627
Atomicity: The atomicity of digesting these op nodes is
guaranteed by either checksum-based ordering for a single-
inode update or transactions for multi-inode updates. We
introduce two representative processing flows as follows.
1) Write Operation for the Single-Inode Atomicity: Op-
worker locates the FDS of the data block and updates
its fields according to the write op node. The FDS is
validated by calculating the checksum and issuing a
Fig.5. Illustrationofdatapersistence,checkpoint,andcrashpoint.Theflush single pair of flush + fence [13]. Note that HUNTER
ofoperationnodesshouldberestrictedinacheckpointinterval.
inserts this FDS into the list header in FT for fast file
recovery (Section III-B). During the insertion process,
is delayed until the next checkpoint when op-workers
HUNTER does not provide atomicity guarantees since
synchronizetheconsistentviewforeliminatingtemporal
the list can be reconstructed by scanning the FDSA
dependency (Section III-C).
during the recovery (as we will introduce later).
2) Create Operation for the Multiinode Atomicity: Op-
E. Data Integrity and Checkpoint worker creates a new create transaction in OTX area,
The background op-workers in HUNTER digest a batch appends the location of dirent, inode, and the parent
of operation nodes in operation queues periodically for data inode to the transaction (recorded in the create op
integrity. We refer to th

</details>

---

### Figure 6 (Page 10) ![fig-06](figures/fig-06.png)

**Caption:** FIO microbenchmark. SplitFS has the best-read performance due
FoF hardware can support around 1 s of residual energy
to its user-space access. Note that we fail to run SplitFS with fsync using
window (considering the energy consumption of the flush under its FIO compile configuration. Thus, its corresponding bandwidth is
process self). Note that we can always adjust the residual zero.(a)SW.(b)RW.(c)SR.(d)RR.(e)Strict-SW.(f)Strict-RW.
energy window to satisfy 1 s by adding more ultracapacitors.
However, discussing how to achieve the minimal price of FoF nonstrict and strict configurations thanks to the soft update
hardware is beyond the scope of this article. technique that hides the metadata I/O overheads and the
Methodology: We compare HUNTER with state-of-the-art collaborated synchronization technique that improves syn-
PMFS [11], NOVA [8], and SplitFS [13] configured as the chronization performance. We observe HUNTER reaches the
POSIX mode for the best performance, and two production- raw PMM bandwidth (also see Fig. 1(c) for the interleaved
ready file systems, EXT4-DAX [34] and XFS-DAX [35]. We configuration) under SW, indicating that HUNTER can fully
comparewithHUNTER-naive[26]andSoupFS[25](withthe release PM write performance. In the read-intensive work-
same 3 s persister interval) as the baseline of delaying crash loads, HUNTER shows similar I/O throughput compared to
consistency file systems. FIO [36] and filebench (FiB) [39] otherkernelPMfilesystemssincetheyallexhibitsimilarread
measure the micro- and macro-level I/O performance of paths (i.e., locating data blocks and using DAX-copy to read
involved PM file systems, respectively. We further leverage them out). SplitFS achieves the highest-read throughput since
FIUtracesforreal-worldevaluation.SinceHUNTERcurrently its user-space accessing prevents many kernel traps.
does not support sparse files, we adjust the offset to manually Concurrency: Fig. 7 further studies the (non)strict concur-
support the replay. Table I summarizes all the workloads in rent write performance of involved PM file systems with
our evaluation. FIO (min)/(max) indicates the smallest/largest multiple threads. Each thread populates a total of 1-GiB
workload used in FIO, and FIO performs pure read/write. For file under the same directory. The read performance is not
all experiments, the workloads w/ or w/o strict operations presented since the evaluated file systems show a similar
meanthatfsyncisenabledordisabled,whichisdifferentfrom performance trend and stabilize at around 6 and 10-GiB/s
the consistency models in other file systems [8], [12], [13]. read bandwidth (under two configurations) when the thread
Each experiment is repeated five times, and the average value number is greater than 9. As Fig. 7(a)–(d) show, HUNTER
is reported. catches up with PM’s write bandwidth (the green line) and
Open-Source Code: Access code at https://github.com/HIT- shows the highest-write performance with 1–8 threads. The
HSSL/HUNTER-File-System.git. performance degradation of HUNTER with a high-thread
number is due to the contention of PMM [33], which is
also observed in competitors. Further, as Fig. 7(e)–(h) show,
B. Microbenchmarks
the interleaved configuration can alleviate the contention by
Inthissection,weevaluatethebasicsequentialandrandom
distributing the I/O requests to multiple PMMs: HUNTER
I/O and concurrent I/O performance of HUNTER under both
drops when the thread number is 9 (instead of 7 as in the
nonstrict (0% sync ratio, i.e., fsync is never issued) and strict
noninterleavedconfiguration).However,addressingcontention
(50%syncratio,i.e.,fsyncisissuedaftereveryI/Ooperation)
issues is beyond the scope of this article; we leave it as future
workload configurations.
work.
I/O Patterns: Fig. 6 evaluates the I/O performance through
sequentially/randomly writing (SW/RW) or reading (SR/RR)
C. Macrobenchmarks
file data ranging from 1 to 64 GiB using a single thread.
We evaluate the write workloads under both nonstrict and FiB [39] is usually used to simulate the behaviors of real-
strict configurations while read workloads are only evaluated world applications. We select four widely studied workloads
undernonstrictconfigurationssincethereadoperationsarenot withconfigurationssimilartopriorworks[8], [14](seeTable I
affected by the fsync. In write-intensive workloads, HUNTER for details). Among these workloads, Fileserver is the most
consistently achieves the highest performance under both write-intensive workload (with many write operations). The
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 11 -->
2630 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
(a) (b)
(a)
(c) (d)
(e) (f) (b)

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2629
TABLEI
CHARACTERISTICSOFEVALUATEDWORKLOADS
(a) (b)
(c) (d)
(e) (f)
configuration. Due to the lack of ultracapacitors-based FoF
hardware for synchronization evaluation, we assume that the
Fig. 6. FIO microbenchmark. SplitFS has the best-read performance due
FoF hardware can support around 1 s of residual energy
to its user-space access. Note that we fail to run SplitFS with fsync using
window (considering the energy consumption of the flush under its FIO compile configuration. Thus, its corresponding bandwidth is
process self). Note that we can always adjust the residual zero.(a)SW.(b)RW.(c)SR.(d)RR.(e)Strict-SW.(f)Strict-RW.
energy window to satisfy 1 s by adding more ultracapacitors.
However, discussing how to achieve the minimal price of FoF nonstrict and strict configurations thanks to the soft update
hardware is beyond the scope of this article. technique that hides the metadata I/O overheads and the
Methodology: We compare HUNTER with state-of-the-art collaborated synchronization technique that improves syn-
PMFS [11], NOVA [8], and SplitFS [13] configured as the chronization performance. We observe HUNTER reaches the
POSIX mode for the best performance, and two production- raw PMM bandwidth (also see Fig. 1(c) for the interleaved
ready file systems, EXT4-DAX [34] and XFS-DAX [35]. We configuration) under SW, indicating that HUNTER can fully
comparewithHUNTER-naive[26]andSoupF

</details>

---

### Figure 9 (Page 11) ![fig-09](figures/fig-09.png)

**Caption:** Normalized OPS under six traces. The numbers above the bar
indicate the OPS of HUNTER. We exclude the evaluations of file systems
(e.g.,PMFSandSoupFS)thatperformin-placewritesincetheyguaranteeno
dataconsistencysincethereal-worldtraceshavemanyoverwriteI/Opatterns.
(a)Nonstricttracereplay.(b)Stricttracereplay.
(g) (h)

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
2630 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
(a) (b)
(a)
(c) (d)
(e) (f) (b)
Fig. 9. Normalized OPS under six traces. The numbers above the bar
indicate the OPS of HUNTER. We exclude the evaluations of file systems
(e.g.,PMFSandSoupFS)thatperformin-placewritesincetheyguaranteeno
dataconsistencysincethereal-worldtraceshavemanyoverwriteI/Opatterns.
(a)Nonstricttracereplay.(b)Stricttracereplay.
(g) (h)
Fig. 8(a)–(d) show operations per second (OPS) under
Fig.7. Concurrencyevaluation.ThegreenlineshowsPMM’sperformance. the single PMM. Each workload is evaluated under 1–16
(a)SW.(b)RW.(c)Strict-SW.(d)Strict-RW.(e)SW-I.(f)RW-I.(g)Strict- threads. In the Fileserver workload, HUNTER is 0.2%–13%,
SW-I.(h)Strict-RW-I. 3.2%–25%, 7%–35%, 12%–42%, and 79%–123% faster than
HUNTER-naive, SoupFS, NOVA, PMFS, and SplitFS when
thethreadnumber≤10.Notethatasthreadnumberincreases,
all PM file systems suffer performance degradation due to the
drawbacksofPM(SectionIV-B),whileinterleavedconfigura-
tioneffectivelyalleviatestheperformancedropandHUNTER
can benefit from it. For the read-intensive workloads, i.e.,
(a) (b) Webserver and Webproxy, HUNTER also shows the top
OPS. The reasons are that HUNTER enables asynchronous
file operations (e.g., create and delete), and thus eliminates
heavy metadata I/O overheads for these operations from the
critical path. Notably, in the Varmail workload, HUNTER
achieves much betterscalabilitycompa

</details>

---

### Figure 8 (Page 11) ![fig-08](figures/fig-08.png)

**Caption:** (a)–(d) show operations per second (OPS) under

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
2630 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
(a) (b)
(a)
(c) (d)
(e) (f) (b)
Fig. 9. Normalized OPS under six traces. The numbers above the bar
indicate the OPS of HUNTER. We exclude the evaluations of file systems
(e.g.,PMFSandSoupFS)thatperformin-placewritesincetheyguaranteeno
dataconsistencysincethereal-worldtraceshavemanyoverwriteI/Opatterns.
(a)Nonstricttracereplay.(b)Stricttracereplay.
(g) (h)
Fig. 8(a)–(d) show operations per second (OPS) under
Fig.7. Concurrencyevaluation.ThegreenlineshowsPMM’sperformance. the single PMM. Each workload is evaluated under 1–16
(a)SW.(b)RW.(c)Strict-SW.(d)Strict-RW.(e)SW-I.(f)RW-I.(g)Strict- threads. In the Fileserver workload, HUNTER is 0.2%–13%,
SW-I.(h)Strict-RW-I. 3.2%–25%, 7%–35%, 12%–42%, and 79%–123% faster than
HUNTER-naive, SoupFS, NOVA, PMFS, and SplitFS when
thethreadnumber≤10.Notethatasthreadnumberincreases,
all PM file systems suffer performance degradation due to the
drawbacksofPM(SectionIV-B),whileinterleavedconfigura-
tioneffectivelyalleviatestheperformancedropandHUNTER
can benefit from it. For the read-intensive workloads, i.e.,
(a) (b) Webserver and Webproxy, HUNTER also shows the top
OPS. The reasons are that HUNTER enables asynchronous
file operations (e.g., create and delete), and thus eliminates
heavy metadata I/O overheads for these operations from the
critical path. Notably, in the Varmail workload, HUNTER
achieves much betterscalabilitycompa

</details>

---

### Figure 7 (Page 11) ![fig-07](figures/fig-07.png)

**Caption:** Concurrencyevaluation.ThegreenlineshowsPMM’sperformance. the single PMM. Each workload is evaluated under 1–16
(a)SW.(b)RW.(c)Strict-SW.(d)Strict-RW.(e)SW-I.(f)RW-I.(g)Strict- threads. In the Fileserver workload, HUNTER is 0.2%–13%,
SW-I.(h)Strict-RW-I. 3.2%–25%, 7%–35%, 12%–42%, and 79%–123% faster than
HUNTER-naive, SoupFS, NOVA, PMFS, and SplitFS when
thethreadnumber≤10.Notethatasthreadnumberincreases,
all PM file systems suffer performance degradation due to the
drawbacksofPM(SectionIV-B),whileinterleavedconfigura-
tioneffectivelyalleviatestheperformancedropandHUNTER
can benefit from it. For the read-intensive workloads, i.e.,
(a) (b) Webserver and Webproxy, HUNTER also shows the top
OPS. The reasons are that HUNTER enables asynchronous
file operations (e.g., create and delete), and thus eliminates
heavy metadata I/O overheads for these operations from the
critical path. Notably, in the Varmail workload, HUNTER
achieves much betterscalabilitycompared toHUNTER-naive;
(c) (d)
thereasonscanbeconcludedintwofolds.First,allfilesystem
operations of HUNTER are asynchronous while HUNTER-
naive only asynchronizes write operations. Second, HUNTER
introduces collaborated asynchronization to minimize the
synchronization overheads while HUNTER-naive suffers the
overheadsofbothsearchingtherequests(ofthefile)inglobal
(e) (f)
queues and under-optimized PM I/O. Through evaluation, we
observe SoupFS shows worse performance than HUNTER
under write-intensive workloads (e.g., Fileserver and Varmail)
due to its spatial dependency (e.g., data index sharing), while
SoupFS catches up with HUNTER in the remaining read-
intensive workloads since its pointer-based dual view design
canavoidforegroundread,createordeleteblockedbysharing.
(g) (h)

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
2630 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
(a) (b)
(a)
(c) (d)
(e) (f) (b)
Fig. 9. Normalized OPS under six traces. The numbers above the bar
indicate the OPS of HUNTER. We exclude the evaluations of file systems
(e.g.,PMFSandSoupFS)thatperformin-placewritesincetheyguaranteeno
dataconsistencysincethereal-worldtraceshavemanyoverwriteI/Opatterns.
(a)Nonstricttracereplay.(b)Stricttracereplay.
(g) (h)
Fig. 8(a)–(d) show operations per second (OPS) under
Fig.7. Concurrencyevaluation.ThegreenlineshowsPMM’sperformance. the single PMM. Each workload is evaluated under 1–16
(a)SW.(b)RW.(c)Strict-SW.(d)Strict-RW.(e)SW-I.(f)RW-I.(g)Strict- threads. In the Fileserver workload, HUNTER is 0.2%–13%,
SW-I.(h)Strict-RW-I. 3.2%–25%, 7%–35%, 12%–42%, and 79%–123% faster than
HUNTER-naive, SoupFS, NOVA, PMFS, and SplitFS when
thethreadnumber≤10.Notethatasthreadnumberincreases,
all PM file systems suffer performance degradation due to the
drawbacksofPM(SectionIV-B),whileinterleavedconfigura-
tioneffectivelyalleviatestheperformancedropandHUNTER
can benefit from it. For the read-intensive workloads, i.e.,
(a) (b) Webserver and Webproxy, HUNTER also shows the top
OPS. The reasons are that HUNTER enables asynchronous
file operations (e.g., create and delete), and thus eliminates
heavy metadata I/O overheads for these operations from the
critical path. Notably, in the Varmail workload, HUNTER
achieves much betterscalabilitycompa

</details>

---

### Figure 8 (Page 11) ![fig-08](figures/fig-08.png)

**Caption:** FiB macrobenchmark. HUNTER achieves top OPS. (a) Fileserver. D. Real-World Trace
(b) Varmail. (c) Webserver. (d) Webproxy. (e) Fileserver-I. (f) Varmail-I.
In this section, we select six (out of eight3) FIU traces
(g)Webserver-I.(h)Webproxy-I.
to evaluate the efficiency of HUNTER under real-world
workloads, as summarized in Table I. We develop a tailor-
remaining workloads mainly perform file operations (e.g.,
replayer tool to adjust the I/O offset and file size to reduce
createanddelete)andreadI/O.Moreover,Varmailissuesfsync
and can be regarded as the representative for strict operation 3PMinourmachinehaslimited512-GiBspace,othertwoworkloads,i.e.,
workload, while others are nonstrict workloads. ug-filesrvandbackup,aretoolarge(895and1006GiB)tobereplayed.
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 12 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2631

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
2630 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
(a) (b)
(a)
(c) (d)
(e) (f) (b)
Fig. 9. Normalized OPS under six traces. The numbers above the bar
indicate the OPS of HUNTER. We exclude the evaluations of file systems
(e.g.,PMFSandSoupFS)thatperformin-placewritesincetheyguaranteeno
dataconsistencysincethereal-worldtraceshavemanyoverwriteI/Opatterns.
(a)Nonstricttracereplay.(b)Stricttracereplay.
(g) (h)
Fig. 8(a)–(d) show operations per second (OPS) under
Fig.7. Concurrencyevaluation.ThegreenlineshowsPMM’sperformance. the single PMM. Each workload is evaluated under 1–16
(a)SW.(b)RW.(c)Strict-SW.(d)Strict-RW.(e)SW-I.(f)RW-I.(g)Strict- threads. In the Fileserver workload, HUNTER is 0.2%–13%,
SW-I.(h)Strict-RW-I. 3.2%–25%, 7%–35%, 12%–42%, and 79%–123% faster than
HUNTER-naive, SoupFS, NOVA, PMFS, and SplitFS when
thethreadnumber≤10.Notethatasthreadnumberincreases,
all PM file systems suffer performance degradation due to the
drawbacksofPM(SectionIV-B),whileinterleavedconfigura-
tioneffectivelyalleviatestheperformancedropandHUNTER
can benefit from it. For the read-intensive workloads, i.e.,
(a) (b) Webserver and Webproxy, HUNTER also shows the top
OPS. The reasons are that HUNTER enables asynchronous
file operations (e.g., create and delete), and thus eliminates
heavy metadata I/O overheads for these operations from the
critical path. Notably, in the Varmail workload, HUNTER
achieves much betterscalabilitycompa

</details>

---

### Figure 10 (Page 12) ![fig-10](figures/fig-10.png)

**Caption:** NormalizedsynchronizationperformancecomparisonamongHUNTER-naive,HUNTER-orig(HUNTERwithoutanysyncoptimizations),HUNTER-
vheader,andHUNTER-collaborate(HUNTER).Workloads1–64GrepresentFIO1–64-GiBsequentialwriteworkloads.FSR,VML,WSR,andWPXrepresent
Fileserver,Varmail,Webserver,andWebproxy,respectively.TTR,FBK,MD,andGSFrepresentTwitter,Facebook,Moodle,andgsf-filesrvtraces.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
2630 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024
(a) (b)
(a)
(c) (d)
(e) (f) (b)
Fig. 9. Normalized OPS under six traces. The numbers above the bar
indicate the OPS of HUNTER. We exclude the evaluations of file systems
(e.g.,PMFSandSoupFS)thatperformin-placewritesincetheyguaranteeno
dataconsistencysincethereal-worldtraceshavemanyoverwriteI/Opatterns.
(a)Nonstricttracereplay.(b)Stricttracereplay.
(g) (h)
Fig. 8(a)–(d) show operations per second (OPS) under
Fig.7. Concurrencyevaluation.ThegreenlineshowsPMM’sperformance. the single PMM. Each workload is evaluated under 1–16
(a)SW.(b)RW.(c)Strict-SW.(d)Strict-RW.(e)SW-I.(f)RW-I.(g)Strict- threads. In the Fileserver workload, HUNTER is 0.2%–13%,
SW-I.(h)Strict-RW-I. 3.2%–25%, 7%–35%, 12%–42%, and 79%–123% faster than
HUNTER-naive, SoupFS, NOVA, PMFS, and SplitFS when
thethreadnumber≤10.Notethatasthreadnumberincreases,
all PM file systems suffer performance degradation due to the
drawbacksofPM(SectionIV-B),whileinterleavedconfigura-
tioneffectivelyalleviatestheperformancedropandHUNTER
can benefit from it. For the read-intensive workloads, i.e.,
(a) (b) Webserver and Webproxy, HUNTER also shows the top
OPS. The reasons are that HUNTER enables asynchronous
file operations (e.g., create and delete), and thus eliminates
heavy metadata I/O overheads for these operations from the
critical path. Notably, in the Varmail workload, HUNTER
achieves much betterscalabilitycompa

</details>

---

### Figure 11 (Page 12) ![fig-11](figures/fig-11.png)

**Caption:** SynchronizationoverheadsbreakdownunderFIO-64GiB.Wefocus
ontheproportiontimeofupd-meta.HUNTER(HUNT)achievesthesmallest
portionofupd-metatimecomparedtootherapproaches.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2631
Fig.10. NormalizedsynchronizationperformancecomparisonamongHUNTER-naive,HUNTER-orig(HUNTERwithoutanysyncoptimizations),HUNTER-
vheader,andHUNTER-collaborate(HUNTER).Workloads1–64GrepresentFIO1–64-GiBsequentialwriteworkloads.FSR,VML,WSR,andWPXrepresent
Fileserver,Varmail,Webserver,andWebproxy,respectively.TTR,FBK,MD,andGSFrepresentTwitter,Facebook,Moodle,andgsf-filesrvtraces.
Fig.11. SynchronizationoverheadsbreakdownunderFIO-64GiB.Wefocus
ontheproportiontimeofupd-meta.HUNTER(HUNT)achievesthesmallest
portionofupd-metatimecomparedtootherapproaches.
Fig. 12. Flush overheads of HUNTER. Nonstrict FiB workload indicates
Fileserver; while the strict one indicates Varmail. The times above the bars
indicatethetimeinsecondsspentundernonstrictconfigurations.
the impact of spare files since HUNTER does not support
them well (see Section III-C). Moreover, tailor-replayer also
supports (dis)enabling fsync to replay (non)strict traces for and data. However, as described in Section III-G, HUNTER-
comparisons. naive maintains the in-PM double-linked list, resulting in
Fig. 9 shows the normalized OPS of involved PM file PM-unfriendly I/O and leading to its deficiency. HUNTER-
systems under these traces. HUNTER outperforms other PM vheader mitigates the issue by delegating the list header to
file systems under write-intensive traces, such as Twitter, the latest view (i.e., in DRAM). HUNTER minimizes t

</details>

---

### Figure 12 (Page 12) ![fig-12](figures/fig-12.png)

**Caption:** Flush overheads of HUNTER. Nonstrict FiB workload indicates
Fileserver; while the strict one indicates Varmail. The times above the bars
indicatethetimeinsecondsspentundernonstrictconfigurations.
the impact of spare files since HUNTER does not support
them well (see Section III-C). Moreover, tailor-replayer also
supports (dis)enabling fsync to replay (non)strict traces for and data. However, as described in Section III-G, HUNTER-
comparisons. naive maintains the in-PM double-linked list, resulting in

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2631
Fig.10. NormalizedsynchronizationperformancecomparisonamongHUNTER-naive,HUNTER-orig(HUNTERwithoutanysyncoptimizations),HUNTER-
vheader,andHUNTER-collaborate(HUNTER).Workloads1–64GrepresentFIO1–64-GiBsequentialwriteworkloads.FSR,VML,WSR,andWPXrepresent
Fileserver,Varmail,Webserver,andWebproxy,respectively.TTR,FBK,MD,andGSFrepresentTwitter,Facebook,Moodle,andgsf-filesrvtraces.
Fig.11. SynchronizationoverheadsbreakdownunderFIO-64GiB.Wefocus
ontheproportiontimeofupd-meta.HUNTER(HUNT)achievesthesmallest
portionofupd-metatimecomparedtootherapproaches.
Fig. 12. Flush overheads of HUNTER. Nonstrict FiB workload indicates
Fileserver; while the strict one indicates Varmail. The times above the bars
indicatethetimeinsecondsspentundernonstrictconfigurations.
the impact of spare files since HUNTER does not support
them well (see Section III-C). Moreover, tailor-replayer also
supports (dis)enabling fsync to replay (non)strict traces for and data. However, as described in Section III-G, HUNTER-
comparisons. naive maintains the in-PM double-linked list, resulting in
Fig. 9 shows the normalized OPS of involved PM file PM-unfriendly I/O and leading to its deficiency. HUNTER-
systems under these traces. HUNTER outperforms other PM vheader mitigates the issue by delegating the list header to
file systems under write-intensive traces, such as Twitter, the latest view (i.e., in DRAM). HUNTER minimizes t

</details>

---

### Figure 9 (Page 12) ![fig-09](figures/fig-09.png)

**Caption:** shows the normalized OPS of involved PM file PM-unfriendly I/O and leading to its deficiency. HUNTER-
systems under these traces. HUNTER outperforms other PM vheader mitigates the issue by delegating the list header to
file systems under write-intensive traces, such as Twitter, the latest view (i.e., in DRAM). HUNTER minimizes the
Moodle, and gsf-filesrv. Compared to the HUNTER-naive, issuebyextendingthecollaborationviewtofullyleveragethe
HUNTER achieves up to 2.17× throughput. Whether issuing file indexes. Fig. 11 further breakdowns the time of 64-GiB
thefsynchasminoreffectsonHUNTERfortworeasons.First, FIO workload. The results suggest HUNTER reduces 89.4%,
the collaborated synchronization technique minimizes the 46.3%, and 40.6% metadata I/O overheads compared to the
fsyncoverheads. Second,real-worldworkloadsintendtorelax HUNTER-naive, HUNTER-orig, and HUNTER-vheader.
thedataintegritydemands(bydelayingissuingfsyncaftersev- Under the remaining workloads, HUNTER-naive also suf-
eraloperations)forhigh-I/Operformance[19], [26].However, fers severe synchronization overheads due to the searching
HUNTER-naive suffers 22%–58% slower performance under overheads in global queues and inefficient metadata I/O, and
strict replay compared to the nonstrict configuration, which is thus it shows the lowest performance under these workloads.
rooted in its deficient synchronization scheme. For the other two variants, HUNTER has a 0.9%–6.8%
performance improvement, which is relatively marginal com-
E. Synchronization pared to FIO workloads since these workloads are under
realistic configurations and have fewer fsync operations.
Thissectioncomparesthesynchronizationperformanceand
answershowcollaboratedsynchronizationtechniqueimproves
F. Flush Overheads
synchronization performance. We compare HUNTER with
HUNTER-naive, HUNTER-orig (a variant of HUNTER with- This section studies HUNTER flush overheads during
out any synchronization optimization), and HUNTER-vheader system failures to answer whether HUNTER can match the
(Section III-G). We leverage previous workloads, i.e., FIO, FoF hardware. In our evaluation, the residual energy window
FiB, and traces, with fsync enabled for evaluation. is set to 1 s (Section IV-A). To measure the flush overheads,

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2631
Fig.10. NormalizedsynchronizationperformancecomparisonamongHUNTER-naive,HUNTER-orig(HUNTERwithoutanysyncoptimizations),HUNTER-
vheader,andHUNTER-collaborate(HUNTER).Workloads1–64GrepresentFIO1–64-GiBsequentialwriteworkloads.FSR,VML,WSR,andWPXrepresent
Fileserver,Varmail,Webserver,andWebproxy,respectively.TTR,FBK,MD,andGSFrepresentTwitter,Facebook,Moodle,andgsf-filesrvtraces.
Fig.11. SynchronizationoverheadsbreakdownunderFIO-64GiB.Wefocus
ontheproportiontimeofupd-meta.HUNTER(HUNT)achievesthesmallest
portionofupd-metatimecomparedtootherapproaches.
Fig. 12. Flush overheads of HUNTER. Nonstrict FiB workload indicates
Fileserver; while the strict one indicates Varmail. The times above the bars
indicatethetimeinsecondsspentundernonstrictconfigurations.
the impact of spare files since HUNTER does not support
them well (see Section III-C). Moreover, tailor-replayer also
supports (dis)enabling fsync to replay (non)strict traces for and data. However, as described in Section III-G, HUNTER-
comparisons. naive maintains the in-PM double-linked list, resulting in
Fig. 9 shows the normalized OPS of involved PM file PM-unfriendly I/O and leading to its deficiency. HUNTER-
systems under these traces. HUNTER outperforms other PM vheader mitigates the issue by delegating the list header to
file systems under write-intensive traces, such as Twitter, the latest view (i.e., in DRAM). HUNTER minimizes t

</details>

---

### Figure 10 (Page 12) ![fig-10](figures/fig-10.png)

**Caption:** shows the normalized synchronization performance we run umount immediately after the workloads are finished.
of these file systems. The performance differences of these The umount operation will explicitly flush in-flight operation
systems are most pronounced under FIO workloads since FIO nodes, and the umount time is measured as the flush time.
issuesthemostfrequentfsyncoperations(i.e.,50%syncratio). Wefurthermeasuretheflushoverheadsunderthepreviously
HUNTER-naiveshowstheworst-synchronizationperformance evaluated workloads. Fig. 12 suggests that the flush time of
since it explicitly separates the metadata of a write oper- these workloads is less than 500 ms, and can match with
ation into file attributes changes and data persistence, and the FoF’s residual energy window. We also observe that the
thus requires updating FALA and FDSA [26]. HUNTER-orig flush time of strict workloads is generally less than that of
improvesthisbydesigningaself-containedFDSstructurethat nonstrictworkloads.Forexample,underthenonstrictFIO-64G
holds the metadata of both file attributes (e.g., size and ctime) workload, HUNTER takes around 400 ms to finish the flush
Authorized licensed use limited to: University Town Library of Shenzhen. Downloaded on November 27,2026 at 07:17:03 UTC from IEEE Xplore. Restrictions apply.

<!-- PAGE 13 -->
2632 IEEETRANSACTIONSONCOMPUTER-AIDEDDESIGNOFINTEGRATEDCIRCUITSANDSYSTEMS,VOL.43,NO.9,SEPTEMBER2024

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
PANetal.:DELAYINGCRASHCONSISTENCYFORBUILDINGAHIGH-PERFORMANCEPMFILESYSTEM 2631
Fig.10. NormalizedsynchronizationperformancecomparisonamongHUNTER-naive,HUNTER-orig(HUNTERwithoutanysyncoptimizations),HUNTER-
vheader,andHUNTER-collaborate(HUNTER).Workloads1–64GrepresentFIO1–64-GiBsequentialwriteworkloads.FSR,VML,WSR,andWPXrepresent
Fileserver,Varmail,Webserver,andWebproxy,respectively.TTR,FBK,MD,andGSFrepresentTwitter,Facebook,Moodle,andgsf-filesrvtraces.
Fig.11. SynchronizationoverheadsbreakdownunderFIO-64GiB.Wefocus
ontheproportiontimeofupd-meta.HUNTER(HUNT)achievesthesmallest
portionofupd-metatimecomparedtootherapproaches.
Fig. 12. Flush overheads of HUNTER. Nonstrict FiB workload indicates
Fileserver; while the strict one indicates Varmail. The times above the bars
indicatethetimeinsecondsspentundernonstrictconfigurations.
the impact of spare files since HUNTER does not support
them well (see Section III-C). Moreover, tailor-replayer also
supports (dis)enabling fsync to replay (non)strict traces for and data. However, as described in Section III-G, HUNTER-
comparisons. naive maintains the in-PM double-linked list, resulting in
Fig. 9 shows the normalized OPS of involved PM file PM-unfriendly I/O and leading to its deficiency. HUNTER-
systems under these traces. HUNTER outperforms other PM vheader mitigates the issue by delegating the list header to
file systems under write-intensive traces, such as Twitter, the latest view (i.e., in DRAM). HUNTER minimizes t

</details>

---

