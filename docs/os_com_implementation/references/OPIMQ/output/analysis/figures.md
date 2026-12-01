# Figures & Tables

### Figure 1 (Page 2) ![fig-01](figures/fig-01.png)

**Caption:** 4KBrandomwritethroughputwithstorageorder
Order-Preserving Mapping Table Update,FTL can update
guarantee: EXT4 with Transfer-and-Flush (EXT4), EXT4
the mapping table with respect to the storage order. With
with Wait-on-Dispatch in Single Command Queue (Wait-
Sibling-AwareDelayedMapping,FTLcanupdatethemap-
on-Dispatch w/ SQ), and EXT4 with Wait-on-Dispatch in
pingtableonlywhenthedual-streamwritesatisfiesthestor-
OPIMQ(Wait-on-Dispatchw/OPIMQ)
ageorderinbothstreams.LinuxIOstackwithOPIMQout-
performsthevanillaLinuxIOstackby2.9×,2.8×,and2.9×
underFilebenchvarmail,dbench,andsysbench,respectively. order among write requests prevents the application from
Theorder-preservingFTLaccompaniesa1.1%performance fullyleveragingtheperformancecapabilitiesoftheunderly-
penaltyinaddresstranslationcomparedtolegacyFTL. ingstorage.
Afewworksproposethestorageorderguaranteemecha-
nismsthatdispensewithTransfer-and-Flush[11,24,25,34].
1 Introduction
BarrierFS[34]exploitsthecache barriercommandtoen-
surethestorageorderandeliminatestheneedforTransfer-
We observed phenomenal advancements in storage device
and-Flush to satisfy the storage orderconstraint. However,
technology from the perspective of both performance and
BarrierFS works only in a single-queue IO stack, e.g.,
capacity.Forthepastseveraldecades,thestorageperformance
eMMC[8]andSATA[7].
hasincreasedby1800×(from300IOPSHDDto550KIOPS
ThemodernIOstackadoptsamulti-queueorganization,
IntelOptane900P[4]).Itisthankstotheconcurrencyand
wherethehostdefinesthemultiplerequestqueues[5],andthe
parallelismintroducedinstoragedevices:multiplecommand
storagedevicedefinesmultiplecommandqueues[6].Single-
queues[5,6],aswellasthewiderchannel/wayparallelismof
queue-basedorder-preservingmechanismsleavesubstantial
storagecontrollers[14].
roomforimprovementinleveragingtheinherentparallelism
Inmanyapplications,ensuringtheorderinwhichasetof
and scalability of multi-queue IO stacks. We examine the
blocksbecomesdurable,storageorder,isanessentialrequire-
performanceofthreedifferentstorageorderguaranteemech-
ment,e.g.,filesystemjournaling[33],log-structuredfilesys-
anisms:Transfer-and-Flush,Wait-On-Dispatchwithasingle
tem[30],soft-update[26],anddatabasetransaction[28].The
queue,andWait-on-DispatchwithOPIMQ.Toexaminethe
applicationensuresthestorageorderthroughaverycostly
many-corescalabilityofthestorageorderguaranteemech-
approach:interleavingthewriterequestswithTransfer-and-
anism,wevaryboththenumberofthreadsandthenumber
Flush[34].Itdispatchesthefollowingrequestonlyafterthe
ofcommandqueuesinthestoragedevicefromonetoforty.
datablocksassociatedwiththeprecedingrequesthavebeen

<details>
<summary>Surrounding context</summary>

<!-- PAGE 2 -->
OPIMQ: Order Preserving IO stack for Multi-Queue Block Device
JieunKim1,JoontaekOh∗2,JuwonKim1,SeungWonYoo1,andYoujipWon1
1KoreaAdvancedInstituteofScienceandTechnology
2UniversityofWisconsin-Madison
Abstract Wait-on-Dispatch w/ OPIMQ Wait-on-Dispatch w/ SQ EXT4
In this work,we address the issue of ensuring the storage Ideal (raw dev, iodepth=64)
orderinthemulti-queueIOstackandproposeOPIMQ,an 800
Order-PreservingIOStackforMulti-QueueBlockDevices. 600
OPIMQ consists of four key components: Epoch Pinning, 400
Dual-StreamWrite,Order-PreservingMappingTableUpdate
200
andSibling-awareDelayedMapping.WithEpochPinning,
0
we can preserve intra-stream order dependency across dif- 0 5 10 15 20
ferentqueues.WithDual-StreamWrite,wecanpreservethe # of Cores (SQ/CQ pairs)
inter-streamorderdependencyacrossdifferentthreads.With
Figure1:4KBrandomwritethroughputwithstorageorder
Order-Preserving Mapping Table Update,FTL can update
guarantee: EXT4 with Transfer-and-Flush (EXT4), EXT4
the mapping table with respect to the storage order. With
with Wait-on-Dispatch in Single Command Queue (Wait-
Sibling-AwareDelayedMapping,FTLcanupdatethemap-
on-Dispatch w/ SQ), and EXT4 with Wait-on-Dispatch in
pingtableonlywhenthedual-streamwritesatisfiesthestor-
OPIMQ(Wait-on-Dispatchw/OPIMQ)
ageorderinbothstreams.LinuxIOstackwithOPIMQout-
performsthevanillaLinuxIOstackby2.9×,2.8×,and2.9×
underFilebenchvarmail,dbench,andsysbench,respectively. order among write requests prevents the application from


</details>

---

### Figure 1 (Page 2) ![fig-01](figures/fig-01.png)

**Caption:** illustratestheresults.Idealrepresentsthecasewhere
transferredtothestoragedeviceandmadedurable.However,
thesystemachievesthemaximumthroughput:thereareforty
thisapproachneutralizesvariousconcurrencyandparallelism
threads,andeachthreaddispatchesthenextwriteimmediately
featuresofthemodernstoragedevice.Enforcingthestorage
afterdispatchingthepreviousone.LegacyEXT4ensuresthe
∗ThisworkwasdonewhiletheauthorwasagraduatestudentatKAIST. storageorderusingTransfer-and-Flush.InWait-On-Dispatch,
USENIX Association 23rd USENIX Conference on File and Storage Technologies 425
)SPOIK(
tuphguorhT

<!-- PAGE 3 -->
thebenchmarkdispatchesthenextrequestimmediatelyafter
dispatchingthepreviouswrite.InWait-On-Dispatchwitha
singlequeue,allrequestsaredirectedtothesamecommand
queue.TheoverheadofTransfer-and-Flushissevere.When
Transfer-and-Flushisusedtoensurethestorageorder,random
writethroughputrendersonly3.4%oftheidealthroughput.
TheperformanceofWait-On-Dispatchwithasinglequeue
reachesonly47%ofthatoftheidealthroughput.Theselimi-
tationshighlightthechallengesofensuringstorageorderin Figure2:Multi-QueueIOStack:Aconcept,SQ:submission
modernmulti-core,multi-queueenvironments. queue
Ensuring storage order in multi-queue block devices
datacenterenvironment.Despiteitssignificantpotential
presentssignificantchallenges:theIOstackmustguarantee
benefit,cache barrier commandhas been employedin
storageordernotonlywithinindividualqueuesbutalsoacross
onlythemobilestorageproductssinceithasbeeneffective
multiplequeues.Thisinter-queuestorageorderisparticularly
onlyinthesingle-queueIOstack.
challengingbecauseeachqueueoperatesindependentlyand
isscheduledwithoutcoordinationwithothers.HORAE[24] • ExploitingtheinternalparallelismofSSD.OPIMQen-
andMQFS[25]addresstheproblemofensuringstorageorder suresbothintra-streamandinter-streamorderdependencies
inthemulti-queueIOstack.Theirapproacheseitherunnec- whilemaximizingtheutilizationofmultiplequeuesand
essarilyimposestorageorderonirrelevantrequests[24]or CPUs. OPIMQ enables the hostto fully exploitthe rich
mayleadtosevereloadimbalancesacrossrequestqueuesand internalbandwidthofmodernFlashstorage.
CPUcores[25]. • Mitigating the overhead for storage order guarantee
Inthiswork,wedevelopanorder-preservingIOstackfor OPIMQ replaces costly Transfer-and-Flush mechanism
themulti-queueblockdevice,OPIMQ.OPIMQisgrounded with a lighter weight cache barrier command. It im-
uponthecachebarriercommandtoensurethestorageorder. proves the performance and scalability of the cloud ap-
Theessentialproblemistoensurethestorageorderbetween plications.
the write requests that are placed at different queues. The
writerequestsatdifferentqueuescanbeeitherfromthesame WeimplementOPIMQonLinux5.18.18.EXT4filesystem
threadorfromthedifferentthreads.Theformerandthelatter ported over OPIMQ achieves up to 2.8× and 2.9× higher
are called Intra-Stream Store Order Guarantee and Inter- throughput than EXT4 in dbench and sysbench, respec-
Stream Storage OrderGuarantee. Forintra-stream storage tively.
orderguarantee,wedevelopEpochPinning.EpochPinning
2 BackgroundandRelatedWorks
places IO requests in the same epoch at the same request
queueeventhoughthethreadismigratedtoanothercore.For 2.1 Multi-QueueIOStack
inter-streamstorageorderguarantee,wedevelopDual-Stream
Write. Dual-stream write is a special type of write request Multi-Queue BlockDevice Layer. Since Linux4.16,the
thatbelongstotwostreamssimultaneously.Order-preserving Linux kernel has defined more than one request queue at
FTL,OPFTL,is responsible for guaranteeing intra-stream theblockdevicelayer[5].Eachrequestqueueisscheduled
orderandinter-streamorderoftheIOcommands.WithOrder- independently. This is to mitigate the lock contention on
preservingMappingTableUpdate,OPFTLguaranteesthat therequestqueueamongthemultiplecores. Inthecurrent
thedatablocksbecomedurableinorder.WithSibling-Aware implementation,the Linux OS creates a request queue for
DelayedMapping,OPFTLensuresthatthedualstreamwrite eachCPUcoreandstaticallybindsarequestqueuetoeach
ismadedurableinordertosatisfytheorderingconstraintsof core.IOrequestsareinsertedtotherequestqueueattachedto
thetwostreamsthatitisassociatedwith. theCPUcorewheretheassociatedthreadisrunning.
Combinedallthesetogether,OPIMQcanensurethestor-
Multi-QueueBlockDevice. Modernstoragedevicesadopt
age order in the multi-queue IO stack fully exploiting the
parallelinternalorganization,includingmulti-channel/way
performance potentialofthe underlying storage device. In
architecture[17,20,23],andlargewritebackcaches.Tofully
ensuringthestorageorder,OPIMQallowstheOStofreely
utilizetherichinternalbandwidthofthestoragedevice,the
migrateathreadfromonecoretoanotherandallowstheIO
recent storage interfaces,e.g.,NVM Express (NVMe) [6],
requeststhataredependentoneachothertobeplacedatdif-
andUFS[16],exportmultiplecommandqueuestothehost.
ferentrequestqueues.Thecontributionofourworkcanbe
The NVMe storage device can export up to 64K SQ/CQ
summarizedasfollows:
pairs,andeachqueuecanhaveupto64Kcommands[6].The
• cache barriercommandforMulti-QueueSSD.OPIMQ storage controllerservices the commands from the queues
opensupannewavenueforthecache barriercommand independently. Typical scheduling policy includes Round-
tobeemployedinthestorageproductsfortheserverandthe Robin[6],WeightedRound-Robin[6,18,35],etc.
426 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 4 -->
Multi-QueueIOStack. Fig.2illustratestheorganizationof
theMulti-QueueIOstack.TheIOstackconsistsoffourlayers:
filesystem,blockdevicelayer,writebackcache(deviceside),
andstoragemedia.Anapplicationinvokesasystemcallto
(a)WaitforTransfer-and-Flush (b)WaitforDispatch
requestanIO.Then,thefilesystemconstructstheIOrequest
(e.g.,struct bioinLinux)forthesystemcallsfromtheap- Figure3:GuaranteeingtheStorageOrder
plication(Issue).BasedontheIOrequest(struct bio)from
Flushoverhead(Fig.3b).
the filesystem, the block device layer constructs a request
object (e.g., struct request) and places it in the per-core
requestqueue.Thedevicedriverassociatedwiththestorage 3 ProblemFormulation
deviceremovestherequestfromtherequestqueue,constructs
Inthiswork,wedevelopamechanismthatensuresthestorage
the command,e.g., struct nvme_command,and places it in
orderinthemulti-queueblockdevice.Weliketoensurethe
the command queue (Dispatch). The storage controller re-
storageorderwithoutrelyingonthetransfer-and-flush.The
movesthecommandfromthecommandqueueandservices
keychallengeispreservingthestorageorderamongthere-
it(Transfer),e.g.,transferringthedatafromthehosttothe
questsplacedatthedifferentcommandqueues.Assumethat
writebackcacheinthestoragedevice(write)ortransferring
thewriterequests,whichmustadheretoaspecificstorageor-
thedatafromthestoragedevicetothehost(read).Thestorage
der,areinsertedintodifferentcommandqueues.Thetransfer
controllerflushesthedatablocksfromthewritebackcache
orderofthewriterequestscanberearrangedbythestorage
(Durable). This occurs either through its own internal pe-
controller,accordingtoitsschedulingpolicy,potentiallyde-
riodic activity orby an explicit request from the host,e.g.,
viatingfromtheirissuedorder.Thestorageorderdependency
flushcommand.Finally,thestoragecontrollerupdatesthe
acrossthedifferentcommandqueuescanariseintwocases:
mapping table so that the host can access the flushed data
intra-streamstorageorderandinter-streamstorageorder.
blocks(Persist).
Weusebarrier-EXT4todemonstratetheissuesandchal-
lengeswithguaranteeingintra-streamstorageorderandinter-
2.2 StorageOrderRevisited streamstorageorder.Barrier-EXT4iscache-barrier-enabled
versionofEXT4.Incommittingajournaltransaction,EXT4
The storage device exports a well-defined, rigid interface
writesthedirtypages,journallogblocks,andajournalcom-
[6,7,16,29]tothehostcomputer.Thisstrictlayeredorgani-
mitblockinorder.Toensurethestorageorderbetweenthe
zationseparatesthestoragedevicefromthehostcomputer
dirtypagesandthejournallogblocks,JBDthreadstartswrit-
andallowsthestoragesystemtoevolveindependentlyofthe
ing the journal log blocks only after all write requests for
host.Althoughtheindependentisolationbetweenthestorage
the dirty pages are serviced. To ensure the storage order
systemandthehostcomputerhasledtophenomenaladvance-
between the log blocks andthe commitblock,JBD thread
mentsinstoragedevicetechnology,italsocreatessignificant
writesthejournalcommitblockafterthejournallogblocksbe-
challengesforcollaborationbetweenthehostcomputerand
comedurable.Inbarrier-EXT4,bothoftheseorder-preserving
thestoragedevice.
mechanisms are replaced with cache barrier. In barrier-
Ensuringthestorageorderisanend-to-endrequirement. EXT4,thefilesystemissuescache barriercommandright
Toensurethestorageorderimposedbytheapplication,each afteritissuesthewriterequestfordirtypages.Then,theJBD
layeroftheIOstack,thefilesystem,theblocklayer,andthe threadstartswritingthelogblockswithoutwaitingforthe
storage device,needs to satisfy a certain partial order in a writerequestsforthedirtypagestofinish.Likewise,theJBD
conjunctivemanner.However,thestrictlayeredorganization threadissuesacachebarriercommandafteritissuesthewrite
of the modern IO stack makes it practically impossible to requests forlog blocks. Then,itwrites the journalcommit
passtheorderingconstraintfromonelayertoanotherandto blockwithoutwaitingforthejournallogblockstobecome
enforcetheotherlayerstopreservethepartialorderthatone durable. Barrier-EXT4workscorrectlyinthesinglequeue
layerhaspassed.Duetothisreason,theapplicationsneedto order-preservingIOstack[34].
enforcethestorageorderusingahighlyexpensivemethod:
interleavingwriterequestswiththecostlyTransfer-and-Flush 3.1 Model
mechanism(Fig.3a).Itneutralizesvariousconcurrencyand
parallelismfeaturesofthemodernstoragedevice,e.g.,deep AstreamisasetofIOrequestsfromthesamethread.Wede-
commandqueue,largewritebackcache,multi-channel/way finewriterequeststhatmustbesubjecttoorderingconstraints
controller.Whentheapplicationneedstoensurethestorage asorderedwrites.Wealsocallthewriterequeststhatarenot
order among the write requests,it fails to fully utilize the associated with any ordering constraints unordered writes.
performancepotentialoftheunderlyingstorage.Whenthe Therearefourcaseswherethepagecachecontentsarewrit-
IOstackcanpreservethepartialorderacrossthelayers,the tentothedisk:periodicpagecacheflush(pdflush),periodic
applicationcanensurethestorageorderwithoutTransfer-and- journaling(JBD),sync()callandfsync()call.Thepdflush
USENIX Association 23rd USENIX Conference on File and Storage Technologies 427

<!-- PAGE 5 -->

<details>
<summary>Surrounding context</summary>

<!-- PAGE 2 -->
OPIMQ: Order Preserving IO stack for Multi-Queue Block Device
JieunKim1,JoontaekOh∗2,JuwonKim1,SeungWonYoo1,andYoujipWon1
1KoreaAdvancedInstituteofScienceandTechnology
2UniversityofWisconsin-Madison
Abstract Wait-on-Dispatch w/ OPIMQ Wait-on-Dispatch w/ SQ EXT4
In this work,we address the issue of ensuring the storage Ideal (raw dev, iodepth=64)
orderinthemulti-queueIOstackandproposeOPIMQ,an 800
Order-PreservingIOStackforMulti-QueueBlockDevices. 600
OPIMQ consists of four key components: Epoch Pinning, 400
Dual-StreamWrite,Order-PreservingMappingTableUpdate
200
andSibling-awareDelayedMapping.WithEpochPinning,
0
we can preserve intra-stream order dependency across dif- 0 5 10 15 20
ferentqueues.WithDual-StreamWrite,wecanpreservethe # of Cores (SQ/CQ pairs)
inter-streamorderdependencyacrossdifferentthreads.With
Figure1:4KBrandomwritethroughputwithstorageorder
Order-Preserving Mapping Table Update,FTL can update
guarantee: EXT4 with Transfer-and-Flush (EXT4), EXT4
the mapping table with respect to the storage order. With
with Wait-on-Dispatch in Single Command Queue (Wait-
Sibling-AwareDelayedMapping,FTLcanupdatethemap-
on-Dispatch w/ SQ), and EXT4 with Wait-on-Dispatch in
pingtableonlywhenthedual-streamwritesatisfiesthestor-
OPIMQ(Wait-on-Dispatchw/OPIMQ)
ageorderinbothstreams.LinuxIOstackwithOPIMQout-
performsthevanillaLinuxIOstackby2.9×,2.8×,and2.9×
underFilebenchvarmail,dbench,andsysbench,respectively. order among write requests prevents the application from


</details>

---

### Figure 6 (Page 5) ![fig-06](figures/fig-06.png)

**Caption:** Inter-streamorderdependencybetweenfsync()

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
Multi-QueueIOStack. Fig.2illustratestheorganizationof
theMulti-QueueIOstack.TheIOstackconsistsoffourlayers:
filesystem,blockdevicelayer,writebackcache(deviceside),
andstoragemedia.Anapplicationinvokesasystemcallto
(a)WaitforTransfer-and-Flush (b)WaitforDispatch
requestanIO.Then,thefilesystemconstructstheIOrequest
(e.g.,struct bioinLinux)forthesystemcallsfromtheap- Figure3:GuaranteeingtheStorageOrder
plication(Issue).BasedontheIOrequest(struct bio)from
Flushoverhead(Fig.3b).
the filesystem, the block device layer constructs a request
object (e.g., struct request) and places it in the per-core
requestqueue.Thedevicedriverassociatedwiththestorage 3 ProblemFormulation
deviceremovestherequestfromtherequestqueue,constructs
Inthiswork,wedevelopamechanismthatensuresthestorage
the command,e.g., struct nvme_command,and places it in
orderinthemulti-queueblockdevice.Weliketoensurethe
the command queue (Dispatch). The storage controller re-
storageorderwithoutrelyingonthetransfer-and-flush.The
movesthecommandfromthecommandqueueandservices
keychallengeispreservingthestorageorderamongthere-
it(Transfer),e.g.,transferringthedatafromthehosttothe
questsplacedatthedifferentcommandqueues.Assumethat
writebackcacheinthestoragedevice(write)ortransferring
thewriterequests,whichmustadheretoaspecificstorageor-
thedatafromthestoragedevicetothehost(read).Thestorage
der,areinsertedintodifferentcommandqueues.Thetransfer
controllerflushesthedatablocksfromthewritebackcache
orderofthewritereq

</details>

---

### Figure 4 (Page 5) ![fig-04](figures/fig-04.png)

**Caption:** Streambounceandintra-streamstorageorder;JBD
callerthreadT andtheJBD,inbarrier-EXT4
1
threadinbarrier-EXT4
requestforthejournalcommitblock(JC).Thewriterequest
daemonandsync()createtheunorderedwriterequests.An for the journal commit block is placed at SQ2. If the stor-
fsync()orperiodicjournalcommitcreatetheorderedwrite age controller services the requests in SQ1 and SQ2 in a
requests. round-robinfashion,thewriterequestforthejournalcommit
An epoch is a set of ordered write requests that can be block, JC, is serviced before the JL 2 and JL 3 are. Subse-
reordered or coalesced with each other. The cache barrier quently,thejournalcommitblockcanbecomedurablewhile
commanddelimitstheepochforeachstream.Writerequests some of the log blocks are in transit. The storage orderof
enclosedwithin"{}"correspondtoasingleepoch.E
k
repre- {JL 1,JL 2,JL 3}(cid:55)→{JC}canbecompromised.
sentthekthepoch.Torepresenttheorderoftwoepochs,we Thestreambounceisthenormratherthananexception.
usethe"(cid:55)→"notation. Allwriterequeststhatbelongtothe We run varmail [32] benchmark with twenty threads. The
precedingepochmustbepersistedinstoragebeforeanywrite serverhas40CPUcores.varmailbenchmarkisknownfor
requestsfromthesubsequentepoch. its frequent fsync() calls. We set the number of applica-
tionthreadsmuchsmallerthanthenumberofCPUsinthe
3.2 Intra-StreamStorageOrderGuarantee system. This is to prohibit the work-stealing module from
migrating the threads unnecessarily. We keep track of the
Theoperatingsystemusestheworkstealing[10]tobalance CPU core on whichthe JBD threadruns. Fig. 5 illustrates
theloadamongthemultiplecoresinthesystem.Thewrite theresults.Contrarytoourexpectations,thework-stealing
requests in a stream can be placed in different queues due module keeps migrating the JBD thread from one core to
totheworkstealing,andastreamcanbesplitovermultiple anothereventhoughthetotalnumberofthreadsinthesystem
queues.Werefertothisphenomenonasstreambounce. ismuchsmallerthanthenumberofcoresinthesystem.De-
We explain howthe stream bounce can compromise the tailedanalysisoftheworking-stealingalgorithmofLinuxOS
storage order among the requests in a stream. Fig. 4 il- isbeyondthescopeofthiswork.Inthisexperiment,wefind
lustrates an example. For ease of explanation, we use the that the JBD thread switches the CPU core approximately
barrier-EXT4. Suppose that the JBD commits the running onceevery120ms(532timesin60seconds).
transaction and creates three write requests for the jour-
nallogblocks(JL ,JL ,JL ),andonewriterequestforthe
1 2 3
3.3 Inter-StreamStorageOrderGuarantee
journalcommitblock(JC). Thejournallogblocksandthe
journalcommitblockshouldbemadedurableinorder,i.e.,
The write requests from different threads may bear order-
{JL ,JL ,JL }(cid:55)→{JC}.Assumethatthework-stealingmod-
1 2 3
ingdependencyamongthem.Wecallthissituationaninter-
uleschedulestheJBDthreadfromcore1tocore2afterthe
streamstorageorder.
JBDinsertsthewriterequestsforJL ,JL ,JL ,andacache
1 2 3
Weexplainhowtheinter-streamstorageordercanbecom-
barriercommand. These requests are placedatSQ1. After
promisedin a multi-queue IO stack. We use barrier-EXT4
theJBDthreadismigratedtocore2,itgeneratesthewrite
journalingasanexample.InEXT4(andbarrier-EXT4)jour-
naling,dirtypagesshouldbemadedurableaheadofthejour-
nalcommitblock.Thereisanorderingdependencybetween
40
thetwodifferentstreams:thewriterequestsfromtheappli-
30
cation thread and the write requests from the JBD thread.
20 Fig.6illustratesanexample.Anapplicationthread,T ,calls
1
10 fsync().Itissuesthewriterequestsforthedirtypages,D ,
1
0 D ,andD .Immediatelyafterdispatchingthewriterequest
0 5 10 15 20 25 30 35 40 45 50 55 60 2 3
Time (sec) D 3,T 1wakesuptheJBDthread.JBDthreadisdeployedata
differentcorethanT .TheJBDthreaddispatchesonewrite
1

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
Multi-QueueIOStack. Fig.2illustratestheorganizationof
theMulti-QueueIOstack.TheIOstackconsistsoffourlayers:
filesystem,blockdevicelayer,writebackcache(deviceside),
andstoragemedia.Anapplicationinvokesasystemcallto
(a)WaitforTransfer-and-Flush (b)WaitforDispatch
requestanIO.Then,thefilesystemconstructstheIOrequest
(e.g.,struct bioinLinux)forthesystemcallsfromtheap- Figure3:GuaranteeingtheStorageOrder
plication(Issue).BasedontheIOrequest(struct bio)from
Flushoverhead(Fig.3b).
the filesystem, the block device layer constructs a request
object (e.g., struct request) and places it in the per-core
requestqueue.Thedevicedriverassociatedwiththestorage 3 ProblemFormulation
deviceremovestherequestfromtherequestqueue,constructs
Inthiswork,wedevelopamechanismthatensuresthestorage
the command,e.g., struct nvme_command,and places it in
orderinthemulti-queueblockdevice.Weliketoensurethe
the command queue (Dispatch). The storage controller re-
storageorderwithoutrelyingonthetransfer-and-flush.The
movesthecommandfromthecommandqueueandservices
keychallengeispreservingthestorageorderamongthere-
it(Transfer),e.g.,transferringthedatafromthehosttothe
questsplacedatthedifferentcommandqueues.Assumethat
writebackcacheinthestoragedevice(write)ortransferring
thewriterequests,whichmustadheretoaspecificstorageor-
thedatafromthestoragedevicetothehost(read).Thestorage
der,areinsertedintodifferentcommandqueues.Thetransfer
controllerflushesthedatablocksfromthewritebackcache
orderofthewritereq

</details>

---

### Figure 5 (Page 5) ![fig-05](figures/fig-05.png)

**Caption:** Workingstealinginreality:CPUIDwheretheJBD
requestforthelogblock(JL).Then,itdispatchesthewrite
isrunning,varmailworkloadwith20threads,40coreserver
requestforthecommitblock(JC).Thereexiststhestorage
428 23rd USENIX Conference on File and Storage Technologies USENIX Association
DI
UPC

<!-- PAGE 6 -->
BarrierFS[34]istheseminalworkonorder-preservingIO
40
stack.BarrierFSmodelsastorageorderasaconjunctionof
30
issueorder,dispatchorder,transferorder,andpersistorder.
20
Theyproposeasetofmechanismsforsatisfyingtheconstraint
10 associatedwitheachoftheseorderingconstraints.Itusesthe
0 cachebarriercommandtoensurethestorageorder.BarrierIO
20 20.2 20.4 20.6 20.8 21
Time (sec) stackisdesignedforasinglecommandqueueblockdevice

<details>
<summary>Surrounding context</summary>

<!-- PAGE 5 -->
Figure6:Inter-streamorderdependencybetweenfsync()
Figure4:Streambounceandintra-streamstorageorder;JBD
callerthreadT andtheJBD,inbarrier-EXT4
1
threadinbarrier-EXT4
requestforthejournalcommitblock(JC).Thewriterequest
daemonandsync()createtheunorderedwriterequests.An for the journal commit block is placed at SQ2. If the stor-
fsync()orperiodicjournalcommitcreatetheorderedwrite age controller services the requests in SQ1 and SQ2 in a
requests. round-robinfashion,thewriterequestforthejournalcommit
An epoch is a set of ordered write requests that can be block, JC, is serviced before the JL 2 and JL 3 are. Subse-
reordered or coalesced with each other. The cache barrier quently,thejournalcommitblockcanbecomedurablewhile
commanddelimitstheepochforeachstream.Writerequests some of the log blocks are in transit. The storage orderof
enclosedwithin"{}"correspondtoasingleepoch.E
k
repre- {JL 1,JL 2,JL 3}(cid:55)→{JC}canbecompromised.
sentthekthepoch.Torepresenttheorderoftwoepochs,we Thestreambounceisthenormratherthananexception.
usethe"(cid:55)→"notation. Allwriterequeststhatbelongtothe We run varmail [32] benchmark with twenty threads. The
precedingepochmustbepersistedinstoragebeforeanywrite serverhas40CPUcores.varmailbenchmarkisknownfor
requestsfromthesubsequentepoch. its frequent fsync() calls. We set the number of applica-
tionthreadsmuchsmallerthanthenumberofCPUsinthe
3.2 Intra-StreamStorageOrderGuarantee system. This is to prohibit the work-stealing module from
migra

</details>

---

### Figure 7 (Page 6) ![fig-07](figures/fig-07.png)

**Caption:** Degreeofdependencyininter-streamstorageorder, andcannotbeusedinthemulti-queueIOstack.
varmailworkloadwith40threads,40coreserver,inbarrier- OPTR[11]assignsauniqueidtothewriterequests,impos-
EXT4 ingtheglobalorderonallofthem.Theidisstoredinthespare
areaofeachflashpage.Whenasystemcrashes,therecovery
orderdependencybetweenthewriterequestsfromT andthe modulerecoversthefilesystemstatewithrespecttotheidin
1
writerequestfromJBD,{D ,D ,D }(cid:55)→{JC}.Ifthestorage thesparearea,ensuringthestorageorder.ItassociatesallIO
1 2 3
controllerservicestherequestsatthequeuesinaround-robin requestsintheglobalsinglestream. Thisapproachfailsto
fashion,D maybeservicedaftertheJC isserviced.Then, fullyexploittheparallelismofthemulti-queueblockdevice.
3
thejournalcommitblock,JCcanbemadedurablebeforeall HORAE[24],RIO[36]andccNVMe[25]separatetheor-
dirtypagesbecomedurable.Thestorageorderingconstraint deringconstraintsfromtheassociateddatablocksandlogthe
canbecompromised. orderingconstraintsatthePersistentMemoryBuffer(PMR)
Ininter-streamstorageorder,afollowingstreamcanhave oftheNVMedevice.Tohandlethestorageorderdependency
morethanoneprecedingstream;awriterequestfromastream amongthestreams,HORAEresortstoaggregatingallwrite
needstobemadedurableafterasetofwriterequestsfrom requestsfromthethreadsintoasingleglobalstream.HORAE
multiplestreamsallbecomedurable.Inthecaseofbarrier- mayunnecessarilyimposeorderingconstraintsonunrelated
EXT4,the application thread T and the JBD thread corre- writerequests.RIO[36]extendsHORAEtoguaranteeorder-
1
spondtoaprecedingstreamandafollowingstream,respec- ingbetweenstoragenodes.RIOsharesthesamelimitations
tively.Wecallthissituationmany-to-oneinter-streamorder withHORAEinensuringthestorageorderamongthestreams.
dependency.Anexampleofsuchascenariocanbeobserved ccNVMe addresses the limitation ofHORAE in thatcc-
inthecompoundtransactionoftheEXT4.InEXT4,allmeta- NVMeallowseachthreadtohaveitsownstream.ccNVMe
datachangesforeveryfileinthefilesystemarecoalescedinto preventstheinter-streamstorageorder.Thefilesystemported
asingleglobaltransaction.Thecommitofasingletransaction on ccNVMe, MQFS, commits a journal transaction in its
involvesthemultiplefsync()operationsforeachfile.Inthis owncontextinsteadofdelegatingthejournalcommittothe
case,asinglewriterequestforthejournalcommitblockfrom dedicated thread. In the absence of a dedicated journaling
the JBD should be durable after the write requests for the thread,itbecomesimpossibletocommitmultiplefileopera-
dirtypagesfrommultiplecallerthreads. tionswithasingletransaction,andeachfsync()separately
Weexaminethedegreeofdependencyofinter-streamstor- commitsitsowntransaction.Whenalargenumberofthreads
age orderin barrier-EXT4. We run the varmail workload callfsync()concurrently,thestoragedeviceisfloodedwith
withfortythreads.Inthisexperiment,wecollectthenumber anexcessivenumberofflushcommands,andthejournaling
ofthreadsthatareassociatedwiththejournaltransactionfor throughputfailstoscale.
each transaction commit. Fig. 7 illustrates the results. We
observethatthedegreeofdependencyvarieswidely,withthe 4 OPIMQ:DesignandImplementation
averagedegreeofdependencybeingseventeen.
4.1 DesignGoals
3.4 LimitationsofExistingWork
WedevelopanOrder-PreservingIOStackforaMulti-queue
Several works have proposed a mechanism to reduce the storagedevice,OPIMQ.Weestablishthreedesignobjectives
overheadofguaranteeingthestorageorder[12,24,25,34,36]. inOPIMQ.First,weaimtopreservethestorageorderwith-
We compare the existing designs for order-preserving IO outexpensiveTransfer-and-Flush.Second,OPIMQshould
stack.Table1summarizestheresults. be able to fully exploit the multiple request queues at the
blocklayer.Third,OPIMQshouldbeabletofullyutilizethe
multiplecommandqueuesatthestoragedevice.
BarrierIO[34] HORAE[24] RIO[36] ccNVMe[25] OPIMQ
Multi-queuedevice x o o o o Mitigating the overhead of ensuring the storage order.
Multi-streams x x x o o
Intra-streamdepend. x o o o o OPIMQexploitsthecachebarrier commandtoensurethe
Inter-streamdepend. x x x x o storageorderbetweenthewriterequests.Whenthefilesystem
OperatewithoutPMR o x x x o
needstoensurethestorageorderbetweenwritingtheblocks,

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
BarrierFS[34]istheseminalworkonorder-preservingIO
40
stack.BarrierFSmodelsastorageorderasaconjunctionof
30
issueorder,dispatchorder,transferorder,andpersistorder.
20
Theyproposeasetofmechanismsforsatisfyingtheconstraint
10 associatedwitheachoftheseorderingconstraints.Itusesthe
0 cachebarriercommandtoensurethestorageorder.BarrierIO
20 20.2 20.4 20.6 20.8 21
Time (sec) stackisdesignedforasinglecommandqueueblockdevice
Figure7:Degreeofdependencyininter-streamstorageorder, andcannotbeusedinthemulti-queueIOstack.
varmailworkloadwith40threads,40coreserver,inbarrier- OPTR[11]assignsauniqueidtothewriterequests,impos-
EXT4 ingtheglobalorderonallofthem.Theidisstoredinthespare
areaofeachflashpage.Whenasystemcrashes,therecovery
orderdependencybetweenthewriterequestsfromT andthe modulerecoversthefilesystemstatewithrespecttotheidin
1
writerequestfromJBD,{D ,D ,D }(cid:55)→{JC}.Ifthestorage thesparearea,ensuringthestorageorder.ItassociatesallIO
1 2 3
controllerservicestherequestsatthequeuesinaround-robin requestsintheglobalsinglestream. Thisapproachfailsto
fashion,D maybeservicedaftertheJC isserviced.Then, fullyexploittheparallelismofthemulti-queueblockdevice.
3
thejournalcommitblock,JCcanbemadedurablebeforeall HORAE[24],RIO[36]andccNVMe[25]separatetheor-
dirtypagesbecomedurable.Thestorageorderingconstraint deringconstraintsfromtheassociateddatablocksandlogthe
canbecompromised. orderingconstraintsatthePersistentMemoryBuffer(PMR)
Ininter-streamstorageorder,afollowingstreamcanh

</details>

---

### Figure 8 (Page 9) ![fig-08](figures/fig-08.png)

**Caption:** Dual Stream Write forhandling the inter-stream a conjunction ofmultiple one-to-one dependencies. Letus
storageorder. provideanexample.Assumethatthreethreads,T ,T andT ,
1 2 3
callfsync()ontheirownfilessimultaneously.Theupdated
metadataassociatedwiththesefsync()callsisinsertedat
4.6.1 Dual-streamwrite
thesamerunningtransaction.Letthedirtypagesupdatedby
threadT ,T ,T beD ,D ,andD ,respectively.Thejour-
To ensure the inter-stream storage order among the write 1 2 3 1 2 3
nalcommitblockshouldbecomedurableonlyafterD ,D ,
requests, we develop a special type of write request, dual 1 2
andD becomedurable.Thereexistsa3:1inter-streamstor-
streamwrite.Dualstreamwriteisanorderedwritewithtwo 3
ageorder,{D ,D ,D }(cid:55)→{JC}.OPIMQdecomposes3-to-1
pairsof<streamid,epochid>.Havingtwopairsofid’s,the 1 2 3
orderdependencyinto the three 1-to-1 orderdependencies
dualstreamwritebelongstothetwostreamssimultaneously.
betweenafsync()callerthreadandJBD,as{D }(cid:55)→{JC},
Subsequently,dual stream write should satisfy the storage 1
{D }(cid:55)→{JC},and{D }(cid:55)→{JC}.OPIMQcreatesthewrite
orderinbothstreams. 2 3
requestsforD ,D ,D asdual-streamwrites.Thesecondary
Forconvenience,wecallthestreamwherethepreceding 1 2 3
streamidofeachofthesedualstreamwritesisthatofJBD.
epochbelongsastheprecedingstreamandthestreamwhere
thefollowingepochbelongsasthefollowingstream.When
4.6.3 Implementation
the filesystem creates the write requests in the preceding
epoch,OPIMQ augments the newly createdwrite requests Inthelimitedscenario,whichweareinterestedin,e.g.,filesys-
withthesecondary<streamid,epochid>pair.Thesecondary tem journaling,there exists only one thread in the system
streamidisthestreamidofthefollowingstream.Thesec- whosestreamcanbeafollowingstreaminanyinter-stream
ondaryepochidisobtainedfromthecurrentepochcounterof storageorderdependency.TheexamplesincludeJBDthread
thefollowingstream.Whentheprecedingepochisdelimited, inEXT4andcheckpointthreadinXFS.Weassumethatthe
OPIMQincreasestheepochcountersoftheprecedingstream process id associated with this following stream does not
andthefollowingstreambyone.OPIMQblocklayerinserts change,andthefilesystemcanobtaintheprocessid(stream
thedualstreamwriteattherequestqueueofthepreceding id,equivalently)associatedwiththefollowingstreamwhen
stream. it constructs the dual stream write. In OP-EXT4,fsync()

<details>
<summary>Surrounding context</summary>

<!-- PAGE 9 -->
A arepersisted.Withthecollaborationbetweendualstream
2
write and OPFTL,the inter-stream storage order,{A ,A }
3 4
and{B ,B },issuccessfullysatisfied.
1 2
4.6.2 Many-to-oneinter-streamorderdependency
Wecanrepresentthemany-to-oneinter-streamorderdepen-
dency using the dual stream write. This is because many-
(a)dual-streamwrite (b)OPFTL
to-one inter-stream order dependency can be expressed as
Figure 8: Dual Stream Write forhandling the inter-stream a conjunction ofmultiple one-to-one dependencies. Letus
storageorder. provideanexample.Assumethatthreethreads,T ,T andT ,
1 2 3
callfsync()ontheirownfilessimultaneously.Theupdated
metadataassociatedwiththesefsync()callsisinsertedat
4.6.1 Dual-streamwrite
thesamerunningtransaction.Letthedirtypagesupdatedby
threadT ,T ,T beD ,D ,andD ,respectively.Thejour-
To ensure the inter-stream storage order among the write 1 2 3 1 2 3
nalcommitblockshouldbecomedurableonlyafterD ,D ,
requests, we develop a special type of write request, dual 1 2
andD becomedurable.Thereexistsa3:1inter-streamstor-
streamwrite.Dualstreamwriteisanorderedwritewithtwo 3
ageorder,{D ,D ,D }(cid:55)→{JC}.OPIMQdecomposes3-to-1
pairsof<streamid,epochid>.Havingtwopairsofid’s,the 1 2 3
orderdependencyinto the three 1-to-1 orderdependencies
dualstreamwritebelongstothetwostreamssimultaneously.
betweenafsync()callerthreadandJBD,as{D }(cid:55)→{JC},
Subsequently,dual stream write should satisfy the storage 1
{D }(cid:55)→{JC},and{D }(cid:55)→{JC}.OPIMQcreatesthew

</details>

---

### Figure 8 (Page 9) ![fig-08](figures/fig-08.png)

**Caption:** aillustratestheconceptofthedual-streamwrite. writesthedirtypages,journallogblocks,andajournalcom-
The preceding stream A contains two epochs: {A ,A } mitblockinorder.OP-EXT4writesthedirtypagesasadual
1 2
and {A ,A }. The following stream B contains one epoch: streamwrite.OP-EXT4setsthesecondarystreamidofthe
3 4
{B ,B }.StreamsAandBhavestreamidsaandb,respec- dualstream writeastheprocessidoftheJBDthread. The
1 2
tively.Thereexisttwostorageorderconstraints:{A ,A }(cid:55)→ secondaryepochidisobtainedfromthecurrentepochcounter
1 2
{A ,A }and{A ,A }(cid:55)→{B ,B }.Forinter-streamstorage ofthestreamassociatedwithJBD.
3 4 1 2 1 2
order,OPIMQcreatesthewriterequestsin{A ,A }asthe Torepresentadual-streamwrite,OP-EXT4addsarefer-
1 2
dual-streamwrites.{A ,A }isassignedtheepochcounter5 enceinthebiostructureofthewriterequest,whichreferences
1 2
asaprecedingstreamandepochcounter10forafollowing thetask_structdatastructureofthefollowingstream.For
stream.Thedual-streamwritesA andA areassignedas<a, single-streamwrites,thispointerissettoNULL.Fordual-
1 2
5>and<b,10>,respectively.Thefollowingepochs{A ,A } stream write,the filesystem sets this pointerto referto the
3 4
and{B ,B }areassignedby6and11,respectively. task_structofthesecondarystream.Theblocklayerexam-
1 2

<details>
<summary>Surrounding context</summary>

<!-- PAGE 9 -->
A arepersisted.Withthecollaborationbetweendualstream
2
write and OPFTL,the inter-stream storage order,{A ,A }
3 4
and{B ,B },issuccessfullysatisfied.
1 2
4.6.2 Many-to-oneinter-streamorderdependency
Wecanrepresentthemany-to-oneinter-streamorderdepen-
dency using the dual stream write. This is because many-
(a)dual-streamwrite (b)OPFTL
to-one inter-stream order dependency can be expressed as
Figure 8: Dual Stream Write forhandling the inter-stream a conjunction ofmultiple one-to-one dependencies. Letus
storageorder. provideanexample.Assumethatthreethreads,T ,T andT ,
1 2 3
callfsync()ontheirownfilessimultaneously.Theupdated
metadataassociatedwiththesefsync()callsisinsertedat
4.6.1 Dual-streamwrite
thesamerunningtransaction.Letthedirtypagesupdatedby
threadT ,T ,T beD ,D ,andD ,respectively.Thejour-
To ensure the inter-stream storage order among the write 1 2 3 1 2 3
nalcommitblockshouldbecomedurableonlyafterD ,D ,
requests, we develop a special type of write request, dual 1 2
andD becomedurable.Thereexistsa3:1inter-streamstor-
streamwrite.Dualstreamwriteisanorderedwritewithtwo 3
ageorder,{D ,D ,D }(cid:55)→{JC}.OPIMQdecomposes3-to-1
pairsof<streamid,epochid>.Havingtwopairsofid’s,the 1 2 3
orderdependencyinto the three 1-to-1 orderdependencies
dualstreamwritebelongstothetwostreamssimultaneously.
betweenafsync()callerthreadandJBD,as{D }(cid:55)→{JC},
Subsequently,dual stream write should satisfy the storage 1
{D }(cid:55)→{JC},and{D }(cid:55)→{JC}.OPIMQcreatesthew

</details>

---

### Figure 8 (Page 9) ![fig-08](figures/fig-08.png)

**Caption:** bdemonstrateshowOPFTLcanensuretheinter- inesthispointerandassigns<streamidandepochid>forthe
stream order dependency between stream A and stream B secondarystream.
usingdualstreamwrite. ItassumesthatrequestsfromFig- 5 OrderPreservingFTL
ure8aareplacedacrossmultiplecommandqueues.OPFTL
extractsthestreamidandepochid.OPFTLpersiststhedata
5.1 DesignOverview
blockswithrespecttotheepochidwithinastream.Instream
B,OPFTLpersistsB andB onlyaftertheA andA are We develop an FTL that ensures that the data blocks are
1 2 1 2
persisted.InstreamA,itpersistsA andA onlyafterA and persistedwhilesatisfyingtheintra-streamandinter-stream
3 4 1
432 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 10 -->
storageorders.WecallitanOrder-PreservingFTL,OPFTL. dated.DelayedMappingisrepresentedby<LPN,PPN,epoch
OPFTLflushesthewritebackcacheentriesasthelegacystor- id,sibling>.Thesiblingfieldisusedonlyinthedualstream
agecontrollerdoesinanyorder,fullyexploitingitsinternal write.Thesiblingreferstothedelayedmappingassociated
parallelism. However,OPFTL controls the order in which withtheotherstream.
themappingtableentriesareupdatedsothatthedatablocks OPFTLmaintainstwopairsof<streamid,epochid>and
becomedurableinorderfromthehost’spointofview. aflag,mappable,foreachblockinthewritebackcache.The
InOPFTL,anepochcanbeinoneofthefourstates:active, secondpairof<streamid,epochid>isonlyforthedualstream
closed,durable,andmapped(Figure9).Anepochiscreated write. The "mappable" flag denotes whether the mapping
andbecomesintheactivestatewhentheorderwritearrives tableentrycanbeupdatedornot.Eachtimewhenthestorage
andtheassociatedepochdoesnotexist.Theepochbecomes controllertransfersthedatablocktothewritebackcache,it
closedifitisdelimited.Theepochbecomesdurableifallof setsthemappableflagfortheassociateddatablockasfollows:
theassociateddatablocksbecomedurable.Theepochgoes ifthedatablockisassociatedwithunorderedwrite,mappable
intomappedstateifFTLfinishesupdatingthemappingtable issettoTRUE.Ifthedatablockisassociatedwiththeordered
entriesofalldatablocksintheepoch. write,thestoragecontrollerexaminesifitsprecedingepoch
OPFTLupdatesthemappingtabledifferentlyforordered isinthemappedstateornot.Iftheprecedingepochisinthe
writeandfortheunorderedwritewhenthedatablocksinthe mappedstate,the"mappable"flagissettoTRUE.Otherwise,
writebackarewrittentothenewphysicallocation.Foranun- itissettoFALSE.
orderedwrite,OPFTLupdatestheassociatedmappingtable OPFTLguaranteesthatthemappingtableentriesareup-
entryimmediately.Foranorderedwrite,OPFTLupdatesthe datedsatisfyingthestorageorderconstraintinastream. A
associatedmappingtableentryonlywhenthemappingtable mappingtableentryinthefollowingepochcanbeupdated
entriesassociatedwiththeprecedingepochsareallupdated. only afterthe preceding epoch in the same stream reaches
Foradualstreamwrite,OPFTLupdatestheassociatedmap- themappedstate. Anepochreachesthemappedstateonly
pingtableentryonlywhenthemappingtableentrieswiththe after all its data blocks are flushed and the mapping table
precedingepochsinbothstreamsareallupdated. entries are updated accordingly. A mapping table entry in
thefollowingepochcanbeupdatedonlyafterallmapping

<details>
<summary>Surrounding context</summary>

<!-- PAGE 9 -->
A arepersisted.Withthecollaborationbetweendualstream
2
write and OPFTL,the inter-stream storage order,{A ,A }
3 4
and{B ,B },issuccessfullysatisfied.
1 2
4.6.2 Many-to-oneinter-streamorderdependency
Wecanrepresentthemany-to-oneinter-streamorderdepen-
dency using the dual stream write. This is because many-
(a)dual-streamwrite (b)OPFTL
to-one inter-stream order dependency can be expressed as
Figure 8: Dual Stream Write forhandling the inter-stream a conjunction ofmultiple one-to-one dependencies. Letus
storageorder. provideanexample.Assumethatthreethreads,T ,T andT ,
1 2 3
callfsync()ontheirownfilessimultaneously.Theupdated
metadataassociatedwiththesefsync()callsisinsertedat
4.6.1 Dual-streamwrite
thesamerunningtransaction.Letthedirtypagesupdatedby
threadT ,T ,T beD ,D ,andD ,respectively.Thejour-
To ensure the inter-stream storage order among the write 1 2 3 1 2 3
nalcommitblockshouldbecomedurableonlyafterD ,D ,
requests, we develop a special type of write request, dual 1 2
andD becomedurable.Thereexistsa3:1inter-streamstor-
streamwrite.Dualstreamwriteisanorderedwritewithtwo 3
ageorder,{D ,D ,D }(cid:55)→{JC}.OPIMQdecomposes3-to-1
pairsof<streamid,epochid>.Havingtwopairsofid’s,the 1 2 3
orderdependencyinto the three 1-to-1 orderdependencies
dualstreamwritebelongstothetwostreamssimultaneously.
betweenafsync()callerthreadandJBD,as{D }(cid:55)→{JC},
Subsequently,dual stream write should satisfy the storage 1
{D }(cid:55)→{JC},and{D }(cid:55)→{JC}.OPIMQcreatesthew

</details>

---

### Figure 9 (Page 10) ![fig-09](figures/fig-09.png)

**Caption:** StateTransitionDiagramofanEpoch
i.e.,the sibling field is not NULL,OPFTL sets the sibling
USENIX Association 23rd USENIX Conference on File and Storage Technologies 433

<!-- PAGE 11 -->
Thispenaltyreflectstheimpactonthroughputandisderived
frommeasurementsofanactualimplementationofOPFTL
on a Cosmos board (section 7.5). BarrierFS is configured
touseasinglerequestqueue.Weusethehost’smemoryto
simulatethePMRregioninMQFS.Weintroducethesame
latencyas[25]inaccessingthePMRregion.MQFSjournals
onlythefilemetadata,e.g.,inode,andindexblocks,butnot
thefilesystemmetadata,e.g.,superblockordirectoryblock.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
storageorders.WecallitanOrder-PreservingFTL,OPFTL. dated.DelayedMappingisrepresentedby<LPN,PPN,epoch
OPFTLflushesthewritebackcacheentriesasthelegacystor- id,sibling>.Thesiblingfieldisusedonlyinthedualstream
agecontrollerdoesinanyorder,fullyexploitingitsinternal write.Thesiblingreferstothedelayedmappingassociated
parallelism. However,OPFTL controls the order in which withtheotherstream.
themappingtableentriesareupdatedsothatthedatablocks OPFTLmaintainstwopairsof<streamid,epochid>and
becomedurableinorderfromthehost’spointofview. aflag,mappable,foreachblockinthewritebackcache.The
InOPFTL,anepochcanbeinoneofthefourstates:active, secondpairof<streamid,epochid>isonlyforthedualstream
closed,durable,andmapped(Figure9).Anepochiscreated write. The "mappable" flag denotes whether the mapping
andbecomesintheactivestatewhentheorderwritearrives tableentrycanbeupdatedornot.Eachtimewhenthestorage
andtheassociatedepochdoesnotexist.Theepochbecomes controllertransfersthedatablocktothewritebackcache,it
closedifitisdelimited.Theepochbecomesdurableifallof setsthemappableflagfortheassociateddatablockasfollows:
theassociateddatablocksbecomedurable.Theepochgoes ifthedatablockisassociatedwithunorderedwrite,mappable
intomappedstateifFTLfinishesupdatingthemappingtable issettoTRUE.Ifthedatablockisassociatedwiththeordered
entriesofalldatablocksintheepoch. write,thestoragecontrollerexaminesifitsprecedingepoch
OPFTLupdatesthemappingtabledifferentlyforordered isinthemappedstateornot.Ifthepre

</details>

---

### Figure 10 (Page 11) ![fig-10](figures/fig-10.png)

**Caption:** Sibling-awaredelayedmapping ItisunclearifMQFScancorrectlyrecoverthefilesystemin
caseofasystemcrash.WeshowtheresultsofMQFSforthe
illustrativepurpose.
fieldoftheotherdelayedmappingentryinthepairtoNULL
anddeletesitfromthelist.Inthismanner,themappingtable 7.1 Throughput
entryisupdatedonlywhenbothepochsassociatedwiththe
precedingstreamandthefollowingstreambecomemapped. WeexamineOPIMQ’sscalabilityagainstEXT4,BarrierFS,
Thisiscalledsibling-awaredelayedmapping. and MQFS in cloud environment. For the same setup as a

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
Thispenaltyreflectstheimpactonthroughputandisderived
frommeasurementsofanactualimplementationofOPFTL
on a Cosmos board (section 7.5). BarrierFS is configured
touseasinglerequestqueue.Weusethehost’smemoryto
simulatethePMRregioninMQFS.Weintroducethesame
latencyas[25]inaccessingthePMRregion.MQFSjournals
onlythefilemetadata,e.g.,inode,andindexblocks,butnot
thefilesystemmetadata,e.g.,superblockordirectoryblock.
Figure10:Sibling-awaredelayedmapping ItisunclearifMQFScancorrectlyrecoverthefilesystemin
caseofasystemcrash.WeshowtheresultsofMQFSforthe
illustrativepurpose.
fieldoftheotherdelayedmappingentryinthepairtoNULL
anddeletesitfromthelist.Inthismanner,themappingtable 7.1 Throughput
entryisupdatedonlywhenbothepochsassociatedwiththe
precedingstreamandthefollowingstreambecomemapped. WeexamineOPIMQ’sscalabilityagainstEXT4,BarrierFS,
Thisiscalledsibling-awaredelayedmapping. and MQFS in cloud environment. For the same setup as a
Fig.10showstheexample.FTLinsertsthetwodelayed cloudserver,wecreatemultiplecontainerswithDocker[1]
mappingentriestostreams1and2.Theyareassociatedwith and run identical benchmarks at each container. We use
thedualstreamwrite<1,6>,<2,15>.Thestoragecontroller Filebench [32] varmail, dbench [19], and sysbench [21]
inserts the entry,<LPN 10,PPN 20,eid 6,sibling> to the OLTP-insertworkloads.Eachcontainerrunsthebenchmark
delayed mapping list of stream 1. It also inserts the entry, with a single thread. We measure the total throughput of
<LPN10,PPN20,eid

</details>

---

### Figure 10 (Page 11) ![fig-10](figures/fig-10.png)

**Caption:** showstheexample.FTLinsertsthetwodelayed cloudserver,wecreatemultiplecontainerswithDocker[1]
mappingentriestostreams1and2.Theyareassociatedwith and run identical benchmarks at each container. We use
thedualstreamwrite<1,6>,<2,15>.Thestoragecontroller Filebench [32] varmail, dbench [19], and sysbench [21]
inserts the entry,<LPN 10,PPN 20,eid 6,sibling> to the OLTP-insertworkloads.Eachcontainerrunsthebenchmark
delayed mapping list of stream 1. It also inserts the entry, with a single thread. We measure the total throughput of
<LPN10,PPN20,eid15,sibling>tothestream2’sdelayed allcontainers.Weincreasethenumberofcontainerstillthe
mappinglist.Thesetwoentriesrefertoeachother.TheRPE performancebecomessaturated.Thenumberofcontainers
valuesofeachstreamare4and13,respectively.Assumethat becomes larger than the number of CPU cores. Figure 11
instream1,epoch5becomes"mapped".TheRPEofstream showstheresults.
1becomes5.WhenOPFTLscansthedelayedmappingsin
varmail(Figure 11a) With 40 containers,OPIMQ outper-
stream 1, it finds that the preceding epoch of the delayed
forms EXT4,BFS-SQ and MQFS by 1.1 ×,3.0 ×,5.2 ×,
mapping<LPN10,PPN20,eid6,sibling>becomesmapped.
respectively.OPIMQshows1.3×,1.8×and6.4×perfor-
This mapping is removed from the list. However, OPFTL
manceagainstBFS-SQ,EXT4,andMQFSwhenthenumber
doesnotupdatethemappingtable.Instead,OPFTLsetsthe
of containers is 450. In BarrierFS,because it can use only
siblingfieldoftheothermappinginformationassociatedwith
oneIOqueuepair,itachieves24%lowerthroughputthan
thedualstreamwritetoNULL.
theOPIMQ,whichemploysall40IOqueuepairs.
dbench(Figure11b) OPIMQoutperformsEXT4andMQFS
6 CrashConsistency by2.8×,6.1×whenthenumberofcontainersisequaltothe
CPUs. When the number of concurrent containers is 600,
WetestthecrashconsistencyofOP-EXT4withCrashMonkey
OPIMQ shows 1.5× and 1.1× 20× performance against
[27].WemodifiedCrashMonkeytorecognizethecachebarrier
EXT4,BFS-SQandMQFS,respectively.
todelimitanepochwhenitencountersacachebarrier.Werun
two workloads: rename_root_to_sub and create_delete. sysbench(Figure11c) OPIMQshows2.9×and1.4×perfor-
Foreachworkload,wegenerate1,000crashstatesandcon- manceagainstEXT4andBFS-SQat40concurrentcontainers.
ductcrashconsistencytests.OP-EXT4passesalltestcases Whenthereare400containers,OPIMQoutperformsEXT4
foreverycrashstate.OPIMQguaranteesthatifasystemcrash by 2.6× and BFS-SQ by 1.4×. For MQFS,OPIMQ has a
occursbeforeanepochisfullypersistedinthestorage,the 0.2%lessperformancewhenthenumberofcontainersis40.
subsequentepochsdonotpersistinthestorage. However,OPIMQhasasaturatedthroughputthatisaround
1.8timeshigherthanMQFS.
Analysis. OPIMQ fully utilizes all CPUs and all request
7 Evaluation
queuesrenderingthebestperformanceinallthreeworkloads.
We compare OP-EXT4 (EXT4 port on OPIMQ) against BarrierFSusesonlyonerequestqueue.EXT4usestransfer-
vanillaEXT4,BarrierFS[34],andMQFS[25].Weimplement and-flushto ensure the storage order. The OPIMQ renders
OPIMQinLinux5.18.18. Weusea40coreserver(DELL the best performance in varmail. This is because OPIMQ
R740XD,20 core/socket,Intel Xeon). We use a Samsung significantlyimprovesthefsync()performanceviareduc-
980ProNVMeSSD(2TB).Samsung980Prodoesnothave ingtheoverheadassociatedwithenforcingthestorageorder
order-preservingFTL.Weadda1.05%performancepenalty inthejournalcommit.dbenchcallsafewerfsync()calls
totheSamusung980Protosimulatetheorder-preservingFTL. comparedtothevarmail.Thenumberoffsync()callsac-
434 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 12 -->
OPIMQ EXT4 600 30
200 BFS-SQ MQFS 500 25
400 20
150
300 15
100 200 10
50 100 5
0 0 0
0 150 300 450 0 200 400 600 0 100 200 300 400
# of containers # of containers # of containers
(a)Filebench varmail (b)Dbench (c)Sysbench OLTP-insertonMySQL

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
Thispenaltyreflectstheimpactonthroughputandisderived
frommeasurementsofanactualimplementationofOPFTL
on a Cosmos board (section 7.5). BarrierFS is configured
touseasinglerequestqueue.Weusethehost’smemoryto
simulatethePMRregioninMQFS.Weintroducethesame
latencyas[25]inaccessingthePMRregion.MQFSjournals
onlythefilemetadata,e.g.,inode,andindexblocks,butnot
thefilesystemmetadata,e.g.,superblockordirectoryblock.
Figure10:Sibling-awaredelayedmapping ItisunclearifMQFScancorrectlyrecoverthefilesystemin
caseofasystemcrash.WeshowtheresultsofMQFSforthe
illustrativepurpose.
fieldoftheotherdelayedmappingentryinthepairtoNULL
anddeletesitfromthelist.Inthismanner,themappingtable 7.1 Throughput
entryisupdatedonlywhenbothepochsassociatedwiththe
precedingstreamandthefollowingstreambecomemapped. WeexamineOPIMQ’sscalabilityagainstEXT4,BarrierFS,
Thisiscalledsibling-awaredelayedmapping. and MQFS in cloud environment. For the same setup as a
Fig.10showstheexample.FTLinsertsthetwodelayed cloudserver,wecreatemultiplecontainerswithDocker[1]
mappingentriestostreams1and2.Theyareassociatedwith and run identical benchmarks at each container. We use
thedualstreamwrite<1,6>,<2,15>.Thestoragecontroller Filebench [32] varmail, dbench [19], and sysbench [21]
inserts the entry,<LPN 10,PPN 20,eid 6,sibling> to the OLTP-insertworkloads.Eachcontainerrunsthebenchmark
delayed mapping list of stream 1. It also inserts the entry, with a single thread. We measure the total throughput of
<LPN10,PPN20,eid

</details>

---

### Figure 11 (Page 12) ![fig-11](figures/fig-11.png)

**Caption:** Performanceofvarmail,dbench,andSysbench OLTP-insertworkloadswithvaryingthenumberofdockercontainers.
DELLPowerEdgeR740XD,20core/socket,2sockets,IntelXeonGold62302.1G.Samsung980Pro
counts for 5.2% of total file operations. The advantage of flushtoensuredatadurability.ForbothOPIMQandEXT4,
usingamulti-queueisnotsignificantindbench.Indbench, T is 1.8 msec. EXT4 sets the FUA flag to the journal
Flush
BFS-SQ andOPIMQ renders similarperformance. MQFS commitblocktoensurethedurabilityofthedata.T is4.2
FUA
generatesanexcessivenumberoftransactioncommits.Incon- milliseconds,which accounts for63 % of the total latency
trast,EXT4,OP-EXT4,andBFSusecompoundtransactions offsync()inEXT4.OPIMQ,ontheotherhand,doesnot
injournaling,whichallowflushrequeststobemergedintoa dispatchtheFUAwriterequest,soT iszero.
FUA
singleone.MQFScalls5.1×,1.6×and1.2×moreflushes
Taillatency Table2showstaillatencyoffsync()varmail,
thanOPIMQinvarmail,dbenchandsysbench,respectively.
dbenchandsysbenchwhenthenumberofcontainersis40.
OPIMQreducestheaveragelatencyoffsync()by67.7%,
7.2 Latency:fsync() 69.5%,and60.9%atvarmail,dbench,andsysbenchagainst
toEXT4,respectively.OPIMQshowsshortertaillatencies
Weanalyzethelatencyoffsync()underFIO[3].Wealsoex-
than EXT4 at 99th,99.9th,and 99.99th percentiles. In the
aminethefsync()latencywiththreeworkloads:Filebench
caseofthe99.99thpercentile,thelatencyinEXT4is2.1×,
varmail,dbench,andsysbenchOLTP-insertworkload.
3.2×,and1.5×longerthaninOPIMQ,atvarmail,dbench,
FIObenchmark Wegeneratea4KByterandomwritefol- andsysbenchrespectively.
lowedbyfsync().Figure12showstheresult.Wedividethe
totallatencyoffsync()intofourparts:T HOST,T DMA,T Flush, OPIMQ OPIMQ (No Epoch Pinning) EXT4
andT FUA.T HOSTistheamountoftimethatthehostspendson 20 16.516.5 5 4.6 4.5 200 159.7159.6
organizinganddispatchingIOrequestsaswellasswitching 15 4 150
contexts.T DMA istheamountoftimethehostwaitsforthe 10 5.2 23 1.6 100 56.9
DMAtransferofthewriterequests.T andT denote 5 1 50
Flush FUA
0 0 0
theamountoftimethehosthastowaitforthestoragedevice
(a) varmail (b) sysbench (c) dbench
to finishprocessing the flushrequestandthe write request
withtheFUAflag,respectively.Figure12showsthefsync()

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
OPIMQ EXT4 600 30
200 BFS-SQ MQFS 500 25
400 20
150
300 15
100 200 10
50 100 5
0 0 0
0 150 300 450 0 200 400 600 0 100 200 300 400
# of containers # of containers # of containers
(a)Filebench varmail (b)Dbench (c)Sysbench OLTP-insertonMySQL
Figure11:Performanceofvarmail,dbench,andSysbench OLTP-insertworkloadswithvaryingthenumberofdockercontainers.
DELLPowerEdgeR740XD,20core/socket,2sockets,IntelXeonGold62302.1G.Samsung980Pro
counts for 5.2% of total file operations. The advantage of flushtoensuredatadurability.ForbothOPIMQandEXT4,
usingamulti-queueisnotsignificantindbench.Indbench, T is 1.8 msec. EXT4 sets the FUA flag to the journal
Flush
BFS-SQ andOPIMQ renders similarperformance. MQFS commitblocktoensurethedurabilityofthedata.T is4.2
FUA
generatesanexcessivenumberoftransactioncommits.Incon- milliseconds,which accounts for63 % of the total latency
trast,EXT4,OP-EXT4,andBFSusecompoundtransactions offsync()inEXT4.OPIMQ,ontheotherhand,doesnot
injournaling,whichallowflushrequeststobemergedintoa dispatchtheFUAwriterequest,soT iszero.
FUA
singleone.MQFScalls5.1×,1.6×and1.2×moreflushes
Taillatency Table2showstaillatencyoffsync()varmail,
thanOPIMQinvarmail,dbenchandsysbench,respectively.
dbenchandsysbenchwhenthenumberofcontainersis40.
OPIMQreducestheaveragelatencyoffsync()by67.7%,
7.2 Latency:fsync() 69.5%,and60.9%atvarmail,dbench,andsysbenchagainst
toEXT4,respectively.OPIMQshowsshortertaillatencies
Weanalyzethelatencyoffsync()underFIO[3].Wealsoex-
than EXT4 at 99t

</details>

---

### Figure 13 (Page 12) ![fig-13](figures/fig-13.png)

**Caption:** EpochPinning:Throughput.40concurrentdocker
latencyofOPIMQandEXT4.Thelatencyoffsync()is2.2
containers.Samsung980Pro.
millisecondsinOPIMQand6.7msecinEXT4.Thefsync()
latency in OPIMQ is 1/3 of that of EXT4. The T of
DMA
OPIMQisabout1/2ofthatofEXT4.ThisisbecauseOPIMQ 7.3 EpochPinning
isfreefromwait-on-transferforallwriterequestsgenerated
Throughput Weexaminethebenchmarkthroughputwith
by fsync(). EXT4 requests a flush command to preserve
andwithoutEpochPinning. WithoutEpochPinning,write
thestorageorderbetweenJLandJC.OPIMQalsorequestsa
requestsareinsertedattherequestqueueassociatedwiththe
currentCPU.Weusethreebenchmarks;varmail,dbench,and
sysbenchworkloads.Wedeploy40clientthreads.Figure13
illustratestheresults.Inallthreebenchmarks,EpochPinning
OPIMQ
TDMA THost TFlush TFUA
doesnotcauseanysignificantperformanceoverhead.
EXT4
Mean Median 99th 99.9th 99.99th
0 1 2 3 4 5 6 7 EXT OPI EXT OPI EXT OPI EXT OPI EXT OPI
Latency (msec) Varmail 12.7 4.1 12.6 3.9 16.7 8.1 32.3 14.3 346.6 162.2
Dbench 11.8 3.6 11.9 3.6 13.4 7.5 25.0 11.2 55.2 17.1
Sysbench 6.9 2.7 6.3 2.1 12.8 6.0 13.6 6.6 22.6 14.8

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
OPIMQ EXT4 600 30
200 BFS-SQ MQFS 500 25
400 20
150
300 15
100 200 10
50 100 5
0 0 0
0 150 300 450 0 200 400 600 0 100 200 300 400
# of containers # of containers # of containers
(a)Filebench varmail (b)Dbench (c)Sysbench OLTP-insertonMySQL
Figure11:Performanceofvarmail,dbench,andSysbench OLTP-insertworkloadswithvaryingthenumberofdockercontainers.
DELLPowerEdgeR740XD,20core/socket,2sockets,IntelXeonGold62302.1G.Samsung980Pro
counts for 5.2% of total file operations. The advantage of flushtoensuredatadurability.ForbothOPIMQandEXT4,
usingamulti-queueisnotsignificantindbench.Indbench, T is 1.8 msec. EXT4 sets the FUA flag to the journal
Flush
BFS-SQ andOPIMQ renders similarperformance. MQFS commitblocktoensurethedurabilityofthedata.T is4.2
FUA
generatesanexcessivenumberoftransactioncommits.Incon- milliseconds,which accounts for63 % of the total latency
trast,EXT4,OP-EXT4,andBFSusecompoundtransactions offsync()inEXT4.OPIMQ,ontheotherhand,doesnot
injournaling,whichallowflushrequeststobemergedintoa dispatchtheFUAwriterequest,soT iszero.
FUA
singleone.MQFScalls5.1×,1.6×and1.2×moreflushes
Taillatency Table2showstaillatencyoffsync()varmail,
thanOPIMQinvarmail,dbenchandsysbench,respectively.
dbenchandsysbenchwhenthenumberofcontainersis40.
OPIMQreducestheaveragelatencyoffsync()by67.7%,
7.2 Latency:fsync() 69.5%,and60.9%atvarmail,dbench,andsysbenchagainst
toEXT4,respectively.OPIMQshowsshortertaillatencies
Weanalyzethelatencyoffsync()underFIO[3].Wealsoex-
than EXT4 at 99t

</details>

---

### Figure 12 (Page 12) ![fig-12](figures/fig-12.png)

**Caption:** Dissectionoffsync()latency,4KByterandom

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
OPIMQ EXT4 600 30
200 BFS-SQ MQFS 500 25
400 20
150
300 15
100 200 10
50 100 5
0 0 0
0 150 300 450 0 200 400 600 0 100 200 300 400
# of containers # of containers # of containers
(a)Filebench varmail (b)Dbench (c)Sysbench OLTP-insertonMySQL
Figure11:Performanceofvarmail,dbench,andSysbench OLTP-insertworkloadswithvaryingthenumberofdockercontainers.
DELLPowerEdgeR740XD,20core/socket,2sockets,IntelXeonGold62302.1G.Samsung980Pro
counts for 5.2% of total file operations. The advantage of flushtoensuredatadurability.ForbothOPIMQandEXT4,
usingamulti-queueisnotsignificantindbench.Indbench, T is 1.8 msec. EXT4 sets the FUA flag to the journal
Flush
BFS-SQ andOPIMQ renders similarperformance. MQFS commitblocktoensurethedurabilityofthedata.T is4.2
FUA
generatesanexcessivenumberoftransactioncommits.Incon- milliseconds,which accounts for63 % of the total latency
trast,EXT4,OP-EXT4,andBFSusecompoundtransactions offsync()inEXT4.OPIMQ,ontheotherhand,doesnot
injournaling,whichallowflushrequeststobemergedintoa dispatchtheFUAwriterequest,soT iszero.
FUA
singleone.MQFScalls5.1×,1.6×and1.2×moreflushes
Taillatency Table2showstaillatencyoffsync()varmail,
thanOPIMQinvarmail,dbenchandsysbench,respectively.
dbenchandsysbenchwhenthenumberofcontainersis40.
OPIMQreducestheaveragelatencyoffsync()by67.7%,
7.2 Latency:fsync() 69.5%,and60.9%atvarmail,dbench,andsysbenchagainst
toEXT4,respectively.OPIMQshowsshortertaillatencies
Weanalyzethelatencyoffsync()underFIO[3].Wealsoex-
than EXT4 at 99t

</details>

---

### Figure 14 (Page 13) ![fig-14](figures/fig-14.png)

**Caption:** EpochPinning: CommandDistribution over40
We generate the 4 KByte random write() followed by
SubmissionQueues.Samsung980Pro.
fsync()[3].Wemeasuretheperformancewhenthenumber
ofconcurrentstreamsisfive.
IOloadbalance WeexamineifEpochPinningintroduces

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
OPIMQ (No Epoch Pinning) OPIMQ PageMappingFTL OPFTL
20 20 Throughput(Kops/sec) 1.91 1.89
16 16 Latency(usec) 2.65 2.65
12 12
8 8
Table 3: Overhead of OPFTL,OpenSSD,4KByte random
4 4
writefollowedbyfsync()for300seconds,fivestreams.
0 0
8 16 24 32 40 8 16 24 32 40
Submission Queue ID d
CosmosOpenSSD(230GByte,8channels,and1core)[15].
Figure 14: EpochPinning: CommandDistribution over40
We generate the 4 KByte random write() followed by
SubmissionQueues.Samsung980Pro.
fsync()[3].Wemeasuretheperformancewhenthenumber
ofconcurrentstreamsisfive.
IOloadbalance WeexamineifEpochPinningintroduces
Table3illustratestheresult.Thethroughput(ops/sec)of
anysignificantloadskewamongthesubmissionqueuesof
OPFTLis1.05%lowerthanthatofpagemapping.OPFTL’s
the storage device. We run the varmail with forty threads
addresstranslationlatencyissimilartopagemappingFTL’s
andexaminethenumberofcommandsfedtoindividualcom-
latency.TheoverheadofensuringthestorageorderinOPFTL
mandqueues.Weuseftrace[31]tocollectthenumberof
isnegligible.OPFTLflushesthewritebackcacheinanyorder
commandsplacedattheindividualcommandqueues.
while updating the associated mapping table entries in the
Figure14illustratestheresult.Thex-axisandy-axisrep-
storageorder. Withthisdesign feature,OPFTLcan ensure
resentthesubmissionqueueIDandthetotalnumberofIO
thestorageorderamongtheepochs,whilefullyexploiting
commandssubmittedtothecommandqueue,respectively.We
theinternalhardwareparallelisminsideSSD.
canhardlyobservethedifferenceinth

</details>

---

### Figure 14 (Page 13) ![fig-14](figures/fig-14.png)

**Caption:** illustratestheresult.Thex-axisandy-axisrep-
storageorder. Withthisdesign feature,OPFTLcan ensure
resentthesubmissionqueueIDandthetotalnumberofIO
thestorageorderamongtheepochs,whilefullyexploiting
commandssubmittedtothecommandqueue,respectively.We
theinternalhardwareparallelisminsideSSD.
canhardlyobservethedifferenceinthenumberofcommands
Discussion Wecannotconductexperimentswithmorethan
submitted to the SQs between the OPIMQ without Epoch
fivestreamsbecausethehostPCcompatiblewiththeCosmos
PinningandwithEpochPinning.
boardhasonly4cores.However,weexpectthatevenwith
Analysis We find that the epoch is split across the queue
anexpansionofstreamsto200,theoverheadofOPFTLwill
veryrarelyandsubsequentlyEpochPinningseldomplaces
notundergosignificantchangescomparedtowhenthereare
therequesttoadifferentrequestqueuefromtheoneassoci-
only 5 streams. The FTL operates in a single thread since
atedwiththecurrentCPU.Invarmail,dbench,andsysbench,
theOpenSSDboardweuseisequippedwithasinglecore.
99.99%oftheepochsconsistofonlyonerequest.Inthethree
Therefore,therearenolockcontentionsinOPFTL.Increas-
workloads,thereoccurs6,0and0epochsplit,respectively.
ingthenumberofconcurrentstreamsbeyondfivedoesnot
resultinanyadditionallockcontention.Memorypressurefor
7.4 Work-StealingandOPIMQ
OPFTLisinsignificant.Eachentryoftheper-streamdelayed
mappingtableis32Byte.
WeexaminehowOPIMQandccNVMe[25]distributethe
load among the CPUs. We run 20 threads in the 40-core
8 Conclusion
machine.Eachthreadcalls4KBwrite()for100timesthen
callsfsync().OPIMQandccNVMerender112KIOPSand
Inthiswork,weproposetheorder-preservingIOstackfor
57KIOPS,respectively.
multi-queueblockdevice,OPIMQ.OPIMQexploitstheno-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
OPIMQ (No Epoch Pinning) OPIMQ PageMappingFTL OPFTL
20 20 Throughput(Kops/sec) 1.91 1.89
16 16 Latency(usec) 2.65 2.65
12 12
8 8
Table 3: Overhead of OPFTL,OpenSSD,4KByte random
4 4
writefollowedbyfsync()for300seconds,fivestreams.
0 0
8 16 24 32 40 8 16 24 32 40
Submission Queue ID d
CosmosOpenSSD(230GByte,8channels,and1core)[15].
Figure 14: EpochPinning: CommandDistribution over40
We generate the 4 KByte random write() followed by
SubmissionQueues.Samsung980Pro.
fsync()[3].Wemeasuretheperformancewhenthenumber
ofconcurrentstreamsisfive.
IOloadbalance WeexamineifEpochPinningintroduces
Table3illustratestheresult.Thethroughput(ops/sec)of
anysignificantloadskewamongthesubmissionqueuesof
OPFTLis1.05%lowerthanthatofpagemapping.OPFTL’s
the storage device. We run the varmail with forty threads
addresstranslationlatencyissimilartopagemappingFTL’s
andexaminethenumberofcommandsfedtoindividualcom-
latency.TheoverheadofensuringthestorageorderinOPFTL
mandqueues.Weuseftrace[31]tocollectthenumberof
isnegligible.OPFTLflushesthewritebackcacheinanyorder
commandsplacedattheindividualcommandqueues.
while updating the associated mapping table entries in the
Figure14illustratestheresult.Thex-axisandy-axisrep-
storageorder. Withthisdesign feature,OPFTLcan ensure
resentthesubmissionqueueIDandthetotalnumberofIO
thestorageorderamongtheepochs,whilefullyexploiting
commandssubmittedtothecommandqueue,respectively.We
theinternalhardwareparallelisminsideSSD.
canhardlyobservethedifferenceinth

</details>

---

### Figure 15 (Page 13) ![fig-15](figures/fig-15.png)

**Caption:** showstheCPUutilizationsofallCPUs.Wesort
tionofstreamandepoch,sothatthewriteorderispreserved
the cores with respect to the CPU utilization in ascending
inamulti-queueenvironment.OPIMQimprovestheoverall
order.TheaverageCPUutilizationforMQFSis34%andfor
performanceofcontainersinFilebenchvarmail,dbench,and
OPIMQis22%,respectively.OPIMQbalancestheloadover
sysbench by 2.9 ×, 2.8 ×, and 2.9 × respectively against
CPUsmoreevenlythanccNVMedoes.
tothedefaultLinuxIOstack.Thisstorage-centricapproach
savesthehostfromtheoverheadofwaitingforthedatablocks
7.5 OverheadofOrderPreservingFTL
tobetransferredtothestorageandfromtheoverheadofwait-
Weexaminetheperformanceandtheaddresstranslationover- ingfortheflushcommandtobeserviced.
head of OPFTL and the page mapping FTL. We use the
9 Acknowledgements
100 100 100
OPIMQ-pin OPIMQ-nopin MQFS
80 80 80 60 60 60 Weextendourgratitudetoourshepherd,MatiasBjørling,for
40 40 40 hisguidanceinrefiningthefinalversionofthispaper.Wealso
20 20 20
0 0 0 appreciatetheinsightfulfeedbackprovidedbytheanonymous
0 8 16 24 32 40 0 8 16 24 32 40 0 8 16 24 32 40
Ranking from lowest to highest reviewers,whichgreatlyenhancedthequalityofthiswork.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
OPIMQ (No Epoch Pinning) OPIMQ PageMappingFTL OPFTL
20 20 Throughput(Kops/sec) 1.91 1.89
16 16 Latency(usec) 2.65 2.65
12 12
8 8
Table 3: Overhead of OPFTL,OpenSSD,4KByte random
4 4
writefollowedbyfsync()for300seconds,fivestreams.
0 0
8 16 24 32 40 8 16 24 32 40
Submission Queue ID d
CosmosOpenSSD(230GByte,8channels,and1core)[15].
Figure 14: EpochPinning: CommandDistribution over40
We generate the 4 KByte random write() followed by
SubmissionQueues.Samsung980Pro.
fsync()[3].Wemeasuretheperformancewhenthenumber
ofconcurrentstreamsisfive.
IOloadbalance WeexamineifEpochPinningintroduces
Table3illustratestheresult.Thethroughput(ops/sec)of
anysignificantloadskewamongthesubmissionqueuesof
OPFTLis1.05%lowerthanthatofpagemapping.OPFTL’s
the storage device. We run the varmail with forty threads
addresstranslationlatencyissimilartopagemappingFTL’s
andexaminethenumberofcommandsfedtoindividualcom-
latency.TheoverheadofensuringthestorageorderinOPFTL
mandqueues.Weuseftrace[31]tocollectthenumberof
isnegligible.OPFTLflushesthewritebackcacheinanyorder
commandsplacedattheindividualcommandqueues.
while updating the associated mapping table entries in the
Figure14illustratestheresult.Thex-axisandy-axisrep-
storageorder. Withthisdesign feature,OPFTLcan ensure
resentthesubmissionqueueIDandthetotalnumberofIO
thestorageorderamongtheepochs,whilefullyexploiting
commandssubmittedtothecommandqueue,respectively.We
theinternalhardwareparallelisminsideSSD.
canhardlyobservethedifferenceinth

</details>

---

### Table 1 (Page 6)

**Caption:** summarizestheresults. be able to fully exploit the multiple request queues at the
blocklayer.Third,OPIMQshouldbeabletofullyutilizethe
multiplecommandqueuesatthestoragedevice.
BarrierIO[34] HORAE[24] RIO[36] ccNVMe[25] OPIMQ
Multi-queuedevice x o o o o Mitigating the overhead of ensuring the storage order.
Multi-streams x x x o o
Intra-streamdepend. x o o o o OPIMQexploitsthecachebarrier commandtoensurethe
Inter-streamdepend. x x x x o storageorderbetweenthewriterequests.Whenthefilesystem
OperatewithoutPMR o x x x o
needstoensurethestorageorderbetweenwritingtheblocks,

---

### Table 1 (Page 6)

**Caption:** Comparison of Different Order-Preserving Tech- e.g.,betweenwritingthedirtypagesandwritingthejournal
niques.PMR:persistentmemoryregionoftheNVMeSSD.
USENIX Association 23rd USENIX Conference on File and Storage Technologies 429
ycnedneped
fo
eergeD

<!-- PAGE 7 -->
commitblockinEXT4journaling[2]orbetweenwritingthe 4.6.1).Insteadofimplementingacachebarrierasaseparate
nodeblocksandwritingthedatablocksinF2FS[22],OPIMQ command,OPIMQusesthebarrierwritecommand[34].It
allowsthefilesystemtousethecachebarriercommand.In allocatesanunusedbitintheNVMecommandasabarrier
thiswork,weportEXT4overOPIMQtoexaminetheeffec- flag.Inbarrierwrite,OPIMQsetsthebarrierflagonthewrite
tivenessofOPIMQinrealizingtheorder-preservingIOstack. command.Withthebarrierwritecommand,wesaveaspace
OPIMQisfilesystemagnostic.Anyfilesystemcanbeported inthecommandqueueandthelatencytodispatchthecache
overOPIMQ. barriercommand.
The storage controller fetches the IO command and ex-
Exploiting Multiple Request Queues at the block layer.
tracts the <stream id,epoch id> pair,and barrier flag. The
OPIMQallowsthewriterequeststobeplacedinthedifferent
storagecontrollerservicesthebarrierwritecommandasifthe
requestqueueseventhoughthereexistsadependencyamong
writecommandisimmediatelyfollowedbythecachebarrier
them.OPIMQallowsthethreadtobefreelyscheduledtothe
commandinthesamestream.OPFTLpersiststhedatablocks
differentcores.Existingworkseitherplacetherequestswith
withrespecttothestorageorderconstraintswithinthestream
anydependencyatthesinglerequestqueueorpinthethread
andacrossstreams.
atthe core to ensure the storage order. This approachfails
tofullyutilizethemultiplerequestqueuesattheblocklayer,
multipleCPUcoresatthesystem,orboth.OPIMQminimizes 4.3 OP-EXT4Filesystem
imposingunnecessaryorderingconstraintsontheirrelevant
requestsandimposespartialordersonlyamongtherelevant WeportEXT4overOPIMQtodemonstratehowthefilesys-
requests. temcanleverageOPIMQ.WecallanewlyportedEXT4over
OPIMQ as OP-EXT4. OPIMQ is filesystem agnostic. The
Exploitingmultiplecommandqueuesatthestoragedevice.
filesystems other than EXT4, e.g., F2FS and XFS, can be
In OPIMQ, the host fully exploits the multiple command
portedoverOPIMQwithoutsignificanteffort.
queuesofthestoragedevicewhensendingtheIOcommands
Forfsync(),OP-EXT4writesthedirtypages,journallog
tothestoragedevice.InOPIMQ,thestoragedevicepersists
blocks,andajournalcommitblockinthesameorderasEXT4
the data blocks in the writeback cache,fully exploiting its
does.OP-EXT4implementsfsync()withthreeepochs:an
internalbandwidth,andyetcanpreservethestorageordering
epochforwritingdirtypages,anepochforwritingjournallog
dependencyamongthem.
blocks,andanepochforwritingthejournalcommitblock.
Theapplicationthreadcreatesthefirstepoch,andtheJBD
4.2 DesignOverview threadcreatesthesecondandthirdepochs.Allwriterequests
associatedwithfsync()areorderedwrite. OP-EXT4sets
OPIMQconsistsofafilesystem,ablockdevicelayer,adevice thelastrequestinwritingthedirtypagesasabarrierwrite.
driver,andFTL.OPIMQdefinesastreamandanepochasa Thisistodelimitanepoch.Thesameruleappliesinwriting
setofwriterequestsfromthesamethreadandthesetofwrite thejournallogblocksandwritingthejournalcommitblock.
requestsinastreamthatcanbereorderedwitheachother. OP-EXT4beginsservicingfsync()bywritingthedirty
Filesystem specifies two attributes for a write request: pagesassociatedwiththejournaltransaction.Afterdispatch-
whetheragivenwriterequestissubjecttoorderingconstraints ingthewriterequestsfordirtypages,theapplicationthread
ornot,andwhetheragivenwriterequestisthelastrequest wakesuptheJBDthreadwithoutwaitingforthecompletion
inanepoch.Forthispurpose,OPIMQintroducestwoflags: ofthewriterequeststhathavejustbeendispatched.Instock
theorderedflagandbarrrierflag.orderedflagandbarrrier EXT4,theapplicationthreadblocksandwaitsforthecom-
flagdenotewhetheragivenwriterequestisorderedwriteor pletionofthesewriterequeststillitwakesuptheJBDthread.
notandwhetheragivenwriterequestisthelastwriteinan The JBD thread in OP-EXT4 commits the journal transac-
epoch. Ifthe write requestis the lastone in the epoch,the tion as follows: it first issues the ordered write for journal
barrierflagisset.Thewriterequestwiththebarrierflagsetis log blocks. Afterissuing the write requests forthe journal
calledbarrierwrite. log blocks,the JBD thread issues the write request forthe
Theblocklayerin OPIMQisresponsibleforspecifying journalcommitblockwithoutwaitingforthecompletionof
theorderingconstraintsonthewriterequest.Theblocklayer thewriterequestsforjournallogblocks.InstockEXT4,the
assigns<streamid,epochid>forawriterequest.Thispair JBD thread waits for the completion of write requests for
ofidisusedtorepresenttheorderingconstraintamongthe journallogblockstillitdispatchesthewriterequestforthe
writerequests. journal commit block. After dispatching the write request
ThedevicedriverconstructstheIOcommandbasedupon forthe journalcommitblock,the JBD threadissues flush
thestruct bioobjectfromtheblocklayer.Weallocatethe commandtoensurethedurabilityofthefsync().Theflush
8-byteunusedspaceintheNVNecommandobjectfortwo commandbelongstotheJBDstreamandformsanepochby
<streamid,epochid>pairs.Weneedthespacefortwopairs itself.
of<streamid,epochid>becauseofdualstreamwrite(section Toensurethedurabilityoffsync(),itiscriticalthatthe
430 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 8 -->
flushcommandisservicedafterthewriterequestsforjournal thesameepocharestillintransit.Subsequently,thestorage
logblocksandforthejournalcommitblockareserviced.OP- controllermaydelimittheepochprematurely.Ifthestorage
EXT4makestheflushcommandaseparateepochfollowing controllerdelimitstheepochprematurely,thefollowingepoch
the epoch of writing the journal commit block. When the can be made durable ahead of the blocks in the preceding
storage device returns the flush command,the OP-EXT4 epochthatwasprematurelydelimited.Asaresult,theepoch
returnsthefsync(). splitcancompromisethestorageorder.
Filesystem Interface. OP-EXT4 provides the file system
EpochPinning Toavoidtheepochsplit,weproposeasimple
interfacesfbarrier()andfdatabarrier()[34].fbarrier()
yeteffectivemechanism,EpochPinning.EpochPinningguar-
and fdatabarrier() are order-preserving counterparts of
anteesthatthewriterequestsatthesameepochareplacedat
fsync() and fdatasync(). fsync() and fdatasync() guar-
thesamerequestqueue.EpochPinningdecouplestherequest
anteethedurabilityoftheassociatedfilesystemblockswhen
queuefromtheCPUandinsteadbindstherequestqueueto
theyreturn.fbarrier()andfdatabarrier()returnafterthey
thethread.Thoughthework-stealingmechanismmigratesa
dispatchalltheassociatedcommandstothestoragedevice
threadfromonecoretoanother,theorderedwriterequestsare
withoutwaitingforthemtobecomedurable.fbarrier()and
placedatthesamerequestqueuewherethefirstwriterequest
fdatabarrier()doesnotguaranteethedurability.Inpartic-
oftheepochisplaced.
ular,fdatabarrier()canbethoughtasafilesystemversion
ofthememorybarrierinstruction,suchasmfence[13]and Implementation. A thread maintains a request queue id,
dmb[9].Byinterleavingwrite()callswithfdatabarrier(), calledacurrentrequestqueue(CRQ).InOPIMQ,athread
the application ensures that the data blocks from write() placestheorderedwritesatthecurrentrequestqueue.When
requeststhatprecedefdatabarrier()aremadedurablebe- a thread is migrated from one core to another,the current
forethosefromwrite()requeststhatfollowfdatabarrier(). requestqueueisupdatedtotherequestqueuethatisbound
fdatabarrier() is an effective method for controlling the tothenewCPUthatthethreadismigratedto.However,the
storage orderamong the write requests without relying on currentrequestqueueisupdatedonlywhenthereisnoactive
heavilyexpensiveflushorfdatasync(). epoch. If the thread has an active epoch, OPIMQ updates
thecurrentrequestqueuewhentheactiveepochisdelimited.
4.4 BlockDeviceLayer WithEpochPinning,arequestqueuecanbeaccessedbymore
thanoneCPUcore.Therequestqueueandcommandqueue
Theblocklayerisresponsibleforassigningastreamidand are protected by the spinlock,so that Epoch Pinning does
anepochidforeachwriterequest.Wedefineastreamidand notcauseraceconditions.Accordingtoourexperiment,nor
anepochidatstruct bio.Whentheblocklayerreceivesa doesitcausesignificantlockcontentionontherequestqueue
writerequestfromthefilesystem,theblocklayerconstructs (section7.3).
awriterequest(struct bio)andassignsastreamidandan
epochid. Foran orderedwrite,the blocklayerassigns the Discussion EpochPinningallowsthework-stealingmodule
processidasitsstreamid.Foranunorderedwrite,theblock tofreelymigrateathreadfromonecoretoanotherandyet
layer assigns 0 as its stream id. Each stream maintains an allowsthewriterequestsinthesameepochclusteredatthe
epochcounter. Anepochcounterisinitializedto0whena samerequestqueue.TheccNVMe[25]alsoclustersthecom-
streamiscreated.Theblocklayerassignstheepochcounter mandsofasingletransaction(similartoanepoch)atthesame
valueastheepochidforeachorderedwriterequest.Whena commandqueue.InccNVMe,however,OScannotmigrate
barrierwritearrives,theblockdevicelayerassignsthecurrent athreadifithasanopenepoch.Theeasiestwaytoprevent
epochcountertothebarrierwriteasepochidandincrements epochsplitistostaticallybindathreadtoarequestqueue.
theepochcounterbyone.Wedefineanepochcounterinthe This approach may cause a severe load imbalance among
task_struct. therequestqueues.Itcanleavetherequestqueueunderlock
contentionsincetherequestqueuecanbesharedbymultiple
threadsfromdifferentCPUcores.
4.5 GuaranteeingIntra-StreamStorageOrder
In OPIMQ,the host is responsible for clustering the write
requestsinanepochatthesamerequestqueue,andthestorage 4.6 GuaranteeingInter-StreamStorageOrder
deviceisresponsibleforensuringthestorageorderbetween
theepochs,whichareplacedatdifferentrequestqueues. Twoepochsthatneedtobemadedurableinordercanbelong
Epoch split The work-stealing mechanism can make the tothedifferentstreamsandtodifferentqueues.Itiscalledan
writerequestsinanepochplacedovermultiplerequestqueues. inter-streamstorageorder.InOPIMQ,thehostspecifiesthe
Wecallthisepochsplit.Whenanepochissplitovermultiple inter-streamstorageorderusingdualstreamwrite,andthe
request queues,the command that delimits the epoch may storagedevicemakesthedatablocksdurable,satisfyingthe
arrive at the storage before some of the write requests in orderingconstraintsinthedualstreamwrite.
USENIX Association 23rd USENIX Conference on File and Storage Technologies 431

<!-- PAGE 9 -->
A arepersisted.Withthecollaborationbetweendualstream
2
write and OPFTL,the inter-stream storage order,{A ,A }
3 4
and{B ,B },issuccessfullysatisfied.
1 2
4.6.2 Many-to-oneinter-streamorderdependency
Wecanrepresentthemany-to-oneinter-streamorderdepen-
dency using the dual stream write. This is because many-
(a)dual-streamwrite (b)OPFTL
to-one inter-stream order dependency can be expressed as

---

### Table 7 (Page 11)

**Caption:** 1 Throughput
entryisupdatedonlywhenbothepochsassociatedwiththe
precedingstreamandthefollowingstreambecomemapped. WeexamineOPIMQ’sscalabilityagainstEXT4,BarrierFS,
Thisiscalledsibling-awaredelayedmapping. and MQFS in cloud environment. For the same setup as a

---

### Table 2 (Page 12)

**Caption:** showstaillatencyoffsync()varmail,
thanOPIMQinvarmail,dbenchandsysbench,respectively.
dbenchandsysbenchwhenthenumberofcontainersis40.
OPIMQreducestheaveragelatencyoffsync()by67.7%,
7.2 Latency:fsync() 69.5%,and60.9%atvarmail,dbench,andsysbenchagainst
toEXT4,respectively.OPIMQshowsshortertaillatencies
Weanalyzethelatencyoffsync()underFIO[3].Wealsoex-
than EXT4 at 99th,99.9th,and 99.99th percentiles. In the
aminethefsync()latencywiththreeworkloads:Filebench
caseofthe99.99thpercentile,thelatencyinEXT4is2.1×,
varmail,dbench,andsysbenchOLTP-insertworkload.
3.2×,and1.5×longerthaninOPIMQ,atvarmail,dbench,
FIObenchmark Wegeneratea4KByterandomwritefol- andsysbenchrespectively.
lowedbyfsync().Figure12showstheresult.Wedividethe
totallatencyoffsync()intofourparts:T HOST,T DMA,T Flush, OPIMQ OPIMQ (No Epoch Pinning) EXT4
andT FUA.T HOSTistheamountoftimethatthehostspendson 20 16.516.5 5 4.6 4.5 200 159.7159.6
organizinganddispatchingIOrequestsaswellasswitching 15 4 150
contexts.T DMA istheamountoftimethehostwaitsforthe 10 5.2 23 1.6 100 56.9
DMAtransferofthewriterequests.T andT denote 5 1 50
Flush FUA
0 0 0
theamountoftimethehosthastowaitforthestoragedevice
(a) varmail (b) sysbench (c) dbench
to finishprocessing the flushrequestandthe write request
withtheFUAflag,respectively.Figure12showsthefsync()

---

### Table 2 (Page 12)

**Caption:** Tail latency (msec) of fsync() in varmail,
writefollowedbyfsync().Samsung980Pro,linux5.18.18
dbench,andsysbench(EXT:EXT4,OPI:OPIMQ)
USENIX Association 23rd USENIX Conference on File and Storage Technologies 435
)ces/spoK(tuphguorhT )ces/spoK(
tuphguorhT
ces/spoK
)301x(
ces/xT
)301X(
s/xT
ces/spoK

<!-- PAGE 13 -->
OPIMQ (No Epoch Pinning) OPIMQ PageMappingFTL OPFTL
20 20 Throughput(Kops/sec) 1.91 1.89
16 16 Latency(usec) 2.65 2.65
12 12
8 8

---

### Table 3 (Page 13)

**Caption:** Overhead of OPFTL,OpenSSD,4KByte random
4 4
writefollowedbyfsync()for300seconds,fivestreams.
0 0
8 16 24 32 40 8 16 24 32 40
Submission Queue ID d
CosmosOpenSSD(230GByte,8channels,and1core)[15].

---

### Table 3 (Page 13)

**Caption:** illustratestheresult.Thethroughput(ops/sec)of
anysignificantloadskewamongthesubmissionqueuesof
OPFTLis1.05%lowerthanthatofpagemapping.OPFTL’s
the storage device. We run the varmail with forty threads
addresstranslationlatencyissimilartopagemappingFTL’s
andexaminethenumberofcommandsfedtoindividualcom-
latency.TheoverheadofensuringthestorageorderinOPFTL
mandqueues.Weuseftrace[31]tocollectthenumberof
isnegligible.OPFTLflushesthewritebackcacheinanyorder
commandsplacedattheindividualcommandqueues.
while updating the associated mapping table entries in the

---

