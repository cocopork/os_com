# Figures & Tables

### Figure 1 (Page 4) ![fig-01](figures/fig-01.png)

**Caption:** RecoverywithuFS,uFS-Sync,AnankeforLevelDB.Firstrow(Load):Afterthep-crashattime700ms,LevelDBon
uFSisnotabletocontinuewithoutmanualintervention. WithuFS-Sync,LevelDBcontinuesafterthep-crash,butperformance
suffersbecausedirtypagesarepersistedaftereveryoperation.Anankeachievesthebestofboth:transparentrecoveryandhigh
performance. Recovery time with uFS-Sync is 285ms; with Ananke 114ms. Second row (YCSB-A): Recovery with uFS-Sync
310ms;Ananke171ms. Thirdrow(YCSB-C):RecoverywithuFS-Sync108ms;Ananke102ms.
AnankeuFS uFS- Mem- Rio[10] Other- TxIPC[33] missestheopportunitiesandbenefitsofp-crashrecovery.
Sync brane[63] world[13]
RecoverStateGap Second, one might consider a client-side recovery mech-
LowPerf.Impact anism, where the client is in charge of the state gap (e.g.,
MemoryCorruption
byretrying). However,thisrequirestheapplicationtotrack
RobustRestart
PromptDetection the state gap, which is complex because the client must be

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
uuFFSS uuFFSS--SSyynncc AAnnaannkkee
115500KK 115500KK 115500KK
112200KK 112200KK 112200KK
LLooaadd 9900KK 9900KK 9900KK
6600KK 6600KK 6600KK
3300KK 3300KK 3300KK
00 225500 550000 775500 11000000 11225500 11550000 00 225500 550000 775500 11000000 11225500 11550000 00 225500 550000 775500 11000000 11225500 11550000
TTiimmee ((mmss)) TTiimmee ((mmss)) TTiimmee ((mmss))
115500KK 115500KK 115500KK
112200KK 112200KK 112200KK
YYCCSSBB--AA 9900KK 9900KK 9900KK
6600KK 6600KK 6600KK
3300KK 3300KK 3300KK
00 11000000 22000000 33000000 44000000 00 11000000 22000000 33000000 44000000 00 11000000 22000000 33000000 44000000
TTiimmee ((mmss)) TTiimmee ((mmss)) TTiimmee ((mmss))
115500KK 115500KK 115500KK
112200KK 112200KK 112200KK
YYCCSSBB--CC 9900KK 9900KK 9900KK
6600KK 6600KK 6600KK
3300KK 3300KK 3300KK
00 550000 11000000 11550000 22000000 00 550000 11000000 11550000 22000000 00 550000 11000000 11550000 22000000
TTiimmee ((mmss)) TTiimmee ((mmss)) TTiimmee ((mmss))
Figure1:RecoverywithuFS,uFS-Sync,AnankeforLevelDB.Firstrow(Load):Afterthep-crashattime700ms,LevelDBon
uFSisnotabletocontinuewithoutmanualintervention. WithuFS-Sync,LevelDBcontinuesafterthep-crash,butperformance
suffersbecausedirtypagesarepersistedaftereveryoperation.Anankeachievesthebestofboth:transparentrecoveryandhigh
performance. Recovery time with uFS-Sync is 285ms; with Ananke 114ms. Second row (YCSB-A): Recovery with uFS-Sync
310ms;Ananke171ms. Thirdrow(YCSB-C):RecoverywithuFS-Sync108ms;Ananke102ms.
Anankeu

</details>

---

### Figure 1 (Page 4) ![fig-01](figures/fig-01.png)

**Caption:** shows that ond column of Figure 1 shows the poor performance when
when LevelDB (with three different workloads) runs on a adopting such an approach in uFS (modified as uFS-Sync);
restartable/reconnectingversionofuFS,ap-crashofthefile- inthiscase, LevelDBisabletocontinuetransparentlyafter
servercausesLevelDBtoterminateandnotbeabletocon- the p-crash, but its throughput is unacceptably low on any
tinuewithoutmanualinterventiontorepairdata. Thefunda- workloadswithsignificantwrites(i.e.,LoadandYCSB-A).
mentalproblemisthatastategapexistsbetweenthefilesys- By contrast, Ananke is able to deliver the full potential
temstatethatLevelDBexpectsandwhatisprovidedbythe ofseparatingp-crashesfroms-crashesforapplications. The
microkernelfilesystemwhenitresumes. third column of Figure 1 shows that when LevelDB is run
on Ananke, it achieves the same common-case throughput
2.4 AlternativesforP-CrashRecovery asitdidontheoriginaluFSsystembeforethep-crash, and
There are several methods to workaround the challenges of continuesoperatingtransparentlyafterthep-crashoccurs.
state gap [12,58] for p-crash recovery, all with their costs.
One straightforward method to handle a p-crash is to trans- 2.5 ChallengesinPrincipledP-CrashRecovery
formitintoans-crash. Specifically,whenthefileservergoes Previous filesystems have made significant steps towards
down,eitherbringdowntheentiresystemortherelatedap- providing transparent filesystem recovery to applications,
plicationsusingthefilesystem. However, suchanapproach but none have yet delivered the full potential of p-crash
USENIX Association 23rd USENIX Conference on File and Storage Technologies 3
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT

<!-- PAGE 5 -->
recovery. We examine the limitations of some exist- 3.1 GoalsforP-CrashRecovery
ing restartable kernel filesystems (such as Membrane [63], Anankeisdesignedwiththefollowinggoals:
Rio [10], and Otherworld [13]) and previous microkernel Transparentp-crashrecovery. P-crashrecoveryshouldbe
filesystems(suchasTxIPC[33]). Table1summarizeshow lossless;applicationsshouldnotperceivethatAnankehasp-
wellthesesystems,includinguFSanduFS-Sync,addressthe crashed and restarted, should not lose updates, and should
followingchallengesforidealrecovery. notreceiveanyconfusingorincorrectresults.
C1Recoverstategap. Recoveringtheexactstategapisthe Fast common-path performance. Since faults are rela-
majorchallengeforfilesystemp-crashrecoveryandensures tively rare, any improvements of fault recovery should not
that applications can continue without knowing the filesys- degradecommon-pathperformance.
tem failed. All of the systems under comparison (except Realistic fault model. Although prior work often assumes
uFS)addressthisfundamentalchallenge. faults are fail-stop and do not lead to memory corrup-
C2 Low impact on common-path performance. Given tion[10,63],Anankehandlesawiderrangeofrealisticfaults
thatrecoveriesarerare,filesystemsmustincurlowmemory includingtransientfaultsthatmaycausememorycorruption
andperformanceoverheadinthecommon-case. WhileRio, (e.g.,duetohardwareorsoftwarefaults).
Otherworld, and TxIPC have sufficiently prioritized recov- Fast p-crash recovery. Since applications may be await-
ering the state gap while maintaining common-case perfor- ingresultsduringp-crashrecovery,thesystemshouldrestart
mance, Membrane has some similar performance problems quicklytominimizedisruption.
asuFS-Sync,sinceMembranemustflushallstatetodiskon Few filesystem codebase modifications. Filesystems are
any fsync or create [63]; we measure this overhead in our complex pieces of code containing many performance op-
evaluation. Anankerecoversthestategapwithlittleimpact timizations,sorecoveryshouldnotrequireonerouschanges
onperformancebyensuringthatupdatesarenotunnecessar- totheoriginalcodebase.
ilyforcedtodisk.
3.2 BaseArchitecture
C3Handlememorycorruption. Thecomparisonsystems
Ananke derives from a high-performance open-source
arenotrobusttofaultsthatcausememorycorruption,since
filesystem microkernel called uFS [36]. uFS is a fully-
they reuse either the entire kernel or process address space
functional, POSIX-compliant, multi-threaded user-space
(as in Membrane [63], Otherworld [13], and TxIPC [33]),
filesystemthatdirectlyinteractswithhigh-performancestor-
orfilesystemmetadata(asinRio[10]andOtherworld[13]).
age devices (via SPDK drivers [60]) and requires minimal
This reuse overlooks the risk that memory may have been
kernel involvement. uFS employs a thread-per-core archi-
corruptedbeforetheerrorwasdetected, potentiallycausing
tectureforscalability[27,47],whereeachthreadiscalleda
further errors during and after recovery. Ananke accesses
worker. Thecentralizedfilesystemserviceissharedamong
well-definedandprotectedmemoryregionsafteranerroris
applicationprocesses.
detected,limitingitstrustinmemory.
Applications connect to the filesystem server and is-
C4Robustrestart. Oncep-crashrecoverybegins,itshould sue filesystem calls (i.e., operations) through message ring
berobustandalwaysabletorestartthefilesystem. However, buffersinsharedmemory(i.e.,App-WorkerMsgRinginFig-
iftherestartedsystemreusessomeresourcesfromthefailed ure 2). uFS has the typical in-memory data structures of a
system, recovery may inadvertently depend on those failed modernfilesystem[4,42,62]: apagecache, directory-entry
resources. Membrane [63] and TxIPC [33] perform non- cache,inodetable,andvariousbitmaps. uFSusesjournaling
trivial cleanup through unwinding and then reuse the failed fors-crashrecovery(i.e.,s-log).
threadforrecoveryandtohandlefuturerequests.Incontrast,
Ananke advocates robust restart with a new process and a 3.3 DesignPrinciplesandOverview
cleanaddressspace. Ananke follows several high-level design principles to
achieve its goals; we label the related challenges that each
C5Prompterrordetection. Previoussystemsmaynotde-
principleaddresses.
tect errors promptly, potentially causing incorrect results to
No force flush (C1,C2). In order to ensure that common-
bereturnedtoapplicationsorcorruptdatatobepersistedto
case performance remains fast, Ananke avoids forcing
disk. Anankeenhanceserrordetectionbyselectivelycheck-
bufferedupdatestodisk. AnankeusesaP-CrashLog(p-log)
ing that important subsets of state – specifically, semantic
toaccuratelycapturesthesourceofstategap.
states – are not corrupted; these checks are lightweight and
Limitedtrustinmemory(C3). Anankelimitsthememory
alwaysenabledinthecommonpath.
regionsusedafterafailuretoonlythep-log. Toensurethe
3 AnankeDesign
p-logcanbetrusted,itisprotectedwithmechanismssuchas
WediscussthedesignofAnanke,beginningwithgoalsand checksumsandreplication.
designprinciples,andthendelveintoAnanke’smechanisms, Cleanrestart(C4).Toavoidusingthefailedfilesystempro-
focusingonthecoredatastructure(thep-crashlog,orp-log) cessresources,Anankelaunchesanewprocesswithaclean
andp-logreplayalgorithm(AIM). addressspacetoexecutetherecoverylogicandhandlenew
4 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 6 -->
App-Worker MsgRing FS Semantic States Trusted Memory Shared 3.4 P-CrashRecoveryMechanisms
between the FS Processes
We now describe the mechanisms Ananke uses to address
Main FS Process Fresh FS Process
theaforementionedchallengesofp-crashrecovery.
Stack
Trusted P-Crash Log and AIM (C1,C2,C3). Ananke’s
Heap FDs P-log Run AIM & Replay
core mechanisms for transparently recovering the state gap
betweenapplications’viewsofthefilesystemanditsactual
DMA-Mem Metadata Data rescue
durablestatearetheP-CrashLog(p-log)datastructureand
reconnect
App-Shared theAIMalgorithm. Amongmemorynotsharedwithclients,
control the p-log is the only trusted region after a failure. The p-
S-log Metadata Data DISK notify
transfer log resides in a dedicated memory region that is shared be-
Host OS Kernel tween the failed process (with write access) and the fresh

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
uuFFSS uuFFSS--SSyynncc AAnnaannkkee
115500KK 115500KK 115500KK
112200KK 112200KK 112200KK
LLooaadd 9900KK 9900KK 9900KK
6600KK 6600KK 6600KK
3300KK 3300KK 3300KK
00 225500 550000 775500 11000000 11225500 11550000 00 225500 550000 775500 11000000 11225500 11550000 00 225500 550000 775500 11000000 11225500 11550000
TTiimmee ((mmss)) TTiimmee ((mmss)) TTiimmee ((mmss))
115500KK 115500KK 115500KK
112200KK 112200KK 112200KK
YYCCSSBB--AA 9900KK 9900KK 9900KK
6600KK 6600KK 6600KK
3300KK 3300KK 3300KK
00 11000000 22000000 33000000 44000000 00 11000000 22000000 33000000 44000000 00 11000000 22000000 33000000 44000000
TTiimmee ((mmss)) TTiimmee ((mmss)) TTiimmee ((mmss))
115500KK 115500KK 115500KK
112200KK 112200KK 112200KK
YYCCSSBB--CC 9900KK 9900KK 9900KK
6600KK 6600KK 6600KK
3300KK 3300KK 3300KK
00 550000 11000000 11550000 22000000 00 550000 11000000 11550000 22000000 00 550000 11000000 11550000 22000000
TTiimmee ((mmss)) TTiimmee ((mmss)) TTiimmee ((mmss))
Figure1:RecoverywithuFS,uFS-Sync,AnankeforLevelDB.Firstrow(Load):Afterthep-crashattime700ms,LevelDBon
uFSisnotabletocontinuewithoutmanualintervention. WithuFS-Sync,LevelDBcontinuesafterthep-crash,butperformance
suffersbecausedirtypagesarepersistedaftereveryoperation.Anankeachievesthebestofboth:transparentrecoveryandhigh
performance. Recovery time with uFS-Sync is 285ms; with Ananke 114ms. Second row (YCSB-A): Recovery with uFS-Sync
310ms;Ananke171ms. Thirdrow(YCSB-C):RecoverywithuFS-Sync108ms;Ananke102ms.
Anankeu

</details>

---

### Figure 2 (Page 6) ![fig-02](figures/fig-02.png)

**Caption:** Illustration of P-Crash Recovery in Ananke. process (read-only access). To protect against corruption,
The difference between in-memory semantic states (red thep-logissafeguardedbychecksumsandreplication. The
boxes) and the on-disk states after completing a sequence
p-log records the source of the state gap – the system calls
of operations is the state gap. After an error is detected in
andargumentsthat,whenreplayedproperly,canreconstruct
mainprocess,recoveryisinitializedbythehostOS;theOS
alsonotifiesthefreshprocesstostartandconsumethep-log. thestategap. Detailsofthep-logareinSection3.5.
Recovering the state gap is challenging for two reasons.
requestsfromapplications. First,theupdatesproducedbysome(butnotall)ofthecom-
Fail fast (C5). To avoid returning incorrect results to ap- pletedoperationsmayhavebeenmadedurable,andinanon-
plications or persisting corruption to disk, Ananke detects sequentialorder. Second, otherimportantstate, suchasfile
errors and memory corruption as early as possible with as- descriptors,maybeaffectedbylateroperationssuchaswrite
sertionsandchecksumsoverimportantdatastructures. andclose,complicatingreplay.Naivelyreplayingoperations
Using these principles, Ananke operates as follows (as is problematic since operations that do not update state do
showninFigure2). notneedtobereplayed, andsubsequentoperationsmayal-
(1). Duringnormalexecution,theAnanke(main)filesys- terthepreconditionsofpreviousoperations.
temprocessservicesapplicationrequestsviashared-memory Toaddressthesecomplications,AnankeemploystheAct-
message ring-buffers, similar to uFS. Ananke differs from Ignore-Modify(AIM)algorithm. Theinputtothisalgorithm
uFS in that, upon completion of each request, Ananke is the precise set of system calls and their arguments exe-
records the operation into a trusted p-log (replicated and cutedbythefilesystem,asrecordedinthep-log. Theoutput
checksummed). After operations have been persisted (after isanewsetofsystemcallsthattheoriginalfilesystemcode
eitheranapplicationcallsfsyncorAnankeperformsanin- canexecutetoreconstructthein-memorystateperceivedby
ternalbackgroundsync)orwhenfiledescriptorsareclosed, theapplications. InAIM,Actindicatestheoperationshould
therelevantentriesinthep-logareupdatedtoindicatethey bedirectlyreplayed;Ignoreindicatesitcanbeignored;and,
willnotneedtobeexactlyreplayedduringrecovery.Ananke Modify means an update must occur that is a modification
ensuresthereissufficientspaceinthep-logbygarbagecol- of the original operation. AIM is used for both garbage
lectingout-datedentriesasneeded. collection (in the common path) and replay (during recov-
(2). When an error is triggered in the Ananke filesystem ery). AIM ensures that the p-log is complementary to the
process(e.g.,byasoftwareexceptionfromachecksumfail- s-log,andtogethertheyconstitutetheup-to-dateviewofthe
ure over important semantic state), the host OS kernel ob- filesystemperceivedbyapplications. AIMisdescribedfully
tains control and invokes a short procedure to rescue the inSection3.6.
data pages referenced by the p-log. After a fresh Ananke Kernel-coordinatedSpeculativeRestart(C4). Weintro-
filesystem process is created with clean state, the p-log and duce kernel-coordinated speculative restart to enable effi-
shared-memorymessagering-buffersaresharedwithit,and cient and robust recovery, following a clean restart of the
thefailedfilesystemprocessissimplydiscarded. Ananke filesystem process. This mechanism addresses two
(3). The fresh filesystem process completes recovery by issues. First,anyexitofafailedAnankefilesystemprocess
re-initializing the pinned memory regions with the storage ispromptlydetectedbythehostOS.Ifthefilesystemprocess
device, performing s-log recovery, transforming entries in exits for any reason (e.g., a hardware exception, a software
thep-logwiththeAIMalgorithmsooperationscanbecor- exception due to a checksum or assertion failure, or a seg-
rectly replayed, and re-attaching message ring-buffers with mentationfault)theOSisnotifiedandtakescontrol;theOS
applications. During replay, Ananke uses only the explic- then coordinates the transition between the failed and fresh
itlyrescuedmemoryandtheon-diskstateofthefilesystem. filesystemprocessesandorchestratestheexecutionofthere-
Finally,theoldp-logmemoryregionisreleased. covery logic across the two. The coordination ensures that
(4). Anankeisnowreadytoresumeservingoldandnew resources shared between the main filesystem process and
applications. applications(i.e.,IPCconnections)andthehostOS(i.e.,per-
USENIX Association 23rd USENIX Conference on File and Storage Technologies 5

<!-- PAGE 7 -->
Each p-log entry, as shown in Figure 3(a), contains an
3 ipc_idx = 0
1 2 IPC reply 4 operation (system call, arguments, and return value) and
syscall_no pid, targets[5], pages[], (a) a p-log-entry descriptor. The descriptor contains the pro-
args op_crc, timestamp,ipc_idx, cess identifier (pid), logical pointers to written data pages
ret targets_status, self_crc (pages[]), a checksum of the operation (op crc), a comple-
Op Descriptor
tiontimestamp,andachecksumforthedescriptor(self crc).
Log on completion
Importantly, the descriptor contains information for track-
open targets_status
35 targets: fd,ino[self, parent, dst_self, dst_parent] ingthisoperation’scontributiontothestategap: thetargets
arraywhichrecordstheinvolvedfiledescriptor(thefirstel-
open write ement) and inodes (the remaining four elements, in order),
35 35 (b) andthebitmaptargets statuswhereeachbitcorrespondsto
a particular target, indicating whether a target’s change in-
open write fsync
ducedbytheoperationispartofthestategap. Suchap-log
35 35 35
design,combinedwithAIM(§3.6),allowsAnanketoaccu-
open write fsync close rately track the state gap while meeting the stringent low-
35 35 35 35 overheadrequirementinthecommonpath.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
App-Worker MsgRing FS Semantic States Trusted Memory Shared 3.4 P-CrashRecoveryMechanisms
between the FS Processes
We now describe the mechanisms Ananke uses to address
Main FS Process Fresh FS Process
theaforementionedchallengesofp-crashrecovery.
Stack
Trusted P-Crash Log and AIM (C1,C2,C3). Ananke’s
Heap FDs P-log Run AIM & Replay
core mechanisms for transparently recovering the state gap
betweenapplications’viewsofthefilesystemanditsactual
DMA-Mem Metadata Data rescue
durablestatearetheP-CrashLog(p-log)datastructureand
reconnect
App-Shared theAIMalgorithm. Amongmemorynotsharedwithclients,
control the p-log is the only trusted region after a failure. The p-
S-log Metadata Data DISK notify
transfer log resides in a dedicated memory region that is shared be-
Host OS Kernel tween the failed process (with write access) and the fresh
Figure 2: Illustration of P-Crash Recovery in Ananke. process (read-only access). To protect against corruption,
The difference between in-memory semantic states (red thep-logissafeguardedbychecksumsandreplication. The
boxes) and the on-disk states after completing a sequence
p-log records the source of the state gap – the system calls
of operations is the state gap. After an error is detected in
andargumentsthat,whenreplayedproperly,canreconstruct
mainprocess,recoveryisinitializedbythehostOS;theOS
alsonotifiesthefreshprocesstostartandconsumethep-log. thestategap. Detailsofthep-logareinSection3.5.
Recovering the state gap is challeng

</details>

---

### Figure 3 (Page 7) ![fig-03](figures/fig-03.png)

**Caption:** P-log Design. (a) A P-log entry. (b) P-log
A p-log entry’s operation is logged upon its completion
entries while serving a sequence of open, write, fsync, and
with the descriptor filled, as shown in the example in Fig-
close. Bluearrows: theinitialloggingofanoperation;cir-
cled numbers: the order of writes for atomicity. Green ar- ure 3(b). The first operation, open, involves two targets: a
rows: clearingthetargets statusfielduponfsyncandclose. file descriptor (=3) and a file inode (ino=5), as recorded in
targets; theopenaddsanewfiledescriptortothestategap,
missionsanddriverconnections),areproperlyestablishedby
sothefirstbitintargets statusisset. Thesecondoperation,
thefreshfilesystemprocess.
write, changes the offset of the file descriptor (=3) and the
Second, passing control from the failed process to the
contentsofthefileinode(ino=5),sothefirsttwobitsintar-
freshprocessisfastandefficient. Anankehidesthelatency
gets status are set. The remaining elements in the targets
ofstartingafreshfilesystemprocessbycreatingandinitial-
correspond to the parent, destination, and destination’s par-
izingthisprocessspeculatively,beforeitisneeded. Specifi-
entinodes(e.g.,forcreat,rename). Thebitswillbecleared
cally,whenanAnankefilesystemprocessstarts,asecondary
when subsequent operations cause the client’s view of that
passiveprocessisalsocreated,whichthenblocksonnotifi-
targettomatchitspersistentstate–eitherthefiledescriptor
cationfromtheOSthatthefirsthasfailed. Importantly,the
is closed or the inode is made durable (e.g., after an fsync
passive process performs costly initialization of device ac-
or a background flush). In the example, after the inode is
cess(i.e.,severalseconds)inparallelwiththemainprocess.
syncedtodisk,Anankefindsallthep-logentriesreferringto
Lightweight detection of corruption (C5). To prevent
thisinodenumberandclearstheircorrespondingbitsintar-
incorrectresultsfrombeingreturnedtoapplicationsorper-
gets status (the 3rd row); after the close, the fd bit of write
sistedtodisk, Anankefailsfastwhenmemoryiscorrupted.
andopenarecleared(the4throw).
Anankeintegratesalightweightmechanismtoenhancefault
Thus, uponap-crash, agivenoperationinthep-logmay
detection by adding checksums to all in-memory semantic
have some bits cleared while others remain set, indicating
structures,suchasfiledescriptorsontheheapandmetadata
that some targets are still part of the state gap while others
anddatainDMA-ablememory(i.e.,redboxesinFigure2).
arenot. Forexample,ifap-crashoccursrightafterthefsync
The checksums are verified on each read or write access
inFigure3(b),onlythefirstbitisstillsetinthep-logentry
and updated on each write. As shown in the evaluation,
ofwrite,indicatingthatthefd(=3)’soffsetispartofthestate
this protection is lightweight, adding only a 0.2% memory
gap,whilethewritetotheinode(ino=5)isnot. AIMlever-
overheadand2.85%performanceoverhead. Notethatthese
ages this information to decide how to reconstruct the state
checksums are not used to determine which data structures
gapduringrecovery.
can be trusted during recovery – no memory other than the
Note that the p-log does not contain a copy of any file
replicatedp-logisusedduringrecovery; thechecksumsare
datatobewritten,butinsteadstoreslogicalpointerstothose
usedonlytodetectthatmemoryhasbeencorruptedandthus
pages in the page cache (i.e., offsets of the pages in the
afaulthasoccurred.
DMA-ableregion). Giventheend-to-endargument, webe-
3.5 P-CrashLog(p-log) lieve that applications should handle user data corruption,
whilethefilesystemprotectsitsowndata[57].
Thepurposeofthep-logistotrackclientoperationswhose
effects contribute to the state gap. The p-log is organized
as a circular buffer. Each core has its private p-log, written 3.6 AIM(Act-Ignore-Modify)Algorithm
only by one worker thread. To be more robust to memory WenowdiscussAIM,thecoremechanismthatleveragesthe
corruption,thep-logisreplicated andpointer-less. p-logtotrackandreconstructthestategap.
6 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 8 -->
inode (leaf file) Consequence
# SystemCallSequencefollowedbyaP-Crash
AIMoutcome
pread
truncate open(f)read(f) BadFd
stat pwrite 1 open(f)lseek(f) AM
open(f)write(f)close(f) DLoss
2 open(f)write(f)close(f) AAA
write
open(f)write(f)sync(f) BadFd
mkdir rmdir creat open close 3 open(f)lseek(f)sync(f) AMI
open(f)write(f) sync(f)write(f) BadFd,DLoss
unlink rename read lseek 4 open(f)lseek(f) sync(f)write(f) AMIA
open(f)write(f)sync(f)close(f) ✓
path inode fd 5 open(f)write(f)sync(f)close(f) IIII
creat(f)write(f) BadFd,FLoss

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
Each p-log entry, as shown in Figure 3(a), contains an
3 ipc_idx = 0
1 2 IPC reply 4 operation (system call, arguments, and return value) and
syscall_no pid, targets[5], pages[], (a) a p-log-entry descriptor. The descriptor contains the pro-
args op_crc, timestamp,ipc_idx, cess identifier (pid), logical pointers to written data pages
ret targets_status, self_crc (pages[]), a checksum of the operation (op crc), a comple-
Op Descriptor
tiontimestamp,andachecksumforthedescriptor(self crc).
Log on completion
Importantly, the descriptor contains information for track-
open targets_status
35 targets: fd,ino[self, parent, dst_self, dst_parent] ingthisoperation’scontributiontothestategap: thetargets
arraywhichrecordstheinvolvedfiledescriptor(thefirstel-
open write ement) and inodes (the remaining four elements, in order),
35 35 (b) andthebitmaptargets statuswhereeachbitcorrespondsto
a particular target, indicating whether a target’s change in-
open write fsync
ducedbytheoperationispartofthestategap. Suchap-log
35 35 35
design,combinedwithAIM(§3.6),allowsAnanketoaccu-
open write fsync close rately track the state gap while meeting the stringent low-
35 35 35 35 overheadrequirementinthecommonpath.
Figure 3: P-log Design. (a) A P-log entry. (b) P-log
A p-log entry’s operation is logged upon its completion
entries while serving a sequence of open, write, fsync, and
with the descriptor filled, as shown in the example in Fig-
close. Bluearrows: theinitialloggingofanoperatio

</details>

---

### Figure 4 (Page 8) ![fig-04](figures/fig-04.png)

**Caption:** Intuition behind P-Log and AIM We enu- 6 creat(f)write(f) AA
merate POSIX APIs and categorize them according to how creat(f)write(f)close(f) FLoss
filesystemabstractionsareupdated. Representativeonesare 7 creat(f)write(f)close(f) AAA
shownforbrevity;mmap,chown,andchmodareexcluded. 8 c or pe ea nt( (D D/ /f f) )w lseri et ke( (D D/ /f f) )s sy yn nc c( (a al ll l)
)
B Ma MdF Id
Intuition. Applications change the runtime states of a 9 c cr re ea at t( (D D/ /f f) )w wr ri it te e( (D D/ /f f) )c cl lo os se e( (D D/ /f f) )s sy yn nc c( (a al ll l) ) II✓ II
filesystem through the lens of APIs and abstractions pro- open(f)write(f)close(f)rname(f,f1) NRevoke,DLoss
vided by the filesystems. We thus categorize the APIs ac- 10 open(f)write(f)close(f)rname(f,f1) #nlink=0 IIIA
open(D/f)write(D/f)close(D/f)rname(D/f,D/f1)sync(all) ✓
cordingtotheabstractionstheychangeinFigure4: filede- 11 open(D/f)write(D/f)close(D/f)rname(D/f,D/f1)sync(all) IIIII
scriptors (fd), file inodes (inode), and mappings from path- open(D/f) write(D/f) close(D/f) rname(D/f,D/f1)sync(D) DLoss
12 open(D/f1)write(D/f1)close(D/f1)rname(D/f,D/f1)sync(D) MAAII
namestoinodes(path↔inode). Essentially,changestothese
creat(D/f1) write(D/f1)sync(D/f1) BadFd,FLoss
abstractionscomposethestategap; amongthem, onlyfdis 13 CreatReuseDInode(D/f1)lseek(D/f1)sync(D/f1) MMI
creat(D/f1)write(D/f1)sync(D) BadFd,Garbage
ephemeralwhileotherchangesarepersistent.Ourp-logcap- 14 open(D/f1)write(D/f1)sync(D) MAI
turesallofthesechangeseffectively,aswediscussnext. creat(D/f1) write(D/f1)close(D/f1)sync(D/f1) FLoss
15 CreatReuseDInode(D/f1)write(D/f1)close(D/f1)sync(D/f1) MIAI
Operations in the green circle of Figure 4 can change
creat(D/f1)write(D/f1)close(D/f1)sync(D) Garbage
an fd, including its existence (e.g., open and close) and 16 open(D/f1)write(D/f1)close(D/f1)sync(D) MAAI
its values (e.g., offset for read and write). Operations in Figure5: ExampleSystem-CallSequencesandoutputof
AIM.Thefirstrowofeachgroupshowsthesystemcallse-
the orange circle can change an inode by changing its data
quence(rname: rename)andtheconsequenceofarestarted
(e.g.,writeandcreatwhichinitializeinodes). Operationsin
uFS that drops the state gap (DLoss: DataLoss; FLoss:
thepurplecircleaffectpath↔inode(e.g.,creatandrename). FileLoss; NRevoke: RenameRevoked; ✓: Successful)after
Other operations, such as pread and stat, do not introduce asinglep-crash.Thesecondrowshowsthesystemcallsper-
changes. The challenge of recovery is that operations can- formedbyAnankeduringreplay(greenoperationsaremod-
not be naively replayed, since subsequent operations could ified;grayoperationsareignored)andtheAIMoutcome.
removesome(orall)ofthechangesfromthestategapmade
Finally,toensurethedeterminedoperationtypecanbeex-
by earlier operations, or could alter preconditions, such as
ecuted successfully, we must use proper arguments regard-
theexistenceofanfdorapath↔inode.
less of whether the original form (i.e., Act) is employed.
Our p-log design tracks the state gap via the targets and
Specifically, we need to ensure that an fd resolves to the
targets status, which covers all three abstractions: fd is the
designatedinode; wemayneedtomodifythepathnamear-
first element, inode isthe secondelement, andpath↔inode
gument so that it resolves to the proper inode, even if the
changes are captured by the parent inodes in the later ele-
specificpath↔inodehasbeenchanged(andpersisted).
ments. Forexample,arenamemaximallyinvolvesasource
We believe our p-log and AIM mechanisms for p-crash
inode,andadestinationinode,andtwoparentinodeswhose
recoveryareapplicabletoPOSIX-compliantfilesystemsand
data contents are path↔inodes. As a result, whether or not
filesystemswhoseAPIarebasedonthesethreeabstractions.
anoperationcontributestothestategap(i.e.,theconditions
Thespecificnumberofbitsneededfortargets statuscanvary
to Ignore an operation) can be checked quickly with those
ineachfilesystemdependingonthenumberoftargetsthatan
bits,whichiscrucialforefficientgarbagecollectionofp-log
APIcanchange.
entriesinthecommonpath.
If an operation does contribute to the state gap, the dis- Algorithm. We now describe how Act/Ignore/Modify is
tinctionbetweenActandModifyaswellastheresultingop- determined.
erations of Modify is determined during recovery. Figure 4 Ignore: an operation can be safely ignored if and only if
helpsdescribetheintuitionforModifiedoperations: ifsome allassociatedfiledescriptorsareclosed,andallinode-related
of an operation’s effects are no longer part of the state gap, stateupdateshavebeenmadedurable. Thatis,allthebitsin
itdegradestooperationsthatcanexerttheremainingeffects, thetargets statusarecleared.
visually moving towards a less overlapped region in the di- Act: the operation is replayed in its original form if and
agram (e.g., creat to open, write to lseek). In this way, we onlyifthefollowingthreeconditionsaretrue: 1)Ifafilede-
leverageexistingAPIs(andtheirimplementation)torecon- scriptorwasupdated,eitherthefiledescriptorisstillopenor
structthestategap. itisclosedbutthecorrespondinginodehasnotbeensynced.
USENIX Association 23rd USENIX Conference on File and Storage Technologies 7

<!-- PAGE 9 -->
2) None of the referenced inodes have been synced. 3) For not replay the create operations; if the file descriptors have
any path-based operation, the dependent path↔inode that beenclosed,AIMwillignoretheoperations,alsoasdesired.
was changed by subsequent operations must not have been Insummary,trackingupdatesbasedonactualchangesatthe
persisted;thatis,thenumberofbitssetforinodesinthetar- file descriptor and inode level makes it straight-forward to
gets statusmatchestheinodetargets(intargets[1:]),andany followcomplexdependenciesacrossoperations.
dependentpath↔inodeisstillvalidondisk. P-logConcurrency. Theoriginalfilesystemdecideswhich
Modify: ifneitherActnorIgnoreapplies,thenamodified corehandlesanoperation; Anankelogsanoperationonthe
formoftheoperationmustbereplayed. core that completes it. Upon a sync that involves multiple
AIMfinalizesthepathnameargumentforapath-basedop- inodes, logged operations related to each inode must clear
erationduringrecovery,withtheassistanceofadditionaldata the status in the targets status. The completion of a sync
structures. AIM scans the p-log entries in order and main- is asynchronously propagated to cores via messages, after
tainsamapofpathtooperationsthatdependonthem.When whicheachcoreupdatesitsprivatep-log.1 Anankeborrows
a pathname is changed by subsequent operations (e.g., re- the idea of using an operation’s timestamp as the lineariz-
name),AIMcanthusfindthepreviousoperationsandupdate abilitypointtoformaglobalordersuchthateachprivateper-
thepathnameaccordingly. corelogavoidsextrainter-corecommunicationinthecritical
Examples. Figure 5 shows examples of p-log sequences path[4].
whereap-crashoccursafterthelastoperation;thefirstrow P-log Replay. After thep-log istransformed byAIM, the
foreachexampleshowstheoutcomeifstategapisnothan- fresh process replays the p-log actions to fully restore the
dled after recovery; the second row shows the transforma- filesystem. Thereplayactionsreuseasmuchoftheexisting
tions performed by AIM. Note that the sync operations can filesystemmachineryaspossible.
eitherbeexplicitcallsfromtheapplicationorinternalback- AnankeincludesseveralnewinternalAPIs.Intheinternal
groundflushesperformedbythefilesystem. API,create/mkdircanspecifyaninodenumber,becausethe
Example1showsthatifrecoverydoesnotreplaythisse- inode number is visable to applications, as specified in the
quence, thensubsequentaccessesbytheapplicationleadto POSIXstandard.Similarly,opencanspecifyafiledescriptor
BadFderrors;AIMreplaystheopenbutmodifiesthereadto number. CreatReuseDInodeisintroducedtoaccommodate
lseek since the read data was already returned to the appli- thesituationwhere,asshowninFigure4,theeffectofcreat
cation. Example 2 illustrates that operations whose effects initializinganinodeisnotneeded(asthesubsequentwrites
havenotbeenpersisted,mustbereplayed,ordatawouldbe havebeenpersisted),butthechangestopath↔inodeandfd
lost; example3showsthatifawritehasbeenpersisted,the needtoberedone.
writemustbechangedtoanlseektostillupdatethefileoff- P-log Garbage Collection. Garbage collection of p-log
setwhilenotoverwriting(potentiallychanged)existingdata. entries is important so that the p-log does not consume too
Example12showsthatasyncofthedirectory,includingthe muchmemory. Garbagecollectionofthep-logisbasedsim-
effectsofarename,requiresthenewpathnameforopendur- ply on AIM: when an operation is safe to Ignore, the log-
ingreplay.Themorecomplexexamples13and15showhow entrycanbegarbagecollected. Unlinkandrenamearepre-
CreatReuseDInodeisusedwhens-crashrecoverydoesnot serveduntilnofiledescriptorreliesontheinvolvedinodes.
sync the directory inode upon an fsync of a newly created
4 Implementation
file inode; for a filesystem that proactively syncs the direc-
toryinode(e.g.,ext4),AIMworksproperlysincethesyncof Anankeisbasedontheopen-sourcerepositoryofuFS[36],
thedirectoryisreflectedinthelogentry,allowingallopera- towhichweaddp-crashdetectionandrecoverymechanisms;
tionstobeIgnored. weaddapproximately4KLoC.
PhysicalDependencies. OnemightwonderhowAIMhan- BasicFlowofControl. InuFS,eachoperationcomesfrom
dlesphysicaldependenciesacrosslogicallyindependentop- an application via IPC in a shared per-client message ring.
erations[17,45]: thesedependenciesarehandledautomati- Thecommandstaysinthemessageringuntilcompleted, at
callybythep-log’smechanismfortrackingupdatestoinodes whichpointitismarked;aclientcanpollonthecompletion
incombinationwiththedurabilityprotocolofthefilesystem. bittoknowtheoperationisfinishedandobtainresults.
For instance, consider the dependencies due to a coupled Thep-logisrealizedasasetofper-corelogs.Forhighper-
imap, where logically independent inodes are stored in the formance,eachworkerthreadinAnankehasitsownprivate
same physical block. When creat(D0/f0) and creat(D1/f1) p-logandthusneednotworryaboutconcurrentupdates[4].
dependonthesameimap,andsynciscalledonD0,thefile Entriesareaddedtothep-logafteranoperationcompletes,
and directory inodes for both D0 and D1 are synced in one atwhichpointAnankeallocatesanentryandcopiesthemes-
transaction to maintain on-disk consistency (i.e., in s-log).
Whensync(D0)iscompleted,thep-logentriesforbothcre-
1uFShandlesdirectoryinodesonasinglecore(primary),andoperations
onagiveninodearehandledexclusivelybyonecoremostofthetimefor
ateoperationsareupdatedtoreflectthatallfourinodeshave
betterCPU-corelocalityandscalability,whichhelpsreducethecomplexity
beensynced. Withthesep-logentries,asdesired,AIMwill ofsuchprotocols.
8 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 10 -->
sage to the p-log. If the filesystem fails while an unlogged on the worker threads’ stacks (by sigaltstack). The no-
operation is executing, the message ring contains the infor- tificationtothefreshprocessisimplementedusingamutex
mationneededtore-executetheoperation. Systemcallsthat shared between the main and fresh processes with the ro-
donotchangein-memorystate(e.g.,stat)arenotlogged. bustness attribute set to PTHREAD MUTEX ROBUST [1]. This
Exactly-OnceSemantics. Toensurecorrectrecovery,each attributesynchronizestheterminationofthemutexholderto
request must update system state exactly once [55]. After thefreshprocess.
restart, Ananke will replay operations in the p-log and the Limitations and Assumptions. We assume the logging
remainingin-flightoperationsinthemessagering. codeiscorrectandthestackisintactduringarecovery. An-
Anankeupdatesthep-logbeforereplyingtoensurethatit otherassumptionisthatsavingdatapagestoaknownloca-
doesnotloseanoperation. IfAnankefirstmarkedthereply tion (currently in tmpfs) can be done successfully. We as-
completeandthenloggedtheoperation,itwouldrisklosing sume that data page corruption is handled by applications;
theoperationifap-crashoccurredimmediatelyaftersetting assuch,wedonotaddprotectionto,oruseredundancyfor,
thecompletionstatus.However,updatingthep-logfirstrisks datapages.
doubleexecution,ifthefilesystemcrashesimmediatelyafter Anankehasnotbeenspecificallydesignedtohandlemem-
loggingandbutbeforesettingthestatusbit. orycorruptionofthesharedmessagering(i.e.,App-Worker
To avoid double execution, Ananke follows a careful up- MsgRing in Figure 2). Our rationale is that the Message-
dateprotocol,asshowninFigure3(b). Instep1,thesystem Ringispartofthesharedstatebetweentheapplicationsand
call information is written to the p-log; in step 2, other in- the filesystem, regulated by their security contract. For ex-
formation about the entry is updated, including a reference ample, amisbehavingapplicationcanalsocorruptthemes-
to the message ring entry (i.e., ipc idx). A (low-cost) com- sage ring. A corruption protection mechanism ensuring se-
piler barrier is inserted between these two updates to avoid curitywouldbeinterestingforfuturework.
compiler reordering [25]; no memory fence is required be-
5 Evaluation
causeeachp-loghasasinglewriterandpossiblereadingof
Wedemonstrate:1)Anankedeliverstransparentrecoveryfor
the p-log during recovery is handled by a single recovery
applicationswithoutsacrificingcommon-caseperformance.
thread[43]. Instep3,Anankesetsthestatusbitinthemes-
2) Ananke recovers from a large number (30,000+) of con-
sagering,andfinally,instep4,Anankeclearsthep-logen-
trolled and random fault-injections emulating both fail-stop
try’sipc idx(andatomicallyupdatestheself crctomatch).
p-crashes and data corruption 3) Ananke incurs negligible
During recovery, when Ananke finds a p-log entry contain-
performance and memory overhead. 4) Ananke recovers in
ing a valid logical offset of ipc idx, it compares it with the
anacceptableamountoftime(≤400ms),basedonthenum-
correspondingmessage(pointedtobyipc idx)todetermine
berofloggedoperations.
iftheon-ringmessageneedstobediscarded.
P-LogReplication. Twocopiesofthep-logaremaintained 5.1 MethodologyandComparisonSystems
toenablerecoverygivenasinglep-logcorruption. Foreach We compare Ananke to the two baseline systems we intro-
update, Ananke writes first to the primary, and then to the ducedinSection2: uFSanduFS-Sync,bothofwhichincor-
secondary, with a compiler barrier between. When updat- porate the restarting mechanism designed for Ananke. uFS
ingthestatusofap-logentry,aCRCvalidationisfirstper- reliessolelyons-crashrecovery,whileuFS-Syncforcesup-
formed for the primary. If it fails, the replica CRC is vali- datestobedirectlyflushedtodisk,eliminatingthestategap.
dated and copied into the primary. During recovery, if the WealsoimplementMembrane-stylereplay[63],whichonly
primary is corrupted, the replica is used (if its CRC valida- logs the operations and requires a full sync for each fsync
tionsucceeds). Ifbotharecorrupted,recoveryaborts. andoperationslikecreate/mkdirtosimplifythestategap.
Checksum. Weaddchecksums(CRC)toeachcoremeta- To emulate faults that cause fail-stop p-crashes, we in-
datastructuretohelpdetectcorruption. Forinodes, theon- sert null pointer dereferences which cause a SIGSEGV. To
disk representation has reserved space for padding to the stress the exactly-once semantics ensured by the p-log, we
diskblocksize, soweembedaone-bytechecksumintothe also inject p-crashes during client operations. We assume
existing representation. For the datablock bitmaps, inode that faults are transient and that the same fault does not re-
bitmaps,anddentryblocks,weaddaone-bytechecksumfor occur during replay; handling deterministic errors requires
every32bytes;calculatingchecksumsforthissmallerchunk additional techniques [35,52]. To emulate faults that lead
(instead of 4KB) reduces the amount of memory touched to memory corruption, we inject targeted memory corrup-
per checksum and can leverage modern CPU hardware- tion into the filesystem process address space, as the litera-
acceleratedinstructions[26]. tureshowsthatrandombitflipsoftendonotmanifestasde-
Kernel-coordinated Speculative Restart. In our current tectableerrors[5,13].Weexhaustivelycorrupteachmemory
implementation, the kernel invokes a signal handler of the region(e.g.,stack,heap,etc.) byuniformlyfillingaparticu-
mainprocess,whichsavesthedatapagesrelatedtop-logen- larchunkofmemorywithaspecificvalue.
tries. Thisprocedureisinvokedinthemainprocessbutnot Ourevaluationsareperformedonamachinewith128GB
USENIX Association 23rd USENIX Conference on File and Storage Technologies 9

<!-- PAGE 11 -->
Failaftereachop Failduringanop
Workload #ofops uFS Ananke Ananke Workload SOKFOKFBADSBAD SOK SOK
Sort 5327 4 0 5322 1 5327 5327
Sort(w/s) 5327 4 0 5322 1 5327 5327
Sort ✓✓✓ ✓ ✓ ✓ ✓✓✓
CpDir 82 4 0 77 1 82 82
CpDir ✓✓✓ ✓✓✓ ✓ ✓ ✓
Cpdir(w/s) 82 6 0 71 5 82 82
Unzip ✓✓ ✓✓✓ ✓ ✓ ✓
SQLite ✓✓✓✓✓ ✓ ✓✓ ✓✓ Unzip 77 11 6 47 13 77 77
LevelDB ✓✓ ✓✓ ✓✓ ✓✓✓✓✓ Unzip(w/s) 77 18 6 27 26 77 77
SQLite 154 3 89 62 0 154 154

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
inode (leaf file) Consequence
# SystemCallSequencefollowedbyaP-Crash
AIMoutcome
pread
truncate open(f)read(f) BadFd
stat pwrite 1 open(f)lseek(f) AM
open(f)write(f)close(f) DLoss
2 open(f)write(f)close(f) AAA
write
open(f)write(f)sync(f) BadFd
mkdir rmdir creat open close 3 open(f)lseek(f)sync(f) AMI
open(f)write(f) sync(f)write(f) BadFd,DLoss
unlink rename read lseek 4 open(f)lseek(f) sync(f)write(f) AMIA
open(f)write(f)sync(f)close(f) ✓
path inode fd 5 open(f)write(f)sync(f)close(f) IIII
creat(f)write(f) BadFd,FLoss
Figure 4: Intuition behind P-Log and AIM We enu- 6 creat(f)write(f) AA
merate POSIX APIs and categorize them according to how creat(f)write(f)close(f) FLoss
filesystemabstractionsareupdated. Representativeonesare 7 creat(f)write(f)close(f) AAA
shownforbrevity;mmap,chown,andchmodareexcluded. 8 c or pe ea nt( (D D/ /f f) )w lseri et ke( (D D/ /f f) )s sy yn nc c( (a al ll l)
)
B Ma MdF Id
Intuition. Applications change the runtime states of a 9 c cr re ea at t( (D D/ /f f) )w wr ri it te e( (D D/ /f f) )c cl lo os se e( (D D/ /f f) )s sy yn nc c( (a al ll l) ) II✓ II
filesystem through the lens of APIs and abstractions pro- open(f)write(f)close(f)rname(f,f1) NRevoke,DLoss
vided by the filesystems. We thus categorize the APIs ac- 10 open(f)write(f)close(f)rname(f,f1) #nlink=0 IIIA
open(D/f)write(D/f)close(D/f)rname(D/f,D/f1)sync(all) ✓
cordingtotheabstractionstheychangeinFigure4: filede- 11 open(D/f)write(D/f)close(D/f)rname(D/f,D/f1)sync(all) IIIII

</details>

---

### Figure 6 (Page 11) ![fig-06](figures/fig-06.png)

**Caption:** OperationsinApplications.Thefiveapplications SQLite(w/s) 154 3 54 97 0 154 154
usearangeofsystemcallsasshownwith✓. Sortisanex- LevelDB 1997 5 26 1966 0 1997 1997
LevelDB(w/s) 1997 5 28 1964 0 1997 1997
ternalgnusortover10Mdata. CpDirandUnzipoperateon

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
Failaftereachop Failduringanop
Workload #ofops uFS Ananke Ananke Workload SOKFOKFBADSBAD SOK SOK
Sort 5327 4 0 5322 1 5327 5327
Sort(w/s) 5327 4 0 5322 1 5327 5327
Sort ✓✓✓ ✓ ✓ ✓ ✓✓✓
CpDir 82 4 0 77 1 82 82
CpDir ✓✓✓ ✓✓✓ ✓ ✓ ✓
Cpdir(w/s) 82 6 0 71 5 82 82
Unzip ✓✓ ✓✓✓ ✓ ✓ ✓
SQLite ✓✓✓✓✓ ✓ ✓✓ ✓✓ Unzip 77 11 6 47 13 77 77
LevelDB ✓✓ ✓✓ ✓✓ ✓✓✓✓✓ Unzip(w/s) 77 18 6 27 26 77 77
SQLite 154 3 89 62 0 154 154
Figure6:OperationsinApplications.Thefiveapplications SQLite(w/s) 154 3 54 97 0 154 154
usearangeofsystemcallsasshownwith✓. Sortisanex- LevelDB 1997 5 26 1966 0 1997 1997
LevelDB(w/s) 1997 5 28 1964 0 1997 1997
ternalgnusortover10Mdata. CpDirandUnzipoperateon
Figure7: TransparentRecoveryofApplications. Asingle
a5-directorytreewithdepthof3and4filesofsizes100KB,
p-crash is inserted after (or during) each system call of the
110KB, 200KB, and 210KB. SQLite performs a sequential
fivebenchmarkapplications. WithuFS,applicationsmayre-
loadwith400keys,2transactions. LevelDBperformsase-
turn the wrong error code (F OK and F BAD) or have the
quentialloadof 2000keys.
wrongdata(S BADandF BAD);withAnanke,allapplica-
RAM,AMD2.80GHzCPU, andanNVMeSSD(Samsung tionsarecorrect.
PM173X) with raw device latency around 70us [15]. The
Figure6showstheseapplicationsexercisearangeoffilesys-
garbagecollectionthresholdforthep-loginAnankeis4MB.
tem calls. For each workload, we inject a simple p-crash
5.2 TransparentRecoveryvs. Performance both after and during each of the 15,000+ filesystem o

</details>

---

### Figure 7 (Page 11) ![fig-07](figures/fig-07.png)

**Caption:** TransparentRecoveryofApplications. Asingle
a5-directorytreewithdepthof3and4filesofsizes100KB,
p-crash is inserted after (or during) each system call of the
110KB, 200KB, and 210KB. SQLite performs a sequential
fivebenchmarkapplications. WithuFS,applicationsmayre-
loadwith400keys,2transactions. LevelDBperformsase-
turn the wrong error code (F OK and F BAD) or have the
quentialloadof 2000keys.
wrongdata(S BADandF BAD);withAnanke,allapplica-
RAM,AMD2.80GHzCPU, andanNVMeSSD(Samsung tionsarecorrect.
PM173X) with raw device latency around 70us [15]. The

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
Failaftereachop Failduringanop
Workload #ofops uFS Ananke Ananke Workload SOKFOKFBADSBAD SOK SOK
Sort 5327 4 0 5322 1 5327 5327
Sort(w/s) 5327 4 0 5322 1 5327 5327
Sort ✓✓✓ ✓ ✓ ✓ ✓✓✓
CpDir 82 4 0 77 1 82 82
CpDir ✓✓✓ ✓✓✓ ✓ ✓ ✓
Cpdir(w/s) 82 6 0 71 5 82 82
Unzip ✓✓ ✓✓✓ ✓ ✓ ✓
SQLite ✓✓✓✓✓ ✓ ✓✓ ✓✓ Unzip 77 11 6 47 13 77 77
LevelDB ✓✓ ✓✓ ✓✓ ✓✓✓✓✓ Unzip(w/s) 77 18 6 27 26 77 77
SQLite 154 3 89 62 0 154 154
Figure6:OperationsinApplications.Thefiveapplications SQLite(w/s) 154 3 54 97 0 154 154
usearangeofsystemcallsasshownwith✓. Sortisanex- LevelDB 1997 5 26 1966 0 1997 1997
LevelDB(w/s) 1997 5 28 1964 0 1997 1997
ternalgnusortover10Mdata. CpDirandUnzipoperateon
Figure7: TransparentRecoveryofApplications. Asingle
a5-directorytreewithdepthof3and4filesofsizes100KB,
p-crash is inserted after (or during) each system call of the
110KB, 200KB, and 210KB. SQLite performs a sequential
fivebenchmarkapplications. WithuFS,applicationsmayre-
loadwith400keys,2transactions. LevelDBperformsase-
turn the wrong error code (F OK and F BAD) or have the
quentialloadof 2000keys.
wrongdata(S BADandF BAD);withAnanke,allapplica-
RAM,AMD2.80GHzCPU, andanNVMeSSD(Samsung tionsarecorrect.
PM173X) with raw device latency around 70us [15]. The
Figure6showstheseapplicationsexercisearangeoffilesys-
garbagecollectionthresholdforthep-loginAnankeis4MB.
tem calls. For each workload, we inject a simple p-crash
5.2 TransparentRecoveryvs. Performance both after and during each of the 15,000+ filesystem o

</details>

---

### Figure 6 (Page 11) ![fig-06](figures/fig-06.png)

**Caption:** showstheseapplicationsexercisearangeoffilesys-
garbagecollectionthresholdforthep-loginAnankeis4MB.
tem calls. For each workload, we inject a simple p-crash
5.2 TransparentRecoveryvs. Performance both after and during each of the 15,000+ filesystem oper-
Webrieflysummarizetheresultsfromtheexperimentsorig- ations; such injection attempts to cover more diverse state
inallyshowninFigure1,wherewerunLevelDBwiththree gap. Since behavior is dependenton when data is persisted
continuous workloads (Load, YCSB-A, YCSB-C), inject a to disk, we control the timing of flushes performed by uFS
single p-crash, and report the throughput delivered by Lev- inthebackground(ifanapplicationdirectlycallsfsync,the
elDBovertimeforuFS,uFS-Sync,andAnanke. flushisperformedimmediately).
With uFS, throughput is high until the p-crash occurs, at The desired result is for each application to exit with the
which point, uFS restarts, replays the on-disk journal for s- same return code and produce the same content as when
crashconsistency,andrecoversitsconnectionswiththeLev- there is no p-crash. We characterize the actual results for
elDBclient. However,onitsnextinteractionwithuFS,Lev- eachfault-injectionexperimentasS OK,S BAD,F OK,and
elDB encounters an error and exits, requiring manual inter- F BAD,whereS/Findicatesthereturncode(successorfail-
vention to repair the database. In contrast, uFS-Sync trans- ure) by the application and OK/BAD indicates whether the
parently recovers from the p-crash, but common-case per- dataisidenticaltoanexecutionwithnofailures;thus,S OK
formance suffers significantly on non-read-only workloads; is ideal and S BAD is strictly incorrect; F OK and F BAD
in particular, YCSB-Load (sequential writes) and YCSB-A maybeacceptable, sincetheyindicateanerrortheapplica-
(1:1read:writemix)areapproximately5xand3xslower. tioncouldnothandle,butrequiremanualintervention.
Finally, as desired, Ananke transparently recovers from Figure 7 shows that with uFS, applications are not ro-
thep-crashwhilestilldeliveringhighthroughputbeforeand bust to p-crashes with many instances of return code fail-
after the p-crash. We make several observations. First, for ures (F OK/F BAD) and bad data (S BAD/F BAD). A sin-
YCSB-Load, the periodic drops in throughput occur due gle background sync can change the consequences drasti-
to compaction threads in LevelDB performing additional cally. Fortheutilities(gnu-sort,cp,unzip),mostofthecases
I/O; performance is similar in uFS and Ananke. Second, are F BAD because the utilities depend on opened file de-
for write-intensive workloads (Load), throughput does not scriptors that are lost. More problematic cases of S BAD
drop after recovery since Ananke re-uses dirty data pages; occurbecauseapplicationsarenotcarefulwithfsync,ignore
for read-only workloads (YCSB-C), performance drops but somefailedreturncodes,orsimplyprinterrormessages.
increases again, because clean pages are discarded and While simple utilities may not be expected to cor-
refetched to rewarm the page cache. Finally, the recovery rectly retry operations when a filesystem returns an error,
timeofAnankeissometimesslightlyfasterthanthatofuFS- production-qualitydurability-awarelibraries,suchasSQLite
Sync;recoverytimeisexploredindetailbelow(§5.6). andLevelDB,aredesignedtohandlethesecaseswithwrite-
ahead-logging. With uFS, as desired, SQLite and Lev-
5.3 TransparentRecovery: RecoveringtheStateGap
elDB never return success if data was lost or corrupted
To stress the recovery of the uFS variants on p-crashes, we
(S BAD=0): ifthereisaproblemwiththedata,SQLiteand
inject 30,000+ faults in workloads of real applications and
LevelDBcorrectlyreturnanerror. However,inmanycases,
randomp-crasheswhilerunningmultipleapplications.
SQLite and LevelDB exit prematurely with error codes. In
5.3.1 RealApplicationBehavior these cases, we reopen the database and try to read back
Weevaluatehowdifferentsystemutilities(gnu-sort,cp,un- the inserted keys: F OK indicates the reopening succeeds
zip) and data-intensive applications (SQLite and LevelDB) and no data is lost; F BAD signifies the reopening fails,
reacttosimplep-crashesandrestartswithuFSandAnanke. and the database reports corruption or data loss. We have
10 23rd USENIX Conference on File and Storage Technologies USENIX Association
esolc etaerc tatsf
)rid(cnysf )elfi(cnysf
keesl ridkm nepo ridnepo daerp etirwp daer emaner tats knilnu etirw

<!-- PAGE 12 -->
Successful Correct Correct
Region #ofCases 6 uFS-Sync Restart FSMetadata FSData Membrane
Stack 15 15(100%) 15(100%) 11(73%) Ananke-NoCrcNoRepl
5 Ananke-NoCrc
Heap 2547 2547(100%)2547(100%)2542(99.8%) Ananke-NoRepl
DMA-mem:Metadata 375 375(100%) 375(100%) 375(100%) 4 Ananke
P-log 436 436(100%) 436(100%) 436(100%)

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
Failaftereachop Failduringanop
Workload #ofops uFS Ananke Ananke Workload SOKFOKFBADSBAD SOK SOK
Sort 5327 4 0 5322 1 5327 5327
Sort(w/s) 5327 4 0 5322 1 5327 5327
Sort ✓✓✓ ✓ ✓ ✓ ✓✓✓
CpDir 82 4 0 77 1 82 82
CpDir ✓✓✓ ✓✓✓ ✓ ✓ ✓
Cpdir(w/s) 82 6 0 71 5 82 82
Unzip ✓✓ ✓✓✓ ✓ ✓ ✓
SQLite ✓✓✓✓✓ ✓ ✓✓ ✓✓ Unzip 77 11 6 47 13 77 77
LevelDB ✓✓ ✓✓ ✓✓ ✓✓✓✓✓ Unzip(w/s) 77 18 6 27 26 77 77
SQLite 154 3 89 62 0 154 154
Figure6:OperationsinApplications.Thefiveapplications SQLite(w/s) 154 3 54 97 0 154 154
usearangeofsystemcallsasshownwith✓. Sortisanex- LevelDB 1997 5 26 1966 0 1997 1997
LevelDB(w/s) 1997 5 28 1964 0 1997 1997
ternalgnusortover10Mdata. CpDirandUnzipoperateon
Figure7: TransparentRecoveryofApplications. Asingle
a5-directorytreewithdepthof3and4filesofsizes100KB,
p-crash is inserted after (or during) each system call of the
110KB, 200KB, and 210KB. SQLite performs a sequential
fivebenchmarkapplications. WithuFS,applicationsmayre-
loadwith400keys,2transactions. LevelDBperformsase-
turn the wrong error code (F OK and F BAD) or have the
quentialloadof 2000keys.
wrongdata(S BADandF BAD);withAnanke,allapplica-
RAM,AMD2.80GHzCPU, andanNVMeSSD(Samsung tionsarecorrect.
PM173X) with raw device latency around 70us [15]. The
Figure6showstheseapplicationsexercisearangeoffilesys-
garbagecollectionthresholdforthep-loginAnankeis4MB.
tem calls. For each workload, we inject a simple p-crash
5.2 TransparentRecoveryvs. Performance both after and during each of the 15,000+ filesystem o

</details>

---

### Figure 8 (Page 12) ![fig-08](figures/fig-08.png)

**Caption:** Performance Overhead of uFS-Sync, Mem-
database,butnotrecoverlostdata;inaddition,requiringof- brane, and Ananke Variants. Ananke-repl writes to 2
fline tools reduces system availability and burdens admin- CRC’ed p-logs; Ananke-CRC adds CRCs to filesystem in-
istrators [50,69]. Thus, even durability-aware applications memory structures (updated on all writes; checked on all
reads);Ananke-repl-CRCcombinesreplicationandCRCs.
needmoresupportthanuFS.
To provide transparent filesystem availability, Ananke leadtoerrorsandsubsequentp-crashes,Anankerestartssuc-
mustgobeyondmerelyrestartingandrebuildingconnections cessfully (column three) and has correct metadata (column
andinsteadensurethatallstatesarerecoveredproperly. Fig- four). Inafewcases(4corruptionsofthestackand5ofthe
ure 7 shows Ananke meets this goal: all five applications heap), filesystem data is not recovered properly due to lim-
proceedsuccessfullyforall30,000+p-crashpoints, regard- itations in our current implementation: after the OS kernel
lessofwhetherthep-crashoccurredafterorduringasystem monitors the exit of the main filesystem process, the main
callandwhetherornotabackgroundsyncoccurred: asde- process runs a signal handler to rescue the data pages; thus
sired, the applications return S OK and have identical data corruptingtheseregionsinthestackandheaphaltsthepro-
aswhennop-crashoccurs. cedure. We expect to address this limitation by moving the
rescueproceduretoread-onlykernelspace(e.g.,witheBPF).
5.3.2 MultipleProcesses
Ananke is a shared filesystem service that handles multiple 5.5 Common-CaseOverheads
clientapplicationsrunningconcurrently.Todemonstratethat WhilebothAnankeanduFS-Syncprovidetransparentrecov-
Ananketransparentlyrecoversmultipleprocesses,wesimul- ery,uFS-Syncprovidesthiswithacostlymethod: persisting
taneouslyrunthreeapplications(LevelDB,Sort,andCpDir) dirtydatabeforereturningtotheclient. Incontrast,Ananke
andinjectp-crashesat300randompoints. Inallcases,with provides transparency efficiently by saving only a small p-
Ananke the three applications continue executing correctly log. We show that Ananke incurs negligible performance
andreturnS OK. andmemoryoverheadcomparedtothebaselineuFS.
5.4 TransparentRecovery: MemoryCorruption 5.5.1 PerformanceOverhead
WedemonstratethatAnankeprovidestransparentp-crashre- Figure8showstheperformanceoverheadsofuFS-Syncand
covery in the presence of memory corruption, showing the AnankenormalizedtouFSforarangeofdata-intensiveap-
benefits of Ananke building from on-disk state and relying plications:copyandLevelDBforLoadandfiveYCSBwork-
on the well-protected p-log; any corrupted state in memory loads. Weusesufficientlylongworkloadstotriggergarbage
issimplydiscarded. collection in Ananke. We separate the sources of overhead
We inject memory corruption into the four major mem- inAnankebyexaminingvariantsthatdonotprotectessential
ory regions of the filesystem process address space (as de- datastructureswithCRCand/ordonotreplicatethep-log.
pictedbyFigure3):stack,heap,filesystemmetadata(within uFS-Synccausessignificantslowdowntotheapplications
DMA-able memory), and the p-log. After completing the (up to 6x slower than uFS); the slowdowns are directly re-
first half of the workload (i.e., creating directories of files), latedtotheamountofmeta-dataanddatawritesinthework-
the fault injection derives the runtime memory layout from load(e.g.,LevelDBLoadisthemostwrite-intensiveandhas
/proc/self/maps, injects memory corruption in a region themostslowdown;YCSB-B,C,Dareread-dominatedand
(64B in the stack; 4KB elsewhere), and then Ananke con- havelowoverhead;copyandYCSB-AandFhavemorebal-
tinues with the rest of the workload. At the end, the cor- ancedread/writeratiosandintermediateoverheads.
rectnessofallfilesystemmetadataanddataisverified. Our WehavealsoimplementedMembrane-stylereplaywhich
experimentsexhaustivelycoverthecorruptionofallmemory requires an extra full sync of all dirty data and meta-data
regions,withatotalof18,100experiments. in order to handle fsync operations and directory updates

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Successful Correct Correct
Region #ofCases 6 uFS-Sync Restart FSMetadata FSData Membrane
Stack 15 15(100%) 15(100%) 11(73%) Ananke-NoCrcNoRepl
5 Ananke-NoCrc
Heap 2547 2547(100%)2547(100%)2542(99.8%) Ananke-NoRepl
DMA-mem:Metadata 375 375(100%) 375(100%) 375(100%) 4 Ananke
P-log 436 436(100%) 436(100%) 436(100%)
Table 2: Ananke Recovery with Memory Corruption. 3
The corruption experiments fully enumerate each memory regionandwereportthenumberofcasesaswherethefault 2
manifests to detected errors (e.g., filesystem or application
1
errors). The percentages of cases with detected errors for
eachmemoryregionare: 0.71%,20.4%,73.5%,and100%. 0
copy ldb-load ldb-a ldb-b ldb-c ldb-d ldb-f
verified that offline tools can manually repair a corrupted Workload
Figure 8: Performance Overhead of uFS-Sync, Mem-
database,butnotrecoverlostdata;inaddition,requiringof- brane, and Ananke Variants. Ananke-repl writes to 2
fline tools reduces system availability and burdens admin- CRC’ed p-logs; Ananke-CRC adds CRCs to filesystem in-
istrators [50,69]. Thus, even durability-aware applications memory structures (updated on all writes; checked on all
reads);Ananke-repl-CRCcombinesreplicationandCRCs.
needmoresupportthanuFS.
To provide transparent filesystem availability, Ananke leadtoerrorsandsubsequentp-crashes,Anankerestartssuc-
mustgobeyondmerelyrestartingandrebuildingconnections cessfully (column three) and has correct metadata (column
andinsteadensurethatallstatesarerecoveredprope

</details>

---

### Figure 9 (Page 13) ![fig-09](figures/fig-09.png)

**Caption:** MemoryUsage(LevelDB).In(c),theamountofBaselineMemincludes:oneisthedifferencebetweentheamountof
memoryinthedatasegment(heap)beforeandafterrunningeachworkload;thesecondisthein-memoryfilesystemstructures
(correspondingtodisk,includingdatablocksandmetadatablocks);OverheadiscalculatedusingtheCRCmemoryadded.
Load, YCSB-A, and YCSB-F. Since Membrane only logs Ananke Ananke Ananke
400 uFS-Sync 400 uFS-Sync 400 uFS-Sync
the operations, its overhead is smaller than that of Ananke uFS uFS uFS
forread-intensiveworkloads(e.g.,YCSB-C),butstillhigher
200 200 200
than Ananke without replication and CRC. The compari-
sonwithMembranedemonstratesthenecessityof“noforce
flush”forhighcommon-pathperformance. 0 0 0
0 10K20K30K40K 0 10K20K30K40K 0 10K20K30K40K
Forallworkloads,theperformanceoverheadofAnankeis (a) CpDir (no sync) (b) CpDir (with sync) (c) LevelDB-Load
low:forverywrite-intensiveworkloads(copyandLevelDB- Figure10:RestarttimewithuFS,uFS-Sync,andAnanke.
Thelightblueverticallinesindicatethetimewhereaback-
Load)theperformanceoverheadofAnankewithnomemory
groundsyncoccurs; thedeepblue(last)verticallinesindi-
protectionislessthan4%, whileaddingbothp-logreplica-
cateacheckpoint.X-axisisthetiming(#ofops)ofap-crash.
tionandCRCprotectiontoessentialdatastructuresraisesit
to7%;forallotherworkloads,theoverheadofAnankewith performancewhenthep-logissufficientlylarge(92%ofthe
fullmemoryprotectionisbelow2%. baseline instead of 96%) due to more frequent sync oper-
ations. Thus, we use GC-NoSync with a p-log threshold
5.5.2 MemoryOverhead (4MB) that is more than sufficient for even the most write-
AnankeaddsasmallamountofmemoryoverheadtouFSin intensiveworkloads.
twoways: forthep-log(anditsreplica)andforCRCcheck- Figure9(c)summarizesCRCmemoryoverheadrelativeto
sums. Wedemonstratethememoryusageofthep-logover thein-memorysizeofeachworkload. Eachin-memory4K
time as well as the trade-off between the maximum size of block of inode bitmaps, data bitmaps, and directory entries
the p-log and performance; we then quantify the memory uses32one-byteCRCs;theone-byteCRCforeachinodeis
overheadforCRCchecksums. embedded within the existing inode structure and therefore
Thememoryusageofthep-logisproportionaltothenum- does not require extra memory. Thus, CRC adds minimal
ber of requests that have not been garbage collected. Fig- memoryoverhead(atmost0.02%).
ure 9(a) presents the memory used by the p-log when Lev-
elDB consecutively runs the Load, YCSB-A, and YCSB-C 5.6 RecoveryPerformance
workloads.Whenthesizeofthep-logreachesaconfigurable In our final experiments, we show recovery time for uFS,
threshold (4MB), Ananke performs garbage collection, re- uFS-Sync, and Ananke in Figure 10. Since recovery time
claiming operations that will not be replayed on a p-crash; depends on the state gap, we consider two write-intensive
thep-logcannotbeshrunkto0becausesomefiledescriptors workloads: CpDir and LevelDB-Load. We inject a p-crash
remainopenasLevelDBruns.Asshown,thewrite-intensive after every 500 system calls (shown along the x-axis), with
Load workload fills the p-log faster than read-write YCSB- each data point corresponding to a single p-crash (i.e., one
A,whichfillsthep-logfasterthanread-onlyYCSB-C. experiment); the y-axis is the time for recovery after that

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
120K
96.33% Baseline Crc Crc Crc Ananke
4.0 100K 87.22% Workload Mem(MB)dentryblocksdatabitmapIbitmapOverhead(%) 92.15%
3.0 80K Sort 419.2 64B(2) 384B(12) 32B(1) 0.00011%
CpDir 133.1 7.8KB(251)19KB(600)32B(1)) 0.01952%
60K
2.0 LevelDB(SeqWrite) 102.0 32B(1) 160B(5) 32B(1) 0.00021%
40K LevelDB(YCSB-A) 115.1 64B(2) 256B(8) 32B(1) 0.00029%
1.0 20K Ananke GC: No Sync LevelDB(YCSB-B) 93.6 32B(1) 96B(3) 32B(1) 0.00016%
0.0 10.07% Ananke GC: Sync LevelDB(YCSB-C) 49.1 32B(1) 64B(2) 32B(1) 0.00025%
100K 200K 300K 400K 500K 0.50.60.70.80.91.01.11.21.3 LevelDB(YCSB-D) 43.2 64B(2) 32B(1) 32B(1) 0.00028%
Number of Filesystem Operations p-log GC threshold (MB) LevelDB(YCSB-F) 100.7 64B(2) 256B(8) 32B(1) 0.00033%
Workload:Load,YCSB-A,andC. Workload:Load.
(c)MemoryOverheadSummary
(a)p-logMemoryUsage. (b)p-logMemoryThresholdTrade-off
Figure9:MemoryUsage(LevelDB).In(c),theamountofBaselineMemincludes:oneisthedifferencebetweentheamountof
memoryinthedatasegment(heap)beforeandafterrunningeachworkload;thesecondisthein-memoryfilesystemstructures
(correspondingtodisk,includingdatablocksandmetadatablocks);OverheadiscalculatedusingtheCRCmemoryadded.
Load, YCSB-A, and YCSB-F. Since Membrane only logs Ananke Ananke Ananke
400 uFS-Sync 400 uFS-Sync 400 uFS-Sync
the operations, its overhead is smaller than that of Ananke uFS uFS uFS
forread-intensiveworkloads(e.g.,YCSB-C),butstillhigher
200 200 200
than Ananke without replication and CRC. The compari-
sonwithMembranedemonstratesthenecessit

</details>

---

### Table 1 (Page 4)

**Caption:** QualitativeComparisonwithRelevantSystems. notified whenever the server persists any of its state (e.g.,
Blackindicatesthebestandwhitetheworst. Thelastthree
from a background sync). Furthermore, retry during recov-
rowsarenotapplicabletouFS.
eryisafundamentallydifficultproblemofdistributedcoor-
server requires less effort, can be fast, and can rely on all dination[6]inthepresenceofmultipleclients.
the services coordinated by the host OS (e.g., fork, tmpfs, A final alternative is to eliminate the state gap by avoid-
pseudo file systems, etc.). In contrast, restarting a kernel ingserver-sidewritebuffering. Byforcingallupdatestobe
filesystem is challenging and less robust when reusing the persistentbeforereplyingtoapplications,theserverensures
samekernel[63]orslowifusinganewkernelinstance[13]. thattheon-diskstateisalwaysup-to-date. Thus,s-crashre-
Unfortunately, current applications are not able to con- covery is sufficient to restore the system to its most recent
tinue operating transparently after microkernel filesystem state. Even though such an approach can provide failure
p-crashes, even when the filesystem, uFS [36], has been transparency to applications, forcing updates to disk results
extended to automatically restart and reconnect with ac- in unacceptably poor common-case performance. The sec-
tive clients. The first column of Figure 1 shows that ond column of Figure 1 shows the poor performance when
when LevelDB (with three different workloads) runs on a adopting such an approach in uFS (modified as uFS-Sync);
restartable/reconnectingversionofuFS,ap-crashofthefile- inthiscase, LevelDBisabletocontinuetransparentlyafter
servercausesLevelDBtoterminateandnotbeabletocon- the p-crash, but its throughput is unacceptably low on any
tinuewithoutmanualinterventiontorepairdata. Thefunda- workloadswithsignificantwrites(i.e.,LoadandYCSB-A).
mentalproblemisthatastategapexistsbetweenthefilesys- By contrast, Ananke is able to deliver the full potential
temstatethatLevelDBexpectsandwhatisprovidedbythe ofseparatingp-crashesfroms-crashesforapplications. The
microkernelfilesystemwhenitresumes. third column of Figure 1 shows that when LevelDB is run
on Ananke, it achieves the same common-case throughput
2.4 AlternativesforP-CrashRecovery asitdidontheoriginaluFSsystembeforethep-crash, and
There are several methods to workaround the challenges of continuesoperatingtransparentlyafterthep-crashoccurs.
state gap [12,58] for p-crash recovery, all with their costs.
One straightforward method to handle a p-crash is to trans- 2.5 ChallengesinPrincipledP-CrashRecovery
formitintoans-crash. Specifically,whenthefileservergoes Previous filesystems have made significant steps towards
down,eitherbringdowntheentiresystemortherelatedap- providing transparent filesystem recovery to applications,
plicationsusingthefilesystem. However, suchanapproach but none have yet delivered the full potential of p-crash
USENIX Association 23rd USENIX Conference on File and Storage Technologies 3
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT
))cceess//qqeerr((
ttuupphhgguuoorrhhTT

<!-- PAGE 5 -->
recovery. We examine the limitations of some exist- 3.1 GoalsforP-CrashRecovery
ing restartable kernel filesystems (such as Membrane [63], Anankeisdesignedwiththefollowinggoals:
Rio [10], and Otherworld [13]) and previous microkernel Transparentp-crashrecovery. P-crashrecoveryshouldbe
filesystems(suchasTxIPC[33]). Table1summarizeshow lossless;applicationsshouldnotperceivethatAnankehasp-
wellthesesystems,includinguFSanduFS-Sync,addressthe crashed and restarted, should not lose updates, and should
followingchallengesforidealrecovery. notreceiveanyconfusingorincorrectresults.
C1Recoverstategap. Recoveringtheexactstategapisthe Fast common-path performance. Since faults are rela-
majorchallengeforfilesystemp-crashrecoveryandensures tively rare, any improvements of fault recovery should not
that applications can continue without knowing the filesys- degradecommon-pathperformance.
tem failed. All of the systems under comparison (except Realistic fault model. Although prior work often assumes
uFS)addressthisfundamentalchallenge. faults are fail-stop and do not lead to memory corrup-
C2 Low impact on common-path performance. Given tion[10,63],Anankehandlesawiderrangeofrealisticfaults
thatrecoveriesarerare,filesystemsmustincurlowmemory includingtransientfaultsthatmaycausememorycorruption
andperformanceoverheadinthecommon-case. WhileRio, (e.g.,duetohardwareorsoftwarefaults).
Otherworld, and TxIPC have sufficiently prioritized recov- Fast p-crash recovery. Since applications may be await-
ering the state gap while maintaining common-case perfor- ingresultsduringp-crashrecovery,thesystemshouldrestart
mance, Membrane has some similar performance problems quicklytominimizedisruption.
asuFS-Sync,sinceMembranemustflushallstatetodiskon Few filesystem codebase modifications. Filesystems are
any fsync or create [63]; we measure this overhead in our complex pieces of code containing many performance op-
evaluation. Anankerecoversthestategapwithlittleimpact timizations,sorecoveryshouldnotrequireonerouschanges
onperformancebyensuringthatupdatesarenotunnecessar- totheoriginalcodebase.
ilyforcedtodisk.
3.2 BaseArchitecture
C3Handlememorycorruption. Thecomparisonsystems
Ananke derives from a high-performance open-source
arenotrobusttofaultsthatcausememorycorruption,since
filesystem microkernel called uFS [36]. uFS is a fully-
they reuse either the entire kernel or process address space
functional, POSIX-compliant, multi-threaded user-space
(as in Membrane [63], Otherworld [13], and TxIPC [33]),
filesystemthatdirectlyinteractswithhigh-performancestor-
orfilesystemmetadata(asinRio[10]andOtherworld[13]).
age devices (via SPDK drivers [60]) and requires minimal
This reuse overlooks the risk that memory may have been
kernel involvement. uFS employs a thread-per-core archi-
corruptedbeforetheerrorwasdetected, potentiallycausing
tectureforscalability[27,47],whereeachthreadiscalleda
further errors during and after recovery. Ananke accesses
worker. Thecentralizedfilesystemserviceissharedamong
well-definedandprotectedmemoryregionsafteranerroris
applicationprocesses.
detected,limitingitstrustinmemory.
Applications connect to the filesystem server and is-
C4Robustrestart. Oncep-crashrecoverybegins,itshould sue filesystem calls (i.e., operations) through message ring
berobustandalwaysabletorestartthefilesystem. However, buffersinsharedmemory(i.e.,App-WorkerMsgRinginFig-
iftherestartedsystemreusessomeresourcesfromthefailed ure 2). uFS has the typical in-memory data structures of a
system, recovery may inadvertently depend on those failed modernfilesystem[4,42,62]: apagecache, directory-entry
resources. Membrane [63] and TxIPC [33] perform non- cache,inodetable,andvariousbitmaps. uFSusesjournaling
trivial cleanup through unwinding and then reuse the failed fors-crashrecovery(i.e.,s-log).
threadforrecoveryandtohandlefuturerequests.Incontrast,
Ananke advocates robust restart with a new process and a 3.3 DesignPrinciplesandOverview
cleanaddressspace. Ananke follows several high-level design principles to
achieve its goals; we label the related challenges that each
C5Prompterrordetection. Previoussystemsmaynotde-
principleaddresses.
tect errors promptly, potentially causing incorrect results to
No force flush (C1,C2). In order to ensure that common-
bereturnedtoapplicationsorcorruptdatatobepersistedto
case performance remains fast, Ananke avoids forcing
disk. Anankeenhanceserrordetectionbyselectivelycheck-
bufferedupdatestodisk. AnankeusesaP-CrashLog(p-log)
ing that important subsets of state – specifically, semantic
toaccuratelycapturesthesourceofstategap.
states – are not corrupted; these checks are lightweight and
Limitedtrustinmemory(C3). Anankelimitsthememory
alwaysenabledinthecommonpath.
regionsusedafterafailuretoonlythep-log. Toensurethe
3 AnankeDesign
p-logcanbetrusted,itisprotectedwithmechanismssuchas
WediscussthedesignofAnanke,beginningwithgoalsand checksumsandreplication.
designprinciples,andthendelveintoAnanke’smechanisms, Cleanrestart(C4).Toavoidusingthefailedfilesystempro-
focusingonthecoredatastructure(thep-crashlog,orp-log) cessresources,Anankelaunchesanewprocesswithaclean
andp-logreplayalgorithm(AIM). addressspacetoexecutetherecoverylogicandhandlenew
4 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 6 -->
App-Worker MsgRing FS Semantic States Trusted Memory Shared 3.4 P-CrashRecoveryMechanisms
between the FS Processes
We now describe the mechanisms Ananke uses to address
Main FS Process Fresh FS Process
theaforementionedchallengesofp-crashrecovery.
Stack
Trusted P-Crash Log and AIM (C1,C2,C3). Ananke’s
Heap FDs P-log Run AIM & Replay
core mechanisms for transparently recovering the state gap
betweenapplications’viewsofthefilesystemanditsactual
DMA-Mem Metadata Data rescue
durablestatearetheP-CrashLog(p-log)datastructureand
reconnect
App-Shared theAIMalgorithm. Amongmemorynotsharedwithclients,
control the p-log is the only trusted region after a failure. The p-
S-log Metadata Data DISK notify
transfer log resides in a dedicated memory region that is shared be-
Host OS Kernel tween the failed process (with write access) and the fresh

---

### Table 2 (Page 12)

**Caption:** Ananke Recovery with Memory Corruption. 3
The corruption experiments fully enumerate each memory regionandwereportthenumberofcasesaswherethefault 2
manifests to detected errors (e.g., filesystem or application
1
errors). The percentages of cases with detected errors for
eachmemoryregionare: 0.71%,20.4%,73.5%,and100%. 0
copy ldb-load ldb-a ldb-b ldb-c ldb-d ldb-f
verified that offline tools can manually repair a corrupted Workload

---

### Table 2 (Page 12)

**Caption:** reports the 3,373 cases where the faults manifest like creat/mkdir [63]. For the copy workload that involves
intoanerror;corruptingmemorythatisnotaccessedbythe manydirectory/filecreations,Membranecausesasignificant
workload does not lead to an error. In all 3,373 cases that slowdown(3.4x);italsoincurslargeoverheadsforLevelDB
USENIX Association 23rd USENIX Conference on File and Storage Technologies 11
daehrevO
ecnamrofreP
dezilamroN
%09.732+ %00.632+
%07.3+ %80.5+ %06.5+ %30.7+ %88.03+ %55.2+ %73.3+ %04.5+ %25.5+
%09.751+
%19.41+ %08.0+ %60.1+ %77.1+ %82.2+ %35.41+ %40.1+ %22.0+ %50.0+ %28.0+ %08.0+ %33.3+ %03.0+ %00.0+ %22.0+ %23.0+ %20.1+ %00.12+ %19.0+ %60.0+ %03.0+ %05.0+ %00.1+
%15.501+
%26.11+ %78.0+ %79.0+ %04.1+ %01.2+

<!-- PAGE 13 -->
120K
96.33% Baseline Crc Crc Crc Ananke
4.0 100K 87.22% Workload Mem(MB)dentryblocksdatabitmapIbitmapOverhead(%) 92.15%
3.0 80K Sort 419.2 64B(2) 384B(12) 32B(1) 0.00011%
CpDir 133.1 7.8KB(251)19KB(600)32B(1)) 0.01952%
60K
2.0 LevelDB(SeqWrite) 102.0 32B(1) 160B(5) 32B(1) 0.00021%
40K LevelDB(YCSB-A) 115.1 64B(2) 256B(8) 32B(1) 0.00029%
1.0 20K Ananke GC: No Sync LevelDB(YCSB-B) 93.6 32B(1) 96B(3) 32B(1) 0.00016%
0.0 10.07% Ananke GC: Sync LevelDB(YCSB-C) 49.1 32B(1) 64B(2) 32B(1) 0.00025%
100K 200K 300K 400K 500K 0.50.60.70.80.91.01.11.21.3 LevelDB(YCSB-D) 43.2 64B(2) 32B(1) 32B(1) 0.00028%
Number of Filesystem Operations p-log GC threshold (MB) LevelDB(YCSB-F) 100.7 64B(2) 256B(8) 32B(1) 0.00033%
Workload:Load,YCSB-A,andC. Workload:Load.
(c)MemoryOverheadSummary
(a)p-logMemoryUsage. (b)p-logMemoryThresholdTrade-off

---

