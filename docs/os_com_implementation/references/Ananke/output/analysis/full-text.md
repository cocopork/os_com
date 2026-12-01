# Extracted Text

<!-- PAGE 1 -->
Fast, Transparent Filesystem Microkernel
Recovery with Ananke
Jing Liu, Microsoft Research; Yifan Dai, Andrea C. Arpaci-Dusseau,
and Remzi H. Arpaci-Dusseau, University of Wisconsin–Madison
https://www.usenix.org/conference/fast25/presentation/liu-jing
This paper is included in the Proceedings of the
23rd USENIX Conference on File and Storage Technologies.
February 25–27, 2025 • Santa Clara, CA, USA
ISBN 978-1-939133-45-8
Open access to the Proceedings
of the 23rd USENIX Conference on
File and Storage Technologies
is sponsored by

<!-- PAGE 2 -->
Fast, Transparent Filesystem Microkernel Recovery with Ananke
JingLiu*,YifanDai†,AndreaC.Arpaci-Dusseau†,RemziH.Arpaci-Dusseau†
MicrosoftResearch∗,UniversityofWisconsin–Madison†
Abstract. We introduce Ananke, a high-performance Despitetheliteratureonmicrokernelrecovery[12,33]and
filesystem microkernel service that provides transparent re- filesystemrecovery[10,39,63],howtofullyrealizethepo-
covery from unexpected filesystem failures. Ananke does tential of a p-crash for microkernel filesystems remains un-
so by leveraging the unique opportunity of the microker- satisfactorilyanswered. Inthispaper,weadvocateaprinci-
nels, running a small amount of recovery code coordinated pledapproachtop-crashrecovery,whichiscomplementary
bythehostOSatthemomentofaprocesscrash.Anankecan tos-crashrecoveryandprovidesabetterguaranteeoftrans-
recordkeypiecesofinformationnotusuallyavailableduring parentrecoverywitharealisticfaultmodel.
full-systemcrashrecovery,enablingfastandtransparentre- We do so by examining the challenges of p-crash recov-
coveryforapplications. Throughover30,000fault-injection ery and leveraging the benefits of the entire machine be-
experiments, we demonstrate that Ananke achieves lossless ing alive – the OS serves as an ideal coordinator, with in-
recovery; we also show that Ananke recovers quickly, usu- formation readily available in server memory that can con-
allyinafewhundredmilliseconds. Throughrealapplication tribute to recovery. We design and implement Ananke, a
workloads,weshowthatAnankedelivershighperformance high-performanceandrobustfilesystemmicrokernelservice.
in the common case; the extra work needed to detect faults AnankeisbasedonuFS[36],addingmechanismsfortrans-
andprepareforrecoveryincursminimaloverheads. parentrecoveryafteranunexpectedfaultwhilemaintaining
1 Introduction highperformanceinthecommoncase.
Central to recovery is an in-memory p-crash log (p-log).
Microkernels have existed for decades [11,19,20,30,53,
Duringnormaloperation,Anankerecordsinformationabout
54,72], finding widespread deployment in millions of de-
ongoing system calls into the p-log. Importantly, as the
vices[9]andusageacrossarangeofdomains,includingreal-
workload continues, the p-log always reflects the source of
time environments [21], mobile devices [34], secure sys-
the state gap, even if the system calls can be persisted in a
tems [30], and desktop computer systems [74]. Recent re-
non-sequentialorder. Afterap-crash,withOScoordination,
searchhasalsoadvocatedpartialmicrokernel-stylearchitec-
anewprocessisstarted,andthep-logandclientconnections
turesforhigh-performancedatacenterenvironments,includ-
areproperlytransferredbetweenthetwoprocesses.Thenew
ingnetworking[28,41]andstorage[36]stacks.Inthesesys-
process can access the p-log – in addition to the on-disk s-
tems,atraditionalkernel(i.e.,Linux)servesasthebaseOS,
crashrecoverylogs(e.g.,journals)–torestorethefilesystem
butthesubsystemofchoiceisplacedwithinaseparateuser
state precisely. Applications continue running undisturbed,
process, with total control over the relevant hardware com-
incurringonlyamomentarydropinperformance.
ponents(e.g.,thenetworkcardorstoragedevice). Theseap-
proachesdeliverhighperformanceandscaleeffectivelywith Ananke includes a range of novel mechanisms. The p-
morecores[36,41]. log with the AIM (Act-Ignore-Modify) algorithm recovers
However,becauseserversoftware–andunderlyinghard- state gaps without impacting common-path performance.
ware–isimperfect,itcanfail. UnlikeatypicalOScrash(a A kernel-coordinated speculative restart robustly restarts a
full system crash, or s-crash for short), which likely brings new process with clean state and avoids the overhead of
downtheentiresystem(andanyprocessesrunninguponit), device connection establishment, greatly reducing recovery
amicrokernelserverfailurecan(likely)becontainedtothe time. Finally, lightweight checksums are used to promptly
processitself;clientapplicationsrunningonthesystemcan detectcorruptionsintheessentialin-memorydatastructures.
(potentially)continuetorun. We perform a thorough evaluation of Ananke, focusing
Ideally, after a server process crash (p-crash), the server on fault handling and performance. We show that Ananke
quicklyrestartsandresumesservingrequestsfromclientap- achieves seamless recovery for applications, including util-
plications.However,inafilesystemservice,doingsoischal- ities (sort, cp, zip) and durability-aware libraries (SQLite,
lenging: the state of the filesystem, including buffered up- LevelDB); Ananke achieves transparent recovery in a large
datesnotyetpersistedandephemeralstatesuchasopenfile number (30,000+) of controlled and random fault-injection
descriptorsmustbeexactlyrecovered.Werefertothediffer- experimentsthatemulatebothfail-stopp-crashesandmem-
ence between applications’ expectation for filesystem state ory corruption. Further, Ananke incurs negligible perfor-
and the state recovered by s-crash recovery (i.e., persisted) mance overhead (less than 2% in most cases) and memory
asthestategap. overhead(8MBpercoreforareplicatedp-logandlessthan
0.01%ofworkloadmemoryforCRCs). Finally,Anankere-
*WorkpartiallydonewhileattheUniversityofWisconsin–Madison. coversinanacceptableamountoftime(≤400ms).
USENIX Association 23rd USENIX Conference on File and Storage Technologies 1

<!-- PAGE 3 -->
This paper is organized as follows. We present back- Thefirstimplicationisbetterfaultisolation,awell-known
ground (§2), design (§3), implementation (§4), evaluation reliability benefit of microkernel design [9], where the OS,
(§5),relatedwork(§6),andconclude(§7). includingothersystemservicescontinuenaturally.
The second implication is that applications interacting
2 BackgroundandExtendedMotivation
withthefilesystemhavetheopportunitytocontinue,butnot
Wepresentthecrashmodelsandimplicationsoffilesystem
withoutchallenges. Themainchallengeisthestategapbe-
failures in monolithic and microkernel systems. We then
tweentheapplication’sperceivedstates(i.e.,bufferedinthe
highlighttheneedforseparateprocesscrashrecoveryinmi-
crashedserver’smemory)andtheon-diskstates. Suchstate
crokernelfilesystems.
gap covers the semantic states of the filesystem, including
on-disk data structures and file descriptors. Performing s-
2.1 MonolithicKernelFilesystemFailure⇒
crashrecoveryisinsufficientbecauseitensuresthattheon-
Full-systemCrash
diskstatesareconsistent,butdoesnotaddressthestategap.
A filesystem may encounter an error that causes it to fail,
Consider,forexample,anapplicationthatissuestenwrites
duetoreasonslikesoftwarebugs[8,23,29,38]andhardware
toanemptyfileandthenclosesthefiledescriptor,atwhich
errors(e.g.,CPUormemory)[2,14,22,31,49,59,61,70,73].
pointthefilesystemservercrashes. Ifwerestartthefilesys-
Thecrashmodelforamonolithickernelfilesystemfailureis
temserver,andtheapplicationopensandreadsthefileagain,
thatwhenthefilesystemcrashes,theentiresystem,including
itwillseeanemptyfile,sincethatisitson-diskstate. How-
the OS kernel, also crashes (i.e., a full-system crash or s-
ever,theapplication’sperceivedstateisthatthefilecontains
crashforshort), resultinginthelossofallvolatilememory
tenwrites–aconfusingoutcomewithseveredataloss.
statesthathavenotbeensavedtodisk.
Thestategapcanbemuchmorecomplexthanthissimple
Oneimplicationisthatafilesystemfailuresharesthesame
example, as discussed later (§3.6). The fundamental issue
crash model as other environmental causes of an s-crash,
is that the in-memory states of the filesystem server can be
suchasapowerfailureorahardmachinereset.Therefore,s-
updated(andbuffered)byarichsetoffilesystemAPIs. The
crashrecoverycommonlytreatsafilesystemcrashthesame
stategapmayalsobealteredbypartialflushesoftheserver’s
asapowerfailure.
states to disk, as a result of the out-of-order durability em-
Allmodernmonolithickernelfilesystemscontainmecha-
ployed by modern filesystems [42,50]. As a result, after a
nisms to recover from an s-crash, relying solely on on-disk
p-crash, opened file descriptors, data writes, and metadata
states. For example, Linux ext3/4 filesystems use journal-
updates (e.g., creating, unlinking, and renaming files) will
ing (a.k.a. write-ahead logging) to record relevant infor-
beunexpectedlylost.
mation (filesystem metadata and/or user data) about pend-
ing updates into what we term an s-log [67,68]; if a later 2.3 SeparateP-crashRecoveryfromS-crashRecovery
s-crashoccurs,thefilesystemutilizesthes-logtorecoverthe In this work, we advocate for a separate p-crash recovery
filesystemtoaconsistentstate. Ofcourse, othertechniques mechanisminadditiontotraditionals-crashrecovery. Such
exist [37,44,56], but all share the goal of ensuring on-disk arecoveryleveragestheopportunityprovidedbyp-crashes:
statesareconsistent,ratherthanguaranteeingnodataloss. iftheservercanquicklyrestart,recover,andresumeserving
Another implication is that when the filesystem fails, all requests, availability increases. With fast p-crash recovery,
applicationsrunningonthesystemalsocrash. Traditionals- applicationsmightnotnoticethatthefilesystemhascrashed.
crash recovery only ensures that the filesystem is returned The benefits of p-crash recovery are manifold. First, ap-
to a consistent state, assuming that applications lose their plicationscancontinuerunningwithbettercorrectnessguar-
progress. Since filesystems buffer updates in memory for antees than those provided by s-crash recovery, achieving
performance [45], many data and metadata updates are not transparent recovery. A microkernel offers the advantage
persistedatanyinstant,resultinginthelossofrecentupdates that filesystem applications do not lose their progress. For
duringans-crash. example,userapplicationsdonotneedtorestarttheirjobsor
Traditionals-crashrecoverycanalsobeslow.Approaches performmanualrecoveries,whichcanbeerror-prone[50].
basedonfull-diskscans(suchasfsck[44])areprohibitively Second, filesystem failures and p-crashes occur fre-
slow [40], as they must scan all filesystem metadata to fix quently[38], whereaspowerfailuresarerelativelyrare[16,
inconsistencies. More modern approaches (e.g., journal- 24]. Whilemoderncloudenvironmentsaredesignedtohan-
ing[51,67])arebetter,withperformanceproportionaltothe dle power failures, these solutions are complex, involving
sizeofthelog(ratherthantheentirefilesystemdiskspace). failover with sophisticated protocols [48]. Delegating a p-
crashtoaglobalfailurescenarioisnotonlyunnecessarybut
2.2 MicrokernelFilesystemFailure⇒ProcessCrash alsoincreasestherisksofsevereissuesfromfailoverinvoked
A microkernel filesystem exhibits a different crash model: byans-crash[24]. Separatingp-crashrecoveryfroms-crash
the process crash (or p-crash for short). In this case, the recoveryreducesthesecomplexitiesandpotentialrisks.
filesystemservergoesdownafterafailure,buttherestofthe Third, p-crash recovery can take advantage of another
systemremainsupandrunning. microkernel architecture’s benefit: restarting the filesystem
2 23rd USENIX Conference on File and Storage Technologies USENIX Association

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
AnankeuFS uFS- Mem- Rio[10] Other- TxIPC[33] missestheopportunitiesandbenefitsofp-crashrecovery.
Sync brane[63] world[13]
RecoverStateGap Second, one might consider a client-side recovery mech-
LowPerf.Impact anism, where the client is in charge of the state gap (e.g.,
MemoryCorruption
byretrying). However,thisrequirestheapplicationtotrack
RobustRestart
PromptDetection the state gap, which is complex because the client must be
Table1: QualitativeComparisonwithRelevantSystems. notified whenever the server persists any of its state (e.g.,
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
Figure 2: Illustration of P-Crash Recovery in Ananke. process (read-only access). To protect against corruption,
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
Figure 3: P-log Design. (a) A P-log entry. (b) P-log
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

## 5 Evaluation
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
Table 2 reports the 3,373 cases where the faults manifest like creat/mkdir [63]. For the copy workload that involves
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
Figure9:MemoryUsage(LevelDB).In(c),theamountofBaselineMemincludes:oneisthedifferencebetweentheamountof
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
Figure9(b)illustratesthetrade-offbetweenthemaximum p-crash point. All approaches recover in less than 400ms,
size allocated to the p-log and performance for LevelDB- sincekernel-coordinatedspeculativerestartoverlapsthe2.9
Load. Weconsidertwoformsofgarbagecollection,bothof seconds to rebuild the device connection with running the
whicharetriggeredwhenthep-logreachesathreshold:GC- workload.
NoSync which returns if no p-log entries can be reclaimed; For uFS, recovery time is relatively constant. Note that
GC-Sync, whichtriggersabackgroundsyncifnop-logen- even though uFS restarts, the currently-running application
tries were reclaimed. For both types of garbage collection, may not be able to usefully continue. uFS sees a jump in
LevelDBthroughputisunacceptablylowifthep-logthresh- recovery time after a sync is performed (CpDir w/ sync at
oldistoosmall. GC-Syncenablesasmallerp-logtobeused 20K ops) because more operations exist in the s-log. The
withacceptableperformancecomparedtoGC-NoSync(e.g., verysmallincreaseinrecoverytimeforotherworkloadsas
0.65MB instead of 0.85MB), but slightly reduces LevelDB theymakemoreprogressoccursbecausethekernelmustde-
12 23rd USENIX Conference on File and Storage Technologies USENIX Association
)BM(
egasU
yromeM
gol-p
)ces/qer(
tuphguorhT
)sm(
ycnetaL
)sm(
ycnetaL
)sm(
ycnetaL

<!-- PAGE 14 -->
stroy a larger uFS address space. For uFS-Sync, recovery filesystem data is in persistent memory. Sinnce Rio’s file
time increases as the applications run longer because every cacheessentiallyfunctionsaspersistentmemoryusedbythe
operation is persisted to the s-log; the time for recovery is restartedOS,memorycorruptioncannotbeoverlooked.
minimalattheendafteruFS-Syncperformsans-logcheck- Ananke is also similar to efforts such as microreboot [7]
point(markedbythelastverticalline). andRx[52]. However,microrebooting[7]requiresapplica-
Finally,therecoverytimeofAnankeisdirectlyrelatedto tionstobedesignedinacrash-onlyfashion,whereimportant
thenumberofoperationsinthep-log. Thesizeofthep-log state must be saved in a separate data store (e.g., a transac-
isreducedwhentheapplicationcallsfsyncorabackground tional database). A crash-only filesystem will incur signifi-
syncisperformed,asillustratedinCpDirwhenabackground cantoverheadwithlargeamountofdata.Rx[52]makessev-
sync is performed at the first vertical line and in LevelDB- eralretryingattemptsfromacheckpointbyalteringvarious
Load periodically with foreground syncs. While recovery environmentalfactorswhilereplaying;whole-systemcheck-
maybefasterinuFSoruFS-Sync,recoverytimeinAnanke pointingwithmultipleversionsiscostlyforafilesystem.
is bounded by the maximum size of the p-log and remains Effortshavebeenmadetomakeoperatingsystemkernels
less than 400ms even for write-intensive workload with no morerobusttofailures. Nooks[64]andShadowDriver[65]
fsyncs. weredesignedtorecoverthekernelfromacomponent(i.e.,
driver) crash. Recovery Domain [32] provides request-
6 RelatedWork
oriented(e.g.,asystemcall)recoveryfortheOSkernel,but
Hardware and Software Faults. Real-world faults assumesthatafault’sinfluenceislimitedtoasinglerequest
and studies motivate transparent filesystem recovery and withoutaffectingtherestofthekernel. Otherworld[13]mi-
Ananke. Hardwarecorruptionisreal. ThestudyofDRAM crorebootsthemonolithicOSkernelandreusestheapplica-
and SRAM faults [61] revealed that hardware-based re- tion’s address space in the new kernel; it risks reusing cor-
silience techniques (e.g., ECC) cannot perfectly detect and ruptedmemory. Anankeonlyreusesthetrustedp-log.
repair the hardware faults, resulting in unpredictable unde- Somepreviousworkonmicrokernelsaddsfault-tolerance
tectederrors(e.g.,corruptions)forsoftwaresystemstohan- machinery [3,33,66]. CuriOS [12] stores service states in
dle. Unfortunately,usersmaynotadoptDRAMwithstrong clients’addressspaceswithvirtualmemorybasedprotection
hardware protections due to cost [73]. More recently, Al- tosurviveaservicecrash;however,thememorypermissions
ibaba [70], Google [22] and Meta [14] reported that CPU andprocessisolationincursignificantoverhead. OSIRIS[3]
corefaultscanleadtosilentdatacorruption. and TxIPC [33] incorporate instruction-level undo logs to
Softwarebugsarealsoprevalent,oftencausingcrashesor roll back problematic in-flight requests but cannot handle
memorycorruption. Luetal.[38]foundthataround20%of badstates(e.g.,corruption)thatoccurredearlierthanthein-
bugsleadtomachinecrashesintheirstudyofLinuxkernel flightrequest. Rust-basedmicrokernelssuchasRedleaf[46]
filesystempatches. Datacorruptionaccountsforthelargest andTheseus[5]providefaultrecovery, buttheyarenotyet
percentage (40%) of bug consequences, although it is un- matureenoughtosupportPOSIX-compliantfilesystems.
clear how many of these bugs cause in-memory corruption. 7 Conclusion
Bugs are also common in the Linux memory management
Wepresentedthedesign,implementation,andevaluationof
subsystem,resultinginasignificantnumberofcrashes[23].
Ananke. Through thorough experimentation, we demon-
Fault Tolerant Systems. Filesystem fault tolerance can be
stratedthatAnankehandlesawiderangeoffaultsandrecov-
improvedbyenhancingdetectiontofailfast.Recon[18]and
ers transparently underneath running applications. Ananke
WAFL [31] both check in-memory filesystem structures to
does so while providing high performance in the common
detectsemanticviolationswhencommittingupdatestodisk;
case,thusshowingthatfaulttolerancedoesnotneedtoincur
theyarecomplementarytoAnanke.
excessivecosts.
Previous works also attempt to recover from kernel
8 Acknowledgement
filesystem crashes. Membrane [63] introduces a restart-
ingframeworkforkernelfilesystemsthatusessophisticated WethankAngelaDemkeBrown(shepherd)andtheanony-
techniques to unwind the threads, unmount the filesystems, mousreviewersfortheircomments,whichgreatlyimproved
and replay logged operations. Yet, it requires additional ourpaper.WethankSwaminathanSundararamanandSriram
flushinginthecommonpath;italsodoesnotfullyleveragea Subramanian for discussion on Membrane. This material
cleanaddress-spaceandisvulnerabletomemorycorruption. was supported by funding from NSF grant CNS-2402859,
Riofilecache[10]preservesthekernelfilecacheanden- Microsoft, andInfluxdata. JingLiuwaspartiallysupported
ablesanautomaticwarmrebootwhentheOSkernelcrashes; byaMetaPhDFellowship.Anyopinions,findings,andcon-
Rio cannot recover when semantic states in the cache are clusions or recommendations expressed in this material are
corrupted before the crash. Nova-Fortis [71] is a kernel thoseoftheauthorsandmaynotreflecttheviewsofNSFor
NVM filesystem that tolerates the corruption of NVM de- otherinstitutions.
vices,highlightingtheproblemofmemorycorruptionwhen
USENIX Association 23rd USENIX Conference on File and Storage Technologies 13

<!-- PAGE 15 -->
References [10] Peter M. Chen, Wee Teck Ng, Subhachandra Chan-
dra, Christopher Aycock, Gurushankar Rajamani, and
David Lowell. The Rio File Cache: Surviving Op-
[1] pthread mutexattr setrobust(3). ,2024.
erating System Crashes. In Proceedings of the 7th
[2] David F. Bacon. Detection and Prevention of Silent InternationalConferenceonArchitecturalSupportfor
DataCorruptioninanExabyte-scaleDatabaseSystem. ProgrammingLanguagesandOperatingSystems(AS-
InThe18thIEEEWorkshoponSiliconErrorsinLogic PLOSVII),Cambridge,MA,October1996.
SystemEffects,2022.
[11] D.R.CheritonandW.Zwaenepoel. ThedistributedV
[3] KoustubhaBhat, DirkVogt, ErikvanderKouwe, Ben kernelanditsperformancefordisklessworkstations.In
Gras, Lionel Sambuc, Andrew S. Tanenbaum, Her- Proceedingsofthe9thACMSymposiumonOperating
bert Bos, and Cristiano Giuffrida. Osiris: Efficient SystemPrinciples(SOSP’83),pages129–140,Bretton
and consistent recovery of compartmentalized operat- Woods,NewHampshire,October1983.
ing systems. In 2016 46th Annual IEEE/IFIP Inter-
[12] Francis M. David, Ellick M. Chan, Jeffrey C. Carlyle,
national Conference on DependableSystems andNet-
andRoyH.Campbell. CuriOS:ImprovingReliability
works(DSN),pages25–36,2016.
throughOperatingSystemStructure.InProceedingsof
[4] Srivatsa S. Bhat, Rasha Eqbal, Austin T. Clements, the 8th Symposium on Operating Systems Design and
M. Frans Kaashoek, and Nickolai Zeldovich. Scaling Implementation(OSDI’08),SanDiego,CA,December
aFileSystemtoManyCoresUsinganOperationLog. 2008.
InProceedingsofthe26thACMSymposiumonOper-
ating Systems Principles (SOSP ’17), Shangai, China, [13] Alex Depoutovitch and Michael Stumm. Otherworld:
October2017. Giving applications a chance to survive os kernel
crashes. In Proceedings of the 5th European Con-
[5] Kevin Boos, Namitha Liyanage, Ramla Ijaz, and Lin
ference on Computer Systems (EuroSys ’10), Paris,
Zhong. Theseus: an Experiment in Operating System
France,April2010.
StructureandStateManagement.InProceedingsofthe
14th USENIX Conference on Operating Systems De- [14] Harish Dattatraya Dixit, Sneha Pendharkar, Matt
sign and Implementation (OSDI ’20), Virtual Confer- Beadon, Chris Mason, Tejasvi Chakravarthy, Bharath
ence,November2020. Muthiah, and Sriram Sankar. Silent Data Corruptions
atScale. CoRR,abs/2102.11245,2021.
[6] MikeBurrows. TheChubbyLockServiceforLoosely-
CoupledDistributedSystems.InProceedingsofthe7th
[15] Dmitry Duplyakin, Robert Ricci, Aleksander Mar-
Symposium on Operating Systems Design and Imple-
icq, Gary Wong, Jonathon Duerig, Eric Eide, Leigh
mentation(OSDI’06),Seattle,WA,November2006.
Stoller, Mike Hibler, David Johnson, Kirk Webb,
AdityaAkella,KuangchingWang,GlennRicart,Larry
[7] George Candea, Shinichi Kawamoto, Yuichi Fujiki,
Landweber, Chip Elliott, Michael Zink, Emmanuel
Greg Friedman, and Armando Fox. Microreboot – A
Cecchet, Snigdhaswin Kar, and Prabodh Mishra. The
TechniqueforCheapRecovery. InProceedingsofthe
design and operation of CloudLab. In Proceedings of
6th Symposium on Operating Systems Design and Im-
the USENIX Annual Technical Conference (USENIX
plementation(OSDI’04),SanFrancisco,CA,Decem-
’19),Renton,WA,July2019.
ber2004.
[8] DongjieChen,YanyanJiang,ChangXu,XiaoxingMa, [16] Daniel Ford, Franc¸ois Labelle, Florentina I. Popovici,
and Jian Lu. Testing file system implementations on Murray Stokely, Van-Anh Truong, Luiz Barroso, Car-
layered models. In Proceedings of the ACM/IEEE rieGrimes,andSeanQuinlan. AvailabilityinGlobally
42nd International Conference on Software Engineer- DistributedStorageSystems. InProceedingsofthe9th
ing,ICSE’20,Seoul,SouthKorea,2020. Symposium on Operating Systems Design and Imple-
mentation (OSDI ’10), Vancouver, Canada, December
[9] Haibo Chen, Xie Miao, Ning Jia, Nan Wang, Yu Li, 2010.
Nian Liu, Yutao Liu, Fei Wang, Qiang Huang, Kun
Li,HongyangYang,HuiWang,JieYin,YuPeng,and [17] Christopher Frost, Mike Mammarella, Eddie Kohler,
Fengwei Xu. Microkernel goes general: Performance AndrewdelosReyes,ShantHovsepian,AndrewMat-
andcompatibilityintheHongMengproductionmicro- suoka,andLeiZhang.GeneralizedFileSystemDepen-
kernel. In Proceedings of the 16th USENIX Confer- dencies.InProceedingsofthe21stACMSymposiumon
enceonOperatingSystemsDesignandImplementation OperatingSystemsPrinciples(SOSP’07),pages307–
(OSDI’24),SantaClara,CA,July2024. 320,Stevenson,WA,October2007.
14 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 16 -->
[18] Daniel Fryer, Kuei Sun, Rahat Mahmood, Ting- [28] Antoine Kaufmann, Tim Stamler, Simon Peter,
hao Cheng, Shaun Benjamin, Ashvin Goel, and An- Naveen Kr. Sharma, Arvind Krishnamurthy, and
gela Demke Brown. Recon: Verifying File System Thomas Anderson. TAS: TCP Acceleration as an OS
Consistency at Runtime. In Proceedings of the 10th Service. In Proceedings of the EuroSys Conference
USENIXSymposiumonFileandStorageTechnologies (EuroSys’19),Dresden,Germany,March2019.
(FAST’12),SanJose,CA,February2012.
[29] SeulbaeKim,MengXu,SanidhyaKashyap,Jungyeon
[19] Per Brinch Hansen. The Nucleus of a Multipro- Yoon, Wen Xu, and Taesoo Kim. Finding Seman-
gramming System. Communications of the ACM, tic Bugs in File Systems with an Extensible Fuzzing
13(4):238–241,April1970. Framework. In Proceedings of the 26th ACM Sympo-
siumonOperatingSystemsPrinciples(SOSP’19),On-
[20] Jorrit N. Herder, Herbert Bos, Ben Gras, Philip Hom-
tario,Canada,October2019.
burg, and Andrew S. Tanenbaum. Construction of a
HighlyDependableOperatingSystem. InProceedings [30] GerwinKlein,KevinElphinstone,GernotHeiser,June
of the 6th European Dependable Computing Confer- Andronick, David Cock, Philip Derrin, Dhammika
ence,October2006. Elkaduwe, Kai Engelhardt, Michael Norrish, Rafal
Kolanski, Thomas Sewell, Harvey Tuch, and Simon
[21] DanHildebrand. Anarchitecturaloverviewofqnx. In Winwood. seL4: FormalVerificationofanOSKernel.
USENIXWorkshoponMicrokernelsandOtherKernel InProceedingsofthe22ndACMSymposiumonOper-
Architectures,pages113–126.Citeseer,1992. ating Systems Principles (SOSP ’09), Big Sky, Mon-
tana,October2009.
[22] Peter H. Hochschild, Paul Turner, Jeffrey C. Mogul,
Rama Govindaraju, Parthasarathy Ranganathan, [31] Harendra Kumar, Yuvraj Patel, Ram Kesavan, and
David E. Culler, and Amin Vahdat. Cores That Don’t SumithMakam. Highperformancemetadataintegrity
Count. InProceedingsoftheWorkshoponHotTopics protectionintheWAFLCopy-on-Writefilesystem. In
in Operating Systems (HOTOS ’21), Ann Arbor, Proceedings of the 15th USENIX Conference on File
Michigan,June2021. andStorageTechnologies(FAST’17),SantaClara,CA,
February2017.
[23] Jian Huang, Moinuddin K. Qureshi, and Karsten
Schwan. An Evolutionary Study of Linux Memory [32] Andrew Lenharth, Vikram S. Adve, and Samuel T.
ManagementforFunandProfit. InProceedingsofthe King. Recovery Domains: An Organizing Principle
USENIXAnnualTechnicalConference(USENIX’16), for Recoverable Operating Systems. In Proceedings
Denver,CO,June2016. of the 14th International Conference on Architectural
Support for Programming Languages and Operating
[24] Lexiang Huang, Matthew Magnusson, Abishek Ban-
Systems(ASPLOSXIV),WA,DC,March2009.
galoreMuralikrishna,SalmanEstyak,RebeccaIsaacs,
Abutalib Aghayev, Timothy Zhu, and Aleksey Chara- [33] Wentai Li, Jinyu Gu, Nian Liu, and Binyu Zang.
pko. Metastable Failures in the Wild. In Proceedings Efficiently recovering stateful system components of
ofthe16thUSENIXConferenceonOperatingSystems multi-servermicrokernels. In2021IEEE41stInterna-
DesignandImplementation(OSDI’22),Carlsbad,CA, tional Conference on Distributed Computing Systems
July2022. (ICDCS),pages494–505,2021.
[25] Google Inc. Google Benchmark: Preventing Op- [34] Jochen Liedtke. Improving ipc by kernel design. In
timization. https://github.com/google/ Proceedings of the 14th ACM Symposium on Operat-
benchmark/blob/main/docs/user_guide. ing Systems Principles (SOSP ’93), Asheville, North
md#preventing-optimization. Carolina,December1993.
[26] Intel. Intelligent Storage Acceleration Library. [35] Jing Liu, Xiangpeng Hao, Andrea Arpaci-Dusseau,
https://github.com/intel/isa-l,2023. Remzi Arpaci-Dusseau, and Tej Chajed. Shadow
filesystems:Recoveringfromfilesystemruntimeerrors
[27] Robert Kallman, Hideaki Kimura, Jonathan Natkins,
viarobustalternativeexecution. InProceedingsofthe
AndrewPavlo,AlexanderRasin,StanleyZdonik,Evan
16thACMWorkshoponHotTopicsinStorageandFile
P. C. Jones, Samuel Madden, Stonebraker Michael,
Systems,HotStorage’24,pages15–22,2024.
Yang Zhang, John Hugg, and Daniel J. Abadi. H-
store: A high-performance, distributed main memory [36] Jing Liu, Anthony Rebello, Yifan Dai, Chenhao Ye,
transaction processing system. Proc. VLDB Endow., Sudarsun Kannan, Andrea C. Arpaci-Dusseau, and
1(2):1496–1499,aug2008. Remzi H. Arpaci-Dusseau. Scale and Performance in
USENIX Association 23rd USENIX Conference on File and Storage Technologies 15

<!-- PAGE 17 -->
aFilesystemSemi-Microkernel. InProceedingsofthe [46] Vikram Narayanan, Tianjiao Huang, David Detweiler,
27thACMSymposiumonOperatingSystemsPrinciples Dan Appel, Zhaofeng Li, Gerd Zellweger, and An-
(SOSP’21),VirtualEvent,Germany,October2021. ton Burtsev. RedLeaf: Isolation and Communication
in a Safe Operating System. In Proceedings of the
[37] R. Lorie. Physical Integrity in a Large Segmented
14th USENIX Conference on Operating Systems De-
Database. ACM Transactions on Databases, 2(1):91–
sign and Implementation (OSDI ’20), Virtual Confer-
104,1977.
ence,November2020.
[38] Lanyue Lu, Andrea C. Arpaci-Dusseau, Remzi H.
[47] Neha Narula, Cody Cutler, Eddie Kohler, and Robert
Arpaci-Dusseau, andShanLu. AStudyofLinuxFile
Morris. PhasereconciliationforcontendedIn-Memory
SystemEvolution. InProceedingsofthe11thUSENIX
transactions. InProceedingsofthe11thSymposiumon
Symposium on File and Storage Technologies (FAST
OperatingSystemsDesignandImplementation(OSDI
’13),SanJose,CA,February2013.
’14),Broomfield,CO,October2014.
[39] Lanyue Lu, Yupu Zhang, Thanh Do, Samer Al-
[48] Andrew Newell, Dimitrios Skarlatos, Jingyuan Fan,
Kiswany, Andrea C. Arpaci-Dusseau, and Remzi H.
Pavan Kumar, Maxim Khutornenko, Mayank Pundir,
Arpaci-Dusseau. Physical Disentanglement in a
Yirui Zhang, Mingjun Zhang, Yuanlai Liu, Linh Le,
Container-Based File System. In Proceedings of the
Brendon Daugherty, Apurva Samudra, Prashasti Baid,
11thSymposiumonOperatingSystemsDesignandIm-
James Kneeland, Igor Kabiljo, Dmitry Shchukin, An-
plementation (OSDI ’14), Broomfield, CO, October
dre Rodrigues, Scott Michelson, Ben Christensen,
2014.
Kaushik Veeraraghavan, and Chunqiang Tang. RAS:
[40] AoMa,ChrisDragga,AndreaC.Arpaci-Dusseau,and Continuously Optimized Region-Wide Datacenter Re-
RemziH.Arpaci-Dusseau.ffsck:TheFastFileSystem source Allocation. In Proceedings of the 27th ACM
Checker. In Proceedings of the 11th USENIX Sympo- Symposium on Operating Systems Principles (SOSP
siumonFileandStorageTechnologies(FAST’13),San ’21),VirtualEvent,Germany,October2021.
Jose,CA,February2013.
[49] Edmund B. Nightingale, John R. Douceur, and Vince
[41] Michael Marty, Marc de Kruijf, Jacob Adriaens, Orgovan. Cycles, Cells and Platters: An Empirical
Christopher Alfeld, Sean Bauer, Carlo Contavalli, AnalysisofHardwareFailuresonaMillionConsumer
Mike Dalton, Nandita Dukkipati, William C. Evans, PCs. In Proceedings of the EuroSys Conference (Eu-
Steve Gribble, Nicholas Kidd, Roman Kononov, Gau- roSys’11),Salzburg,Austria,April2011.
tam Kumar, Carl Mauer, Emily Musick, Lena Ol-
[50] Thanumalayan Sankaranarayana Pillai, Vijay Chi-
son, MikeRyan, ErikRubow, KevinSpringborn, Paul
dambaram, Ramnatthan Alagappan, Samer Al-
Turner, Valas Valancius, Xi Wang, and Amin Vahdat.
Kiswany, Andrea C. Arpaci-Dusseau, and Remzi H.
Snap: aMicrokernelApproachtoHostNetworking. In
Arpaci-Dusseau. All File Systems Are Not Created
Proceedings of the 26th ACM Symposium on Operat-
Equal: On the Complexity of Crafting Crash-
ing Systems Principles (SOSP ’19), Ontario, Canada,
Consistent Applications. In Proceedings of the 11th
October2019.
Symposium on Operating Systems Design and Im-
[42] Avantika Mathur, Mingming Cao, Suparna Bhat- plementation (OSDI ’14), Broomfield, CO, October
tacharya,AlexTomasAndreasDilgeand,andLaurent 2014.
Vivier. The New Ext4 filesystem: Current Status and
[51] Vijayan Prabhakaran, Andrea C. Arpaci-Dusseau, and
FuturePlans. InOttawaLinuxSymposium(OLS’07),
Remzi H. Arpaci-Dusseau. Analysis and Evolution
Ottawa,Canada,July2007.
of Journaling File Systems. In Proceedings of the
[43] PaulE.McKenney. Isparallelprogramminghard,and, USENIXAnnualTechnicalConference(USENIX’05),
ifso,whatcanyoudoaboutit?(releasev2023.06.11a), pages105–120,Anaheim,CA,April2005.
2023.
[52] Feng Qin, Joseph Tucek, Jagadeesan Sundaresan, and
[44] Marshall Kirk McKusick, Willian N. Joy, Samuel J. Yuanyuan Zhou. Rx: Treating Bugs As Allergies. In
Leffler, and Robert S. Fabry. Fsck - The UNIX File Proceedingsofthe20thACMSymposiumonOperating
SystemCheckProgram.UnixSystemManager’sMan- SystemsPrinciples(SOSP’05),Brighton,UK,October
ual-4.3BSDVirtualVAX-11Version,April1986. 2005.
[45] Jeffrey C. Mogul. A Better Update Policy. In Pro- [53] Richard Rashid, Avadis Tevanian, Michael Young,
ceedingsoftheUSENIXSummerTechnicalConference David Golub, Robert Baron, David Black, William
(USENIXSummer’94),Boston,MA,June1994. Bolosky, and Jonathan Chew. Machine-Independent
16 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 18 -->
Virtual Memory Management for Paged Uniprocessor [63] Swaminathan Sundararaman, Sriram Subramanian,
and Multiprocessor Architectures. In Proceedings of Abhishek Rajimwale, Andrea C Arpaci-Dusseau,
the2ndInternationalConferenceonArchitecturalSup- RemziHArpaci-Dusseau,andMichaelMSwift.Mem-
port for Programming Languages and Operating Sys- brane: Operating System Support for Restartable File
tems(ASPLOSIV),pages31–39,PaloAlto,CA,1987. Systems. ACMTransactionsonStorage(TOS),6(3):1–
30,2010.
[54] RichardF.RashidandGeorgeG.Robertson.Accent:A
communicationorientednetworkoperatingsystemker- [64] Michael M. Swift, Brian N. Bershad, and Henry M.
nel. InProceedingsofthe8thACMSymposiumonOp- Levy. Improving the Reliability of Commodity Oper-
eratingSystemsPrinciples(SOSP’81), PacificGrove, ating Systems. In Proceedings of the 19th ACM Sym-
CA,December1981. posium on Operating Systems Principles (SOSP ’03),
BoltonLanding,NewYork,October2003.
[55] Tom Ridge, David Sheets, Thomas Tuerk, Andrea
[65] Michael M. Swift, Brian N. Bershad, and Henry M.
Giugliano, Anil Madhavapeddy, and Peter Sewell.
Levy. Recoveringdevicedrivers. InProceedingsofthe
SibylFS:FormalSpecificationandOracle-BasedTest-
6th Symposium on Operating Systems Design and Im-
ing for POSIX and Real-World File Systems. In Pro-
plementation (OSDI ’04), pages 1–16, San Francisco,
ceedings of the 25th ACM Symposium on Operating
CA,December2004.
Systems Principles (SOSP ’15), Monterey, California,
October2015. [66] Andrew S Tanenbaum, Jorrit N Herder, and Herbert
Bos. Can we make operating systems reliable and se-
[56] MendelRosenblumandJohnOusterhout. TheDesign
cure? Computer,39(5):44–51,2006.
and Implementation of a Log-Structured File System.
ACMTransactionsonComputerSystems,10(1):26–52, [67] Stephen C. Tweedie. Journaling the Linux ext2fs File
February1992. System. In The Fourth Annual Linux Expo, Durham,
NorthCarolina,May1998.
[57] Jerome H Saltzer, David P Reed, and David D Clark.
[68] Stephen C. Tweedie. EXT3, Journaling File System.
End-to-end arguments in system design. ACM Trans-
olstrans.sourceforge.net/release/
actions on Computer Systems (TOCS), 2(4):277–288,
OLS2000-ext3/OLS2000-ext3.html, July
1984.
2000.
[58] Russel Sandberg. The Design and Implementation of
[69] User Requests Help to Restore Corrupted
the Sun Network File System. In Proceedings of the
Data due to WiredTiger Panic. Corrupt
1985 USENIX Summer Technical Conference, pages
Collections WT Panic ERROR. https:
119–130,Berkeley,CA,June1985.
//jira.mongodb.org/browse/SERVER-
[59] Bianca Schroeder, Eduardo Pinheiro, and Wolf-
32795?jql=text%20˜%20%22WT_PANIC%22,
2018.
Dietrich Weber. DRAM Errors in the Wild: A Large-
scaleFieldStudy.InProceedingsoftheEleventhInter-
[70] Shaobu Wang, Guangyan Zhang, Junyu Wei, Yang
nationalJointConferenceonMeasurementandModel-
Wang, Jiesheng Wu, and Qingchao Luo. Understand-
ing of Computer Systems, SIGMETRICS ’09, Seattle,
ingSilentDataCorruptionsinaLargeProductionCPU
WA,USA,2009. Population. In Proceedings of the 28th ACM Sym-
posium on Operating Systems Principles (SOSP ’23),
[60] SPDK Open-source Team. The Storage Performance
Koblenz,Germany,October2023.
DevelopmentKit. https://spdk.io/doc,2021.
[71] JianXu,LuZhang,AmirsamanMemaripour,Akshatha
[61] Vilas Sridharan, Nathan DeBardeleben, Sean Blan- Gangadharaiah, Amit Borase, Tamires Brito Da Silva,
chard, Kurt B. Ferreira, Jon Stearley, John Shalf, and Steven Swanson, and Andy Rudoff. NOVA-Fortis: A
SudhanvaGurumurthi. MemoryErrorsinModernSys- Fault-Tolerant Non-Volatile Main Memory File Sys-
tems: TheGood,TheBad,andTheUgly. InProceed- tem. In Proceedings of the 26th ACM Symposium
ingsofthe20thInternationalConferenceonArchitec- onOperatingSystemsPrinciples(SOSP’17),Shangai,
tural Support for Programming Languages and Oper- China,October2017.
ating Systems (ASPLOS ’15), Istanbul, Turkey, March
2015. [72] M. Young, A. Tevanian, R. Rashid, D. Golub, J. Ep-
pinger, J. Chew, W. Bolosky, D. Black, and R. Baron.
[62] SunMicrosystems. ZFS:Thelastwordinfilesystems. TheDualityofMemoryandCommunicationintheIm-
www.sun.com/2004-0914/feature/,2006. plementationofaMultiprocessorOperatingSystem.In
USENIX Association 23rd USENIX Conference on File and Storage Technologies 17

<!-- PAGE 19 -->
Proceedingsofthe11thACMSymposiumonOperating
Systems Principles (SOSP ’87), pages 63–76, Austin,
Texas,November1987.
[73] YupuZhang,AbhishekRajimwale,AndreaC.Arpaci-
Dusseau,RemziH.Arpaci-Dusseau. End-to-endData
IntegrityforFileSystems: AZFSCaseStudy. InPro-
ceedings of the 8th USENIX Symposium on File and
StorageTechnologies(FAST’10),SanJose,CA,Febru-
ary2010.
[74] AsmaeZiani. UnderstandingtheDifferencesbetween
Popular Operating Systems. https://medium.
com/@asmaeziani47/understanding-
the-differences-between-popular-
operating-systems-77aec4bdcddc,2023.
18 23rd USENIX Conference on File and Storage Technologies USENIX Association