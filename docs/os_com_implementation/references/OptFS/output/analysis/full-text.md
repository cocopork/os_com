# Extracted Text

<!-- PAGE 1 -->
Optimistic Crash Consistency
VijayChidambaram, ThanumalayanSankaranarayanaPillai,
AndreaC.Arpaci-Dusseau,RemziH.Arpaci-Dusseau
DepartmentofComputerSciences
UniversityofWisconsin,Madison
vijayc,madthanu,dusseau,remzi @cs.wisc.edu
{ }
Abstract the disk has received the request, not that the data has
beenwrittentothedisksurfacepersistently.
We introduce optimistic crash consistency, a new ap-
Out-of-order write completion, in particular, greatly
proach to crash consistency in journaling file systems.
complicates known techniques for recovering from sys-
Usinganarrayofnoveltechniques,wedemonstratehow
tem crashes. For example, modern journaling file sys-
to build an optimistic commit protocol that correctly
tems such as Linux ext3, XFS, and NTFS all carefully
recovers from crashes and delivers high performance.
orchestrateasequenceofupdatestoensurethatwritesto
We implement this optimistic approach within a Linux
mainfile-systemstructuresandthejournalreachdiskina
ext4 variant which we call OptFS. We introduce two
particularorder[22];copy-on-writefilesystemssuchas
newfile-systemprimitives,osync()anddsync(),that
LFS,btrfs,andZFSalsorequireorderingwhenupdating
decouple ordering of writes from their durability. We
certain structures. Without ordering, most file systems
show through experiments that OptFS improves perfor-
cannotensurethatstatecanberecoveredafteracrash[6].
mance for many workloads, sometimes by an order of
Write ordering is achieved in modern drives via ex-
magnitude; we confirm its correctness through a series
pensive cache flush operations [30]; such flushes cause
of robustness tests, showing it recovers to a consistent
all buffered dirty data in the drive to be written to the
state after crashes. Finally, we show that osync() and
surface(i.e.,persisted)immediately. ToensureAiswrit-
dsync() are useful in atomic file system and database
ten before B, a client issues the write to A, and then a
updatescenarios,bothimprovingperformanceandmeet-
cacheflush;whentheflushreturns,theclientcansafely
ingapplication-levelconsistencydemands.
assume that A reached the disk; the write to B can then
besafelyissued,knowingitwillbepersistedafterA.

## 1 Introduction
Unfortunately,cacheflushingisexpensive,sometimes
Modern storage devices present a seemingly innocuous prohibitively so. Flushes make I/O scheduling less effi-
interfacetoclients. Toreadablock,onesimplyissuesa cient, as the disk has fewer requests to choose from. A
low-levelreadcommandandspecifiestheaddressofthe flushalsounnecessarilyforcesallpreviouswritestodisk,
block (or set of blocks) to read; when the disk finishes whereastherequirementsoftheclientmaybelessstrin-
theread, itistransferredintomemoryandanyawaiting gent. In addition, during a large cache flush, disk reads
clients notified of the completion. A similar process is may exhibit extremely long latencies as they wait for
followedforwrites. pending writes to complete [26]. Finally, flushing con-
flates ordering and durability; if a client simply wishes
Unfortunately,theintroductionofwritebuffering[28]
toorder one writebeforeanother, forcingthefirstwrite
inmoderndisksgreatlycomplicatesthisapparentlysim-
todiskisanexpensivemannerinwhichtoachievesuch
ple process. With write buffering enabled, disk writes
anend. Inshort,theclassicapproachofflushingispes-
maycompleteoutoforder,asasmartdiskschedulermay
simistic; itassumesacrashwilloccurandgoestogreat
reorderrequestsforperformance[13,24,38];further,the
lengths to ensure that the disk is never in an inconsis-
notificationreceivedafterawriteissueimpliesonlythat
tent state via flush commands. The poor performance
thatresultsfrompessimismhasledsomesystemstodis-
ableflushing, apparently sacrificingcorrectnessforper-
Permissiontomakedigitalorhardcopiesofpartorallofthisworkfor
personalorclassroomuseisgrantedwithoutfeeprovidedthatcopies formance; for example, the Linux ext3 default configu-
arenotmadeordistributedforprofitorcommercialadvantageandthat rationdidnotflushcachesformanyyears[8].
copiesbearthisnoticeandthefullcitationonthefirstpage.Copyrights
Disablingflushesdoesnotnecessarilyleadtofilesys-
forthird-partycomponentsofthisworkmustbehonored.Forallother
uses,contacttheOwner/Author. tem inconsistency, but rather introduces it as a possibil-
ity. Werefertosuchanapproachasprobabilisticcrash
CopyrightisheldbytheOwner/Author(s). consistency,inwhichacrashmightleadtofilesystemin-
SOSP’13,Nov.3–6,2013,Farmington,Pennsylvania,USA.
consistency,dependingonmanyfactors,includingwork-
ACM978-1-4503-2388-8/13/11.
http://dx.doi.org/10.1145/2517349.2522726 load,systemanddiskparameters,andtheexacttimingof
228

<!-- PAGE 2 -->
thecrashorpowerloss.Inthispaper,oneofourfirstcon- enables application-level consistency at high perfor-
tributionsisthecarefulstudyofprobabilisticcrashcon- mance. OptFS introduces two new file-system primi-
sistency,whereinweshowwhichexactfactorsaffectthe tives: osync(),whichensuresorderingbetweenwrites
odds that a crash will leave the file system inconsistent but only eventual durability, and dsync(), which en-
(§3).Weshowthatforsomeworkloads,theprobabilistic suresimmediatedurabilityaswellasordering.
approachrarelyleavesthefilesysteminconsistent. We show how these primitives provide a useful base
Unfortunately, a probabilistic approach is insufficient on which to build higher-level application consistency
for many applications, where certainty in crash recov- semantics (§7). Specifically, we show how a document
ery is desired. Indeed, we also show, for some work- editing application can use osync() to implement the
loads, that the chances of inconsistency are high; to atomicupdateofafile(viaacreateandthenatomicre-
realize higher-level application-level consistency (i.e., name), and how the SQLite database management sys-
something a DBMS might desire), the file system must temcanusefile-systemprovidedorderingtoimplement
provide something more than probability and chance. ordered transactions with eventual durability. We show
Thus, in this paper, we introduce optimistic crash con- that these primitives are sufficient for realizing useful
sistency, a new approach to building a crash-consistent application-levelconsistencyathighperformance.
journaling file system (§4). This optimistic approach Of course, the optimistic approach, while useful in
takes advantage of the fact that in many cases, ordering many scenarios, is not a panacea. If an application
can be achieved through other means and that crashes requires immediate, synchronous durability (instead of
are rare events (similar to optimistic concurrency con- eventual,asynchronousdurabilitywithconsistentorder-
trol[12,16]). However,realizingconsistencyinanopti- ing), an expensive cache flush is still required. In this
misticfashionisnotwithoutchallenge;wethusdevelop case, applications can use dsync() to request durabil-
arangeofnoveltechniques,includinganewextensionof ity (as well as ordering). However, by decoupling the
the transactional checksum [23] to detect data/metadata durabilityofwritesfromtheirordering,OptFSprovides
inconsistency,delayedreuseofblockstoavoidincorrect ausefulmiddleground,thusrealizinghighperformance
dangling pointers, and a selective data journaling tech- andmeaningfulcrashconsistencyformanyapplications.
niquetohandleblockoverwritecorrectly. Thecombina-
2 Pessimistic Crash Consistency
tion of these techniques leads toboth high performance
and deterministic consistency; in the rare event that a
Tounderstandtheoptimisticapproachtojournaling,we
crash does occur, optimistic crash consistency either
first describe standard pessimistic crash consistency in
avoids inconsistency by design or ensures that enough
journaling file systems. To do so, we describe the nec-
information is present on the disk to detect and discard
essarydisksupport(i.e.,cache-flushingcommands)and
improperupdatesduringrecovery.
detailsonhowsuchcrashconsistencyoperates. Wethen
Wedemonstratethepowerofoptimisticcrashconsis- demonstrate the negative performance impact of cache
tency through the design, implementation, and analysis flushingduringpessimisticjournaling.
oftheoptimisticfilesystem(OptFS).OptFSbuildsupon
2.1 DiskInterface
the principles of optimistic crash consistency to imple-
ment optimistic journaling, which ensures that the file Forthepurposesofthisdiscussion,weassumethepres-
system is kept consistent despite crashes. Optimistic ence of a disk-level cache flush command. In the ATA
journaling is realized as a set of modifications to the family of drives, this is referred to as the “flush cache”
Linuxext4filesystem,butalsorequiresaslightchange command; in SCSI drives, it is known as “synchronize
inthediskinterfacetoprovidewhatwerefertoasasyn- cache”. Bothoperationshavesimilarsemantics,forcing
chronousdurabilitynotification,i.e.,anotificationwhen all pending dirty writes in the disk to be written to the
awriteispersistedinadditiontowhenthewritehassim- surface. Notethataflushcanbeissuedasaseparatere-
plybeenreceivedbythedisk. Wedescribethedetailsof quest,oraspartofawritetoagivenblockD;inthelatter
ourimplementation(§5)andstudyitsperformance(§6), case,pendingwritesareflushedbeforethewritetoD.
showing that for a range of workloads, OptFS signifi- Some finer-grained controls also exist. For exam-
cantly outperforms classic Linux ext4 with pessimistic ple, “force unit access” (FUA) commands read or write
journaling, and showing that OptFS performs almost around the cache entirely. FUAs are often used in tan-
identically to Linux ext4 with probabilistic journaling dem with flush commands; for example, to write A be-
whileensuringcrashconsistency. foreB,buttoalsoensurethatbothAandBaredurable,a
Central to the performance benefits of OptFS is clientmightwriteA,thenwriteBwithbothcacheflush-
the separation of ordering and durability. By allow- ing and FUA enabled; this ensures that when B reaches
ing applications to order writes without incurring a thedrive,A(andotherdirtydata)willbeforcedtodisk;
disk flush, and request durability when needed, OptFS subsequently,BwillbeforcedtodiskduetotheFUA.
229

<!-- PAGE 3 -->
2.2 PessimisticJournaling tem crash (or power loss) would leave that transaction
in a seemingly committed state but with garbage con-
Given the disk interface described above, we now de-
tents. Bycomputingachecksumovertheentiretransac-
scribehowajournalingfilesystemsafelycommitsdata
tion and placing its value inJ , the writes to J and J
todiskinordertomaintainconsistencyintheeventofa C M C
canbeissuedtogether,improvingperformance;withthe
systemcrash. Webaseourdiscussiononordered-mode
checksumpresent,crashrecoverycanavoidreplayofim-
Linux ext3 and ext4 [34,35], though much of what we
properlycommittedtransactions.Withthisoptimization,
sayisapplicabletootherjournalingfilesystemssuchas
theorderingisD J J M (wherethebaroverthe
SGI XFS [32], Windows NTFS [27], and IBM JFS [3]. M C
→ | →
journalupdatesindicatestheirprotectionviachecksum).
In ordered mode, file-system metadata is journaled to
Interestingly,thesetwooptimizationsdonotcombine,
maintainitsconsistency;dataisnotjournaled,aswriting
i.e., DJ J M is not correct; if the file system is-
eachdatablocktwicereducesperformancesubstantially. M C
| | →
sues D, J , and J together, it is possible that J and
When an application updates file-system state, either M C M
J reach the disk first. In this case, the metadata com-
metadata,userdata,or(often)bothneedtobeupdatedin C
mits before the data; if a crash occurs before the data
apersistentmanner. Forexample, whenauserappends
is written, an inode (or indirect block) in the commit-
ablocktoafile,anewdatablock(D)mustbewrittento
ted transaction could end up pointing to garbage data.
disk(atsomepoint);inaddition,variouspiecesofmeta-
Oddly, ext4 allows this situation with the “right” set of
data (M) must be updated as well, including the file’s
mountoptions.
inodeandabitmapmarkingtheblockasallocated.
Werefertotheatomicupdateofmetadatatothejour- Weshouldnotethatoneotherimportantorderingex-
nalasatransaction. BeforecommittingatransactionTx istsamongupdates,specificallytheorderbetweentrans-
tothejournal,thefilesystemfirstwritesanydatablocks actions; journaling file systems assume transactions are
(D) associated with the transaction to their final desti- committedtodiskinorder(i.e.,Tx i Tx i+1)[35]. Not
→
nations; writing data before transaction commit ensures following this ordering could lead to odd results during
thatcommittedmetadatadoesnotpointtogarbage. Af- crashrecovery. Forexample,ablockBcouldhavebeen
ter these data writes complete, the file system uses the freed in Tx i, and then reused in Tx i+1; in this case, a
journaltologmetadataupdates;werefertothesejournal crash after Tx i+1 committed but before Tx i did would
writesasJ .Afterthesewritesarepersisted,thefilesys- leadtoastatewhereBisallocatedtotwofiles.
M
temissuesawritetoacommitblock(J );whenthedisk Finally,andmostimportantly,wedrawattentiontothe
C
persists J , the transaction Tx is said to be committed. pessimistic nature of this approach. Whenever ordering
C
Finally,afterthecommit,thefilesystemisfreetoupdate isrequired,anexpensivecacheflushisissued,thusforc-
themetadatablocksinplace(M);ifacrashoccursduring ingallpendingwritestodisk,whenperhapsonlyasub-
this checkpointing process, the file system can recover setofthemneededtobeflushed. Inaddition,theflushes
simplybyscanningthejournalandreplayingcommitted areissuedeventhoughthewritesmayhavegonetodisk
transactions. Detailscanbefoundelsewhere[22,35]. in the correct order anyhow, depending on scheduling,
We thus have the following set of ordered writes that workload, and other details; flushes induce extra work
must take place: D before J before J before M, or that may not be necessary. Finally, and perhaps most
M C
more simply: D J J M. Note that D, J , harmful,isthefactthattheburdenofflushesisaddedde-
M C M
andM canreprese→ ntmo→ rethan→ asingleblock(inlarger spitethefactthatcrashesarerare,thusexactingaheavy
transactions), whereas J is always a single sector (for costinanticipationofanextremelyoccasionalevent.
C
the sake of write atomicity). To achieve this ordering,
2.3 FlushingPerformanceImpact
thefilesystemissuesacacheflushwhereverorderisre-
quired(i.e.,wherethereisa symbol). To better understand the performance impact of cache
→
Optimizationstothisprotocolhavebeensuggestedin flushing during pessimistic journaling, we now perform
theliterature,someofwhichhavebeenrealizedinLinux a simple experiment. Specifically, we run the Varmail
ext4. For example, some have noted that the ordering benchmarkatopLinuxext4,bothwithandwithoutcache
betweendataandjournaledmetadata(D J )issuper- flushing; with cache flushing enabled, we also enable
M
→
fluous; removing that ordering can sometimes improve transactionalchecksumstoseetheirperformanceimpact.
performance(DJ J M)[22]. Varmail is a good choice here as it simulates an email
M C
| → →
Others have suggested a “transactional check- server and includes many small synchronous updates to
sum”[23]whichcanbeusedtoremovetheorderingbe- disk, thus stressing the journaling machinery described
tweenthejournalmetadataandjournalcommit(J and above. The experimental setup for this benchmark and
M
J ). Inthenormalcase, thefilesystemcannotissueJ configurationisdescribedinmoredetailinSection6.
C M
andJ together,becausethedrivemightreorderthem;in From Figure 1, we can observe the following. First,
C
thatcase,J mighthitthediskfirst,atwhichpointasys- transactional checksums increase performance slightly,
C
230

<!-- PAGE 4 -->
Ext4
45 00 00 00 (No Flush) P inc= t W W = t 2- t 1
workload
3000
2000 Ext4 Ext4 1 2 5 3 4 6
1000 (Flush) (Flush+Checksum) t 1 t 2
0 t
workload
Figure1:TheCostofFlushing. Thefigureshowstheper-
formanceofFilebenchVarmailondifferentext4configurations.
Figure2: TheProbabilityofInconsistency(P inc). An
example of a window of vulnerability is shown. Blocks 1
Performanceincreases5Xwhenflushesaredisabled.
through6weremeanttobewritteninstrictordertodisk.How-
showing how removing a single ordering point (via a ever,block5(darkgray)iswrittenearly.Once5iscommitted,
checksum)canhelp.Second,andmostimportantly,there awindowofvulnerabilityexistsuntilblocks3and4(lightgray)
isavastperformanceimprovementwhencacheflushing arecommitted;acrashduringthistimewillleadtoobservable
is turned off, in this case nearly a factor of five. Given reordering. The probability of inconsistency is calculated by
dividingthetimespentinsuchawindow(i.e.,W =t t )by
this large performance difference, in some installations, 2 − 1
thetotalruntimeoftheworkload(i.e.,t ).
cache flushing is disabled, which leads to the follow- workload
ingquestion: whatkindofcrashconsistencyisprovided tenoccurslongafterthetransactionhasbeencommitted,
when flushing is disabled? Surprisingly, the answer is andthusorderingispreservedwithoutaflush.
not“none”,aswenowdescribe. We refer to this arrangement as probabilistic consis-
tency. Insuchaconfiguration, typicaloperationmayor
3 Probabilistic Crash Consistency
may not result in much reordering, and thus the disk is
onlysometimesinaninconsistentstate. Acrashmaynot
Given the potential performance gains, practitioners
lead to inconsistency despite a lack of enforcement by
sometimes forgo the safety provided by correct im-
thefilesystemviaflushcommands.Despiteprobabilistic
plementations that issue flushes and choose to disable
crashconsistencyofferingnoguaranteesonconsistency
flushes[8]. Inthisfastmode,ariskoffile-systemincon-
after a crash, many practitioners are drawn to it due to
sistency is introduced; if a crash occurs at an untimely
largeperformancegainsfromturningoffflushing.
point in the update sequence, and blocks have been re-
orderedacrossorderingpoints,crashrecoveryasrunby 3.1 QuantifyingProbabilisticConsistency
thefilesystemwillresultinaninconsistentfilesystem.
Unfortunately, probabilistic consistency is not well un-
In some cases, practitioners observed that skipping
derstood. To shed light on this issue, we quantify how
flushcommandssometimesdidnotleadtoobservablein-
often inconsistency arises without flushing via simula-
consistency,despitethepresenceof(occasional)crashes.
tion. To do so, we disable flushing in Linux ext4 and
SuchcommentaryledtoadebatewithintheLinuxcom-
extractblock-leveltracesunderneathext4acrossarange
munityastounderlyingcauses. Long-timekerneldevel-
of workloads. We analyze the traces carefully to deter-
operTheodoreTs’ohypothesizedwhysuchconsistency
mine the chances of an inconsistency occurring due to
wasoftenachieveddespitethelackoforderingenforce-
a crash. Our analysis is done via a simulator built atop
mentbythefilesystem[33]:
DiskSim [4], which enables us to model complex disk
behaviors(e.g.,scheduling,caching).
Isuspecttherealreasonwhywegetawaywith
Themainoutputofoursimulationsisadetermination
itsomuchwithext3isthatthejournalisusu-
of when a window of vulnerability (W) arises, and for
allycontiguousondisk,hence,whenyouwrite
howlongsuchwindowslast. Suchawindowoccursdue
tothejournal,it’shighlyunlikelythatcommit
to reordering. For example, if A should be written to
blockwillbewrittenandtheblocksbeforethe
diskbeforeB,butBiswrittenattimet andAwrittenat
commitblockhavenot. ... Themostimportant 1
t , thestateofthesystemisvulnerabletoinconsistency
reason, though, is that the blocks which are 2
in the time period between, W =t t . If the system
dirtydon’tgetflushedouttodiskrightaway! 2 1
−
crashes during this window, the file system will be left
WhattheTs’oHypothesisreferstospecificallyistwo inaninconsistentstate;conversely,oncethelatterblock
orderings: J J andJ M. Inthefirstcase,Ts’o (A)iswritten,thereisnolongeranyconcern.
M C C
→ →
notes that the disk is likely to commit J to disk after Givenaworkloadandadiskmodel,itisthuspossible
C
J even without an intervening flush (note that this is to quantify the probability of inconsistency (P ) by di-
M inc
withoutthepresenceoftransactionalchecksums)dueto vidingthetotaltimespentinwindowsofvulnerabilityby
layout and scheduling; disks are simply unlikely to re- thetotalruntimeoftheworkload(P = W/t );
inc i workload
∪
ordertwowritesthatarecontiguous. Inthesecondcase, Figure2showsanexample. Notethatwhenaworkload
Ts’o notes thatJ M often holds without a flush due isrunonafilesystemwithcache-flushingenabled, P
C inc
→
totime;thecheckpointtrafficthatcommitsMtodiskof- isalwayszero.
231
)s/OI(
tuphguorhT

<!-- PAGE 5 -->
60 Early Checkpoint 50%
Transaction Misorder P (inconsistency) 300
50 Mixed 200
Early Commit 25% Time
40
100
30
0% 0
1 2 4 8 16
20
Queue Size
10 Figure 4: The Effect of Queue Size. Thefigureshows
0 P inc(lefty-axis)andtotalI/Ocompletiontime(righty-axis)as
Seq Rand Create Web File Varmail MySQL the queue size of the simulated disk varies (x-axis). For this
Write Write Files Server Server
experiment,weusetheVarmailworkload.
Figure3: WorkloadStudyofP inc. ThefigureshowsP
inc
forsixworkloads. Thefirsttwoworkloadsaresequentialand
beforeD)hasresulted. ThegraphbreaksdownP into
inc
randomwritestoa1GBfile. Fileserver,Webserver,andVar-
these fine-grained reordering categories, grouped into
mailarepartoftheFilebenchbenchmarksuite[17].Fileserver
the following relevant cases: early commit (e.g., J
performs a sequence of creates, deletes, appends, reads, and C
→
writes. Webserveremulatesamulti-threadedwebhostserver, J M D), early checkpoint (e.g., M DJ M J C), transac-
| → | |
performingsequencesofopen-read-closeonmultiplefilesplus tionmisorder(e.g.,Tx i Tx i 1),andmixed(e.g.,where
a log file append. Varmail emulates a multi-threaded mail
morethanonecategory→ could−beattributed).
server, performing a sequence of create-append-sync, read- Ourexperimentsshowthatearlycommitbeforedata,
append-sync,reads,anddeletesinasingledirectory. MySQL (J D), is the largest contributor to P , accounting
C inc
representstheOLTPbenchmarkfromSysbench[1]. Eachbar →
forover90%ofinconsistencyacrossallworkloads,and
is broken down into the percent contribution of the different
100% in some cases (Fileserver, random writes). This
typesofmisordering.Standarddeviationsareshownaswell.
isnotsurprising,asincaseswheretransactionsarebeing
3.2 FactorsaffectingP forcedtodisk(e.g.,duetocallstofsync()),datawrites
inc
(D)areissuedjustbeforetransactionwrites(J andJ );
M C
We now explore P more systematically. Specifically,
inc slight re-orderings by the disk will result in J being
C
we determine sensitivity to workload and disk param-
persistedfirst. Also,forsomeworkloads(MySQL,Var-
eters such as queue size and placement of the journal
mail),allcategoriesmightcontribute;thoughrare,early
relative to file-system structures. We use the validated
checkpointsandtransactionmisorderingcanarise.Thus,
Seagate Cheetah 15k.5 disk model [4] provided with
any approach to provide reliable consistency mecha-
DiskSimforourexperiments.
nismsmustconsiderallpossiblecauses,notjustone.
3.2.1 Workload
3.2.2 QueueSize
WefirstshowhowtheworkloadcanimpactP . Forthis
inc Fortheremainingstudies,wefocusonVarmail,asitex-
experiment, we use 6 different workloads described in
hibits the most interesting and varied probability of in-
the caption of Figure 3. From the figure, we make the
consistency. First, we show how disk scheduler queue
following observations. Most importantly, P is work-
inc depth matters. Figure 4 plots the results of our experi-
load dependent. For example, if a workload is mostly
ment. The left y-axis plots P as we vary the number
inc
read oriented, there is little chance of inconsistency, as
ofoutstandingrequeststothedisk;therighty-axisplots
file-system state is not updated frequently (e.g., Web-
performance(overalltimeforallI/Ostocomplete).
server). Second, for write-heavy workloads, the nature
From the figure, we observe the following three re-
ofthewritesisimportant;workloadsthatwriterandomly
sults. First,whenthereisnoreorderingdonebythedisk
orforcewritestodiskviafsync()leadtoafairlyhigh
(i.e.,queuesizeis1),thereisnochanceofinconsistency,
chance of a crash leaving the file system inconsistent
aswritesarecommittedinorder;wewouldfindthesame
(e.g.,randomwrites,MySQL,Varmail). Third,therecan
resultifweusedFIFOdiskscheduling(insteadofSPTF).
behighvarianceinP ;smalleventsthatchangetheor-
inc Second,evenwithsmallqueues(e.g.,8),agreatdealof
derofpersistenceofwritescanleadtolargedifferences
inconsistency can arise; one block committed too early
inchancesofinconsistency. Finally,evenunderextreme
todiskcanresultinverylargewindowsofvulnerability.
circumstances,P neverreaches100%(thegraphiscut
inc Finally, we observe that a modest amount of reordering
off at 60%); there are many points in the lifetime of a
does indeed make a noticeable performance difference;
workloadwhenacrashwillnotleadtoinconsistency.
in-diskSPTFschedulingimprovesperformancebyabout
Beyond the overall P inc shown in the graph, we also 30%withaqueuesizeof8ormore.
break the probability further by the type of reordering
3.2.3 JournalLayout
thatleadstoawindowofvulnerability. Specifically,as-
suming the following commit ordering (DJ J We now study how distance between the main file-
M C
| → →
M), wedeterminewhenaparticularreordering(e.g., J system structures and the journal affects P . Figure 5
C inc
232
)ycnetsisnocni(
P
)ycnetsisnocni(
P
)s(
emiT
O/I
latoT

<!-- PAGE 6 -->
50% 4 Optimistic Crash Consistency
300
Time
25% 200 Given that journaling with probabilistic consistency of-
100 ten gives consistent results even in the presence of sys-
P (inconsistency)
tem crashes, we note a new opportunity. The goal of
0% 0
0 20 40 60 80 100 120 140 optimisticcrashconsistency,asrealizedinanoptimistic
Distance Between Data and Journal (GB)
journaling system, is to commit transactions to persis-
Figure5: TheEffectofDistance. ThefigureshowsP tentstorageinamannerthatmaintainsconsistencytothe
inc
(lefty-axis)andtotalI/Ocompletiontime(righty-axis)asthe sameextentaspessimisticjournaling,butwithnearlythe
distance(inGB)betweenthedataregionandthejournalofthe sameperformanceaswithprobabilisticconsistency. Op-
simulated disk is increased (x-axis). For this experiment, we
timistic journaling requires minimal changes to current
usetheVarmailworkload,withqueuesizesetto8.
diskinterfacesandthejournalinglayer;inparticular,our
approach does not require changes to file-system struc-
plotstheresultsofvaryingthelocationofVarmail’sdata turesoutsideofthejournal(e.g.,backpointers[6]).
andmetadatastructures(whichareusuallylocatedinone To describe optimistic crash consistency and journal-
diskarea)fromclosetothejournal(left)tofaraway. ing, we begin by describing the intuition behind opti-
From the figure, we observe distance makes a signif- mistictechniques. Optimisticcrashconsistencyisbased
icant difference in P . Recall that one of the major ontwomainideas.First,checksumscanremovetheneed
inc
causesofreorderingisearlycommit(i.e.,J writtenbe- for ordering writes. Optimistic crash consistency elim-
C
foreD); byseparatingthelocationofdataandthejour- inates the need for ordering during transaction commit
nal,itbecomesincreasinglyunlikelyforsuchreordering by generalizing metadata transactional checksums [23]
to occur. Secondly, we also observe that increased dis- toincludedatablocks. Duringrecovery,transactionsare
tance is not a panacea; inconsistency (10%) still arises discardeduponchecksummismatch.
for Varmail. Finally, increased distance from the jour- Second,asynchronousdurabilitynotificationsareused
nalcanaffectperformancesomewhat;thereisa14%de- to delay checkpointing a transaction until it has been
crease inperformance when moving Varmail’sdata and committed durably. Fortunately, this delay does not af-
metadatafromrightnexttothejournalto140GBaway. fectapplicationperformance,asapplicationsblockuntil
thetransactioniscommitted,notuntilitischeckpointed.
We also studied a number of other factors that might
Additionaltechniquesarerequiredforcorrectnessinsce-
affectP ,includingtheplacementofthejournalasitre-
inc
nariossuchasblockreuseandoverwrite.
latestotrackboundariesonthedisk,andotherpotential
factors.Ingeneral,theseparametersdidnotsignificantly We first propose an additional notification that disk
affectP andthusarenotincluded. drives should expose. We then explain how optimistic
inc
journaling provides different properties to preserve the
consistency semantics of ordered journaling. We show
3.3 Summary
thatthesepropertiescanbeachievedusingacombination
ofoptimistictechniques. Wealsodescribeanadditional
Theclassicapproachtojournalingisoverlypessimistic,
optimistictechniquewhichenablesoptimisticjournaling
forcing writes to persistent storage often when only or-
toprovideconsistencyequivalenttodatajournaling.
dering is desired. As a result, users have sometimes
turned to probabilistic journaling, taking their chances
4.1 AsynchronousDurabilityNotification
withconsistencyinordertogainmoreperformance. We
have carefully studied which factors affect the consis- The current interface to the disk for ensuring that write
tency of the probabilistic approach, and shown that for operations are performed in a specified order is pes-
some workloads, it works fairly well; unfortunately, for simistic: theupper-levelfilesystemtellsthelower-level
other workloads with a high number of random-write diskwhenitmustflushitscache(orcertainblocks)and
I/Os,orwheretheapplicationitselfforcestraffictodisk, thediskmustthenpromptlydoso. However, theactual
the probability of inconsistency becomes high. As de- ordering and durability of writes to the platter does not
vicesbecomemoresophisticated,andcanhandlealarge matter,unlessthereisacrash. Therefore,thecurrentin-
numberofoutstandingrequests,theoddsthatacrashwill terfaceisoverlyconstrainingandlimitsI/Operformance.
causeinconsistencyincreases. Thus,toadvancebeyond Rather than requiring the disk to obey ordering and
the probabilistic approach, a system must include ma- durability commands from the layer above, we propose
chinery to either avoid situations that lead to inconsis- that the disk be freed to perform reads and writes in
tency, or be able to detect and recover when such oc- theorderthatoptimizesitsschedulingandperformance.
currences arise. We now describe one such approach: Thus, the performance of the disk is optimized for the
optimisticcrashconsistency. commoncaseinwhichthereisnocrash.
233
)ycnetsisnocni(
P
)s(
emiT
O/I
latoT

<!-- PAGE 7 -->
Giventhatthefilesystemmuststillbeabletoguaran- In-Memory
teeconsistencyanddurabilityintheeventofacrash,we M:1 M:2 M:3
proposeaminimalextensiontothediskinterface. With On-Disk Journal
anasynchronousdurabilitynotificationthediskinforms JM:0 Ck(DJc :0:0 ,M:0) JM:1 Ck(DJc :1:1 ,M:1) JM:2 Ck(DJc :2:2 ,M:2) JM:3 Ck(DJc :3:3 ,M:3)
the upper-level client that a specific write request has
In-Place Checkpoint
completed and is now guaranteed to be durable. Thus
there willbe twonotifications fromthedisk: firstwhen D:0 M:0 D:1 D:2 D:3
the disk has received the write and later when the write
Figure6: OptimisticJournaling. Thefigureshowsfour
hasbeenpersisted. Someinterfaces,suchasForcedUnit
transactionsinprogress,involvingwritestomainmemory,the
Access (FUA), provide a single, synchronous durability on-disk journal, and to in-place checkpoints on disk. A rect-
notification: thedrivereceivestherequestandindicates angleblockindicatesthatthefilesystemhasbeennotifiedthat
completionwhentherequesthasbeenpersisted[14,37]. thewritehasbeendurablycompleted.Cloud-shapedblocksin-
Tagged Queuing allows a limited number of requests to dicatethatthewritehasbeeninitiated,butthefilesystemhas
be outstanding at a given point of time [15,37]. Unfor- not yet been notified of its completion and it may or may not
bedurable. Circlesindicatedirtyblocksinmainmemorythat
tunately, many drives do not implement tagged queuing
cannot bewrittenuntilaprevious writeis durable; adashed
and FUA reliably [18]. Furthermore, a request tagged
line indicates the write it is dependent on. Finally, the solid
with FUA also implies urgency, prompting some im-
arrowindicatesthatthemeta-datamayrefertothedatablock.
plementations to force the request to disk immediately.
While a correct implementation of tagged queuing and blocks are not reused across transactions (i.e., they are
FUA may suffice for optimistic crash consistency, we not freed and re-allocated to different files or overwrit-
feel that an interface that decouples request acknowl- ten);wewillremovethisassumptionlater(§4.3.5).
edgement from persistence enables higher levels of I/O In Figure 6, four transactions are in progress: Tx:0,
concurrency and thus provides a better foundation on Tx:1, and Tx:2, and Tx:3. At this point, the file sys-
whichtobuildOptFS. tem has received notification that Tx:0 is durable (i.e.,
D:0,J :0,andJ :0)andsoitisintheprocessofcheck-
4.2 OptimisticConsistencyProperties M C
pointingthemetadataM:0toitsin-placelocationondisk
As described in Section 2.2, ordered journaling mode (notethatM:0maypointtodataD:0). Ifthereisacrash
involves the following writes for each transaction: data at this point, the recovery mechanism will properly re-
blocks,D,toin-placelocationsondisk;metadatablocks play Tx:0 and re-initiate the checkpoint of M:0. Since
tothejournal,J ;acommitblocktothejournal,J ;and Tx:0isdurable,theapplicationthatinitiatedthesewrites
M C
finally, a checkpoint of the metadata to its in-place lo- canbenotifiedthatthewriteshavecompleted(e.g.,ifit
cation, M. We refer to writes belonging to a particular calledfsync()). NotethatthejournalentriesforTx:0
transaction i with the notation :i; for example, the jour- canfinallybefreedoncethefilesystemhasbeennotified
naledmetadataoftransactioniisdenotedJ :i. thatthein-placecheckpointwriteofM:0isdurable.
M
Ordered journaling mode ensures several properties. The file system has also started transactions Tx:1
First,metadatawrittenintransactionTx:i+1cannotbe through Tx:3; many of the corresponding disk writes
observed unless metadata from transaction Tx:i is also havebeeninitiated,whileothersarebeingheldinmem-
observed. Second,itisnotpossibleformetadatatopoint orybasedonunresolveddependencies. Specifically,the
to invalid data. These properties are maintained by the writesforD:1,J M:1,andJ C:1havebeeninitiated;how-
recoveryprocessandhowwritesareordered. Ifacrash ever, D:1 is not yet durable, and therefore the metadata
occurs after the transaction is properly committed (i.e., (M:1),whichmayrefertoit,cannotbecheckpointed. If
D, J , and J are all durably written), but before M is M:1werecheckpointedatthispointandacrashoccurred
M C
written,thentherecoveryprocesscanreplaythetransac- (with M:1 being persisted and D:1 not), M:1 could be
tionsothatMiswrittentoitsin-placelocation.Ifacrash leftpointingtogarbagevaluesforD:1. Ifacrashoccurs
occursbeforethetransactioniscompleted,thenordered now,beforeD:1isdurable,checksumsaddedtothecom-
journaling ensures that no in-place metadata related to mitblockofTx:1willindicateamismatchwithD:1;the
thistransactionwasupdated. recoveryprocesswillnotreplayTx:1,asdesired.
Optimisticjournalingallowsthedisktoperformwrites Tx:2 is allowed to proceed in parallel with Tx:1; in
inanyorderitchooses, butensuresthatinthecaseofa thiscase,thefilesystemhasnotyetbeennotifiedthatthe
crash,thenecessaryconsistencypropertiesareupheldfor journal commit block J :2 has completed; again, since
C
ordered transactions. To give the reader some intuition the transaction is not yet durable, metadata M:2 cannot
for why particular properties are sufficient for ordered becheckpointed. IfacrashoccurswhenJ :2isnotyet
C
journaling semantics, we walk through the example in durable,thentherecoveryprocesswilldetectamismatch
Figure6. Forsimplicity,webeginbyassumingthatdata between the data blocks and the checksums and not re-
234

<!-- PAGE 8 -->
play Tx:2. Note that D:2 may be durable at this point a specific transaction has occurred. Specifically, check-
with no negative consequences because no metadata is sums can optimistically “enforce” two orderings: that
allowedtorefertoityet,andthusitisnotreachable. the journal commit block (J ) persists only after meta-
C
Finally, Tx:3isalsoinprogress. Evenifthefilesys- datatothejournal(J )andafterdatablockstotheirin-
M
temisnotifiedthatD:3, J :3, andJ :3arealldurable, placelocation(D). Thistechniqueforensuringmetadata
M C
thecheckpointofM:3cannotyetbeinitiatedbecausees- is durably written to the journal in its entirety has been
sentialwritesinTx:1andTx:2arenotdurable(namely, referred to as transactional checksumming [23]; in this
D:1 and J :2). Tx:3 cannot be made durable until all approach, a checksum is calculated over J and placed
C M
previoustransactionsareguaranteedtobedurable;there- in J . If a crash occurs during the commit process, the
C
fore,itsmetadataM:3cannotbecheckpointed. recoveryprocedurecanreliablydetectthemismatchbe-
tween J and the checksum in J and not replay that
4.3 OptimisticTechniques M C
transaction (or any transactions following). To identify
The behavior of optimistic journaling described above this particular instance of transactional checksumming
can be ensured with a set of optimistic techniques: in- werefertoitasmetadatatransactionalchecksumming.
order journal recovery and release, checksums, back- A similar, but more involved, version of data trans-
ground writes after notification, reuse after notification, actional checksumming can be used to ensure that data
andselectivedatajournaling. Wenowdescribeeach. blocksDarewrittenintheirentiretyaspartofthetrans-
4.3.1 In-OrderJournalRecovery action. Collectingthesedatablocksandcalculatingtheir
checksums as they are dirtied in main memory is more
The most basic technique for preserving the correct or-
involvedthanperformingthechecksumsoverJ ,butthe
M
dering of writes after a crash occurs during the journal
basicideaisthesame.Withthedatachecksumsandtheir
recovery process itself. The recovery process reads the
on-disk block addresses stored in J , the journal recov-
C
journaltoobservewhichtransactionsweremadedurable
eryprocesscanaborttransactionsuponmismatch. Thus,
and it simply discards or ignores any write operations
data transactional checksums enable optimistic journal-
thatoccurredoutofthedesiredordering.
ing to ensure that metadata is not checkpointed if the
Thecorrectionthatoptimisticjournalingappliesisto
correspondingdatawasnotdurablywritten.
ensurethatifanypartofatransactionTx:iwasnotcor-
rectlyorcompletelymadedurable,thenneithertransac- 4.3.4 BackgroundWriteafterNotification
tionTx:inoranyfollowingtransactionTx:jwhere j>i
An important optimistic technique ensures that the
isleftdurable. Thus, journalrecovery mustproceedin-
checkpointofthemetadata(M)occursafterthepreced-
order, sequentially scanning the journal and performing
ing writes to the data and the journal (i.e., D, J , and
checkpointsin-order,stoppingatthefirsttransactionthat M
J ). Whilepessimisticjournalingguaranteedthisbehav-
isnotcompleteupondisk.Thein-orderrecoveryprocess C
iorwithaflushafterJ , optimisticjournaling explicitly
will use the checksums described below to determine if C
postpones the checkpoint write of metadata M until it
atransactioniswrittencorrectlyandcompletely.
hasbeennotifiedthatallprevioustransactionshavebeen
4.3.2 In-OrderJournalRelease durablycompleted. NotethatitisnotsufficientforMto
occur after only J ; D and J must precede M as well
Giventhatcompleted,durablejournaltransactionsdefine C M
since optimistic journaling must ensure that the entire
the write operations that are durable on disk, optimistic
transactionisvalidandcanbereplayedifanyofthein-
journaling must ensure that journal transactions are not
placemetadataM iswritten. Similarly,M:i+1mustbe
freed(oroverwritten)untilallcorrespondingcheckpoint
postponed until all transactions Tx:i have been durably
writes(ofmetadata)areconfirmedasdurable.
committed to ensure that M:i+1 is not durable if M:i
Thus,optimisticjournalingmustwaituntilithasbeen
cannotbereplayed. WenotethatM:i+1doesnotneed
notified by the disk that the checkpoint writes corre-
towaitforM:itocomplete,butmustinsteadwaitforthe
sponding to this transaction are durable. At this point,
responsibletransactionTx:itobedurable.
optimisticjournalingknowsthatthetransactionneednot
be replayed if the system crashes; therefore, the trans- Checkpointing is one of the few points in the opti-
action can be released. To preserve the property that mistic journaling protocol where the file system must
Tx:i+1 is made durable only if Tx:i is durable, trans- wait to issue a particular write until a specific set of
actionsmustbefreedinorder. writes have completed. However, this particular wait-
ing is not likely to impact performance because check-
4.3.3 Checksums
pointing occurs in the background. Subsequent writes
Checksums are a well-known technique for detecting by applications will be placed in later transactions and
datacorruptionandlostwrites[20,31]. Achecksumcan thesejournalupdatescanbewrittenindependentlyofany
also be used to detect whether or not a write related to other outstanding writes; journal writes do not need to
235

<!-- PAGE 9 -->
waitforpreviouscheckpointsortransactions. Therefore, allocatedtoanotherfileuntilthefilesystemhasbeenno-
evenapplicationswaitingforjournalwrites(e.g.,bycall- tifiedbythediskthatJ :ihasbeendurablywritten;at
M
ingfsync())willnotobservethecheckpointlatency. thispoint,thedatablockA D′ is“durablyfree.” Whenthe
A
Forthisreason,waitingfortheasynchronousdurabil- fileM Bmustbeallocatedanewdatablock,theoptimistic
itynotificationbeforeabackgroundcheckpointisfunda- file system allocates a “durably-free” data block that is
mentallymorepowerfulthanthepessimisticapproachof knowntonotbereferencedbyanyotherfiles; findinga
sending an ordering command to the disk (i.e., a cache durably-freedatablockisstraight-forwardgiventhepro-
flush). With a traditional ordering command, the disk posedasynchronousdurabilitynotificationfromdisks.
is not able to postpone checkpoint writes across multi- Performingreuseonlyafternotificationisunlikelyto
ple transactions. On the other hand, the asynchronous cause the file system to wait or to harm performance.
durabilitynotificationcommanddoesnotartificiallycon- Unless the file system is nearly 100% full, there should
straintheorderingofwritesandgivesmoreflexibilityto always exist a list of data blocks that are known to be
thedisksothatitcanbestcacheandschedulewrites;the durablyfree;undernormaloperatingconditions,thefile
commandalsoprovidestheneededinformationtothefile systemisunlikelytoneedtowaittobeinformedbythe
systemsothatitcanallowindependentwritestoproceed diskthataparticulardatablockisavailable.
whileappropriatelyholdingbackdependentwrites.
4.3.6 SelectiveDataJournaling
4.3.5 ReuseafterNotification
Our final optimistic technique selectively journals data
The preceding techniques were sufficient for handling blocksthathavebeenoverwritten. Thistechniqueallows
the cases where blocks were not reused across transac- optimistic journaling to provide data journaling consis-
tions. The difficulty occurs with ordered journaling be- tencysemanticsinsteadoforderedjournalingsemantics.
cause data writes are performed to their in-place loca- Aspecialcaseofanupdatedependency occurswhen
tions,potentiallyoverwritingdataondiskthatisstillref- adatablockisoverwritteninafileandthemetadatafor
erencedbydurablemetadatafromprevioustransactions. that file (e.g., size) must be updated consistently. Opti-
Therefore, additional optimistic techniques are needed misticjournalingcouldhandlethisusingreuseafternoti-
toensurethatdurablemetadatafromearliertransactions fication: anewdurably-freedatablockisallocatedtothe
never points to incorrect data blocks changed in later file and written to disk (D :j), and then the new meta-
B
transactions. This is a security issue: if user A deletes dataisjournaled(J :j).Thedrawbackofthisapproach
MB
theirfile,andthenthedeletedblockbecomespartofuser isthatthefilesystemtakesonthebehaviorofacopy-on-
B’s file, a crash should not lead to user A being able to writefilesystemandlosessomeofthelocalitybenefitsof
viewuserB’sdata. Thisisalsooneoftheupdatedepen- anupdate-in-placefilesystem[21];sinceoptimisticjour-
dencyrulesrequiredforSoftUpdates[25],butoptimistic naling forces a durably-free data block to be allocated,
journaling enforces this rule with a different technique: afilethatwasoriginallyallocatedcontiguouslyandpro-
reuseafternotification. videdhighsequentialreadandwritethroughputmaylose
To understand the motivation for this technique, con- itslocalityforcertainrandom-updateworkloads.
sider the steps when a data block D A is freed from one If update-in-place is desired for performance, a dif-
file M A and allocated to another file, M B and rewritten ferent technique can be used: selective data journaling.
with the contents D B. Depending on how writes are re- Data journaling places both metadata and data in the
orderedtodisk,adurableversionofM Amaypointtothe journalandbotharethenupdatedin-placeatcheckpoint
erroneouscontentofD B. time.Theattractivepropertyofdatajournalingisthatin-
Thisproblemcanbefixedwithtransactionsasfollows. placedatablocksarenotoverwrittenuntilthetransaction
First, thefreeingofD andupdatetoM , denotedM , is checkpointed; therefore, data blocks can be reused if
A A A
′
is written as part of a transaction J :i; the allocation their metadata is also updated in the same transaction.
M
ofD toM iswritteninalatertransA a′ctionasD :i+1 The disadvantage of data journaling is that every data
B B B
andJ :i+1. PessimisticjournalingensuresthatJ :i blockiswrittentwice(onceinthejournal,J ,andonce
occurM sB
before D :i+1 with a traditional flush
betwM eA′en initscheckpointedin-placelocation,D)andtD
hereforeof-
B
every transaction. Theoptimistictechniques introduced tenhasworseperformancethanorderedjournaling[22].
sofararenotsufficienttoprovidethisguaranteebecause Selectivedatajournalingallowsorderedjournalingto
the writes to D B:i+1 in their in-place locations cannot be used for the common case and data journaling only
berecoveredorrolledbackifM A′ islost(evenifthereis when data blocks are repeatedly overwritten within the
achecksummismatchandtransactionsTx:iorTx:i+1 samefileandthefileneedstomaintainitsoriginallayout
arefoundtobeincomplete). on disk. In selective data journaling, the checkpoint of
OptimisticjournalingguaranteesthatJ :ioccursbe- bothDandMsimplywaitsfordurablenotificationofall
M
fore D :i+1 by ensuring that data blockA D′ is not re- thejournalwrites(J ,J ,andJ ).
B A D M C
236

<!-- PAGE 10 -->
sueflushestoforcetheissue.Toseparatethesecases,we
In-Memory D:3 M:3
believetwocallsshouldbeprovided;an“ordering”sync,
On-Disk Journal osync(), guarantees ordering between writes, while a
JD:1 JM:1 Ck(DJc :1:1 ,M:1) JD:2 JM:2 Ck(DJc :2:2 ,M:2) JD:3 JM:3 Ck(DJc :3:3 ,M:3) “durability”sync,dsync(),ensureswhenitreturnsthat
pendingwriteshavebeenpersisted.
In-Place Checkpoint
We now define and compare the guarantees given by
D:1 M:1 D:2 M:2 osync() and dsync(). Assume the user makes a se-
riesofwritesW ,W ,...,W . Ifnoosync()ordsync()
1 2 n
Figure7: OptimisticJournaling: SelectiveDataJour- calls are made, there is no guarantee as to file-system
naling. Thefigureshowsthatselectivedatajournalingmay stateafteracrash: anyoralloftheupdatesmaybelost,
be used when transactions involve overwriting in-place data. andupdatesmaybeappliedoutoforder,i.e.,W maybe
2
Data blocks are now placed in the journal and checkpointed appliedwithoutW .
1
afterthetransactioniscommitted. Now consider when every write is followed by
Figure7showsanexampleofhowselectivedatajour- dsync(), i.e., W 1,d 1,W 2,d 2,...,W n,d n. If a crash hap-
nalingcanbeusedtosupportoverwrite,inparticularthe pensafterd i, thefilesystemwillrecovertoastatewith
casewhereblocksarereusedfromprevioustransactions W 1,W 2,...,W iapplied.
without clearing the original references to those blocks. If every write was followed by osync(), i.e.,
In this example, data blocks for three files have been W 1,o 1,W 2,o 2,...,W n,o n,andacrashhappensaftero i,the
overwritteninthreeseparatetransactions. file system will recover to a state with W 1,W 2,...,W i k
The first transaction illustrates how optimistic order- applied, where the last k writes had not been ma−de
ing ensures that durable metadata does not point to durablebeforethecrash. Wetermthiseventualdurabil-
garbage data. After the file system has been notified of ity. Thus osync() provides prefix semantics [36], en-
the durability of Tx:1 (specifically, of J :1, J :1, and suring that users always see a consistent version of the
D M
J :1), it may checkpoint both D:1 and M:1 to their in- filesystem,thoughthedatamaybestale. Priorresearch
C
place locations. Because the file system can write M:1 indicatesthatthisisusefulinmanydomains[7].
withoutwaitingforadurablenotificationofD:1, inthe
5 Implementation of OptFS
caseofcrashitispossibleforM:1torefertogarbageval-
ues in D:1; however, the recovery process will identify We have implemented the Optimistic File System
this situation due to the checksum mismatch and replay (OptFS) inside Linux 3.2, based on the principles out-
Tx:1withthecorrectvaluesforD:1. linedbefore(§4),asavariantoftheext4filesystem,with
Thesecondandthirdtransactionsillustratehowopti- additionalchangestotheJBD2journalinglayerandvir-
misticorderingensuresthatlaterwritesarevisibleonly tualmemorysubsystem.
ifallearlierwritesarevisibleaswell. Specifically,D:2
5.1 AsynchronousDurabilityNotifications
andM:2havebeencheckpointed,butonlybecauseboth
Tx:2andTx:1arebothdurable; therefore,aclientcan- Sincecurrentdisksdonotimplementtheproposedasyn-
not see new contents for the second file without seeing chronousdurabilitynotificationinterface,OptFSusesan
newcontentsforthefirstfile. Furthermore, neitherD:3 approximation: durabilitytimeouts. Durabilitytimeouts
norM:3(oranylatertransactions)canbecheckpointed represent the maximum time interval that the disk can
yetbecausenotallblocksofitstransactionareknownto delaycommittingawriterequesttothenon-volatileplat-
bedurable. Thus, selectivedatajournalingprovidesthe ter. When a write for block A is received at time T by
desiredconsistencysemanticswhileallowingoverwrites. the disk, the block must be made durable by time T+
T . ThevalueofT isspecifictoeachdisk,andmustbe
4.4 Durabilityvs. Consistency D D
exportedbythedisktohigherlevelsinthestoragestack.
Optimistic journaling uses an array of novel techniques UponexpirationofthetimeintervalT ,OptFSconsid-
D
toensurethatwritestodiskareproperlyordered,orthat erstheblocktobedurable;thisisequivalenttothedisk
enoughinformationexistsondisktorecoverfromanun- notifying OptFS after T seconds. Note that to account
D
timely crash when writes are issued out of order; the for other delays in the I/O subsystem, T is measured
D
result is file-system consistency and proper ordering of fromthetimethewriteisacknowledgedbythedisk,and
writes, but without guarantees of durability. However, notfromthetimethewriteisissuedbythefilesystem.
someapplicationsmaywishtoforcewritestostablestor- Thisapproximationislimiting;T mightoverestimate
D
ageforthesakeofdurability,notordering. Inthiscase, thedurabilityinterval,leadingtoperformanceproblems
something more than optimistic ordering is needed; the andmemorypressure;T mightunderestimatethedura-
D
file system must either wait for such writes to be per- bility interval, comprising consistency. OptFS errs to-
sisted(viaanasynchronousdurabilitynotification)oris- wardssafetyandsetsT tobe30seconds.
D
237

<!-- PAGE 11 -->
5.2 HandlingDataBlocks forefreeingupjournalblocks. Undermemorypressure,
OptFS may need to free memory buffers of checkpoint
OptFSdoesnotjournalalldatablocks: newlyallocated
blocksthathavebeenissuedtothediskandarewaiting
datablocksareonlychecksummed;theircontentsarenot
for durability timeouts. In such cases, OptFS issues a
stored in the journal. This complicates journal recov-
disk flush, ensuring the durability of checkpoint blocks
ery as data-block contents may change after the check-
that have been acknowledged by the disk. This allows
sum was recorded. Due to selective data journaling, a
OptFStocleanjournalblocksbelongingtosomecheck-
datablockthatisnotjournaled(asitisnewlyallocated)
pointedtransactionsandfreeassociatedmemorybuffers.
inonetransactionmightbeoverwritteninthefollowing
transaction and therefore journaled. For example, con- Checksums: OptFS checksums data blocks using the
siderdatablockDwithcontentAbelongingtoTx 1. The sameCRC32algorithmusedformetadata. Atagiscre-
checksumAwillberecordedinTx 1. Disoverwrittenby ated for each data block which stores the block number
Tx 2, withcontentB. Though thissequenceisvalid, the anditschecksum. Datatagsarestoredinthedescriptor
checksumAinTx 1 willnotmatchthecontentBinD. blocksalongwithtagsformetadatachecksums.
This necessitates individual block checksums, since
BackgroundWriteafterNotification: OptFSusesthe
checksum mismatch of a single block is not a problem
VM subsystem to perform background writes. Check-
if the block belongs to a later valid transaction. In con-
point metadata blocks are marked as dirty and the
trast,sincethefrozenstateofmetadatablocksarestored
expiryfieldofeachblockissettobeT+T (thedisk
inthejournal,checksummingovertheentiresetissuffi- D
acknowledgedthecommitblockatT). T willreflectthe
cientformetadatatransactionalchecksums. Weexplain
time that the entire transaction has been acknowledged
howOptFShandlesthisduringrecoveryshortly.
becausethecommitisnotissueduntilthediskacknowl-
OptFS does not immediately writeout checksummed
edges data and metadata writes. The blocks are then
datablocks;theyarecollectedinmemoryandwrittenin
handedofftotheVMsubsystem.
large batches upon transaction commit. This increases
performanceinsomeworkloads. During periodic background writes, the VM subsys-
tem checks if each dirty block has expired: if so,
5.3 OptimisticTechniques
the block is written out; otherwise the VM subsystem
We now describe the implementation of the optimistic recheckstheblockonitsnextperiodicwrite-outcycle.
journaling techniques. We also describe how OptFS re-
Reuse after Notification: Upon transaction commit,
verts to more traditional mechanisms in some circum-
OptFS adds deleted data blocks to a global in-memory
stances(e.g.,whenthejournalrunsoutofspace).
listofblocksthatwillbefreedafterthedurabilitytime-
In-Order Journal Recovery: OptFS recovers transac-
out, T . A background thread periodically frees blocks
D
tionsintheordertheywerecommittedtothejournal. A
with expired durability timeouts. Upon file-system un-
transactioncanbereplayedonlyifallitsdatablocksbe-
mount,alllistblocksarefreed.
long to valid transactions, and the checksum computed
overmetadatablocksmatchesthatinthecommitblock. Whenthefilesystemrunsoutofspace,ifthereuselist
OptFSperformsrecoveryintwopasses: thefirstpass contains blocks, a disk flush is issued; this ensures the
linearlyscansthejournal,compilingalistofdatablocks durability of transactions which freed the blocks in the
withchecksummismatchesandthefirstjournaltransac- list. Theseblocksarethensettobefree. Weexpectthat
tionthatcontainedeachblock. Ifalatervalidtransaction these“safety”flusheswillbeusedinfrequently.
matches the block checksum, the block is deleted from
Selective Data Journaling: Upon a block write, the
thelist. Attheendofthescan,theearliesttransactionin
block allocation information (which is reflected in New
thelistisnoted. Thenextpassperformsjournalrecovery
stateofthebuffer head)isusedtodeterminewhether
untilthefaultingtransaction,thusensuringconsistency.
the block was newly allocated. If the write is an over-
OptFS journal recovery might take longer than ext4
write,theblockisjournaledasifitwasmetadata.
recoverysinceOptFSmightneedtoreaddatablocksoff
non-contiguous disk locations while ext4 only needs to

## 6 Evaluation
readthecontiguousjournaltoperformrecovery.
In-Order Journal Release: When the virtual memory
(VM) subsystem informs OptFS that checkpoint blocks WenowevaluateourprototypeimplementationofOptFS
havebeenacknowledgedattimeT,OptFSsetsthetrans- on two axes: reliability and performance. Experiments
actioncleanuptimeasT+T ,afterwhichitisfreedfrom were performed on an Intel Core i3-2100 CPU with 16
D
thejournal. GB of memory, a Hitachi DeskStar 7K1000.B 1 TB
When the journal is running out of space, it may not drive,andrunningLinux3.2. Theexperimentswerere-
beoptimaltowaitforthedurabilitytimeoutintervalbe- peatable;numbersreportedaretheaverageover10runs.
238

<!-- PAGE 12 -->
4
Crashpoints Ext4 (Flush) 301.68 Op/s
Ext4 (No Flush)
Workload DelayedBlocks Total Consistent 3
OptFS 2839.68
Data 50 50 Op/s
Append JM,JC 50 50 2
Multipleblocks 100 100 106 MB/s 106 MB/s
1
Data 50 50
Overwrite JM,JC 50 50
0
Multipleblocks 100 100 Sequential Sequential Random Create
Write Overwrite Write Files
Table1: ReliabilityEvaluation. Thetableshowstheto- 20
21.80 Tx/s
talnumberofsimulatedcrashpoints,andthenumberofcrash-
16
pointsresultinginaconsistentstateafterremount.
12 825.81
6.1 Reliability Op/s
8
1176.28 9671.90
ToverifyOptFS’sconsistencyguarantees, webuildand 4 Op/s Op/s
applyacrash-robustnessframeworktoitundertwosyn- 0
Fileserver Webserver Varmail MySQL
theticworkloads.Thefirstappendsblockstotheendofa
file;thesecondoverwritesblocksofanexistingfile;both Figure 8: Performance Comparison. Performance is
issueosync()callsfrequentlytoinducemoreordering shownnormalizedtoext4orderedmodewithflushes.Theabso-
pointsandthusstressOptFSmachinery. luteperformanceoforderedmodewithflushesisshownabove
Crash simulation is performed by taking a workload eachworkload.Sequentialwritesareto80GBfiles.200Kran-
domwritesareperformedovera10GBfile,withanfsync()
trace, reordering some requests (either by delaying the
every1Kwrites. Theoverwritebenchmarksequentiallywrites
writeofasingledatablock,journalcommitormetadata
over a 32 GB file. Createfiles uses 64 threads to create 1M
blocks,ormultipleblockschosenatrandom),creatinga
files. Fileserveremulatesfile-serveractivity,using50threads
file-system image that contains a subset of those writes
toperformasequenceofcreates,deletes,appends,reads,and
upuntilaparticularcrashpoint,andthenrecoveringthe writes. Webserveremulatesamulti-threadedwebhostserver,
filesystemfromthatimage. performingsequencesofopen-read-closeonmultiplefilesplus
Table 1 shows the results of 400 different crash sce- alogfileappend,with100threads. Varmailemulatesamulti-
narios. OptFS recovers correctly in each case to a file threadedmailserver,performingasequenceofcreate-append-
systemwithaconsistentprefixofupdates(§4.4). sync, read-append-sync, reads, and deletes in a single direc-
tory. Eachworkloadwasrunfor660seconds. MySQLOLTP
6.2 Performance benchmarkperforms200Kqueriesoveratablewith1Mrows.
WenowanalyzetheperformanceofOptFSunderanum- even with flushes disabled, does not perform as well as
berofmicro-andmacro-benchmarks.Figure8illustrates OptFS since OptFS delays writing dirty blocks, issuing
OptFSperformanceundertheseworkloads;detailsofthe theminlargebatchesperiodicallyoroncommit;incon-
workloadsarefoundinthecaption. trast,thebackgroundthreadsinext4issuewritesinsmall
Micro-benchmarks: OptFS sequential-write perfor- batchessoastonotaffectforegroundactivity.
mance is similar to ordered mode; however, sequential Finally, we run the MySQL OLTP benchmark from
overwritescausebandwidthtodroptohalfofthatofor- Sysbench[1]toinvestigatetheperformanceondatabase
dered mode as OptFS writes every block twice. Ran- workloads. OptFS performs 10x better than ordered
domwritesonOptFSare3xfasterthanonext4ordered mode with flushes, and 40% worse than ordered mode
mode,asOptFSconvertsrandomoverwritesintosequen- without flushes (due to the many in-place overwrites of
tialjournalwrites(duetoselectivedatajournaling). MySQL,whichresultinselectivedatajournaling).
OntheCreatefilesbenchmark,OptFSperforms2xbet- Summary: OptFS significantly outperforms ordered
ter than ext4 ordered mode, as ext4 writes dirty blocks mode with flushes on most workloads, providing the
in the background for a number of reasons (e.g., hitting same level of consistency at considerably lower cost.
the threshold for the amount of dirty in-memory data), Onmanyworkloads,OptFSperformsaswellasordered
while OptFS consolidates the writes and issues them modewithoutflushes,whichoffersnoconsistencyguar-
uponcommit. Whenwemodifiedext4tostoptheback- antees. OptFS may not be suited for workloads which
groundwrites,itsperformancewassimilartoOptFS. consistmainlyofsequentialoverwrites.
Macro-benchmarks: We run the Filebench File-
6.3 Resourceconsumption
server, Webserver, and Varmail workloads [17]. OptFS
performssimilarlytoext4orderedmodewithoutflushes Table 2 compares the resource consumption of OptFS
for Fileserver and Webserver. Varmail’s frequent and ext4 for a 660 second run of Varmail. OptFS con-
fsync() calls cause a significant number of flushes, sumes 10% more CPU than ext4 ordered mode without
leading to OptFS performing 7x better than ext4. ext4, flushes. Some of this overhead in our prototype can be
239
ecnamrofreP
dezilamroN

<!-- PAGE 13 -->
500 Filesystem CPU% Memory(MB)
400 ext4 without flushes ext4orderedmodewithflushes 3.39 486.75
OptFS ext4orderedmodewithoutflushes 14.86 516.03
300
OptFS 25.32 749.4
200
100 ext4 with flushes Table2:ResourceConsumption. Thetableshowstheav-
0 erageresourceconsumptionbyOptFSandext4orderedmode
32 64 128 512
fora660secondrunofFilebenchVarmail.OptFSincursaddi-
Journal Size (MB)
tionaloverheadduetotechniqueslikedelayedcheckpointing.
Figure 9: Performance with Small Journals. Thefig-
ureshowsthevariationinOptFSperformanceontheMySQL
gedit SQLite
OLTP benchmark as the journal size is varied. When OptFS
ext4w/oext4w/OptFSext4w/oext4w/OptFS
runsoutofjournalspace,itissuesflushestosafelycheckpoint
flush flush flush flush
transactions.Notethateveninthisstressscenario,OptFSper- Totalcrashpoints 50 50 50 100 100 100
formanceis5xbetterthanext4orderedmodewithflushes. Inconsistent 7 0 0 73 0 0
Oldstate 26 21 36 8 50 76
attributed to CRC32 data checksumming and the back-
Newstate 17 29 14 19 50 24
groundthreadwhichfreesdatablockswithexpireddura-
Timeperop(ms) 1.12 39.4 0.84 23.38 152 15.3
bilitytimeouts,thoughfurtherinvestigationisrequired.
Table 3: Case Study: Gedit and SQLite. The table
OptFS delays checkpointing and holds metadata in
shows the number of simulated crashpoints that resulted in a
memory longer, thereby increasing memory consump-
consistentorinconsistentapplicationstateafterremounting.It
tion. Moreover, OptFS delays data writes until trans- alsoshowsthetimerequiredforanapplicationoperation.
action commit time, increasing performance for some
workloads (e.g., Filebench Createfiles), but at the cost TostudytheeffectivenessofOptFSforthisusage,we
ofadditionalmemoryload. modifiedgedittouseosync()insteadoffsync(),thus
ensuring order is preserved. We then take a block-level
6.4 Journalsize
I/Otracewhenrunningunderbothext4(withandwith-
WhenOptFSrunsoutofjournalspace,itissuesflushesin out flushes) and OptFS, and simulate a large number of
ordertocheckpointtransactionsandfreejournalblocks. crash points and I/O re-orderings in order to determine
To investigate the performance of OptFS in such a sit- what happens during a crash. Specifically, we create
uation, we reduce the journal size and run the MySQL a disk image that corresponds to a particular subset of
OLTP benchmark. The results are shown in Figure 9. writes taking place before a crash; we then mount the
Notethatduetoselectivejournaling,OptFSperformance image,runrecovery,andtestforcorrectness.
will be lower than that of ext4 without flushes, even Table3showsourresults. WithOptFS,thesavedfile-
with large journals. We find that OptFS performs well name always points to either the old or new versions of
with reasonably sized journals of 512 MB and greater; the data in their entirety; atomic update is achieved. In
only with smaller journal sizes does performance de- a fair number of crashes, old contents are recovered, as
gradenearthelevelofext4withflushes. OptFSdelayswritingupdates; thisisthebasictrade-off
OptFSmakes,increasingperformancebutdelayingdura-
7 Case Studies
bility. With ext4 (without flush), a significant number
of crashpoints resulted in inconsistencies, including un-
WenowshowhowtouseOptFSorderingguaranteesto
mountable file systems and corrupt data. As expected,
provide meaningful application-level crash consistency.
ext4(withflush)didbetter,resultinginneworoldcon-
Specifically, we study atomic updates in a text editor
tentsexactlyasdictatedbythefsync()boundary.
(gedit)andloggingwithinadatabase(SQLite).
ThelastrowofTable3comparestheperformanceof
7.1 AtomicUpdatewithinGedit
atomic updates in OptFS and ext4. OptFS delivers per-
Manyapplicationsatomicallyupdateafilewiththefol- formance similar to ext4 without flushes, roughly 40x
lowing sequence: first, create a new version of the file fasterperoperationthanext4withflushes.
under a temporary name; second, call fsync() on the
7.2 TemporaryLogginginSQLite
filetoforceittodisk;third,renamethefiletothedesired
filename,replacingtheoriginalatomicallywiththenew We now investigate the use of osync() in a database
contents (some applications issue another fsync() to managementsystem,SQLite.ToimplementACIDtrans-
the parent directory, to persist the name change). The actions, SQLite first creates a temporary log file, writes
gedittexteditor,whichwestudyhere,performsthisse- someinformationtoit,andcallsfsync(). SQLitethen
quencetoupdateafile,ensuringthateithertheoldornew updatesthedatabasefileinplace,callsfsync()onthe
contentsareinplaceintheirentirety,butneveramix. database file, and finally deletes the log file. After a
240
s/xT

<!-- PAGE 14 -->
crash, if a log file is present, SQLite uses the log file plication developers: Featherstitch requires developers
forrecovery(ifnecessary);thedatabaseisguaranteedto to explicitly encapsulate sets of file-system operations
berecoveredtoeitherthepre-orpost-transactionstate. into units called patchgroups and define dependencies
Although SQLite transactions provide durability by between them. Since osync() builds upon the famil-
default,itsdevelopersassertthatmanysituationsdonot iar semantics of fsync(), we believe it will be easier
requireit,andthat“sync”canbereplacedwithpureor- forapplicationdeveloperstouse.
deringpointsinsuchcases. Thefollowingisanexcerpt Other work on “rethinking the sync” [19] has a sim-
fromtheSQLitedocumentation[29]: ilar flavor to our work. In that work, the authors clev-
erly note that disk writes only need to become durable
Aslongasallwritesthatoccurbeforethesync
when some external entity can observe said durability;
are completed before any write that happens
thus, by delaying persistence until such externalization
afterthesync,nodatabasecorruptionwilloc-
occurs, hugegainsinperformancecanberealized. Our
cur. [...] the database will at least continue
workiscomplimentary, inthatitreducesthenumberof
tobeconsistent, andthatiswhatmostpeople
such durability events, instead enforcing a weaker (and
careabout(emphasisours).
higher performance) ordering among writes, but avoid-
We now conduct the same consistency and perfor- ingthecomplexityofimplementingdependencytracking
mance tests for SQLite. With a small set of tables withintheOS.Incaseswheredurabilityisrequired(i.e.,
( 30KBinsize),wecreateatransactiontomoverecords applicationsusedsync()andnotosync()),optimistic
≈
fromonehalfthetablestotheotherhalf. Afterasimu- journalingdoesnotprovidemuchgain;thus,Nightingale
lated disk image that corresponds to a particular crash- etal.’sworkstillcanbeofbenefittherein.
point is mounted, if consistent, SQLite should convert More recently, Chidambaram et al. implement
the database to either the pre-transaction (old) or post- NoFS [6], which removes the need for any ordering to
transaction(new)state. TheresultsinTable3aresimilar diskatall, thusprovidingexcellentperformance. How-
tothegeditcase-study:OptFSalwaysresultsinaconsis- ever, a lack of ordered writes means certain kinds of
tent state, while ext4, without flushes, does not. OptFS crashes can lead to a recovered file system that is con-
performs10xbetterthanext4withflushes. sistent, but that contains data from partially completed
operations. Asaresult,NoFScannotimplementatomic

## 8 Related Work
actions, such as rename(). Atomic rename is critical
A number of approaches to building higher performing inthefollowingupdatesequence: createtemporaryfile;
filesystems relatetoour workon OptFS and optimistic write temporary file with the entire contents of the old
crashconsistency.Forexample,SoftUpdates[11]shows file, plus updates; persist temporary file via fsync();
howtocarefullyorderdiskupdatessoastoneverleave atomically rename temporary file over old file. At the
anon-diskstructureinaninconsistentform. Incontrast endofthissequence,thefileshouldexistineithertheold
withOptFS,FreeBSDSoftUpdatesissuesflushestoim- stateorthenewstatewithalltheupdates. Ifrename()
plement fsync() and ordering (although the original is not atomic, or operations can be re-ordered, the en-
workmodifiedtheSCSIdrivertoavoidissuingflushes). tirefilecouldbelostduetoaninopportunecrash(some-
Given the presence of asynchronous durability noti- thingthathasbeenobservedindeployment[9]). OptFS,
fications, Soft Updates could be modified to take ad- in contrast, realizes many of the benefits of the NoFS
vantage of such signals. We believe doing so would approach but still delivers meaningful semantics upon
bemorechallengingthanmodifyingjournalingfilesys- whichhigher-levelapplicationsemanticscanbebuilt.
tems; while journaling works at the abstraction level of Some real systems provide different flavors of
metadataanddata,SoftUpdatesworksdirectlywithfile- fsync() to applications. For example, on Mac OS X,
systemstructures,significantlyincreasingitscomplexity. fsync() only ensures that writes have been issued to
Our work is similar to that of Frost et al.’s work on the disk from main memory; as the man page states, if
Featherstitch [10], which provides a generalized frame- anapplicationdesiresdurability,itshouldcallfcntl()
work to order file-system updates, in either a soft- with the F FULLSYNC flag. While the latter is identical
updating or journal-based approach. Our work instead to dsync(), the former is not equivalent to osync();
focuses on delayed ordering for journal commits; some importantly, simply flushing a write to the disk cache
ofourtechniquescouldincreasethejournalperformance does not provide any higher-level ordering guarantees
observedintheirwork. andthusdoesnotserveasasuitableprimitiveatopwhich
Featherstitch provides similar primitives for ordering tobuildapplicationconsistency; incontrast,aswehave
and durability: pg depend() is similar to osync(), shown,osync()isquiteaptforthisusagescenario.
whilepg sync()issimilartodsync(). Themaindif- Prior work in distributed systems aims to measure
ference lies in the amount of work required from ap- eventual consistency (among replicas) and understand
241

<!-- PAGE 15 -->

## 9 Conclusion
Wepresentoptimisticcrashconsistency,anewapproach
to crash consistency in journaling file systems that uses
a range of novel techniques to obtain both a high level
Technique
of consistency and excellent performance in the com-
File-systemcheck L H L L √√
× moncase. Weintroducetwonewfile-systemprimitives,
Metadatajournaling MMH H √
×× osync()anddsync(), whichdecoupleorderingfrom
Datajournaling HMH H √
×× durability,andshowthattheycanprovidebothhighper-
SoftUpdates MMH H √ √
× formance and meaningful semantics for application de-
Copy-on-write HMH H √
×× velopers. Webelievethatsuchdecouplingholdsthekey
Backpointer-BasedConsistency MH H L √√
× to resolving the constant tension between consistency
OptimisticCrashConsistency H H H H √√√
∗ andperformanceinfilesystems.
Table 4: Consistency Techniques. Thetablecompares The source code for OptFS can be obtained at:
various approaches to providing consistency in file systems. http://www.cs.wisc.edu/adsl/Software/optfs.
Legend:L–Low,M–Medium,H–High.H indicatesthatop- We hope that this will encourage adoption of the
∗
timisticcrashconsistencycanprovideimmediatedurability,if optimisticapproachtoconsistency.
required,usingdsync().Notethatonlyoptimisticcrashcon-
sistencyprovidessupportfortransactions,immediatedurabil-
Acknowledgments
ityondemand,andhighperformancewhileeliminatingflushes
inthecommoncase.
We thank James Mickens (our shepherd), the anony-
why it works in practice, similar to how probabilistic mous reviewers, and Eddie Kohler for their insightful
crash consistency seeks to understand how file systems comments. We thank Mark Hill, Michael Swift, Ric
maintaincrashconsistencywithoutflushes.Yuetal.pro- Wheeler,Joo-youngHwang,SankaralingamPanneersel-
videmetricstomeasureconsistencyamongreplicasand vam, MohitSaxena, AsimKadav, ArunKumar, andthe
show that such quantification allows replicated services membersoftheADSLlabfortheirfeedback. Wethank
to make useful trade-offs [39]. Bailis et al. bound data Sivasubramanian Ramasubramanian for helping us run
stalenessineventuallyconsistentdistributedsystemsand the probabilistic crash consistency experiments. This
explainwhyeventualconsistencyworksinpractice[2]. material is based upon work supported by the NSF un-
Finally,wecompareoptimisticcrashconsistencywith der CNS-1319405 and CNS-1218405 as well as dona-
other approaches to providing crash consistency in file tionsfromEMC,Facebook,Fusion-io,Google,Huawei,
systems. We have discussed some of them, such as Microsoft, NetApp, Sony, and VMware. Any opin-
SoftUpdatesandBackpointer-BasedConsistency,inde- ions,findings,andconclusions,orrecommendationsex-
tail. Table4broadlycomparesvariousconsistencytech- pressedhereinarethoseoftheauthorsanddonotneces-
niques on aspects such as durability, availability, and sarilyreflecttheviewsoftheNSForotherinstitutions.
performance. Transactional support indicates support
for multi-block atomic operations such as rename().
Flush-free indicates that the technique does not issue
flushesinthecommoncase.
We observe that there are four approaches which
are optimistic: the file-system check [5], Soft Updates,
Backpointer-Based Consistency, and Optimistic Crash
Consistency. Soft Updates issues flushes to ensure or-
dering,andhenceisnotflush-free. Whilethefile-system
checkandbackpointer-basedconsistencyarecompletely
flush-free, they cannot force writes to disk, and hence
have eventual durability. Pessimistic approaches like
journalingandcopy-on-writeemployflushestoprovide
transactionalsupportandhighlevelsofconsistencyand
durability; however, they cannot implement ordering
withoutflushes,andhenceofferreducedperformanceon
workloadswithmanyorderingpoints. Duetoosync()
and dsync(), optimistic crash consistency can persist
writesondemand(leadingtoimmediatedurability),and
yetremainflush-freewhenonlyorderingisrequired.
242
ycnetsisnoC
ecnamrofreP
ytilibaliavA
ytilibaruD
troppusXT
eerf-hsulF citsimitpO

<!-- PAGE 16 -->
References [20] Swapnil Patil, Anand Kashyap, Gopalan Sivathanu, and Erez
Zadok. I3FS:AnIn-kernelIntegrityCheckerandIntrusionde-
[1] Alexey Kopytov. SysBench: a system performance bench- tection File System. In LISA ’04, pages 69–79, Atlanta, GA,
mark. http://sysbench.sourceforge.net/index. November2004.
html,2004.
[21] ZacharyN.J.Peterson.DataPlacementforCopy-on-writeUsing
[2] Peter Bailis, Shivaram Venkataraman, Michael J. Franklin, VirtualContiguity.Master’sthesis,U.C.SantaCruz,2002.
JosephM.Hellerstein,andIonStoica.ProbabilisticallyBounded
[22] VijayanPrabhakaran,AndreaC.Arpaci-Dusseau,andRemziH.
StalenessforPracticalPartialQuorums. PVLDB,5(8):776–787,
Arpaci-Dusseau. AnalysisandEvolutionofJournalingFileSys-
2012.
tems.InUSENIX’05,pages105–120,Anaheim,CA,April2005.
[3] SteveBest. JFSOverview. http://jfs.sourceforge. [23] Vijayan Prabhakaran, Lakshmi N. Bairavasundaram, Nitin
net/project/pub/jfs.pdf,2000.
Agrawal, Haryadi S. Gunawi, Andrea C. Arpaci-Dusseau, and
[4] JohnS.Bucy,JiriSchindler,StevenW.Schlosser,andGregoryR. RemziH.Arpaci-Dusseau. IRONFileSystems. InSOSP’05,
Ganger. TheDiskSimSimulationEnvironmentVersion4.0Ref- pages206–220,Brighton,UK,October2005.
erenceManual. TechnicalReportCMU-PDL-08-101,Carnegie [24] MargoSeltzer,PeterChen,andJohnOusterhout. DiskSchedul-
MellonUniversity,May2008. ingRevisited. InUSENIXWinter’90,pages313–324,Washing-
[5] RemyCard,TheodoreTs’o,andStephenTweedie. Designand ton,DC,January1990.
Implementation of the Second Extended Filesystem. In First [25] Margo I. Seltzer, Gregory R. Ganger, M. Kirk McKusick,
DutchInternationalSymposiumonLinux, Amsterdam, Nether- KeithA.Smith, CraigA.N.Soules, andChristopherA.Stein.
lands,December1994. JournalingVersusSoftUpdates: AsynchronousMeta-dataPro-
[6] VijayChidambaram,TusharSharma,AndreaC.Arpaci-Dusseau, tectioninFileSystems.InUSENIX’00,pages71–84,SanDiego,
andRemziH.Arpaci-Dusseau. ConsistencyWithoutOrdering. CA,June2000.
InFAST’12,pages101–116,SanJose,CA,February2012. [26] DickSites. HowFastIsMyDisk? SystemsSeminarattheUni-
[7] James Cipar, Greg Ganger, Kimberly Keeton, Charles B Mor- versityofWisconsin-Madison, January2013. http://www.
reyIII,CraigANSoules,andAlistairVeitch. LazyBase:trading
cs.wisc.edu/event/how-fast-my-disk.
freshnessforperformanceinascalabledatabase.InEuroSys’12, [27] DavidA.Solomon.InsideWindowsNT.MicrosoftProgramming
pages169–182,Bern,Switzerland,April2012. Series.MicrosoftPress,2ndedition,May1998.
[8] JonathanCorbet.BarriersandJournalingFilesystems.http:// [28] JonA.SolworthandCyrilU.Orji. Write-OnlyDiskCaches. In
lwn.net/Articles/283161,May2008. SIGMOD’90,pages123–132,AtlanticCity,NJ,May1990.
[9] Jonathan Corbet. That massive filesystem thread. http:// [29] SQLite Team. How To Corrupt An SQLite Database
lwn.net/Articles/326471/,March2009. File. http://www.sqlite.org/howtocorrupt.html,
2011.
[10] Christopher Frost, Mike Mammarella, Eddie Kohler, Andrew
de los Reyes, Shant Hovsepian, Andrew Matsuoka, and Lei [30] MartingSteigerwald. ImposingOrder. LinuxMagazine, May
Zhang. GeneralizedFileSystemDependencies. InSOSP’07, 2007.
pages307–320,Stevenson,WA,October2007.
[31] Christopher A. Stein, John H. Howard, and Margo I. Seltzer.
[11] GregoryR.GangerandYaleN.Patt. MetadataUpdatePerfor- UnifyingFileSystemProtection. InUSENIX’01,pages79–90,
manceinFileSystems. InOSDI’94, pages49–60, Monterey, Boston,MA,June2001.
CA,November1994.
[32] AdanSweeney,DougDoucette,WeiHu,CurtisAnderson,Mike
[12] MauriceHerlihy. ApologizingVersusAskingPermission: Op- Nishimoto,andGeoffPeck. ScalabilityintheXFSFileSystem.
timistic Concurrency Control for Abstract Data Types. ACM InUSENIX1996,SanDiego,CA,January1996.
TransactionsonDatabaseSystems(TODS),15(1):96–124,1990. [33] Theodore Tso. Re: [PATCH 0/4] (RESEND) ext3[34] barrier
[13] D. M. Jacobson and J. Wilkes. Disk Scheduling Algorithms changes. Linux Kernel Mailing List. http://article.
BasedonRotationalPosition. TechnicalReportHPL-CSP-91-7, gmane.org/gmane.comp.file-systems.ext4/
HewlettPackardLaboratories,1991. 6662,May2008.
[14] KnowledgeTek. Serial ATA Specification Rev. 3.0 Gold. [34] TheodoreTs’oandStephenTweedie. FutureDirectionsforthe
http://www.knowledgetek.com/datastorage/ Ext2/3Filesystem.InFREENIX’02,Monterey,CA,June2002.
courses/SATA_3.0-8.14.09(CD).pdf,2009. [35] StephenC.Tweedie.JournalingtheLinuxext2fsFileSystem.In
[15] CharlesM.Kozierok. OverviewandHistoryoftheSCSIInter- TheFourthAnnualLinuxExpo, Durham, NorthCarolina, May
face. http://www.pcguide.com/ref/hdd/if/scsi/ 1998.
over-c.html,2001. [36] YangWang,ManosKapritsos,ZuochengRen,PrinceMahajan,
[16] Hsiang-TsungKungandJohnTRobinson.OnOptimisticMeth- JeevithaKirubanandam,LorenzoAlvisi,andMikeDahlin. Ro-
odsforConcurrencyControl. ACMTransactionsonDatabase bustnessintheSalusScalableBlockStore. InNSDI’13,pages
Systems(TODS),6(2):213–226,1981. 357–370,Lombard,IL,April2013.
[37] Ralph O. Weber. SCSI Architecture Model - 3 (SAM-
[17] Richard McDougall and Jim Mauro. Filebench. http://
3). http://www.t10.org/ftp/t10/drafts/sam3/
sourceforge.net/apps/mediawiki/filebench/
sam3r14.pdf,September2004.
index.php?title=Filebench,2005.
[38] B. L. Worthington, G. R. Ganger, and Y. N. Patt. Scheduling
[18] MarshallKirkMcKusick. DisksfromthePerspectiveofaFile
AlgorithmsforModernDiskDrives.InSIGMETRICS’94,pages
System.CommunicationsoftheACM,55(11),2012.
241–251,Nashville,TN,May1994.
[19] EdmundB.Nightingale,KaushikVeeraraghavan,PeterMChen,
[39] HaifengYuandAminVahdat. DesignandEvaluationofaCon-
andJasonFlinn. RethinktheSync. InOSDI’06,pages1–16,
tinuousConsistencyModelforReplicatedServices.InOSDI’00,
Seattle,WA,November2006.
SanDiego,CA,October2000.
243