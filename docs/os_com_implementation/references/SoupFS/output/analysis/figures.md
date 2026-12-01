# Figures & Tables

### Figure 1 (Page 3) ![fig-01](figures/fig-01.png)

**Caption:** Storagestackandpath
ofthevirtualfilesysteminLinux.Evaluationsusingdif-
While new software can leverage the load/store in-
ferent NVM configurations show that SoupFS provides
terface to access NVM directly, quite a lot of software
notably lower latency and modestly higher throughput
may continue to access persistent data in NVM through
compared to state-of-the-art NVM file systems such as
the file system interface. Hence, there have been inten-
PMFS and NOVA. Specifically, SoupFS achieves up to
siveeffortsindesigningNVMfilesystems(NVMFS)[4–
80% latencyreduction for file systemrelatedsyscalls in
6,8,25,44,45].Figure1(a)illustratesthestoragestacks
the micro-benchmarks and improves the throughput by
from applicationstopersistentstorage fordisks(includ-
upto89%and50%forFilebenchandPostmark.
ing SSD) and NVM. Compared to disk file systems,
Insummary,thecontributionsofthispaperinclude:
NVMFS can avoid major storage software layers like
• A detailedanalysis ofthe complexityofsoft updates
page cache, device mapper, block layer and drivers, but
andtheargumentthatsoftupdatescanbemadesimple
instead only relies on memory management for space
forNVM(§2).
management.However,therearealsoseveralchallenges
• A review of the update dependencies of file systems
thatrequirearedesignoffilesystemsforNVM.
onNVM,asimplesemantic-awaredependencytrack-
Fine-grained Failure-Atomic Updates: Although it
ingandenforcementmechanismandefficientpointer-
is claimed that memory controllers supporting Intel
baseddualviews(§3).
• An implementation of SoupFS on Linux and an ex- DIMM will also support Asynchronous DRAM Re-
fresh[32],thefailure-atomicwriteunitisonlyonecache
tensiveevaluation(§4)thatconfirmstheefficiencyof
linesize,stillfarlessthan512-/4096-bytefordisks.This
SoupFS.
fine-grained failure atomicity prevents the use of prior
2SoupFS has passed the POSIX-compliant test in http://www. approaches (like backpointers [3]) relying on coarse-
tuxera.com/community/posix-test-suite/. grainedfailureatomicity.
720 2017 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 4 -->
Hardware-controlled Ordering: NVMFS elevates 2.3 SoftUpdates
the level of persistency boundary from DRAM/Disk to
Soft updates [10, 11, 23, 35] is an intriguing metadata
CPU cache/NVM. However, unlike disk-based file sys-
updatetechniqueandhasbeenimplementedinFreeBSD
tems that have complete control of the order of data
UFS [23]. It has the promise of mostly eliminating syn-
flushed to disk, CPU cache is hardware-managed and
chronous metadata updates and providing fast crash re-
unanticipated cache line eviction may break the order-
covery by instantly providing a consistent file system.
ing enforced by sfence/mfence, which only orders on-
While soft updates is an intriguing and concise idea to
chip visibility of data updates across CPU cores. To
achievelowlatencyandhighthroughput,theblockinter-
this end, prior NVMFS needs to eagerly use clflush or
face exposedby the underlying disk complicatesdepen-
clflushopt to flush data from CPU cache to the mem-
dencytrackingandenforcementinthefollowingways:
ory controller [4, 8, 25, 44, 45]. clflushopt allows asyn-
Block-oriented directory organization complicates
chronously flushing data compared to synchronous and
dependencies:Likemanyotherdisk-basedfilesystems,
serializedfeatureofclflush.Buttheorderingofclflushopt
soft updates treats directories as regular files organized
mustbeenforcedbymemoryfenceslikesfence.Eagerly
bydirectblocksandindirectblocks.Thisblock-oriented
flushingcachelinesandpersistingdatawouldcausehigh
directory organization simplifies the implementation of
latency in the critical path, especially for NVM with
file systems for block devices but complicates the de-
higherwritelatencythanDRAM.
pendencies due to false sharing. For example, placing
SoftwareEfficiency:Unlikeinconventionalfilesys-
multipledentriesinthesameblockallowscyclicdepen-
tems where slow storage devices dominate access la-
dencies, which must be resolved by complicated roll-
tency, the cost of clflush and clflushopt+sfence is much
back/forward.Italsonecessitatestheadditionaltracking
highercomparedtoCPUcacheaccesses.Itbecomesthe
ofwhethertheblocktostorethenewdentryisnewlyal-
new bottleneck and must be minimized in the critical
located or reused, so that it can be treated differently in
path to approach the near-cache access speed. Besides,
theenforcement.
thescarcityofCPUcachevolumerequireseconomizing
Delayed writes complicate dependency tracking:
cacheusagetoprovidemorespaceforapplications.
Delayingdiskwritesofmetadataupdatesisonekeyidea
directory inode directory inode Journaled Journaled of soft updates specially designed for disk-based stor-
attach 6 6 inode dentry age with high write latency. A sequence of dependent
inode dentry dentry inode dentry 2’ 6’ 4’ 5’ metadata changes, which otherwise can be written syn-
2 5 4 5 chronously,isdelayedwithvariousdependencytracking
in i o n d it e a in tt o a d c e h de in n i t t ry 2 4 0:cmt Jo b u it r m na a l p ed structures attached. While asynchronous disk writes im-
1’ prove creation throughput by a factor of two compared
7:cmp 3’ withsynchronouswrites[23],softupdatesmusttrackthe
1 alloc 3 alloc 3
inode dentry 1 Commit/Complete status of delayedoperations to maintainordering for in-
Allocation bitmaps Allocation bitmaps Journal tegrity and security. However, the page cache usually is
(a)General (b)Journaling
unaware of the content in the page, which creates a se-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 3 -->
thecriticalpathoffilesystemrelatedsyscalls,whichin- 2. BackgroundandMotivation
evitablyextendsthecriticalpathlatency.
2.1 NVMandNVMFS
Toovercometheconsistencyissuefromunanticipated
Emerging NVM technologies such as PCM, STT-
cache line eviction without page cache and cache flush
MRAM, Memristor, NVDIMM and Intel/Micron’s 3D
operations,wereviewdualviews,alatestviewandacon-
XPointarerevolutionizingthestoragehierarchybyoffer-
sistentview,whichisusedinsoftupdatesforfilesystem
ing features like byte-addressability, non-volatility, and
metadata. All metadata in the consistent view is always
close-to-DRAMspeed.STT-RAMhaslowerlatencythan
persistedandconsistent,whilemetadatainthelatestview
DRAMbuthighcost,makingitapromisingreplacement
isalwaysup-to-dateandmightbevolatile.Withoutcaring
for on-chip cache instead of DRAM replacement [47].
about the cache line eviction, a syscall handler operates
Other emerging NVM media like PCM or 3D XPoint
directly in the latest view and tracks the dependencies
generallyhavehigherlatencyespeciallyhigherwrite la-
ofmodifications.Unanticipatedcachelineevictioninthe
tency than DRAM, which indicates that synchronous
latestviewcanneveraffectthepersistedmetadatainthe
write to NVM would cause higher latency than that to
consistentviewbydesign.Backgroundpersistersarere-
DRAM. NVDIMM, a commercially available NVM so-
sponsible for asynchronously persisting metadata from
lution, generally has the same performance character-
the latest view to the

</details>

---

### Figure 2 (Page 4) ![fig-02](figures/fig-02.png)

**Caption:** Persistencydependencyofcreatingafile
mantic gapbetweenthe page cache(where enforcement
2.2 TheCostofConsistency happens) and the file system (where tracking happens).
To address fine-grained atomicity and hardware- Thegapforcessoftupdatestoinvolvecomplexstructures
controlled ordering, prior file systems need to order for status and dependency tracking, which complicates
operations carefully and use synchronous flushing to boththecriticalpathofsynchronoussystemcallsandthe
preserve crash consistency, which leads to high latency. syncerdaemonthatisresponsibleforflushingthedelayed

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
Hardware-controlled Ordering: NVMFS elevates 2.3 SoftUpdates
the level of persistency boundary from DRAM/Disk to
Soft updates [10, 11, 23, 35] is an intriguing metadata
CPU cache/NVM. However, unlike disk-based file sys-
updatetechniqueandhasbeenimplementedinFreeBSD
tems that have complete control of the order of data
UFS [23]. It has the promise of mostly eliminating syn-
flushed to disk, CPU cache is hardware-managed and
chronous metadata updates and providing fast crash re-
unanticipated cache line eviction may break the order-
covery by instantly providing a consistent file system.
ing enforced by sfence/mfence, which only orders on-
While soft updates is an intriguing and concise idea to
chip visibility of data updates across CPU cores. To
achievelowlatencyandhighthroughput,theblockinter-
this end, prior NVMFS needs to eagerly use clflush or
face exposedby the underlying disk complicatesdepen-
clflushopt to flush data from CPU cache to the mem-
dencytrackingandenforcementinthefollowingways:
ory controller [4, 8, 25, 44, 45]. clflushopt allows asyn-
Block-oriented directory organization complicates
chronously flushing data compared to synchronous and
dependencies:Likemanyotherdisk-basedfilesystems,
serializedfeatureofclflush.Buttheorderingofclflushopt
soft updates treats directories as regular files organized
mustbeenforcedbymemoryfenceslikesfence.Eagerly
bydirectblocksandindirectblocks.Thisblock-oriented
flushingcachelinesandpersistingdatawouldcausehigh
d

</details>

---

### Figure 2 (Page 4) ![fig-02](figures/fig-02.png)

**Caption:** (a) illustrates the dependency to create a file, writes.
wherethedashedarrowsdenotethepersistencyordering. Roll-back/forward complicates dependency en-
For example, the arrow from init inode to alloc inode forcement:Softupdatestracksper-pointermetadataup-
dictates that the initialization of the new inode must dates to eliminate false sharing. However, during en-
not be persisted until its allocation information is made forcement, as a disk block still contains many metadata
persistent. Prior file systems like PMFS [8] usually use structures,therearestillmanycyclicdependenciesatthe
journalingtohandlethisissue,whichfurthercomplicates block level during write-back. Soft updates handles this
the dependencies (as shown in Figure 2(b)) and still complexity by rolling back metadata changes that have
requireseagerlyflushingthelogs.Inthisexample,there pending dependencies to only write consistent metadata
are around 19 persistencydependencies to be respected, updates and then rolling forward the reverted metadata
which requires around 14 clflushes. Packing multiple changestopersistthechangeagain.This,however,would
journaled metadata into a single cache line can reduce double the disk updates and diminish its gain over jour-
thenumberofclflushes,butcannoteliminatethem. nalingmechanisms[36].
USENIX Association 2017 USENIX Annual Technical Conference 721

<!-- PAGE 5 -->
Soft updates is considered difficult and complicated lengthdentriesinoneblockcausesfalsesharingthatal-
to implement and maintain [1, 13]. By rethinking soft lows cyclic dependencies, which must be resolved by
updates on NVM, we find that the byte-addressability roll-back/forward and thus significantly complicates the
of NVM can simplify the design of soft updates and dependencyenforcement.
delayedpersistencyofsoftupdatescanfurtherboostthe Withthebyte-addressabilityofNVM,were-organize
performanceoffilesystemsonNVM. directories using hash tables as shown in Figure 3. The
root of a directory points to an array of buckets, each
3. DesignandImplementation of whichpoints to a list ofdentries. A dentry is a fixed-
sizedstructureconsistingoffourpointerstothefilename,
Toembracehighperformanceandbyte-addressabilityof
the inode, the latest and the consistent next dentry. The
NVM,wedesignSoupFS,asoftupdatesimplementation
filenameisexternalizedtoreducefragmentation,andthe
that is simple and fast on NVM. SoupFS redesigns the
hashvalueandlengtharestoredaheadofthefilenamefor
directory organization using hash tables to simplify the
fastcomparison.Nextpointerspointtothenextdentryin
complicated dependencies caused by block-oriented di-
thehashtable.Twonextpointersarestoredsinceadentry
rectory organization. The roll-back/forward complexity
canbeintwohashtables(dualviewsofthedirectory)at
is eliminated by removing page cache, thanks to byte-
the same time. The usage of these two next pointers is
addressabilityofNVM.The removalofpagecachealso
explainedin§3.4.
enablesasemantic-awaredependencytrackingwhichal-
Hash-table-baseddirectoryorganizationsimplifiesde-
leviatesthecomplexitycausedbydelayedwrites.
pendencies in SoupFS. Finer-grained structures used in
Asaresult,asyscallhandlersimplytrackstheopera-
hash tables avoid false sharing and further the roll-
tiontypealongwithrelatedpointers,andwithfilesystem
back/forward in the enforcement. Also, since SoupFS
semanticsinmind,backgroundpersisterscanenforcethe
allocates a new dentry for each directory insertion, we
persistency and dependencies according to the type and
don’t need to track the dependency additionally. As
pointerstrackedduringthesyscall.
a result, tracking the operation type and a pointer to
SoupFSisfastmainlybecauseitappliesdelayedper-
the added/removed dentry is sufficient for persisting the
sistency which eliminates almost all synchronous cache
metadataandenforcingthedependenciesformostofthe
flushes in the file system syscall critical path. Providing
time.Updatedependenciesarefurtherdiscussedin§3.3.
dualviews,alatestviewandaconsistentview,offilesys-
Adentryoccupies32Bwhichisusuallylessthanone
tem metadata is the key technique to allow delayed per-
cachelinesize.Intheimplementation,thefirstfewbytes
sistencyandeliminatefilesystemcheckingafteracrash.
ofafilenamecanbestoredtogetherwithitscorrespond-
However,pagecache,whichfacilitatestheimplemen-
ingdentryformemoryefficiency.
tationofdualviewsinsoftupdates,isremovedinSoupFS
for performance and simplicity. To provide dual views
without page cache, we propose efficient pointer-based 3.2 ContentObliviousAllocator
dualviewsbyspeciallydesigningitsmetadatastructures SomefilesystemslikeEXT4pre-allocatededicatedspace
sothatmoststructuresaresharedbybothviewsanddif- for inodes. Dedicating space for inodes facilitates inode
ferentviewsareobservedbyfollowingdifferentpointers. managementandyieldsgoodperformanceindisk-based
filesystems.However,itfixesthenumberofavailablein-
3.1 DirectoryOrganization
odesandincapacitatesthefilesystemwheninodeareais
hash len filename full even though free data blocks are abundant. Such an
0x7b 6 “file-a”
issue is exacerbated significantly when more data struc-
inode
buckets dentry turesareinvolved,suchasthefilenameandthedentryin
1 filename inode latest consistent SoupFS.
di i r n e o c d to e ry 3 2 pointer pointer next next To address this issue, we provide a content-oblivious
4 allocator which treats the whole NVM space as a large
…
memory pool and allocates memory without knowing
directory
hash table what the memory is used for. The content-unawareness

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
Hardware-controlled Ordering: NVMFS elevates 2.3 SoftUpdates
the level of persistency boundary from DRAM/Disk to
Soft updates [10, 11, 23, 35] is an intriguing metadata
CPU cache/NVM. However, unlike disk-based file sys-
updatetechniqueandhasbeenimplementedinFreeBSD
tems that have complete control of the order of data
UFS [23]. It has the promise of mostly eliminating syn-
flushed to disk, CPU cache is hardware-managed and
chronous metadata updates and providing fast crash re-
unanticipated cache line eviction may break the order-
covery by instantly providing a consistent file system.
ing enforced by sfence/mfence, which only orders on-
While soft updates is an intriguing and concise idea to
chip visibility of data updates across CPU cores. To
achievelowlatencyandhighthroughput,theblockinter-
this end, prior NVMFS needs to eagerly use clflush or
face exposedby the underlying disk complicatesdepen-
clflushopt to flush data from CPU cache to the mem-
dencytrackingandenforcementinthefollowingways:
ory controller [4, 8, 25, 44, 45]. clflushopt allows asyn-
Block-oriented directory organization complicates
chronously flushing data compared to synchronous and
dependencies:Likemanyotherdisk-basedfilesystems,
serializedfeatureofclflush.Buttheorderingofclflushopt
soft updates treats directories as regular files organized
mustbeenforcedbymemoryfenceslikesfence.Eagerly
bydirectblocksandindirectblocks.Thisblock-oriented
flushingcachelinesandpersistingdatawouldcausehigh
d

</details>

---

### Figure 3 (Page 5) ![fig-03](figures/fig-03.png)

**Caption:** DirectoryanddentriesinSoupFS of the allocator breaks the boundary between various
Directoryoperationsarethecoreofmanyfilesystem data structures, making the memory management more
syscalls. In traditional file systems, a directory is orga- flexibleandsimplerwithoutsacrificingperformanceand
nized akin to regular files but with different registered correctness.
operations. Despite poor performance of lookups due to We also categorize the data structures into two kinds
linear scans, reusing the regular file structures as dentry accordingtothesizetheyuseforallocation(seeTable1).
arrays is simple to implement and conforms to the us- Asaresult,thecontent-obliviousallocatoronlyneedsto
ageofblockdevices.However,storingmultiplevariable- manage the memory in page size (4KB) and cache line
722 2017 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 6 -->

<details>
<summary>Surrounding context</summary>

<!-- PAGE 5 -->
Soft updates is considered difficult and complicated lengthdentriesinoneblockcausesfalsesharingthatal-
to implement and maintain [1, 13]. By rethinking soft lows cyclic dependencies, which must be resolved by
updates on NVM, we find that the byte-addressability roll-back/forward and thus significantly complicates the
of NVM can simplify the design of soft updates and dependencyenforcement.
delayedpersistencyofsoftupdatescanfurtherboostthe Withthebyte-addressabilityofNVM,were-organize
performanceoffilesystemsonNVM. directories using hash tables as shown in Figure 3. The
root of a directory points to an array of buckets, each
3. DesignandImplementation of whichpoints to a list ofdentries. A dentry is a fixed-
sizedstructureconsistingoffourpointerstothefilename,
Toembracehighperformanceandbyte-addressabilityof
the inode, the latest and the consistent next dentry. The
NVM,wedesignSoupFS,asoftupdatesimplementation
filenameisexternalizedtoreducefragmentation,andthe
that is simple and fast on NVM. SoupFS redesigns the
hashvalueandlengtharestoredaheadofthefilenamefor
directory organization using hash tables to simplify the
fastcomparison.Nextpointerspointtothenextdentryin
complicated dependencies caused by block-oriented di-
thehashtable.Twonextpointersarestoredsinceadentry
rectory organization. The roll-back/forward complexity
canbeintwohashtables(dualviewsofthedirectory)at
is eliminated by removing page cache, thanks to byte-
the same time. The usage of these two ne

</details>

---

### Figure 5 (Page 6) ![fig-05](figures/fig-05.png)

**Caption:** Dependenciesofcreatingafile
size(64B).Filenames,theonlyvariable-lengthstructure,
1 An inode is allocated and initialized with correct in-
aresplitintomultiplecachelineslinkedwithpointers if
formation. 2 Ablockofmemoryisallocatedandinitial-
asinglecachelineisnotsufficient(seeFigure4).
ized with the filename. 3 A dentry is allocated and the
Metadata of the allocator is stored in the bitmap in
pointerstotheinodeandfilenamearefilled. 4 Theden-
NVM,andin-DRAMper-CPUfree-listsareusedtoim-
tryisinsertedintothehashtableofthedirectory. 5 The
prove the performance of frequent allocations and deal-
inode of the parent directory is updated. There are sev-
locations.Theimplementationoftheallocatorisderived
eral pointers in the above operations. However, the only
fromssmalloc[21]andsimplifiedaccordingtotwofixed
persistencydependenciesweneedtoguaranteeare:
allocationsizes.
1. 1 2 3 are persisted before the insertion of the
hash len filename next filename cont’d next dentryispersisted(4).
0x3c 25 “A-long-lo” “ng-long-filename” 2. The parent directory inode information(5) is per-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
Table1:DatastructuresizesinSoupFS buckets hash len filename
2 0x7b 6 “file-a”
DataStructure Size AllocationSize 5 1 1
inode 64B 64B directory 2 3 inode
filename variable 64B inode 3
dentry 32B 64B 4 4
hashtable(buckets) 4KB 4KB
…
B-treenode 4KB 4KB
datablock 4KB 4KB directory
hash table
Figure5:Dependenciesofcreatingafile
size(64B).Filenames,theonlyvariable-lengthstructure,
1 An inode is allocated and initialized with correct in-
aresplitintomultiplecachelineslinkedwithpointers if
formation. 2 Ablockofmemoryisallocatedandinitial-
asinglecachelineisnotsufficient(seeFigure4).
ized with the filename. 3 A dentry is allocated and the
Metadata of the allocator is stored in the bitmap in
pointerstotheinodeandfilenamearefilled. 4 Theden-
NVM,andin-DRAMper-CPUfree-listsareusedtoim-
tryisinsertedintothehashtableofthedirectory. 5 The
prove the performance of frequent allocations and deal-
inode of the parent directory is updated. There are sev-
locations.Theimplementationoftheallocatorisderived
eral pointers in the above operations. However, the only
fromssmalloc[21]andsimplifiedaccordingtotwofixed
persistencydependenciesweneedtoguaranteeare:
allocationsizes.
1. 1 2 3 are persisted before the insertion of the
hash len filename next filename cont’d next dentryispersisted(4).
0x3c 25 “A-long-lo” “ng-long-filename” 2. The parent directory inode information(5) is per-
Figure4:LongfilenamesinSoupFS sistedafterthepersistenceofdentryinsertion(4).
3.3 UpdateDependencies buckets 

</details>

---

### Figure 4 (Page 6) ![fig-04](figures/fig-04.png)

**Caption:** LongfilenamesinSoupFS sistedafterthepersistenceofdentryinsertion(4).
3.3 UpdateDependencies buckets hash len filename
2 1 3 0x7b 6 “file-a” 5
It is seldom a single operation to finish a syscall in file directory 2 inode
systems. Different data structures are modified in the inode 3 4
file system, and the orders of these modifications are
4
dedicatedlyarrangedfor crashconsistency.Soft updates 1
…
summariestheseorderingrequirementsinthreerules:
directory
• C1: Neverpoint to a structure before it has beenini- hash table

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
Table1:DatastructuresizesinSoupFS buckets hash len filename
2 0x7b 6 “file-a”
DataStructure Size AllocationSize 5 1 1
inode 64B 64B directory 2 3 inode
filename variable 64B inode 3
dentry 32B 64B 4 4
hashtable(buckets) 4KB 4KB
…
B-treenode 4KB 4KB
datablock 4KB 4KB directory
hash table
Figure5:Dependenciesofcreatingafile
size(64B).Filenames,theonlyvariable-lengthstructure,
1 An inode is allocated and initialized with correct in-
aresplitintomultiplecachelineslinkedwithpointers if
formation. 2 Ablockofmemoryisallocatedandinitial-
asinglecachelineisnotsufficient(seeFigure4).
ized with the filename. 3 A dentry is allocated and the
Metadata of the allocator is stored in the bitmap in
pointerstotheinodeandfilenamearefilled. 4 Theden-
NVM,andin-DRAMper-CPUfree-listsareusedtoim-
tryisinsertedintothehashtableofthedirectory. 5 The
prove the performance of frequent allocations and deal-
inode of the parent directory is updated. There are sev-
locations.Theimplementationoftheallocatorisderived
eral pointers in the above operations. However, the only
fromssmalloc[21]andsimplifiedaccordingtotwofixed
persistencydependenciesweneedtoguaranteeare:
allocationsizes.
1. 1 2 3 are persisted before the insertion of the
hash len filename next filename cont’d next dentryispersisted(4).
0x3c 25 “A-long-lo” “ng-long-filename” 2. The parent directory inode information(5) is per-
Figure4:LongfilenamesinSoupFS sistedafterthepersistenceofdentryinsertion(4).
3.3 UpdateDependencies buckets 

</details>

---

### Figure 6 (Page 6) ![fig-06](figures/fig-06.png)

**Caption:** Dependenciesofremovingafile
tialized,e.g.,aninodemustbeinitializedbeforeadi-
Forafileremoval,theoperationsarerevertedasshown
rectoryentryreferencesit.
• C2:Neverre-usearesourcebeforenullifyingallpre- inFigure63. 1 Removethedentryfromthehashtable.
2 The parent directory inode is modified. 3 The file-
vious pointers to it, e.g., an inode’s pointer to a data
name can be freed. 4 The dentry can be freed. 5 The
blockmustbenullifiedbeforethatdiskblockmaybe
inodecanbefreedifitslinkcountiszero.Thistime,the
re-allocatedforanewinode.
• C3:Neverresettheoldpointertoa liveresourcebe- only ordering requirement is that 2 3 4 5 shall be
doneafterthedentryremoval(1)ispersisted.
forethenewpointerhasbeenset,e.g.,whenrenaming
The creation and removal of directories are largely
a file, do not remove the old name for an inode until
asdescribedabove.Onedifferenceisthatadditionalop-
afterthenewnamehasbeenwritten.
erations for hash table construction and destruction are
These three rules are the guidelines of soft updates
needed. The construction of a hash table includes allo-
dependency tracking and enforcement. SoupFS follows
cating a page as hash table buckets and erasing it to be
C2 and C3 and generalizes C1 which is over-restrictive
all zeros. The destruction is simply freeing the memory
inmostfilesystemoperations.Takingthefilecreationas
since a directorycanbe removedonlyif it is empty, i.e.
anexample,thenewdentrycanholdthereferencetothe
thereisnodentryinthehashtable.Additionally,weomit
new inode even before the initialization of the inode is
the “.” dentry since it points the current inode. For the
persisted,aslongasthedentryhasnotbeenpersistently
“..”dentry,wesimplystoreitintheinodetoavoidother
inserted into the hash table in NVM. That is, before
unnecessarydependencies.
the dentry becomes reachable from the root, pointers in
B-tree nodes are metadata structures to organize data
the dentry can temporarily violate C1 without causing
blocks which contain file data. When a file is enlarged,
anyconsistencyissue.Basedonsuchanobservation,we
thenewlywrittendataandmetadatastructuremodifica-
generalizeC1tobe“neverletthestructurebereachable
tionsneedtobepersistedbeforethenewfilesizeisper-
from the root until it has been initialized,” which can
sisted.ThesemetadatastructuremodificationsincludeB-
furthersimplifythedependenciesinSoupFS.
tree height increases, B-tree node allocations and mod-
We then review the update dependencies in different
filesystemoperationsinSoupFS.Forafilecreation,ase- 3Itisnotshowninthefigurethatifthedentrytoremoveistheheadof
riesofoperationsneedtobedoneasshowninFigure5. thelist,thepointerinthecorrespondingbucketismodified.
USENIX Association 2017 USENIX Annual Technical Conference 723

<!-- PAGE 7 -->
ifications, and data block allocations. Adding new data persisted.Otherwise,acrashmightleavethefilesystem
blocksandnewinnerB-treenodestotheB-treecannotbe inconsistentwhentherearemultiplenot-yet-persistedin-
doneatomicallywithoutcopy-on-write.Butevenifthisis sertionsandremovals.
notdoneatomically,itwillnotcauseanyproblemssince Tosharedentriesinbothviews,SoupFSstoresapair
allthechangesarenotvisibletousersbeforetheupdate of next pointers, latest next and consistent next, in a
of the file size. The B-tree root and height are stored in dentry. With these two next pointers, a traversal in the
theinodeandcanbepersistedatomically. latestviewisdonebyfollowingthelatestnextpointerifit
When a file is truncated, the reduced file size shall isnon-null.Otherwise,theconsistentnextpointerisused.
be firstly persisted before reduced file data space is re- This guarantees that the latest information is retrieved
claimed. For efficiency, the reclamations of these space by following the latest-next-first rule and the consistent
areusuallydelayedforlaterfilesizeincreasesunlessthe view is observed by following only the consistent next
freespaceinthefilesystemsisnearlyexhausted. pointers. Since the latest next is also stored in NVM, to
differentiatethereallatestnextandtheleftoverlatestnext
3.4 Pointer-basedDualViews ofacrash,SoupFSembedsanepochnumberinthelatest
next. The epoch number is increased after a crash and
One key property of soft updates is that it ensures that
latest next pointers with old epoch numbers are treated
metadata present in memory always reflects the latest
as null. This on-demand checking prevents after-crash
stateofthefilesystems(i.e.,thelatestview)andmetadata
stop-the-world checking in which all leftover latest next
persistedindisksisconsistent(i.e.,theconsistentview).
pointersarenullified.
Thedualviewstechniqueallowsdelayedpersistencyand
Directory hash table buckets are changed upon an
eliminatesfilesystemcheckingafteracrash.Softupdates
insertiontothedentrylistortheremovalofthelastden-
implementsdualviewsbasedonpagecache.However,as
try. To provide two views, we maintain a latest bucket
memorybecomesstorage,thepagecacheisremovedfor
for each of the buckets and if not null, it always points
performanceconcernsinmostNVMFS.
tothelatestfirstdentryinthedentrylist.Alatestbucket
Thus, to provide dual views in NVMFS, a naive ap-
anditscorrespondingrealbuckettogetheractsimilarlyto
proachistobringbackthe“cache”formetadatabymain-
thetwonextpointersindentries.Forconvenientmemory
taininganothercopyofthefilesystemmetadata.Thisap-
management,alllatestbucketsforahashtablearegath-
proach, however, doubles the memory usage and causes
eredtogetherinavolatilepageandallocatedondemand.
unnecessary memory copies when synchronizing meta-
buckets
databetweenthelatestviewandtheconsistentview.For directory
1 C B A
inode
example,thewholepersistedmetadatastructurehastobe 2
3
copiedtoitscachebeforethemodification.
4
To implement efficient dual views, we propose directory …
pointer-based dual views in which most structures are in V o F d S e 1 D points to latest next dentry
sharedbybothviewsanddifferentviewsareobservedby 2 points to consistent next dentry
following different pointers. We will then describe how 3 points to latest buckets
4
points to consistent buckets
different metadata structures (shown in Table 1) are de- …
mutually reachable
latest buckets
signedtoprovidepointer-baseddualviewsinSoupFS.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
Table1:DatastructuresizesinSoupFS buckets hash len filename
2 0x7b 6 “file-a”
DataStructure Size AllocationSize 5 1 1
inode 64B 64B directory 2 3 inode
filename variable 64B inode 3
dentry 32B 64B 4 4
hashtable(buckets) 4KB 4KB
…
B-treenode 4KB 4KB
datablock 4KB 4KB directory
hash table
Figure5:Dependenciesofcreatingafile
size(64B).Filenames,theonlyvariable-lengthstructure,
1 An inode is allocated and initialized with correct in-
aresplitintomultiplecachelineslinkedwithpointers if
formation. 2 Ablockofmemoryisallocatedandinitial-
asinglecachelineisnotsufficient(seeFigure4).
ized with the filename. 3 A dentry is allocated and the
Metadata of the allocator is stored in the bitmap in
pointerstotheinodeandfilenamearefilled. 4 Theden-
NVM,andin-DRAMper-CPUfree-listsareusedtoim-
tryisinsertedintothehashtableofthedirectory. 5 The
prove the performance of frequent allocations and deal-
inode of the parent directory is updated. There are sev-
locations.Theimplementationoftheallocatorisderived
eral pointers in the above operations. However, the only
fromssmalloc[21]andsimplifiedaccordingtotwofixed
persistencydependenciesweneedtoguaranteeare:
allocationsizes.
1. 1 2 3 are persisted before the insertion of the
hash len filename next filename cont’d next dentryispersisted(4).
0x3c 25 “A-long-lo” “ng-long-filename” 2. The parent directory inode information(5) is per-
Figure4:LongfilenamesinSoupFS sistedafterthepersistenceofdentryinsertion(4).
3.3 UpdateDependencies buckets 

</details>

---

### Figure 7 (Page 7) ![fig-07](figures/fig-07.png)

**Caption:** Dualviewsinadirectory
Inodes are already duplicated since VFS has its own
Anexample is shownin Figure 7, inwhichthe latest
data structure (VFS inode) to present an inode. So
viewcanbeobservedbyfollowingdashedarrowsandthe
SoupFS uses its owninodes to store the consistentview
consistentviewisorganizedbysolidarrows.Wecanalso
andthecorrespondingVFSinodeforthelatestmetadata.
knowfromFigure7thatdentryDisrecentlyinsertedand
Filenames are immutable in SoupFS. A filename al-
Bisremovedfromthedirectoryandboththeinsertionof
ways co-exists with its dentry and this binding relation DandremovalofBhavenotbeenpersistedyet4.
neverchangesbeforetheremovalofthedentry.Thusthe
B-tree nodes and data blocks: SoupFS focuses on
filenameofadentrycanbedirectlysharedbybothviews.
metadataanddoesnotprotectconsistencyofwrittendata,
Dentries are almost read-only. During insertion, a whichisthesameassoftupdates5.SoupFSdoesnotpro-
dentry is inserted to the head of the linked list in the
videtwoviewsforB-treenodesanddatablocks.Never-
correspondingbucket.Thisproceduremodifiesnoexist-
theless, there are still two views of file data in SoupFS.
ingdentries.Whenremovingadentry,itspredecessoris
modified to point to the next dentry. SoupFS should be 4Sincemodifications toDandCare directlywritteninNVM,these
aware of such a modification so that it can traverse the changesmighthavebeenpersisted.Butthesechangeswillbeignored
afteracrashsincetheyarenotobservableintheconsistentview.
listwithouttheremoveddentryinthelatestview.Atthe
5Even though soft updates can leverage page cache to provide two
sametime,theremoveddentryshouldbestillobservable
copiesofdata,itcannotguaranteeawritespanningtwoblockscanbe
intheconsistentviewifthewholeremovalhasnotbeen persistedatomically.
724 2017 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 8 -->

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
ifications, and data block allocations. Adding new data persisted.Otherwise,acrashmightleavethefilesystem
blocksandnewinnerB-treenodestotheB-treecannotbe inconsistentwhentherearemultiplenot-yet-persistedin-
doneatomicallywithoutcopy-on-write.Butevenifthisis sertionsandremovals.
notdoneatomically,itwillnotcauseanyproblemssince Tosharedentriesinbothviews,SoupFSstoresapair
allthechangesarenotvisibletousersbeforetheupdate of next pointers, latest next and consistent next, in a
of the file size. The B-tree root and height are stored in dentry. With these two next pointers, a traversal in the
theinodeandcanbepersistedatomically. latestviewisdonebyfollowingthelatestnextpointerifit
When a file is truncated, the reduced file size shall isnon-null.Otherwise,theconsistentnextpointerisused.
be firstly persisted before reduced file data space is re- This guarantees that the latest information is retrieved
claimed. For efficiency, the reclamations of these space by following the latest-next-first rule and the consistent
areusuallydelayedforlaterfilesizeincreasesunlessthe view is observed by following only the consistent next
freespaceinthefilesystemsisnearlyexhausted. pointers. Since the latest next is also stored in NVM, to
differentiatethereallatestnextandtheleftoverlatestnext
3.4 Pointer-basedDualViews ofacrash,SoupFSembedsanepochnumberinthelatest
next. The epoch number is increased after a crash and
One key property of soft updates is that it ensures that
latest next po

</details>

---

### Figure 8 (Page 8) ![fig-08](figures/fig-08.png)

**Caption:** Dependencytrackingstructures by SoupFS, i.e., the persistence of the creation should
be completed before the persistence of the removal. To

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
Table2:OperationstrackedbySoupFS type (op type) and related information such as pointers
to data structures involved during the operation. Table 2
OPType RecordedDataStructures
diradd addeddentry,sourcedirectory∗,overwritteninode∗ showstheoperationsSoupFStracksindetail,inwhichdi-
dirrem removeddentry,destinationdirectory∗ raddanddirremareusedtotrackin-directoryoperations,
sizechg theoldandnewfilesize sizechg is for regular file structure changes and attrchg
attrchg -
isforattribute-onlyupdatesofaninode.Anoperationis
One is the latest file data that are available by inspect- created and inserted to the operation list of the VFS in-
ing the B-tree root and the file size stored in VFS in- odeduringthesyscalls(see§3.6).Oncetheoperationlist
ode. The other is the persisted file data which can be is not empty, the VFS inode is added to the dirty inode
obtained by following the B-tree root and the file size list,waitingtobehandledbythepersisters.
inSoupFS’sinode.ThesetwoB-treerootsandfilesizes Trackingtheseoperationsissufficientfordependency
formtwoB-treesthatarebuiltonthesamesetofB-tree enforcement.SupposingaVFSdirectoryinodecontainsa
nodes and data blocks. However, neither data in two B- diradd,bycheckingaddeddentry,SoupFSknowsalmost
treesareguaranteedtobeconsistentafteracrash.Topro- everythingabouttheoperation,e.g.,thefilenameandthe
vide data consistency in SoupFS, techniques like copy- new inode. SoupFS can then persist these operations in
on-writecanbeadopted. th

</details>

---

### Figure 8 (Page 8) ![fig-08](figures/fig-08.png)

**Caption:** shows dependency tracking structures in
track this dependency, source directory and destination
SoupFS. In each VFS inode, an operation list (op list)
directoryarerespectivelyrecordedindiradd anddirrem
tracksallrecentoperationsonthisinodethatarenotyet
asshowninTable2.
persisted.Eachoftheoperationsconsistsofanoperation
Ifanexistingdentryisoverwritteninrename,itisdi-
∗Thesestructuresareonlyforrename. rectlymodifiedbyreplacingitsinodepointer.Toreclaim
USENIX Association 2017 USENIX Annual Technical Conference 725

<!-- PAGE 9 -->
the original inode in the overwritten dentry, SoupFS Both kinds of atomic writes only guarantee
recordsitindiraddastheoverwritteninode. that an update is not partially persisted. It is the
clflush/clflushopt+sfence that can guarantee the persis-
3.7 DependencyEnforcement tenceoftheupdate.
Dependencyenforcementisdonebydaemonscalledper-
3.9 FileSystemChecking
sisters.Persistersperiodicallywakeup,retrievealldirty
SoupFSisthesameassoftupdatesinfilesystemcheck-
inodes from the dirty inode list, and persist each oper-
ingandrecovery.Thankstotheconsistentview,SoupFS
ation in the operation list according to the ordering re-
can be instantly used after a crash without having to
quirements. The wake-up frequency can be specified at
wait for file system checking or recovery. But in order
mounttimeastheboundofpersistence.
tocollectthe memoryleakedbythecrash,aspecialized
Itissimpletopersistanoperation.Fordiradd,aper-
fsckneedstobeinvokedmanually.Thefscktraversesthe
sister first ensures the persistence of the allocations and
wholefilesystemfromtherootandreconstructstheallo-
newstructures.Then,itreflectstheoperationinthecon-
cationbitmapsinwhichallallocatedmemoryisuseful.
sistent view by updating the corresponding consistent
pointerwiththelatestpointer.
3.10 Endurance
Fordirrem,apersisterfirstmakesthetargetdatastruc-
Although write endurance is not the design goal of
ture persistentlyremovedfrom the consistentview, then
SoupFS, we expect better write endurance than other
reclaimsmemoryusedbytheremoveddatastructures.
NVMFS, since SoupFS eliminates journaling mecha-
Forsizechg,apersistercangetthenewlyallocatedB-
nisms which frequently need to write temporary backup
treenodesanddatablocksbyinspectingtheoldandthe
data in NVM.In SoupFS, almost allwrites toNVM are
new file size. Allocations are firstly persisted and then
tomodifythepersistentstateofthefilesystem.Theonly
data blocks and B-tree nodes are persisted in a correct
exceptionisupdatestothelatestnextpointerindentries.
order. The file size, the B-tree root and height in the
While storing latest next in DRAM can further benefit
consistent view are updated only after all modifications
the endurance, it involves additional data structures to
within the B-tree are persisted. If it is a truncation, the
tracktherelationbetweendentriesandlatestnextpoint-
truncatedB-treenodesanddatablockscanbereclaimed
ers, which is complex. Moreover, the negative effect of
afterthepersistenceofthenewfilesize,B-treerootand
updatinglatestnextpointersislimitedsinceintheimple-
height.Asanoptimization,thereclamationisdelayedfor
mentationtheupdateonlyhappensinremovaloperations
laterfilesizeincreases.
anditislikelytobekeptinthecachebeforetheoperation
For attrchg, attributes in the VFS inode are persis-
ispersistedbythepersisters.
tently written to the consistent inode. The atomicity of
theseoperationsisdiscussedin§3.8.
4. Evaluation
Finally, the persisted operation is removed from the
operation list and the VFS inode is removed from the 4.1 ExperimentalSetup
dirtyinodelistwhenitsoperationlistisempty.
To evaluate the performance of SoupFS, we run micro-
In the implementation, we deploy one persister for
benchmarks and macro-benchmarks with a dual-socket
each NUMA node to prevent expensive cross-NUMA
Intel XeonE5serverequippedwithNVDIMM.Each 8-
memoryaccesses.
coreprocessorrunsat2.3GHzwithfourDDR4channels.
Thereare48GBDRAMand64GBNVDIMMequipped
3.8 Atomicity
ontheserver,andweuseonepmemdevicewhose32GB
SoupFS assumes that the failure-atomic write unit of NVDIMMlocateononeNUMAnodeintheevaluation.
NVM is a cache line, which is no less than 64 bytes. We compare SoupFS against four Linux file sys-
Basedonthisassumption,therearetwokindsofatomic tems:EXT4,EXT4withDAX(EXT4-DAX),PMFSand
writesusedinSoupFS. NOVA. EXT4 can be directly used in Linux 4.9.6, but
Themostcommonlyusedoneisanatomicupdateofa PMFS and NOVA need simple modifications to run on
pointer,whichisdoneusingatomicoperationsprovided Linux4.9.6.
by CPU. The other write is persisting an inode. Since PMFS, NOVA, and SoupFS obtain a range of NVM
the inode size in SoupFS is 64 bytes which is the cache from kernel driver and manage NVM independently.
line size, SoupFS needs to prevent the cache line from EXT4-DAXbypassesthepagecacheusingtheDAXin-
being evicted before updates to the inode are finished. terfaceexposedbythepersistentmemorydriver.Weeval-
ThisisguaranteedbyusingIntelRTMtechnologywhich uate EXT4 only for reference since it cannot guarantee
will hold the cache line in cache until the transaction crash consistency in NVM. We provide no comparison
ends. Per-CPU cache-line-sized journals can be used as with the original soft updates as there is no available
fallbacksofRTMtoguaranteeprogress. softupdatesimplementationinLinuxandsimplyrunning
726 2017 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 10 -->
FreeBSDUFSwithsoftupdatesonNVMcannotguaran- 4.3 Macro-benchmarks
teeconsistencyduetothelackofblockwriteatomicity.
We evaluate the performance of SoupFS for real world

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
Table2:OperationstrackedbySoupFS type (op type) and related information such as pointers
to data structures involved during the operation. Table 2
OPType RecordedDataStructures
diradd addeddentry,sourcedirectory∗,overwritteninode∗ showstheoperationsSoupFStracksindetail,inwhichdi-
dirrem removeddentry,destinationdirectory∗ raddanddirremareusedtotrackin-directoryoperations,
sizechg theoldandnewfilesize sizechg is for regular file structure changes and attrchg
attrchg -
isforattribute-onlyupdatesofaninode.Anoperationis
One is the latest file data that are available by inspect- created and inserted to the operation list of the VFS in-
ing the B-tree root and the file size stored in VFS in- odeduringthesyscalls(see§3.6).Oncetheoperationlist
ode. The other is the persisted file data which can be is not empty, the VFS inode is added to the dirty inode
obtained by following the B-tree root and the file size list,waitingtobehandledbythepersisters.
inSoupFS’sinode.ThesetwoB-treerootsandfilesizes Trackingtheseoperationsissufficientfordependency
formtwoB-treesthatarebuiltonthesamesetofB-tree enforcement.SupposingaVFSdirectoryinodecontainsa
nodes and data blocks. However, neither data in two B- diradd,bycheckingaddeddentry,SoupFSknowsalmost
treesareguaranteedtobeconsistentafteracrash.Topro- everythingabouttheoperation,e.g.,thefilenameandthe
vide data consistency in SoupFS, techniques like copy- new inode. SoupFS can then persist these operations in
on-writecanbeadopted. th

</details>

---

### Figure 11 (Page 10) ![fig-11](figures/fig-11.png)

**Caption:** (a) to 11(d) SoupFS performs

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
FreeBSDUFSwithsoftupdatesonNVMcannotguaran- 4.3 Macro-benchmarks
teeconsistencyduetothelackofblockwriteatomicity.
We evaluate the performance of SoupFS for real world
Table3:Micro-benchmarkcharacteristics applicationsbyrunningasetofmacro-benchmarkwork-
Name Workload loads,includingFilebenchandPostmark.
filetest (I)create(104×100)(II)unlink(104×100) Filebench:Filebenchisafilesystembenchmarkthat
dirtest (I)mkdir(104×100)(II)rmdir(104×100)
simulatesalargevarietyofworkloadsbyspecifyingdif-
4.2 Micro-benchmarks ferentmodels.WeintegratetherecentfixestoFilebench
byDongetal.[7]tomakeourevaluationmoreaccurate.
We use two single-threaded micro-benchmarks to eval-
Table4showsthecharacteristicsofFilebenchworkloads.
uate the throughput and latency of SoupFS, as shown
We run these benchmarks from 1 to 20 threads multiple
in Table 3. The benchmarks run 100 iterations and in
timesandreporttheaveragetoshowthethroughputand
each iteration, the filetest creates 104 files in one direc-
scalability. The coefficient of variation is 1.8% in aver-
toryandthendeletesallofthem.Thedirtestissimilarto
age.
thefiletestbutitcreatesdirectoriesinsteadoffiles.
As shown in Figure 11(a) to 11(d) SoupFS performs
Figure 9(a) and 9(b) show the throughput and la-
bestingeneral.Theperformancedropaftereightthreads
tencyofcreate,unlink,mkdirandrmdirtestedusingthe
is caused by the NUMA architecture. When the num-
filetest and dirtest. Generally, SoupFS performs best in
ber of threads exceeds eight, eith

</details>

---

### Figure 9 (Page 10) ![fig-09](figures/fig-09.png)

**Caption:** (a) and 9(b) show the throughput and la-
bestingeneral.Theperformancedropaftereightthreads
tencyofcreate,unlink,mkdirandrmdirtestedusingthe
is caused by the NUMA architecture. When the num-
filetest and dirtest. Generally, SoupFS performs best in
ber of threads exceeds eight, either the threads contend
all these tests. It outperforms NOVA in throughput by
on eight cores of a NUMA node, or there are a lot of
43% to 405%, and reduces latency by 30% to 80%. We
cross-NUMA memory accesses. We thus evaluate with
attribute the performance improvement to the reduction
Filebench bound to one NUMA node and report the re-
of flushes in the system call path. NOVA also performs
sultinFigure12(a)to12(d),inwhichthethroughputstill
well in the tests since it leverages in-DRAM radix trees
cannotscalewell,buttheperformancedropdisappears.
tomanageitsdirectories.However,itstillneedslogsand
The throughput of fileserver is lower than those of
cache flush operations to guarantee crash consistency,
other Filebench workloads. This is because the default
whichcausesrelativelyworseperformancethanSoupFS.
average file size is 128KB, causing each operation to
Besidesjournalingandexcessiveflushoperations,PMFS
write more data and the data write speed dominates.
hashighlatencyandlowthroughputalsobecauseitscost
SoupFSperformsslightlybetterinthisworkloadsinceit
of directory lookup grows linearly with the increasing
providestwoviewsofthefilesizesothatitdoesnotneed
numberofdirectoryentries.Thisisnotableforcreateand
to persist the B-tree structures immediately. As a draw-
mkdir since one insertion to the directory needs to scan
back,thefiledataarenotguaranteedtobepersistedafter
all existing dentries to find an available slot. For unlink
thewritesyscall,whichisdifferentfromotherNVMFS.
andrmdir,thelatencyisverylowsinceourbenchmarks
Wealsoevaluatefileserverwith1Kfilesizetohighlight
deletethefiles/directoriesinthesameordertheyarecre-
the metadata operations (Figure 11(b)). The throughput
ated.Ifthedentryprecedingtheto-be-removeddentryis
of all file systems increases and SoupFS outperforms
not in use, PMFS will merge those two dentries during
NOVAbyupto89%andPMFSbyupto47%.
the removal. Thus in unlink and rmdir, PMFS needs to
Thewebproxyinvolvesrecreatingandreadingseveral
searchatmosttwodentriestofindthedentrytoremove,
filesinadirectorywithmanyfiles.PMFSperformsworst
yieldinglowlatenciesasshowninthefigure.EXT4and
duetoitsinefficientdirectoryaccess,whileotherfilesys-
EXT4-DAX leverage hashed B-trees to speed up direc-
tems,byusinghashtables(SoupFS),radixtrees(NOVA)
toryaccesses,thustheyachievebetterperformancethan
and hashed B-trees (EXT4 and EXT4-DAX), perform
PMFS.
muchbetter.SoupFSperformsslightlybetterwhenthere

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
FreeBSDUFSwithsoftupdatesonNVMcannotguaran- 4.3 Macro-benchmarks
teeconsistencyduetothelackofblockwriteatomicity.
We evaluate the performance of SoupFS for real world
Table3:Micro-benchmarkcharacteristics applicationsbyrunningasetofmacro-benchmarkwork-
Name Workload loads,includingFilebenchandPostmark.
filetest (I)create(104×100)(II)unlink(104×100) Filebench:Filebenchisafilesystembenchmarkthat
dirtest (I)mkdir(104×100)(II)rmdir(104×100)
simulatesalargevarietyofworkloadsbyspecifyingdif-
4.2 Micro-benchmarks ferentmodels.WeintegratetherecentfixestoFilebench
byDongetal.[7]tomakeourevaluationmoreaccurate.
We use two single-threaded micro-benchmarks to eval-
Table4showsthecharacteristicsofFilebenchworkloads.
uate the throughput and latency of SoupFS, as shown
We run these benchmarks from 1 to 20 threads multiple
in Table 3. The benchmarks run 100 iterations and in
timesandreporttheaveragetoshowthethroughputand
each iteration, the filetest creates 104 files in one direc-
scalability. The coefficient of variation is 1.8% in aver-
toryandthendeletesallofthem.Thedirtestissimilarto
age.
thefiletestbutitcreatesdirectoriesinsteadoffiles.
As shown in Figure 11(a) to 11(d) SoupFS performs
Figure 9(a) and 9(b) show the throughput and la-
bestingeneral.Theperformancedropaftereightthreads
tencyofcreate,unlink,mkdirandrmdirtestedusingthe
is caused by the NUMA architecture. When the num-
filetest and dirtest. Generally, SoupFS performs best in
ber of threads exceeds eight, eith

</details>

---

### Figure 9 (Page 10) ![fig-09](figures/fig-09.png)

**Caption:** (c) shows the latency distribution for create
arefewerthreadsbecauseofmetadataoperationslikefile
in the filetest. Latencies longer than 30us are not shown
removalsandcreations.
in the figure for clarity. The result proves the average
Thevarmailactsasamailserveronwhichusersread,
latenciesshowninFigure9(b).Mostofthelatenciesfor
remove, reply, and write mails. In this workload, fsync
SoupFS locate at around 3us and latencies for NOVA at
operations eliminate the benefit of page cache in EXT4
around4us.Duetotheinefficientdirectoryorganization,
and the performance of PMFS is limited by its slow
latenciesforPMFSevenlydistributeandsteadilyriseas
directory design. SoupFS outperforms NOVA by up to
thenumberoffilesinadirectoryincreases.
75%duetofastmetadataoperations.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
FreeBSDUFSwithsoftupdatesonNVMcannotguaran- 4.3 Macro-benchmarks
teeconsistencyduetothelackofblockwriteatomicity.
We evaluate the performance of SoupFS for real world
Table3:Micro-benchmarkcharacteristics applicationsbyrunningasetofmacro-benchmarkwork-
Name Workload loads,includingFilebenchandPostmark.
filetest (I)create(104×100)(II)unlink(104×100) Filebench:Filebenchisafilesystembenchmarkthat
dirtest (I)mkdir(104×100)(II)rmdir(104×100)
simulatesalargevarietyofworkloadsbyspecifyingdif-
4.2 Micro-benchmarks ferentmodels.WeintegratetherecentfixestoFilebench
byDongetal.[7]tomakeourevaluationmoreaccurate.
We use two single-threaded micro-benchmarks to eval-
Table4showsthecharacteristicsofFilebenchworkloads.
uate the throughput and latency of SoupFS, as shown
We run these benchmarks from 1 to 20 threads multiple
in Table 3. The benchmarks run 100 iterations and in
timesandreporttheaveragetoshowthethroughputand
each iteration, the filetest creates 104 files in one direc-
scalability. The coefficient of variation is 1.8% in aver-
toryandthendeletesallofthem.Thedirtestissimilarto
age.
thefiletestbutitcreatesdirectoriesinsteadoffiles.
As shown in Figure 11(a) to 11(d) SoupFS performs
Figure 9(a) and 9(b) show the throughput and la-
bestingeneral.Theperformancedropaftereightthreads
tencyofcreate,unlink,mkdirandrmdirtestedusingthe
is caused by the NUMA architecture. When the num-
filetest and dirtest. Generally, SoupFS performs best in
ber of threads exceeds eight, eith

</details>

---

### Figure 10 (Page 10) ![fig-10](figures/fig-10.png)

**Caption:** shows that SoupFS outper-
Webproxy 16KB 10000 16K 5:1
Varmail 16KB 5000 1M 1:1 formsotherfilesystemsbyabout50%.
USENIX Association 2017 USENIX Annual Technical Conference 727

<!-- PAGE 11 -->
700 600 500
400 300
200
100
0 create unlink m
kdir
rm
dir
)s/po 301(
tuphguorhT
20 ext4 ext4dax pmfs nova 15 soupfs
10
5
0 create unlink m
kdir
rm
dir
(a)Throughput
)po/su(
ycnetaL
1 57.5 57.7 ext4 e d x a t4 x 0.9 n p o m v f a s 0.8 soupfs 0.7
0.6 0.5 0.4
0.3
0.2 0.1
0
0 5 10 15 20 25 30
(b)Latency
noitubirtsiD 350 ext4 ext4dax 300 pmfs so n u o p v f a s 250
200 150
100
50
0
read write
Latency (us)
(c)LatencyCDFforcreate

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
FreeBSDUFSwithsoftupdatesonNVMcannotguaran- 4.3 Macro-benchmarks
teeconsistencyduetothelackofblockwriteatomicity.
We evaluate the performance of SoupFS for real world
Table3:Micro-benchmarkcharacteristics applicationsbyrunningasetofmacro-benchmarkwork-
Name Workload loads,includingFilebenchandPostmark.
filetest (I)create(104×100)(II)unlink(104×100) Filebench:Filebenchisafilesystembenchmarkthat
dirtest (I)mkdir(104×100)(II)rmdir(104×100)
simulatesalargevarietyofworkloadsbyspecifyingdif-
4.2 Micro-benchmarks ferentmodels.WeintegratetherecentfixestoFilebench
byDongetal.[7]tomakeourevaluationmoreaccurate.
We use two single-threaded micro-benchmarks to eval-
Table4showsthecharacteristicsofFilebenchworkloads.
uate the throughput and latency of SoupFS, as shown
We run these benchmarks from 1 to 20 threads multiple
in Table 3. The benchmarks run 100 iterations and in
timesandreporttheaveragetoshowthethroughputand
each iteration, the filetest creates 104 files in one direc-
scalability. The coefficient of variation is 1.8% in aver-
toryandthendeletesallofthem.Thedirtestissimilarto
age.
thefiletestbutitcreatesdirectoriesinsteadoffiles.
As shown in Figure 11(a) to 11(d) SoupFS performs
Figure 9(a) and 9(b) show the throughput and la-
bestingeneral.Theperformancedropaftereightthreads
tencyofcreate,unlink,mkdirandrmdirtestedusingthe
is caused by the NUMA architecture. When the num-
filetest and dirtest. Generally, SoupFS performs best in
ber of threads exceeds eight, eith

</details>

---

### Figure 9 (Page 11) ![fig-09](figures/fig-09.png)

**Caption:** Throughputandlatencyoffilesystemoperations
)s/BM(
tuphguorhT
ext4 ext4dax pmfs nova soupfs

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
700 600 500
400 300
200
100
0 create unlink m
kdir
rm
dir
)s/po 301(
tuphguorhT
20 ext4 ext4dax pmfs nova 15 soupfs
10
5
0 create unlink m
kdir
rm
dir
(a)Throughput
)po/su(
ycnetaL
1 57.5 57.7 ext4 e d x a t4 x 0.9 n p o m v f a s 0.8 soupfs 0.7
0.6 0.5 0.4
0.3
0.2 0.1
0
0 5 10 15 20 25 30
(b)Latency
noitubirtsiD 350 ext4 ext4dax 300 pmfs so n u o p v f a s 250
200 150
100
50
0
read write
Latency (us)
(c)LatencyCDFforcreate
Figure9:Throughputandlatencyoffilesystemoperations
)s/BM(
tuphguorhT
ext4 ext4dax pmfs nova soupfs
Figure10:Postmark
450
400 350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
1200
ext4
ext4dax pmfs 1000 nova
soupfs 800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figure11:ThroughputofFilebench(EXT4doesnotguaranteecorrectness)
350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
900
800
700
600
500
400
300
200
100
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figu

</details>

---

### Figure 10 (Page 11) ![fig-10](figures/fig-10.png)

**Caption:** Postmark
450
400 350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
1200
ext4
ext4dax pmfs 1000 nova
soupfs 800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
700 600 500
400 300
200
100
0 create unlink m
kdir
rm
dir
)s/po 301(
tuphguorhT
20 ext4 ext4dax pmfs nova 15 soupfs
10
5
0 create unlink m
kdir
rm
dir
(a)Throughput
)po/su(
ycnetaL
1 57.5 57.7 ext4 e d x a t4 x 0.9 n p o m v f a s 0.8 soupfs 0.7
0.6 0.5 0.4
0.3
0.2 0.1
0
0 5 10 15 20 25 30
(b)Latency
noitubirtsiD 350 ext4 ext4dax 300 pmfs so n u o p v f a s 250
200 150
100
50
0
read write
Latency (us)
(c)LatencyCDFforcreate
Figure9:Throughputandlatencyoffilesystemoperations
)s/BM(
tuphguorhT
ext4 ext4dax pmfs nova soupfs
Figure10:Postmark
450
400 350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
1200
ext4
ext4dax pmfs 1000 nova
soupfs 800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figure11:ThroughputofFilebench(EXT4doesnotguaranteecorrectness)
350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
900
800
700
600
500
400
300
200
100
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figu

</details>

---

### Figure 11 (Page 11) ![fig-11](figures/fig-11.png)

**Caption:** ThroughputofFilebench(EXT4doesnotguaranteecorrectness)
350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
900
800
700
600
500
400
300
200
100
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
700 600 500
400 300
200
100
0 create unlink m
kdir
rm
dir
)s/po 301(
tuphguorhT
20 ext4 ext4dax pmfs nova 15 soupfs
10
5
0 create unlink m
kdir
rm
dir
(a)Throughput
)po/su(
ycnetaL
1 57.5 57.7 ext4 e d x a t4 x 0.9 n p o m v f a s 0.8 soupfs 0.7
0.6 0.5 0.4
0.3
0.2 0.1
0
0 5 10 15 20 25 30
(b)Latency
noitubirtsiD 350 ext4 ext4dax 300 pmfs so n u o p v f a s 250
200 150
100
50
0
read write
Latency (us)
(c)LatencyCDFforcreate
Figure9:Throughputandlatencyoffilesystemoperations
)s/BM(
tuphguorhT
ext4 ext4dax pmfs nova soupfs
Figure10:Postmark
450
400 350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
1200
ext4
ext4dax pmfs 1000 nova
soupfs 800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figure11:ThroughputofFilebench(EXT4doesnotguaranteecorrectness)
350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
900
800
700
600
500
400
300
200
100
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figu

</details>

---

### Figure 12 (Page 11) ![fig-12](figures/fig-12.png)

**Caption:** ThroughputofFilebenchwithNUMAbinding(EXT4doesnotguaranteecorrectness)
70 4.4 SensitivitytoNVMCharacteristics 6 6 6 8 64
62 Different NVM technologies have different write laten- 60 58
56 cies.TheNVDIMMweusehasthesameperformanceas 14 12
DRAM;however,NVMbuiltbyPCMand3DXPointis 1 8 0
6 expected to have higher latency especially higher write 2 4
0
latencythanDRAM.Weroughlyevaluatethesensitivity 0 200 400 600 800
Delay (ns)
toNVMwritelatencyofdifferentfilesystemsbyinsert-
ingdelaysaftereachclflushinstruction.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
700 600 500
400 300
200
100
0 create unlink m
kdir
rm
dir
)s/po 301(
tuphguorhT
20 ext4 ext4dax pmfs nova 15 soupfs
10
5
0 create unlink m
kdir
rm
dir
(a)Throughput
)po/su(
ycnetaL
1 57.5 57.7 ext4 e d x a t4 x 0.9 n p o m v f a s 0.8 soupfs 0.7
0.6 0.5 0.4
0.3
0.2 0.1
0
0 5 10 15 20 25 30
(b)Latency
noitubirtsiD 350 ext4 ext4dax 300 pmfs so n u o p v f a s 250
200 150
100
50
0
read write
Latency (us)
(c)LatencyCDFforcreate
Figure9:Throughputandlatencyoffilesystemoperations
)s/BM(
tuphguorhT
ext4 ext4dax pmfs nova soupfs
Figure10:Postmark
450
400 350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
1200
ext4
ext4dax pmfs 1000 nova
soupfs 800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figure11:ThroughputofFilebench(EXT4doesnotguaranteecorrectness)
350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
900
800
700
600
500
400
300
200
100
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figu

</details>

---

### Figure 13 (Page 11) ![fig-13](figures/fig-13.png)

**Caption:** showsthelatencyofcreateandunlinkinthe
filetest micro-benchmark with different delays inserted
afterclflush.Inbothcases,thelatencyofSoupFSremains
unchangedwithincreasingdelaysduetotheelimination
ofcacheflushesinthecriticalpath.ThelatencyofPMFS
andNOVAincreasesbecausetheyneedcacheflushesfor
crash consistency during the syscall. Increasing the de-
layfrom0to800ns,the latencyofNOVAincreases8us
whichisnearly200%ofitsoriginalvalueforcreate(Fig-
ure13(a)).Theincreasedvaluematchesourestimationin
§2.2.AlthoughtheincreasedlatencyforPMFSissimilar,
thecreatelatencyofPMFSisstilldominatedbytheslow
directorylookupperformance,sotherelativeinfluenceis
not significant. For unlink in Figure 13(b), both NOVA
andPMFSareaffectedbytheclflushdelays,withlatency
increasedfrom6usto18us.
)su(
ycnetaL
pmfs 20 nova 18 soupfs 16
14 12
10 8
6 4
2 0
0 200 400 600 800
(a)create
)su(
ycnetaL
pmfs nova soupfs
Delay (ns)
(b)unlink

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
700 600 500
400 300
200
100
0 create unlink m
kdir
rm
dir
)s/po 301(
tuphguorhT
20 ext4 ext4dax pmfs nova 15 soupfs
10
5
0 create unlink m
kdir
rm
dir
(a)Throughput
)po/su(
ycnetaL
1 57.5 57.7 ext4 e d x a t4 x 0.9 n p o m v f a s 0.8 soupfs 0.7
0.6 0.5 0.4
0.3
0.2 0.1
0
0 5 10 15 20 25 30
(b)Latency
noitubirtsiD 350 ext4 ext4dax 300 pmfs so n u o p v f a s 250
200 150
100
50
0
read write
Latency (us)
(c)LatencyCDFforcreate
Figure9:Throughputandlatencyoffilesystemoperations
)s/BM(
tuphguorhT
ext4 ext4dax pmfs nova soupfs
Figure10:Postmark
450
400 350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
1200
ext4
ext4dax pmfs 1000 nova
soupfs 800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figure11:ThroughputofFilebench(EXT4doesnotguaranteecorrectness)
350
300
250
200
150
100
50
0
0 2 4 6 8 10 12 14 16 18 20
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(a)fileserver
)s/spo
301(
tuphguorhT
1200
1000
800
600
400
200
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(b)fileserver-1K
)s/spo
301(
tuphguorhT
900
800
700
600
500
400
300
200
100
0
0 2 4 6 8 10 12 14 16 18 20
# Threads
(c)webproxy
)s/spo
301(
tuphguorhT
# Threads
(d)varmail
Figu

</details>

---

### Table 1 (Page 5)

**Caption:** ).
arrays is simple to implement and conforms to the us- Asaresult,thecontent-obliviousallocatoronlyneedsto
ageofblockdevices.However,storingmultiplevariable- manage the memory in page size (4KB) and cache line
722 2017 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 6 -->

---

### Table 1 (Page 6)

**Caption:** DatastructuresizesinSoupFS buckets hash len filename
2 0x7b 6 “file-a”
DataStructure Size AllocationSize 5 1 1
inode 64B 64B directory 2 3 inode
filename variable 64B inode 3
dentry 32B 64B 4 4
hashtable(buckets) 4KB 4KB
…
B-treenode 4KB 4KB
datablock 4KB 4KB directory
hash table

---

### Table 1 (Page 7)

**Caption:** ) are de- …
mutually reachable
latest buckets
signedtoprovidepointer-baseddualviewsinSoupFS.

---

### Table 2 (Page 8)

**Caption:** OperationstrackedbySoupFS type (op type) and related information such as pointers
to data structures involved during the operation. Table 2
OPType RecordedDataStructures
diradd addeddentry,sourcedirectory∗,overwritteninode∗ showstheoperationsSoupFStracksindetail,inwhichdi-
dirrem removeddentry,destinationdirectory∗ raddanddirremareusedtotrackin-directoryoperations,
sizechg theoldandnewfilesize sizechg is for regular file structure changes and attrchg
attrchg -
isforattribute-onlyupdatesofaninode.Anoperationis
One is the latest file data that are available by inspect- created and inserted to the operation list of the VFS in-
ing the B-tree root and the file size stored in VFS in- odeduringthesyscalls(see§3.6).Oncetheoperationlist
ode. The other is the persisted file data which can be is not empty, the VFS inode is added to the dirty inode
obtained by following the B-tree root and the file size list,waitingtobehandledbythepersisters.
inSoupFS’sinode.ThesetwoB-treerootsandfilesizes Trackingtheseoperationsissufficientfordependency
formtwoB-treesthatarebuiltonthesamesetofB-tree enforcement.SupposingaVFSdirectoryinodecontainsa
nodes and data blocks. However, neither data in two B- diradd,bycheckingaddeddentry,SoupFSknowsalmost
treesareguaranteedtobeconsistentafteracrash.Topro- everythingabouttheoperation,e.g.,thefilenameandthe
vide data consistency in SoupFS, techniques like copy- new inode. SoupFS can then persist these operations in
on-writecanbeadopted. thecorrectorderthatenforcesupdatedependencies.
Allocator: The allocation information in NVM
bitmap presentsthe consistentview and in-DRAM free-
3.6 POSIXSyscalls
listsprovidethelatestview.
SoupFSclassifiesPOSIXsyscallsintothefollowingcat-
3.5 DependencyTracking egoriesandhandlesthemaccordingly.
Dependency tracking is one of the key parts of soft up- Attribute-only Modification: These syscalls, chmod
dates and is much simplified in SoupFS. Thanks to the andchownfor instance,onlychange the attributes ofan
byte-addressabilityofNVM,therearenomorecyclicde- inode.SoupFShandlesthesesyscallsbydirectlyupdating
pendencies in the system. We thus can use a DAG to the attributesinthe correspondingVFS inode andinsert
present dependencies among different parts of the file anattrchgintotheinode’soperationlist.
system,accordingtothepaperofsoftupdates[10].How- Directory Modification: Syscalls like create, mkdir,
ever, since SoupFS abandons the page cache and the unlink and rmdir modify the content of a parent direc-
blocklayer, the gapbetweenthe pagecacheandthe file tory. SoupFS handles these syscalls according to steps
system disappear. In other words, a persister can know describedin§3.3.Thenitinsertsadiradd oradirremto
whichoperationonwhichstructureneedstobepersisted. thedirectoryinode’soperationlist.Theaffecteddentryis
By endowing with file system semantics, dependency recordedasrelateddataintheoperation.
trackingandenforcementarefurthersimplified. File Data Modification: These syscalls might mod-
Dependency Tracking Structures: Although soft ify the B-tree structures of a regular file. Examples in-
updates tracks dependencies in byte-level granularity, it cludewriteandtruncate.Thedeallocationsofnodesare
isstillablock-orienteddependencytrackingthatusesad- delayed, and the allocations and attachments of B-tree
ditional structures to track the dependencies among dif- nodesanddatablocksaredirectlydoneintheB-tree.The
ferent blocks. Different from the original soft updates, new file size and new file root (if changed) are updated
SoupFSusesaninode-centricsemantic-awarewaytoor- onlyinthelatestview(VFSinode).Finally,asizechgis
ganizealldependencies. insertedintotheinode’soperationlist.
VFS inode VFS inode VFS inode Rename:Renameisspecialsinceitcaninvolvemore
dirty inode list than one directory. Same as soft updates, SoupFS treats
metadata metadata metadata rename as a combination of a creation in the destina-
list next list next list next tion directory and a removal in the source directory. As
op list op list op list a result, two operations, diradd and dirrem are inserted
list next into the operation lists of the destination directory in-
op type odeandthesourcedirectoryinoderespectively.Softup-
related
dates’s ordering requirement for rename is also adopted
information

---

### Table 2 (Page 8)

**Caption:** persisted.Eachoftheoperationsconsistsofanoperation
Ifanexistingdentryisoverwritteninrename,itisdi-
∗Thesestructuresareonlyforrename. rectlymodifiedbyreplacingitsinodepointer.Toreclaim
USENIX Association 2017 USENIX Annual Technical Conference 725

<!-- PAGE 9 -->
the original inode in the overwritten dentry, SoupFS Both kinds of atomic writes only guarantee
recordsitindiraddastheoverwritteninode. that an update is not partially persisted. It is the
clflush/clflushopt+sfence that can guarantee the persis-
3.7 DependencyEnforcement tenceoftheupdate.
Dependencyenforcementisdonebydaemonscalledper-
3.9 FileSystemChecking
sisters.Persistersperiodicallywakeup,retrievealldirty
SoupFSisthesameassoftupdatesinfilesystemcheck-
inodes from the dirty inode list, and persist each oper-
ingandrecovery.Thankstotheconsistentview,SoupFS
ation in the operation list according to the ordering re-
can be instantly used after a crash without having to
quirements. The wake-up frequency can be specified at
wait for file system checking or recovery. But in order
mounttimeastheboundofpersistence.
tocollectthe memoryleakedbythecrash,aspecialized
Itissimpletopersistanoperation.Fordiradd,aper-
fsckneedstobeinvokedmanually.Thefscktraversesthe
sister first ensures the persistence of the allocations and
wholefilesystemfromtherootandreconstructstheallo-
newstructures.Then,itreflectstheoperationinthecon-
cationbitmapsinwhichallallocatedmemoryisuseful.
sistent view by updating the corresponding consistent
pointerwiththelatestpointer.
3.10 Endurance
Fordirrem,apersisterfirstmakesthetargetdatastruc-
Although write endurance is not the design goal of
ture persistentlyremovedfrom the consistentview, then
SoupFS, we expect better write endurance than other
reclaimsmemoryusedbytheremoveddatastructures.
NVMFS, since SoupFS eliminates journaling mecha-
Forsizechg,apersistercangetthenewlyallocatedB-
nisms which frequently need to write temporary backup
treenodesanddatablocksbyinspectingtheoldandthe
data in NVM.In SoupFS, almost allwrites toNVM are
new file size. Allocations are firstly persisted and then
tomodifythepersistentstateofthefilesystem.Theonly
data blocks and B-tree nodes are persisted in a correct
exceptionisupdatestothelatestnextpointerindentries.
order. The file size, the B-tree root and height in the
While storing latest next in DRAM can further benefit
consistent view are updated only after all modifications
the endurance, it involves additional data structures to
within the B-tree are persisted. If it is a truncation, the
tracktherelationbetweendentriesandlatestnextpoint-
truncatedB-treenodesanddatablockscanbereclaimed
ers, which is complex. Moreover, the negative effect of
afterthepersistenceofthenewfilesize,B-treerootand
updatinglatestnextpointersislimitedsinceintheimple-
height.Asanoptimization,thereclamationisdelayedfor
mentationtheupdateonlyhappensinremovaloperations
laterfilesizeincreases.
anditislikelytobekeptinthecachebeforetheoperation
For attrchg, attributes in the VFS inode are persis-
ispersistedbythepersisters.
tently written to the consistent inode. The atomicity of
theseoperationsisdiscussedin§3.8.
4. Evaluation
Finally, the persisted operation is removed from the
operation list and the VFS inode is removed from the 4.1 ExperimentalSetup
dirtyinodelistwhenitsoperationlistisempty.
To evaluate the performance of SoupFS, we run micro-
In the implementation, we deploy one persister for
benchmarks and macro-benchmarks with a dual-socket
each NUMA node to prevent expensive cross-NUMA
Intel XeonE5serverequippedwithNVDIMM.Each 8-
memoryaccesses.
coreprocessorrunsat2.3GHzwithfourDDR4channels.
Thereare48GBDRAMand64GBNVDIMMequipped
3.8 Atomicity
ontheserver,andweuseonepmemdevicewhose32GB
SoupFS assumes that the failure-atomic write unit of NVDIMMlocateononeNUMAnodeintheevaluation.
NVM is a cache line, which is no less than 64 bytes. We compare SoupFS against four Linux file sys-
Basedonthisassumption,therearetwokindsofatomic tems:EXT4,EXT4withDAX(EXT4-DAX),PMFSand
writesusedinSoupFS. NOVA. EXT4 can be directly used in Linux 4.9.6, but
Themostcommonlyusedoneisanatomicupdateofa PMFS and NOVA need simple modifications to run on
pointer,whichisdoneusingatomicoperationsprovided Linux4.9.6.
by CPU. The other write is persisting an inode. Since PMFS, NOVA, and SoupFS obtain a range of NVM
the inode size in SoupFS is 64 bytes which is the cache from kernel driver and manage NVM independently.
line size, SoupFS needs to prevent the cache line from EXT4-DAXbypassesthepagecacheusingtheDAXin-
being evicted before updates to the inode are finished. terfaceexposedbythepersistentmemorydriver.Weeval-
ThisisguaranteedbyusingIntelRTMtechnologywhich uate EXT4 only for reference since it cannot guarantee
will hold the cache line in cache until the transaction crash consistency in NVM. We provide no comparison
ends. Per-CPU cache-line-sized journals can be used as with the original soft updates as there is no available
fallbacksofRTMtoguaranteeprogress. softupdatesimplementationinLinuxandsimplyrunning
726 2017 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 10 -->
FreeBSDUFSwithsoftupdatesonNVMcannotguaran- 4.3 Macro-benchmarks
teeconsistencyduetothelackofblockwriteatomicity.
We evaluate the performance of SoupFS for real world

---

### Table 3 (Page 10)

**Caption:** Micro-benchmarkcharacteristics applicationsbyrunningasetofmacro-benchmarkwork-
Name Workload loads,includingFilebenchandPostmark.
filetest (I)create(104×100)(II)unlink(104×100) Filebench:Filebenchisafilesystembenchmarkthat
dirtest (I)mkdir(104×100)(II)rmdir(104×100)
simulatesalargevarietyofworkloadsbyspecifyingdif-
4.2 Micro-benchmarks ferentmodels.WeintegratetherecentfixestoFilebench
byDongetal.[7]tomakeourevaluationmoreaccurate.
We use two single-threaded micro-benchmarks to eval-

---

### Table 4 (Page 10)

**Caption:** showsthecharacteristicsofFilebenchworkloads.
uate the throughput and latency of SoupFS, as shown
We run these benchmarks from 1 to 20 threads multiple
in Table 3. The benchmarks run 100 iterations and in
timesandreporttheaveragetoshowthethroughputand
each iteration, the filetest creates 104 files in one direc-
scalability. The coefficient of variation is 1.8% in aver-
toryandthendeletesallofthem.Thedirtestissimilarto
age.
thefiletestbutitcreatesdirectoriesinsteadoffiles.
As shown in Figure 11(a) to 11(d) SoupFS performs

---

### Table 4 (Page 10)

**Caption:** Filebenchworkloadcharacteristics
Postmark:Postmarkisabenchmarktosimulatemail
Workload Averagefilesize #offiles I/Osize r:wratio servers.Weenlargethenumberoftransactionsto106 in
Fileserver 128KB 10000 1M 1:2
thedefaultsingle-threadedPostmarkconfigurationtotest
Fileserver-1K 1KB 10000 1M 1:2
the performance. Figure 10 shows that SoupFS outper-
Webproxy 16KB 10000 16K 5:1
Varmail 16KB 5000 1M 1:1 formsotherfilesystemsbyabout50%.
USENIX Association 2017 USENIX Annual Technical Conference 727

<!-- PAGE 11 -->
700 600 500
400 300
200
100
0 create unlink m
kdir
rm
dir
)s/po 301(
tuphguorhT
20 ext4 ext4dax pmfs nova 15 soupfs
10
5
0 create unlink m
kdir
rm
dir
(a)Throughput
)po/su(
ycnetaL
1 57.5 57.7 ext4 e d x a t4 x 0.9 n p o m v f a s 0.8 soupfs 0.7
0.6 0.5 0.4
0.3
0.2 0.1
0
0 5 10 15 20 25 30
(b)Latency
noitubirtsiD 350 ext4 ext4dax 300 pmfs so n u o p v f a s 250
200 150
100
50
0
read write
Latency (us)
(c)LatencyCDFforcreate

---

