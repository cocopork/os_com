# References

1. 1 2
asaprecedingstreamandepochcounter10forafollowing thetask_structdatastructureofthefollowingstream.For
stream.Thedual-streamwritesA andA areassignedas<a, single-streamwrites,thispointerissettoNULL.Fordual-
1 2
5>and<b,10>,respectively.Thefollowingepochs{A ,A } stream write,the filesystem sets this pointerto referto the
3 4
and{B ,B }areassignedby6and11,respectively. task_structofthesecondarystream.Theblocklayerexam-
1 2
Figure8bdemonstrateshowOPFTLcanensuretheinter- inesthispointerandassigns<streamidandepochid>forthe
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
tableentriesintheprecedingepochsareupdated.Hence,the
5.2 OrderPreservingMappingTableUpdate
OPFTLpreservestheintra-streamstorageorder.
Whenthestoragecontrollerflushthedatablock,itexam-
OPFTLmaintainsastreamobjectforeachstream.Whenthe
inesthe"mappable"flagofthelogicalblock.If"mappable"is
stream id of the incoming write command does not match
TRUE,thestoragecontrollerupdatesthemappingtableentry
anyoftheexistingstreamobjects,theOPFTLcreatesanew
immediately.If"mappable"isFALSE,thestoragecontroller
streamobject.Astreamobjectconsistsof(i)asetofepochs,
insertstheentry<LPN,PPN,epochid,sibling>tothedelayed
(ii) the most recently persisted epoch (RPE), and (iii) the
mappinglistoftheassociatedstream.
setofdelayedmappings.Thestreamobjectmaintainsaset
of epochs. An entry in the epoch set is represented by the
epoch id and the epoch state. The most recently persisted 5.3 Sibling-awareDelayedMapping
epochdenotesthemostrecentepochwhosedatablocksare
OPFTL inserts an entry to the delayed mapping list when
all made durable and whose mapping table entries are all
itflushesthewritebackcacheentry,butitcannotupdatethe
updated.Whenanepochgoesintothemappedstate,OPFTL
mappingtableimmediately.Forthedualstreamwrite,OPFTL
updates the recently persisted epoch (RPE) of the associ-
insertstwodelayedmappingentries,<LPN,PPN,epochid,
atedstreamtothenewlymappedepoch.OPFTLdeletesthe
sibling>,at the lists: one for the preceding stream and the
mapped epoch from the epoch set in the background. The
otherforthefollowingstream,respectively.Thesetwoentries
mappinginformationthatcannotbereflectedatthemapping
tableistemporarilystoredatthedelayedmappinglist.De- containthesame<LPN,PPN>.The"sibling"fieldofeach
entryreferstotheotherentryinthepair.Fororderedwrite
layedmappingismappinginformationforthedatablockthat
forthesinglestream,thesiblingfieldisNULL.
ismadedurablebutwhosemappingtableentryisyettobeup-
OPFTLperiodicallyscansthedelayedmappingsineach
streamandexaminesiftheprecedingepochoftheentryisin
mappedstate.Iftheprecedingepochoftheentryisinmapped
stateandifthemappingisassociatedwithasinglestream,
i.e.,thesiblingfieldisNULL,OPFTLupdatesthemapping
tablewiththedelayedmappingentryanddeletesitfromthe
list. Ifthe precedingepochoftheentryisin mapped state,
butifthemappingisassociatedwiththedualstreamwrite,
Figure9:StateTransitionDiagramofanEpoch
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

2. [27].WemodifiedCrashMonkeytorecognizethecachebarrier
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
Figure13:EpochPinning:Throughput.40concurrentdocker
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
Figure12:Dissectionoffsync()latency,4KByterandom
Table 2: Tail latency (msec) of fsync() in varmail,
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
Figure15showstheCPUutilizationsofallCPUs.Wesort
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
Figure15:CPUloadbalancing:OPIMQvsccNVMe[25].20 ThisworkwasinpartsupportedbyIITP,Korea(RS-2024-
threadsinthe40-coremachine. 00459026)andNRF,Korea(NRF-2020R1A2C3008525).
436 23rd USENIX Conference on File and Storage Technologies USENIX Association
)301x(
sdnammoc
#
)%(
noitazilitU
UPC

<!-- PAGE 14 -->
References [15] KibinParkJinwooJeongJaewookKwak,SangjinLee
andYongHoSong. Cosmos+OpenSSD:RapidProto-

3. [1] Docker. https://www.docker.com/. typeforFlashStorageSystems. ACMTransactionson
Storage(TOS),2020,16(3):1–35.

4. [2] EXT4mountoptions. https://lwn.net/Articles/
283161/. [16] JEDEC. UniversalFlashStorage(UFS)4.0,2022.

5. [17] N.Jhala,J.Li,andY.Zhou. Multi-channelandmulti-

6. [3] FIO. https://fio.readthedocs.io/en/latest/
waycontrollerarchitectureforhigh-performanceflash
fio_doc.html/.
memorystorage. InProc.oftheInternationalSympo-

7. [4] Intel Optane SSD 900P Series. https://www. siumonPerformanceAnalysisofSystemsandSoftware
intel.com/content/www/us/en/products/ (ISPASS),2012.
memory-storage/solid-state-drives/

8. [18] KaushalYadavJoshi,KanchanandPravalChoudhary.
consumer-ssds/optane-ssd-9-series.html.
EnablingNVMeWRRsupportinLinuxBlockLayer."
9thUSENIXWorkshoponHotTopicsinStorageand

9. [5] Multi-QueueBlockIOQueueingMechanism(blk-mq).
FileSystems. InProc.ofthe9thUSENIXWorkshopon
https://docs.kernel.org/block/blk-mq.html.
HotTopics in Storage andFile Systems (HotStorage),

10. [6] NVMExpressSpecification. https://nvmexpress. 2017.
org/specifications/.

11. [19] Karama Kanoun, Henrique Madeira, Mario Dalcin,
Francisco Moreira, and Juan Carlos Ruiz Garcia.

12. [7] Serial ATA Revision 3.3 Specification. http:
Dbench*(dependabilitybenchmarking). InProc.of5th
//www.usedsite.co.kr/pds/file/SerialATA_
EuropeanDependableComputingConference(EDCC),
Revision_3_0_RC11.pdf.
2005.

13. [8] SKhynixe-NANDProductFamilyeMMC5.1Compat-

14. [20] Y.Kim,H.Hwang,andK.Yoo. Amulti-channeland
ible. https://community.nxp.com/pwmxy87654/
multi-waycontrollerforhigh-performancenandflash-
attachments/pwmxy87654/qoriq-grl/8936/1/
basedstoragesystems.InProc.oftheInternationalCon-
SKhynix1znm_128Gb_eMMC51_ver1.0.pdf/.
ference on Embedded Software and Systems (ICESS),
2013.

15. [9] ARM. Architecture Reference Manual, ARMv8, for
ARMv8-Aarchitectureprofile,2018. [21] Alexey Kopytov. Sysbench: a system performance
benchmark. http://sysbench.sourceforge.net/,2004.

16. [10] RobertDBlumofeandCharlesELeiserson. Scheduling
multithreadedcomputationsbyworkstealing. Journal [22] Changman Lee,Dongho Sim,Jooyoung Hwang,and
oftheACM(JACM),1999,46(5):720–748. Sangyeun Cho. F2FS: A New File System forFlash
Storage. InProc.of13thUSENIXConferenceonFile

17. [11] Yun Sheng Chang and Ren Shuo Liu. OPTR:Order- andStorageTechnologies(FAST),2015.
PreservingTranslationandRecoveryDesignforSSDs

18. [23] S. Lee and I. Park. Multi-channel and multi-way
withaStandardBlockDeviceInterface.InProc.of2019
controllersforhigh-performancenandflash-basedstor-
USENIXAnnualTechnicalConference(ATC),2019.
age systems. Journal of Systems Architecture, 2015,

19. [12] VijayChidambaram,ThanumalayanSankaranarayana 61(9):480–492.
Pillai,AndreaCArpaci-Dusseau,andRemziHArpaci-

20. [24] XiaojianLiao,YouyouLu,ErciXu,andJiwuShu.Write
Dusseau. Optimisticcrashconsistency. InProc.ofthe
dependencydisentanglementwithHORAE. InProc.of
24thACMSymposiumonOperatingSystemsPrinciples
14thUSENIXSymposiumonOperatingSystemsDesign
(SOSP),2013.
andImplementation(OSDI),2020.

21. [13] JaejinLeeFang,XingandSamuelP.Midkiff.Automatic [25] Xiaojian Liao, Youyou Lu, Zhe Yang, and Jiwu Shu.
fenceinsertionforsharedmemorymultiprocessing. In Crash Consistent Non-Volatile Memory Express. In
Proc. of the 17th annual international conference on Proc.of28thACMSymposiumonOperatingSystems
Supercomputing,2003. Principles(SOSP),2021.

22. [14] CHEN Feng,LEE Rubao,andZHANG X. Essential [26] MKMcKusickandGRGanger. ATechniqueforElimi-
rolesofexploitinginternalparallelismofflashmemory natingMostSynchronousWritesintheFastFilesystem.
basedsolidstatedrivesinhigh-speeddataprocessing. InProc.of1999USENIXAnnualTechnicalConference
2011. (ATC),1999.
USENIX Association 23rd USENIX Conference on File and Storage Technologies 437

<!-- PAGE 15 -->

23. [27] Jayashree Mohan, Ashlie Martinez, Soujanya Ponna-
palli, Pandian Raju, and Vijay Chidambaram. Find-
ingCrash-ConsistencyBugswithBoundedBlack-Box
CrashTesting. In13thUSENIXSymposiumonOperat-
ingSystemsDesignandImplementation(OSDI2018),
Carlsbad,CA,2018.USENIXAssociation.

24. [28] RaghuRamakrishnan,JohannesGehrke,andJohannes
Gehrke. PartVTransactionManagement-Database
Management Systems,volume 3. McGraw-Hill New
York,2003.

25. [29] H Rev. SCSI Commands Reference Manual.
http://www.seagate.com/files/staticfiles/
support/docs/manual/Interface%20manuals/
100293068h.pdf/,Jul2014. Seagate.

26. [30] Mendel Rosenblum and John K Ousterhout. The de-
signandimplementationofalog-structuredfilesystem.
ACMTransactionsonComputerSystems(TOCS),1992,
10(1):26–52.

27. [31] StevenRostedt. Findingoriginsoflatenciesusingftrace.
InProc.ofRealTimeLinuxWorkshop(RTLinuxWS),
2009.

28. [32] Vasily Tarasov, Erez Zadok, and Spencer Shepler.
Filebench:Aflexibleframeworkforfilesystembench-
marking. USENIXlogin,2016,41(1):6–12.

29. [33] StephenCTweedieetal. JournalingtheLinuxext2fs
filesystem. InProc.ofthe4thAnnualLinuxExpo,1998.

30. [34] YoujipWon,JaeminJung,GyeongyeolChoi,Joontaek
Oh,andSeongbaeSon. Barrier-EnabledIOStackfor
FlashStorage. InProc.of16thUSENIXConferenceon
FileandStorageTechnologies(FAST),2018.

31. [35] Jiwon Woo, Minwoo Ahn, Gyusun Lee, and Jinkyu
Jeong. D2FQ:Device-DirectFairQueueingforNVMe
SSDs. InProc.of19thUSENIXConferenceonFileand
StorageTechnologies(FAST),2021.

32. [36] ZheYangXiaojianLiaoandJiwuShu. Rio:Reliable
i/oisolationforcontainerizedcloudservices. InProc.
ofthe2023EuropeanConferenceonComputerSystems
(EuroSys),2023.
438 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 16 -->
A ArtifactAppendix No special hardware beyond a standard NVMe SSD is re-
quiredforreproducingmostexperiments.
Abstract
Theartifactpackagefor"OPIMQ:Order-PreservingIOStack
for Multi-Queue Block Device" includes the source code,
benchmarks,andscripts necessary to evaluate the OPIMQ
framework.Thekeyideaistooptimizefsync()operations
by preserving I/O order using stream IDs,epoch IDs,and
barrier flags. This package enables users to reproduce the
experimentspresentedinthepaperandvalidatetheproposed
techniques.
Scope
Thisartifactallowsvalidationofclaimsrelatedtotheorder-
preserving I/O stack’s effectiveness in reducing fsync()
latencyandmaintainingwrite-orderdependenciesinmulti-
queueenvironments.ItcanbeusedtocompareOPIMQwith
baselinesystemssuchasEXT4andotherorder-preserving
solutionslikeMQFS.
Contents
Theartifactincludes:
• Source code for OPIMQ and OPFTL (on GitHub:
https://github.com/ESOS-Lab/OPIMQ.git).
• Precompiled kernels fordifferent configurations (e.g.,
OPIMQenabled,baseline).
• Experiment scripts for benchmarks (e.g.,fsync() la-
tency,epochpinning,andcontainerthroughput).
• Instructionsforquickvalidationanddetailedexperimen-
talsetups.
Hosting
The artifact is hosted on GitHub under the repository
https://github.com/ESOS-Lab/OPIMQ.git.
• Branch:main
• CommitVersion:Ensureyouusethelatestcommitfor
theexperiments.
Requirements
• Hardware: Tested on Samsung 980 Pro NVMe SSD
(1TB).
• Software: Linux kernel 5.18.18, Docker, tmux, FIO
benchmarktool.
• AccessCredentials:SSHclientandaccesstotherepro-
ducibilityserver.
USENIX Association 23rd USENIX Conference on File and Storage Technologies 439

