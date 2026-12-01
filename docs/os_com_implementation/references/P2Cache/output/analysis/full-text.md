# Extracted Text

<!-- PAGE 1 -->
2C : Exploring Tiered Memory for
p ache
In-Kernel File Systems Caching
Zhen Lin, Binghamton University; Lingfeng Xiang and Jia Rao,
The University of Texas at Arlington; Hui Lu, Binghamton University
https://www.usenix.org/conference/atc23/presentation/lin
This paper is included in the Proceedings of the
2023 USENIX Annual Technical Conference.
July 10–12, 2023 • Boston, MA, USA
978-1-939133-35-9
Open access to the Proceedings of the
2023 USENIX Annual Technical Conference
is sponsored by

<!-- PAGE 2 -->
P2CACHE: Exploring Tiered Memory for In-Kernel File Systems Caching
ZhenLin∗,LingfengXiang†,JiaRao†,HuiLu∗
∗BinghamtonUniversity,†TheUniversityofTexasatArlington
Abstract ofslow,block-addressablestoragedevices(e.g.,HDD/SSD)
Fast, byte-addressable persistent memory (PM) is becom-
sittingbelow.Thelayeredin-kernelstoragestacktransforms
ingarealityinproducts.However,portinglegacykernelfile
I/Orequestsfromapplicationstoblockoperationsforstorage
systemstofullysupportPMrequiressubstantialeffortand
devices.Asstoragedevicesbecomefaster,theoverheadofthe
encountersthechallengeofbridgingthegapbetweenblock-
layeredstoragestackbecomesmoresignificant.Forexample,
basedaccessgranularityandbyte-addressability.Moreover,
softwarecontributes50%ofthereadlatencyonalowlatency
new PM-specific file systems remain far from production-
(3us)NVMeSSD[45].Thesoftwareoverheadbecomeseven
ready,preventingthemfrombeingwidelyused. Inthispa-
moredominantasstoragedevicesbecomefasterandcloser
per,weproposeP2CACHE,anovelin-kernelcachingmecha-
totheCPU.Intel’sOptanePersistentMemory[10]sittingon
nismtoexplorehowlegacykernelfilesystemscaneffectively thememorybusincursreadlatencyaslowas∼170ns[44].
evolve in the face of fast,byte-addressable PM. P2CACHE
Toaddressthispressingchallenge,someapproachestended
exploitsa read/write-distinguishablememoryhierarchyupon
todiscardtraditionalkernelfilesystems.Indeed,abatchof
a tiered memory system involving both PM and DRAM.
new file systems [5,18,19,23,27,28,40,42,43] has been
P2CACHE leverages PM to serve all write requests for in-
proposed–i.e.,tailoredforpersistentmemory(PM)[10]–
stantdatadurabilityandstrongcrashconsistencywhileusing
andachievedhighI/Obandwidth,lowI/Olatency,andstrong
DRAM to serve most read I/Os for high I/O performance.
crashconsistency.Otherapproachesbypassedthekernelstor-
Further,P2CACHE employsasimpleyeteffectivesynchro-
agestackbyexposingPMorlow-latencySSDsdirectlyto
nizationmodelbetweenPMandDRAMbyleveragingdevice-
applicationswithuserspacelibraries[2]orfilesystems[32].
levelparallelism. Ourevaluationshowsthat P2CACHE can
However,suchnewfilesystemsandstoragemechanismsmay
significantlyincreasetheperformanceoflegacykernelfile
takealongtimetomatureandbecomeproduction-ready–
systems–e.g.,by200xforRocksDBonExt4–meanwhile
e.g.,beforehavingsufficientfeaturesandbugfixings.
equippingthemwithinstantdatadurabilityandstrongcrash
We,instead,seektoanswerthequestion:Canexistingwell-
consistency,similartoPM-specializedfilesystems.
tested,production-readykernelfilesystemseffectivelyevolve
1 Introduction toharnessperformancebenefitsandnewcharacteristicsof
Rapidchangesinstoragetechnologies,rangingfromrotating emergingstoragetechnologies,achievingthesameproperties
hard disk drives (HDD) to NAND-based solid-state drives asthosedevice-specializedfilesystemswhilerequiringno
(SSD),Non-VolatileMemoryExpress(NVMe)[9],andStor- applicationmodificationsandradicalsystemredesign?
ageClassMemory(SCM)[10],playanessentialroleindriv- Toanswerthisquestion,wegatherthemaininsightsfrom
ing the evolution of kernel file systems,such as Ext4 [35], PM/SSD-specialized approaches that focus on minimizing
Btrfs[37],andXFS[24].Featureshavebeencontinuously systemsoftwareoverhead.First,maximizingtheperformance
added to accommodate new and unique characteristics of advantagesoffaststoragedevicesinvolvesavoidingasmuch
storagedevices.ExamplesincludeI/Oschedulersdesigned workaspossibleinthecriticalpath.Forexample,approaches
fordifferenttypesofstoragemedia[21,31,39],concurrency likeSplitFS[27]andStrata[28]useauserspacelibraryto
andscalabilitysupportforhigh-speedstorageonmulti-core handle data (and metadata) operations directly, which are
systems[17,20],andtheintroductionofdirectaccessmode thenasynchronouslyprocessedbythekernelfilesystem.Sec-
(DAX)forbyte-addressableSCM[5,22]. ond,faststorage devices,along witha lightweightjournal-
However,theevolutionofkernelfilesystemshitsaplateau ing/loggingmechanism,canenablestrongconsistencywith
in light of emerging fast, byte-addressable storage [9,10]. littleoverhead.Forinstance,NOVA[43]ensuresthateachfile
Kernelfilesystemsareinherentlybuiltwiththeassumption systemupdateissynchronouslypersistedinanatomicmanner.
USENIX Association 2023 USENIX Annual Technical Conference 801

<!-- PAGE 3 -->
Third,PMormodernNVMeSSD,withtheadventofthehigh- withtheirown(slow)storagedevices(e.g.,HDD/SSD).(2)
speedCPU-to-deviceinterconnecttechnologylikeCompute P2CACHEdoesnotprovidecomplexfilesystemfunctionali-
ExpressLink[4],provideamemory-like,byte-addressable ties(e.g.,maintainingin-memory/on-diskdatastructuresor
interface[26],offeringnewdesignandoptimizationoppor- disk block management). Instead, it focuses on efficiently
tunities,includingefficienthandlingofsmallwritesforfile persisting and buffering file system updates using PM as
systemupdateswithoutwriteamplification. a persistent cache. It is extremely lightweight and enables
Theseinsightsleadustoreapfast,byte-addressablestorage legacykernelfilesystemstoachievehigherperformancethan
forlegacykernelfilesystemswithanovelin-kernelcaching PM-specializedfile systems (e.g.,NOVA [43]). (3) Unlike
mechanism,P2CACHE.P2CACHEexploitsanewread/write- existingPM-basedapproachesthatfullybypassDRAM(or
distinguishable memory hierarchy within a tiered memory page cache), P2CACHE leverages DRAM to maximize I/O
systeminvolvingbothPMandDRAM.P2CACHEleverages performance–i.e.,althoughPMhassimilarwritelatencyas
fastPMtoserveallwriterequestsforinstantdatadurability DRAM,thereisaconsiderablelatencygapforreads(e.g.,3x
and strong crash consistency while using DRAM to serve slower[44]).(4)Persistentlybufferingfilesystemoperations
mostreadI/OsforhighI/OperformancebecauseDRAM’s (i.e.,metadata/data)enablesnewsystemoptimizations.For
readperformanceremainssignificantlyhigherthanPM. example, P2CACHE accelerates the performance of a cold-
P2CACHE first introduces a persistent cache located be- startfilesystem(e.g.,afterre-mountingorrecoveringfrom
lowtheVFSlayer.ThepersistentcacheusesPMtoquickly asystemcrash)byquicklyre-buildingitsin-memorycache
andsynchronouslypersist/bufferfile system metadata/data (e.g.,dentrycache)fromthepersistentcache.
updates,guaranteeinginstantdatadurabilityandstrongcrash WehaveimplementedP2CACHE asaLinuxkernelmod-
consistency.Thebufferedoperationsarethenasynchronously uleinterfacingwiththeVFSlayer.Ourevaluationwithmi-
appliedtounderlyingkernelfilesystemsviatheexistingI/O crobenchmarks andapplications shows thatthe read/write-
interface,ensuringcompatibilitywithkernelfilesystems.The
distinguishablememoryhierarchyallowsP2CACHEtosignif-
persistentcacheisbuiltuponalightweightoperationlogthat icantlyincreasetheperformanceoflegacyfilesystems(e.g.,
capturesminimaloperations(i.e.,filesystemupdatesfrom Ext4)byupto200xforRocksDB[1]whileprovidinginstant
theVFS)andrecordstheminawrite-aheadlog.Itleverages
datadurabilityandstrongcrashconsistency.P2CACHEalso
PM’sbyte-addressabilitytoefficientlypersistmetadata/data achieveshigherI/OperformancethanexistingPM-specialized
updateswithoutcostly,block-basedCopy-on-Write(CoW) filesystems,e.g.,byupto70%forRocksDBtoNOVA[43].
(commonlyusedinPM-basedapproaches[19,23,43])–byde- 2 Motivation
couplingthecopyoperationfromthewriteoperation,wherea 2.1 FastStorageandInterconnect
writeoperation(ofanysize)issynchronouslyrecordedwhile Enabledbynewstoragetechnologies,suchas3DXPoint[12],
thedatacopyisperformedasynchronously. NVMeSSDsoverthePCIebusachievemuchhigherband-
P2CACHEfurtheradvancesthepagecachetoservemost width(e.g.,8GB/sunderthe70/30mixedread/writecase)
readsviafasterbutvolatileDRAM.Toallowthetwocaches– andlowerlatency(e.g.,aslowas3µs)[45]thanbefore.
namely,thepersistentcacheandpagecache–toworkcollab- Further,byte-addressablepersistentmemory(PM)hasbeen
orativelyandefficiently,P2CACHEleverages“device-level” commerciallyavailableinaDIMMpackageonthememory
parallelism.Specifically,weobservethattheI/Olatencyof bus,e.g.,Intel Optane DC persistent memory [10]. PM al-
writingdatatobothPMandDRAM(atthesametime)isal- lowsprogramstodirectlyaccessdatainnon-volatilememory
mostthesameasthatofwritingdatatoPMonly,becausethe fromtheCPUusingloadandstoreinstructions.PMoffers
latencyofthe(extra)copytoDRAMishidden(overlapped) approximately an orderof magnitude highercapacity than
bytheparallel-but-slowerPMwrite.Thisleadsustoadopta DRAM(e.g.,8xcapacityinOptaneDIMMs)andwithinan
simpleandeffectiveinclusivecachemodel,wheremultiple orderofmagnitudeperformanceofDRAM[44](e.g.,aslow
copies of the same data are stored across the tiered mem- as80nsforwritelatencyand170nsforreadlatency).
ory,andthetopmostlayer(i.e.,DRAM)alwayscontainsthe DespiteInteldiscontinuingitsOptaneproduct,thestorage
latestversion.Theinclusivecachemodelsimplifiesthesyn- communityisactivelyembracinghigh-speedCPU-to-device
chronizationbetweenthetwocaches:Forwrites,P2CACHE interconnecttechnologies[11],suchasComputeExpressLink
updatesbothcaches;forreads,P2CACHEsearchesfromthe (CXL)[4].CXLprovidesamoregeneral,unifiedinterfaceto
pagecache,persistentcache,andunderlyingfilesystemsse- disaggregatevarioustypesofstoragedevices(e.g.,DRAM,
quentiallyuntilitfirstfindsthedata. PM,and PCIe devices) directly to the CPU. CXL has the
ThebenefitsofP2CACHEaremanifold:(1)P2CACHEre- potential to offer a memory-like,byte-addressable alterna-
quiresnomodificationstouserapplications,libraries,orker- tive(i.e.,vialoadandstoreinstructions)toPCIestorage’s
nel file systems while leveraging fast storage technologies blockinterfacewithminormodifications[26].Weenvision
toprovidehighI/Operformance,highI/Oconcurrency,in- thatthistrendwillcontinue–storagedeviceswillbeincreas-
stantdatadurability,andstrongconsistencyforlegacykernel inglyfasterwithhigherbandwidthandlowerlatencyandoffer
filesystems.Meanwhile,kernelfilesystemscanstilloperate byte-addressabilityviaamemory-likeinterface.Althoughour
802 2023 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 4 -->
1K I/O SIZE 4K I/O SIZE 16K I/O SIZE 64K I/O SIZE 256K I/O SIZE
800
100
10
1
0.1
EXT4-NJ EXT4-DO EXT4-DJ EXT4-NJ EXT4-DO EXT4-DJ EXT4-DAX-NJEXT4-DAX-DO EXT4-NJ EXT4-DO EXT4-DJ TMPFS NOVA
SSD SSD SSD PM PM PM PM PM DRAM DRAM DRAM DRAM PM
(a) EXT4 + SSD (b) EXT4 + PM (c) EXT4 + DAX + PM (d) EXT4 + DAX + DRAM (e) TMPFS (f) NOVA
Figure 1: I/O performance comparisons for writes between cases with the combination of (1) distinct file systems: EXT4,
EXT4-DAX,tmpfs,andNOVA;(2)journalingmode:nojournal(NJ),dataorder(DO),anddatajournal(DJ);(3)storagemedium:
SSD,PM,andDRAM;and(4)variousI/Osizes:1KB,4KB,16KB,64KB,and256KB.
workfocusesonDIMM-basedPM,itshedslightonbridging files/directories)andfunctionalities(e.g.,pathname lookup
thegapbetween(1)byte-addressability,(2)auser-friendly to locate a file/directory given a path name and dcache to
andbackward-compatibleprogramminginterfaceinPMand cachesuchmappingsinDRAMforquicklookup),commonly
futureCXLmemory,and(3)theinherentdifferencesbetween usedbyunderlying file systems. Observation 2: A storage
PMandtraditionalDRAM-basedmemory. layer(e.g.,apersistentcacheorpagecache)–sittingbelow
theVFS–canreuseVFS’srichfunctionalitywhilebeingslim.
2.2 KernelFileSystems
Pagecache:Becausetraditionaldiskaccesses(e.g.,HDDor
Kernelfilesystems[7,24,29,35,37]haveundergonecontinu-
SSD)aresignificantlyslowerthanDRAMaccesses,theoper-
ousdevelopmentandevolution,withtheadditionoffeatures,
atingsystem(OS)keepsfrequently-accesseddiskblocksina
bugfixes,andimprovementsinperformanceandreliability.
dedicatedregionofDRAM,namelythepagecache.Thepage
Forexample,Ext4,thedefaultgeneral-purposefilesystemin
cachereducesthenumberofdiskaccessesandspeedsupI/O
mostLinuxdistributions,wasinitiallyreleasedin2001.
performance.However,asdataupdatesarefirstappliedtothe
Thein-kernelstoragestackconvertsI/Orequestsfromap-
pagecacheandlaterflushedtothestorage,datamodifications
plicationsintoblockoperationsthatarepersistedtostorage
maynotimmediatelyreflectinthebackingstorageincaseof
devices through multiple software layers – i.e.,the virtual
suddensystemcrashesorpowerlosses.Thiscouldcausean
filesystem(VFS),kernelfilesystems,genericblocklayers,
on-diskfilesystemtoenteraninconsistentstate[34].
journaling,anddevicedrivers.Whilethelayereddesignof
Journaling:Toprovideconsistentandrecoverableupdates
the storage stack works well with slow underlying storage
formetadataand/ordata,kernelfilesystemsoftenusejour-
devices,suchasHDD/SSD,itintroducesnontrivialsoftware
nalingtechniques.Forexample,LinuxExt4employsthejour-
overheadthatbecomesmorepronouncedasstoragedevices
nalingblockdeviceversion2(JBD2)[15],whichimplements
becomefaster.Forexample,inthecaseoflowlatency(3us)
awrite-aheadlogtorecordupdatestoajournalareabefore
NVMeSSD,softwarecontributes50%toreadlatency[45].
applying them to the corresponding file system locations.
Ourstudyonfasterdevicesconfirmsthisobservation.Obser-
In the event of system failures,it replays the journal to re-
vation1:Thein-kernelstoragestackbecomesthedominant
storethefilesystemtoaconsistentstate.JBD2operateswith
storagebottleneck,renderingtraditionalkernelfilesystems
threejournalingmodes:writeback,ordered,anddatamodes,
unabletofullyexplorethepotentialoffaststoragedevices.
providingtrade-offsbetweenperformanceandconsistency.
AsdepictedinFigure1(a),(b),and(d),Ext4demonstrates
Inwritebackandorderedmodes,onlythemetadataisjour-
onlyamarginalimprovementinI/Operformance(forwrites)
naled. However,theorderedmode(i.e.,thedefaultoption)
withPM(orevenDRAM1)comparedtoSSD,despitethe
imposesanorderingrequirementthatdatamustbecompleted
considerablyfasterspeedsofPM/DRAMoverSSD.
beforetheassociatedmetadataiscommitted.Thisordering
Virtualfilesystem:Notallin-kernelstoragelayerscontribute
constraintensuresstrongerfilesystemconsistencythanwrite-
equallytothestoragesoftwareoverhead. TheVFS,sitting
back,albeitwithincreasedjournaling latency [36]. On the
atop the storage stack,incurs less than 10% of the overall
otherhand,thedatamodejournalsbothdataandmetadata,
software overhead [45]. Further, tmpfs,a lightweight ker-
offeringthehighestlevelofconsistencyattheexpenseofthe
nelfilesystemthatworksatopDRAM,achievesthehighest
highestperformanceoverhead.
performance(Figure1(e)),indicatingthatathinfilesystem
Observation3:Journalingplacesaseriousimpedimentto
beneaththeVFScanstillleveragethebenefitsoffaststorage
thehighperformanceofkernelfilesystemsandcanoffsetthe
media.Ontheotherhand,theVFSimplementskeyfilesystem
performance benefits providedbythe page cache. Figure1
abstractions(e.g.,inodestorepresentmetadataofon-disk
(a)and(b)showthatintheorderedjournalmode,thewrite
1WeusedDRAMtoemulatefaststoragedevices. performanceunderSSDandPMdropsby∼20%compared
USENIX Association 2023 USENIX Annual Technical Conference 803
)0001
*(
SPOI

<!-- PAGE 5 -->
to the “no journal mode”. The “data mode” substantially Legacy Applications
diminishes the write performance to only ∼10% of the no System calls
journalmodeforSSDand∼30%forPM. Itisbecause(1) Virtual File System
journalingrequireswritingmetadata/datatwice2:onetothe Write requests Read requests
logareaandonetothefilesystemlocation;thoughjournaling Persistent PM Write DRAM Page cache
sync-up
isperformedasynchronously,itcanbefrequentlyinvokedbya cache Write
backgroundthread,competingforsystemresourceswithuser
Ah Loe gad N Do an ta-V Bo ll oa ct kil se
Read
Vola Bt loile
ck
D sata dCache
look-up
applications.(2)JBD2operatesattheblocklevelbeneaththe Metadata log area File data log area Cached Cached
file data blocks metadata
filesystemlayer,recordingallmodifiedmetadata/datablocks
Asynchronous writeback Read look-up
inablockunitwithinthejournalarea,evenifonlyasmall
Legacy Kernel File Systems
portionofthemetadata/datablocksismodified(i.e.,thesmall Figure2:OverviewofP2CACHE.
writecase)–causingwriteamplification.(3)JBD2journals
thewritebandwidthisonly1/6[44].Furthercompounding
allfilesystemupdateswithasinglekernelthread,limiting
thissituation,PM-specializedfilesystemsusuallytradeI/O
its scalability. In addition, the existing journaling scheme
performanceforwriteatomicityandconsistency,forexam-
cannotensureinstantdatadurability.Instead,itreliesonan
ple,vialog-structuredfilesystemtechniques(cumbersometo
explicitsynchronousoperationfromusers(e.g.,fsync()or
reads)orshadowpaging(causingwriteamplification)[19,43].
fdatasync())forinstantdatadurability.
Figure1(f)showsthatusingCopy-on-Write(CoW)inNOVA
2.3 RelatedWork to ensure data consistency incurs nontrivial overhead and
Alargebodyofworkhasbeenrecentlyproposedtoexploit provesdetrimentaltosmallwrites(e.g.,1KB).
performancebenefitsanduniquecharacteristicsoffaststorage PM-enhancedfilesystems:Astraightforwardapproachfor
technologies.Wecategorizethemastwogroups: traditionalblock-basedkernelfilesystemstoadoptPMisto
PM-specializedfilesystems:ManyPM-specializedfilesys- extendthemwithDirectAccess(DAX),suchasExt4-DAX
tems have been studied [5,18,19,23,27,28,40,42,43]. andXFS-DAX[5].DAX-enabledkernelfilesystemsbypass
They are tailored for the fast, byte-addressable PM to ad- thepagecacheandperformreads/writesdirectlytoPM.How-
dresschallengesinwriteorderingandupdateatomicity,pro- ever,DAX-enabledfilesystemsstilloperateattheblocklevel
viding various levels of data/metadata consistency. For in- andcannotexplorePM’sbyte-addressabilityanditsperfor-
stance,BPFS[19]leveragedshadowpagingformetadata/data mance benefits. Figure1 (c) shows that Ext4-DAX in the
consistency; PMFS [23] used journaling for metadata up- data-ordermodeachieveslessthan50%oftheperformance
date atomicity, while performing in-place update for data ofNOVA.Further,Ext4-DAXlackssupportforthedatajour-
(no atomicity andconsistency); andNOVA [43] adopteda nalmodeanddoesnotprovidestrongcrashconsistency.
per-inodelog-structuredfilesystemthatofferssynchronous
MostlyrelatedtoP2CACHE,effortsthatexploredthenon-
persistence. Figure1(f)showsthatNOVAachieveshigher volatile nature of PM in building a cache layer have been
performancethanExt4withthedatajournalmode(i.e.,EXT4- conducted [30,38]. They united either the journaling and
DJinFigure1(b)),whileensuringstrongconsistency.User- caching[30]orthestorageandcaching[38]functionalities
levelPM-specializedfilesystemshavebeenproposedtomiti- into a single cache layer. However,theyare limiteddue to
gatetheoverheadofsystemcalls:Aerie[40]implementeda (1)likePM-specializedfilesystems,theyeliminateDRAM
POSIX-likefilesysteminuserspace;Strata[28]appendedup- despiteitssignificantperformancebenefitsforreads;(2)they
datestoauserspaceper-processlog;andSplitFS[27]useda onlyfocusoncachingdata,whilemetadataoperationsremain
userspacelibrarytohandledataoperationswhilestillrelying ontheslowpath.Notethatmetadatacantakeupmorethan
onthekernel-levelfilesystemtohandlemetadataoperations. 50%offilesystemoperations[3];(3)theyremainworkingat
Observation 4: the process of adapting existing storage theblocklevel(e.g.,block-basedCoWfordatajournalingor
systemstoPM-specializedfilesystemsremainsinitsearly read-modify-writeforpartialwrites),failingtoleveragethe
days.Makinganyofthoseprojectsproduction-readyneeds byte-addressabilityofPM.Observation5:Itisvitaltohavean
substantialeffort(andyears)toachieveacombinationofhigh OScachingapproachthatrecognizesbothdataandmetadata
performance,strongconsistency,andcomprehensivedatapro- anddistinctcharacteristicsbetweenPMandDRAM.
tection.Inaddition,PM-specializedfilesystemsunanimously 3 P2CACHE
bypassDRAM.WhileeliminatingDRAMsimplifiessystem
We introduce P2CACHE,a novel in-kernel caching mecha-
designbyallowingdirectaccesstoPMandavoidingsynchro-
nism.ThegoalofP2CACHEistoenablethekeyproperties
nization complexity between PM and DRAM,it results in
ofPM-specializedfilesystemsforlegacykernelfilesystems,
sub-optimalI/Operformance.Forexample,thereadlatency
includinginstantdatadurability,strongconsistency,highper-
ofIntelOptanePMis2x-3xhigherthanthatofDRAM,while
formance,andhighconcurrencywhilerequiringnomodifi-
2AlthoughP2CACHEalsowritesmetadataanddatatwice,ithasavery cationstouserapplications,libraries,andkernelfilesystems.
lightweightdesignwithlowoverhead.
AsillustratedinFigure2,thekeyideabehindP2CACHEisto
804 2023 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 6 -->
exploitaread/write-distinguishablememoryhierarchywithin A 64-byte log entry (for directory updates)
thetieredPM/DRAMsystem,whereP2CACHEleveragesfast oD pir s P ina ore dn et iC nh oi dld e Timestamp Invalid lN ea nm gte h Name A fi l6 e4 a-b ny dt e d alo tag uen pt dr ay t ( ef so )r
PMtoserveallwriterequestsforinstantdatadurabilityand Small partial writes Entry Write Modify inode File Data Block
type type time no. offset length no.
strongcrashconsistency,whilerelyingonDRAMtohandle Log tail
Large partial writes Points to full data blocks
mostreadI/Osforhighperformance. P2CACHE comprises
twokeykernelcomponents:apersistentcache(Section3.2)
andapagecache(Section3.3).Basedontheobservationsin
Section2,P2CACHEadoptsthefollowingkeydesignchoices. Dir Ae hct eo ar dy LW ogrite AF hile
e
aW
d
r Li ote
g
3.1 DesignOverview Metadata log area File data log area
Aread/write-distinguishablememoryhierarchy:Weshare Figure3:ThelayoutofoneCPUcore’sPMspace.
thesameobservationas [41]thatthe(modern)storagehi- databeforethecommitstageandavoidingthecostlyCoW
erarchy is not a hierarchy given the advent of fast, byte- operationscommonlyemployedinotherPM-basedsolutions.
addressablestoragelikePM.Unlikeatraditionalhierarchy Fastreadsviain-DRAMindexes:While P2CACHE’sper-
whereallI/Orequestsarefirsthandledbytheupperperfor- sistentcachebenefitswrites,itchallengesreads.Forexam-
mance layer(s) and then consumed by the lower capacity ple,areadoperationmayinvolvedatascatteredacrossvar-
layer(s),P2CACHEdistinguishesreadandwriteoperationsin ious locations, and P2CACHE may even create “holes” in
thePM/DRAMmemoryhierarchywiththegoaltoallowPM the data blocks (in PM and/orDRAM) due to partialover-
tohandleallwriterequestswhileDRAMtoservemostread writesthatarenotalignedwiththeblocksize.Toensurefast
I/Osbecause(1)P2CACHEmustpersisteachupdateinPMfor reads,P2CACHEleveragesin-DRAMindexestofacilitatedata
instantdatadurabilityandstrongcrashconsistency;and(2) search,includingindexesfor(1)logentriesinPM’smetadata
DRAM’sreadperformanceissignificantlyhigherthanPM. log;(2)datablocksinPM’sfiledatalogarea;(3)datablocks
Toachievethis,P2CACHEemploysthefollowingread/write inthepagecache;and(4)partial-writeslotsinthepagecache.
strategies:(1)AllwritesaredirectedtoPM,withacopyof Theseindexesenabletherapidassemblyofreadcontent,even
the data modification also made in DRAM. Itensures that whenitisdistributedacrossmultiplestoragemedia.Impor-
bothPMandDRAMhavethesamedataversion.(2)Reads tantly,these indexes reside exclusively in DRAM and can
arefirstservedfromDRAM.Ifnotfound,P2CACHEsearches bequicklyreconstructedfromthepersistentcache,suchas
PMandunderlyingfilesystems.WhileP2CACHEwritesdata duringasystemrebootorrecovery.
tobothPMandDRAM,itleveragesdevice-levelparallelism
3.2 Write-centricPersistentCache
withlittleperformancedegradation–thelatencyofeachdata
Toachievehighperformance,itiscrucialtodefer“writes”to
copytoDRAMishiddenbytheparallel(slower)PMwrite.
slow storage foras long as possible. This is precisely why
A lightweight operation log: To harness the high perfor-
mostkernelfilesystemsemployDRAM-basedcaches,such
manceofPM,P2CACHEminimizestheoperationsinthecriti-
as dcache formetadata andthe page cache forfile data,to
calpaththatinvolvesPM.AsshowninFigure2,P2CACHE’s
expediteI/Ooperations.AsdepictedinFigure2,P2CACHE
persistentcacheresidesatanearlyI/Olayer,justbelowthe
introducesanewOScomponent,aPM-basedpersistentcache,
VFStoleverageitsgeneralfilesystemabstractionsandfunc-
positionedbeneaththeVFSandaboveanylegacykernelfile
tionalitieswhilebeingslim.Theroleofthepersistentcache
systems.ItinterfaceswiththeVFStoefficientlypersistup-
istocaptureallfilesystemupdatesfromtheVFS(e.g.,data
datestofilesystemdataandmetadata,ensuringcrashconsis-
overwrites/appendsandmetadataupdates)andquickly,atom-
tencyandquicklyrespondingtouserapplications.Meanwhile,
icallypersisttheminanoperationlogstoredinPM.
APM-optimizedloggingmechanism:P2CACHE’soperation
P2CACHEreliesonmature,well-testedunderlyingkernelfile
systemsfordataorganizationandmanagement–i.e.,theper-
loginPMconsistsoftwologareas:oneformetadataupdates
sistedmetadata/dataupdateoperationsinthepersistentcache
andoneforfiledataupdates.First,P2CACHEusesfixed-sized
areeventuallyflushedbacktounderlyingfilesystems.
logentries(e.g.,64bytes)torecordmetadataupdatesinthe
metadatalogarea.Fordataupdates,P2CACHEusesdifferent 3.2.1 LayoutofPM
strategies:(1)Forunalignedoverwrites(i.e.,coveringoneor Operation log: P2CACHE’s persistent cache captures and
spanningacrosstwopartialdatablocks),P2CACHEdirectly records file system operations related to writes (i.e.,meta-
appendsthedatatotheendofitsmetadataupdatelogentry data/dataupdates)inaPM-backedwrite-aheadoperationlog
for fast persistence. (2) For aligned overwrites (i.e.,cover- (WAL). As illustrated in Figure3,a WAL is implemented
ingoneormultiplecontiguousfulldatablocks),P2CACHE as a circular buffer consisting of fixed-size log entries. As
allocates free data blocks in the file data log area to store there are two types ofoperations,directoryoperations and
thedata.(3)Fordataappends,P2CACHEsimplystoresthe file operations, P2CACHE builds two WALs: the directory
appended data at the end of its data blocks in the file data write-ahead-log(dWAL)andthefilewrite-ahead-log(fWAL).
logarea(allocatingadditionalblocks,ifnecessary).Thisap- ToimprovetheconcurrencyofP2CACHE,eachCPUcorehas
proachensuresdataconsistencybyneveroverwritinganyold itsownWALstologupdatesonthatcoreindependently.
USENIX Association 2023 USENIX Annual Technical Conference 805

<!-- PAGE 7 -->
VFSInterface newdatashouldalsobesynchronouslystoredfordatadura-
Directory create(),link(),unlink(),symlink(),mkdir(),rmdir(), bility(moredetailsinSection3.2.3).Notethatachievingin-
mknod(),update_time(),setattr(),rename() stantmetadata/datadurabilityintraditionalkernelfilesystems
File write(),write_iter(),fsync(),flush()
requiresuserapplicationstoexplicitlyinvokesynchronous
open()(accesstimemightneedtoupdated)
operations,suchasfsync()orfdatasync().Forexample,
Table1:InterfaceexposedbyVFSformetadata/dataupdates.
mostdatabasesystemsusefsync()toensureimmediatedata
Algorithm1Atomicallypersistingfilesystemupdates
durability.Incontrast,withP2CACHE’sinstantdatadurabil-
1: functionPERSISTENCE(operation) ity,(1)thosefsync()issuedbylegacyapplicationscanbe
2: log_entry:=create_a_log_entry(operation);
3: ifis_directory_opthen
immediatelyreturned;(2)P2CACHE-awareapplicationscan
4: write_to_dWAL(log_entry); eliminate fsync(); the return of a file operation indicates
5: else thatbothmetadataanddatahavebeenpersisted.
6: write_to_fWAL(log_entry); Strongcrashconsistency:P2CACHEfurtherprovidesstrong
7: data_persistence(log_entry); //Section3.2.3
8: endif crashconsistencysimilartoPM-specializedfilesystems[43].
9: update_in_DRAM_indexes(); //Section3.3.2 P2CACHEachievesthisbyensuringthateachfileoperationis
10: sfence(); atomic–i.e.,updatesmadebytheoperationarecommitted
11: update_log_tail();
inanall-or-nonefashion.AsdescribedinAlgorithm1,fora
12: sfence();
13: endfunction
metadataupdate,P2CACHEappendstheoperationtotheend
ofthedWAL/fWALbycreatingalogentry(sizeof64bytes).
Then,P2CACHEatomicallyupdatesthelogtailtocommitthe
PMspacemanagement:P2CACHEpartitionsthePMspace metadataupdate.Foradataupdate,P2CACHEfirstappends
into n groups,where n is the number of CPU cores. Each the operation in the fWAL. Depending on the type of the
groupisfurtherdividedintotwomainareas: themetadata writes (partial or full-block), P2CACHE stores the file data
logareaforstoringdWALsandfWALsandthefiledatalog eithertothefWALbycreatinglogentriesorinthefiledatalog
areaforstoringdataupdates,asdepictedinFigure3.Insys- areabyallocatingfreedatablocks(Section3.2.3).Finally,the
temswithmultiplePMDIMMs,P2CACHEemploystheinter- logtailwillbeupdatedtocommitthedataupdate.Notethat
leavedmode,whichdistributescontiguousdatablocksacross asOptanePMonlyguaranteesatomicityforan8-byteupdate,
the DIMMsin an interleavedmanner. The managementof ensuring the atomicity of updates largerthan 8 bytes (e.g.,
PMspaceallowsP2CACHEtoachievehighconcurrency:(1) metadata/dataupdates)requiresP2CACHEtoatomicallymove
P2CACHE-relatedtaskscanbeindependentlyhandledondif- thelogtailtotheendofthedWAL/fWAL,thuscommitting
ferentcores;(2)Sequentialreads/writescanbeconcurrently theupdate.Toensurecorrectwriteorderingandpreventthe
servedbymultiplePMDIMMs.Whilefileanddirectoryop- tailupdatefromoccurringbeforethemetadata/dataupdate,
erationscanbeprocessedbydifferentcoresandstoredacross P2CACHEusestwosfenceinstructions:oneafterWALsor
multipleWALs,theseoperationsareinherentlyorderedby filedataarewritten,andoneafterthelogtailisupdated.
theirtimeofoccurrence.EachoperationlogentryintheWAL Comparedtoin-kernelfilesystemjournaling(e.g.,JBD2),
containsatimestamp,asdepictedinFigure3.Thisguarantees whichoffers“relaxed”consistency,P2CACHE’sstrongconsis-
thatloggedoperationsarelaterconsumedbytheunderlying tencyprovidesthefollowingbenefits:(1)Eachfileoperation
filesystemintheexactorderinwhichtheywereissuedby mostlyinvolvesupdatingasmalllogentry(e.g.,64bytes),
userapplications.P2CACHEreliesontheVFStopreventcon-
whichismuchlightweight,whereasJBD2needsacomplex
flictsarisingfromconcurrentupdatestothesamedirectory transactionoperationinvolvingmultiple(4KB)blocks,such
orfile(viatheper-inoderead-writelock).Forexample,while asajournalheader,multipledescriptorblocks,andajournal
onethreadiswritingdatatoafile,allotherthreadsattempting commitblock.(2)SincethelogsinP2CACHEarecommitted
toreadfromorwritetothesamefilemustwait.Asaresult, toPM,theyarepersistent.AsPMhasamuchlargercapacity
writestothesamefilearerecordedsequentiallyacrossthe (thanDRAM),persisteddatacanstayforquitealongtime.
WALs,andtheirordersaredeterminedbytheirtimestamps. Hence,P2CACHEcandefer“writes”totheunderlyingslow
3.2.2 DurabilityandCrashConsistency filesystemsandstoragedevicesaslongaspossible.(3)Once
Instant metadata/data durability: Using the PM-backed operationsareasynchronouslyconsumedbytheunderlying
operationlog,P2CACHEfirstensuresinstantdata/metadata filesystem,manyoptimizationscanbeemployed,suchasco-
durability. Any metadata/data updates are captured by the alescingrepeatedwritesandremovingobsoletedata,similar
persistent cache and synchronously persisted in the WALs. to[28].(4)AsshowninSection4,P2CACHE(thoughwith
P2CACHEcapturestheseupdatesviatheVFS-exposedinter- strongconsistency)achievesmuchhigherperformancethan
face as listedin Table 1. Foreachupdate,one ormore log legacykernelfilesystems(withrelaxedconsistency)because
entriesaresynchronouslycreatedtostoresuchanupdateoper-
P2CACHEsignificantlymitigatessoftwareoverhead.
ationineitherthedWALorthefWALformetadatadurability. WhileP2CACHEcanimplement“relaxed”consistencyby
Iftheoperationinvolvesthefiledataupdate(e.g.,write()), placingWALsinDRAMfirstandasynchronouslyflushing
806 2023 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 8 -->
thembacktoPM,itscurrentfocusliesinprovidingstrong 9
(synchronous) consistency to kernel file systems. Further, 8
P2CACHEdoesnotsupportatomicmmap,as“mmapped”I/Os
7
bypass the VFS and access “mmapped” files directly via
load/storeinstructions.Currently,P2CACHEreliesonuser 6
applicationstoachieveinstantdatadurabilityandstrongcon-
5
Single write
sistencyformmap,whileamodified(ornew)mmapinterface
(DRAM-to-PM)
forupdateatomicityisourongoinginvestigation. 4 Double writes
(DRAM-to-both PM/DRAM)
3.2.3 Fine-grained,Highly-efficientDataLogging 3 1KB 16KB 256KB 4096KB
I/O size
Comparedtometadata,persistingdataoperationscanincur Figure4:Device-levelparallelism:TheI/Olatencyofwriting
muchhigheroverhead.Tomitigatesuchoverhead,P2CACHE
datatobothPMandDRAM(i.e.,onesfenceaftertwowrites:
inventsafine-grained,highly-efficientdataloggingmecha- onetoPM,andonetoDRAM)isalmostthesameasthatof
nismthatleveragesPM’sbyte-addressability. writingdatatoPMonly(i.e.,onesfenceaftereachPMwrite).
Toensureconsistency,oneshouldneveroverwriteolddata
inPM,aread-modify-write(RMW)operationisinvokedto
beforecommittingitsnewupdate.Otherwise,ifacrashhap-
copytherequireddatafromtheunderlyingfilesystem.
pens in the middle of an overwrite,it may corrupt the old
data,causinginconsistency.Toconsistentlypersistafiledata
ThedecoupledCoWapproachallowsP2CACHEtoquickly
persistpartialupdatesbyleveragingPM’sbyte-addressability.
update,anintuitiveapproachistoallocatefreedatablocksin
Real-worldI/Otracesshowthatasignificantnumberofpar-
PMforstoringthenewfiledata,recordtheaddressesofthese
tialupdates,rangingfrom30%to90%[33],commonlyexist.
blocks,andfinallycommitthedataupdate.Uptothispoint,
thedatablocksthatstoreolddatacanbereleased.Reclaiming
Inaddition,bydistinguishingwritesbytheirsizes,P2CACHE
ensuresthatitrequirescopyingatmosthalfablockofdata
theseblockscanbedoneasynchronously(Section3.4).
Notethatiftheupdatedfiledataalignsperfectlywithone
(e.g.,2KBwithablocksizeof4KB):P2CACHEeithercopies
thedataofsmallpartialwrites(<2KB)totheirdatablocks
ormultipleblockboundaries(e.g.,4KB),nodatacopying
or the unmodified portion of old data (< 2KB) to the data
isrequired.Inthiscase,thenewfiledatablockssimplyre-
blocksoflargepartialwrites(>2KB).Section4demonstrates
placetheolddatablocksoncetheupdateiscommitted.Ifthe
updatedfiledatadoesnotalignwiththedatablocks,partial
that P2CACHE, with the fine-grained data logging mecha-
nism, achieves much higher performance for small writes
updatesareinvolved.Existingapproaches[19,23,43]usea
thanNOVA[43],aleadingPM-specializedfilesystem.
CoWstrategytocopytheolddatatoanewdatablockand
thenapplythepartialupdates.Unfortunately,thisapproach 3.3 Read-centricPageCache
leadstowriteamplificationandlongwritelatency. P2CACHEadvancesthepagecachetohandlemostreadI/Os
P2CACHEaddressesthisissuebydecoupling(anddelaying)
inthetieredPM/DRAMhierarchy.P2CACHE’spagecacheis
“copy”from“write”inaCoWoperation,nameddecoupled
aseparateimplementationotherthanthenativepagecache.
CoW.DecoupledCoWdistinguisheswritesofdifferentsizes. Itdoesnotimpactthebehaviorsofnon-P2CACHEsupported
AsdepictedinFigure3,therearetwotypesofpartialwrites:
kernelfilesystems,whichstillaccessthenativepagecache.
(1)Forasmallpartialwrite(<2KB,assumingablocksize To allow the persistent cache and P2CACHE’s read-centric
of 4 KB), P2CACHE first appends the write operation log
pagecachetoworkefficientlywithoutcomprisingstrongcon-
entrytotheendofthefWALandthendirectlyappendsthe sistency,P2CACHEemploysasimple-and-effectiveinclusive
datacontentafterthelogentry.Finally,P2CACHEatomically
cachemodeltoexploitdevice-levelparallelism.
updatesthelogtailtotheendofthedatacontenttocommit
theupdate.(2)Foralargepartialwrite(≥2KBand<4KB), 3.3.1 InclusiveCacheModel
P2CACHEinsteadallocatesafreeblocktostorethecontentof Similartotraditionalcachingmechanisms,P2CACHEstrives
thepartialwrite.SimilartoNOVA[43],P2CACHEemploysa to maximize the hit ratio of the DRAM-based page cache.
red-blacktreefortrackingandallocatingfreeblocks. P2CACHE employs an inclusive cache model where multi-
Inboththeaforementionedcases,P2CACHEdoesnotcopy ple copies ofthe same data can be storedacross the tiered
theolddatainthewritepath,neitherdoesitinthereadpath memory, and the topmost layer (i.e., DRAM) always con-
–P2CACHEdevisesanapproachtoefficientlyassembledis- tainsthelatestdataversion. Itworksasfollows:(1)Given
tinctpartialupdatesduringreads(Section3.3.2).P2CACHE a write access, it will be persisted by the persistent cache
performsdatacopyingtoconvertapartiallyupdatedblock (Section3.2.2);meanwhile,adatacopywillbemadetothe
toafullblockatanylatertime.Forinstance,whenreclaim- pagecachebeforecommittingtheupdateinPM.Inthisway,
ingspaceinPM(Section3.4),P2CACHEcopiessmallpartial P2CACHE allows the page cache to always have the latest
writesfromthefWALtotheirdatablocksinthefiledatalog versionofallcacheddata.(2)Givenareadaccess,P2CACHE
area,orfillsthemissingportioninthedatablockofthelarge searchesfromthepagecache(inDRAM),thenthepersistent
partialwritewitholddata. Ifsuchdatablocksdonotexist cache (in PM),and finally the underlying file system until
USENIX Association 2023 USENIX Annual Technical Conference 807
)6^01*(SPOI

<!-- PAGE 9 -->
④Index for data ①Index for data ②Index for partial ③Index for log adataupdate,P2CACHEneedstoinsertthemappinginforma-
blocks in PM blocks in DRAM writes in DRAM entries in fWAL
tion–betweentheupdateddatarangeandthelogentryinthe
Page fWAL–inindex③.Ifadatablockinthefiledatalogarea
cache
Case 1 Case 2 Case 3 Case 4 Case 5 orthepagecachehasbeenallocated,index④or①shouldbe
updated.Ifsuchanupdateinvolvesapartialwrite,theoffset
read
DRAM
Page cache hit Page cache miss Partial cache miss
andlengthofthepartialwriteshouldbestoredinindex②.
read read
Persistent Assemblingdataforreads:Withthesein-DRAMindexes,
cache thedatacontentofareadrequest,specifiedbyoffsetand
PM File data log area fWAL length,canbequicklyassembledasfollows:
read read
File system Staledata First, P2CACHE uses the offset to query its per-inode
SSD/HDD Latest data index①tocheckwhetherthedatahasbeenfullycachedin
Figure5:Fastreadassemblingviain-DRAMindexes. thedatablock(s)ofthepagecache.Ifso,P2CACHEreturnsthe
itfinds the data. Fora page cache miss (e.g.,the firsttime dataoftherequestedlengthtouserapplicationsdirectly(e.g.,
readorduetopageeviction),therequireddatamustbetrans-
case1inFigure5).Otherwise,P2CACHEusesthe2-tuplekey
ferredeitherfromthepersistentcacheortheunderlyingfile {offset, length}toqueryindex②tocheckwhetherone
systemtothepagecache,butdataarenevermovedfromthe ormorepartialslotsintherangeoftherequesteddataexist
underlyingfilesystemtothepersistentcache.(3)P2CACHE inthepagecache(e.g.,case4&5).Iftheaggregatedpartial
usesLRUforcachedpagereplacement,thoughotherpolicies
slotsdonotcoverthewholerequesteddata,P2CACHEmoves
alsoapply.Evicted(dirtied)pagesaredroppedbecauseany tothepersistentcacheforthemissingslots(e.g.,case4&5).
modificationshavebeenrecordedinthepersistentcache. P2CACHE usesthesame2-tuplekey{offset, length}
AlthoughP2CACHEinvolves“doublewrites”foreachdata toqueryindex③togetalllogentriesbelongingtothequeried
update, these two writes can be performed in parallel as datarange,someofwhichmaycontainsmallpartialwrites
theytargetseparatedevices:oneforPMandoneforDRAM. (e.g.,case 5). Further,by providing the offset, P2CACHE
P2CACHEcanbenefitfromdevice-levelparallelism.Figure4 retrieves the data block(s) stored in the file data log area
showsthatthebandwidth(andlatency)under“doublewrites” via index ④ (e.g.,case 2 & 4). Then, P2CACHE copies the
(i.e., writing to DRAM and PM at the same time) is very needed(missing)dataslots–fromthecombinedsmallpartial
close to the “single-write” case (i.e.,writing to PM only), writes(fromthefWAL)andlargepartialwrites(fromPM’s
indicatingthattheslowerPMhidesthelatencyoftheextra data blocks) – to the page cache (e.g., case 2, 4 & 5). If,
datacopytoDRAMaslongasthesetwowritesoverlapeach unfortunately,therearestilluncovered“holes”(e.g.,case3&
other. This way, P2CACHE trades DRAM’s bandwidth for 4),P2CACHEcontactstheunderlyingfilesystemforreading
simple synchronization between the two caches leading to theneededdatablockstothepagecache,takinglongertime.
asimplifiedreadpath.NotethatDRAMhasamuchhigher
3.4 SystemRecoveryandDigest
writebandwidththanPM(e.g.,6x[44]).Similartothenative
pagecache,P2CACHE’spagecacheonlyuses“idle”DRAM Rebuildingcache:P2CACHEupdatesthelogtailtocommit
andcangrow/shrink.AsalldataonDRAMareinsyncwith operation-relatedrecords (Algorithm 1),indicating thatall
PM,whenthesystemmemorypressureishigh,theDRAM recordsprecedingthelogtailareconsideredvalid. In case
usedbyP2CACHEcanbereclaimedforotherapplications. ofasystemcrashorsystemremount,P2CACHEdiscardsany
uncommittedrecordsintheoperationlog(WALs). During
3.3.2 FastReads systemrecovery/remount,tofacilitatefastreads,P2CACHE
WhileP2CACHE’sdatalogging(Section3.2.3)greatlysharp-
needstoscanthelogsandbuild(1)twoin-DRAMindexes,
ensthewritepath,itbringsnewchallengestothereadpath i.e.,index③andindex④(Section3.3.2)and(2)ahashta-
due to: (1) While an operation log is efficient for updates, ble (i.e.,dCache). The process ofscanning andbuilding is
but notanymore forsearching data (in the eventof a page
considerablyquickbecauselogsaretypicallysmall(nodata
cachemiss);(2)DecoupledCoWcouldleaveholesinapage
scanning is needed) and stored in fast PM. Table 2 shows
cache’sdatablock–i.e.,regionsthatareneitherwrittenby
thatgivenapracticalsetup–forinstance,with10thousand
applicationsnorfetchedfromPMorunderlyingfilesystems.
openeddirectories/filesand1millionlogentries(typically
In-DRAMindexes:Toaddressthesechallenges,P2CACHE multipleupdatestargetonedirectory/file)–P2CACHEusesa
usesin-DRAMindexes.P2CACHEleveragesLinuxkernel’s singlecoretorecoverindex③within33mswhilelessthan17
XArray–amemory-efficient,parallelizabletreeddatastruc- mstorebuilddCache.Moreover,therecoveryofin-DRAM
turethatperformslookupswithoutlocking–tocreatefourper- indexescanbemadeinparallelduetothedesignofper-core
inode,in-DRAMindexes(Figure5)totrack①datablocks WALs–thetimetorebuild③dropsto14mswith8cores.
inthepagecache;②partial-writeslotsinthepagecache;③ Digestingcache:P2CACHEappliescachedoperationsinPM
logentriesinthefWAL;and④datablocksinPM’sfiledata tounderlyingfilesystemsasynchronouslyviatheexistingI/O
logarea.Inconsequence,inthewritepath,beforecommitting interface,namelythedigestprocess[28].Thelargecapacity
808 2023 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 10 -->
#oflogentries/files 104 105 106 107 4 Evaluation
RebuilddCache(ms) 16.52 95.57 904.84 8009.02 WehaveimplementedP2CACHE asaLinuxkernelmodule
Rebuildindex③(ms) 0.89 4.44 32.92 320.50 with ∼2000 lines of kernel code. P2CACHE is available at
Table2:TimetorebuilddCacheandin-DRAMindexes. https://github.com/YesZhen/P2CACHE. As an indepen-
dentkernelmodule,P2CACHEcanbeeasily(un-)loadedwith-
120
90
outmodifyingotherkernelcomponents.P2CACHEhaspassed
Fill-up time
allthetestcases(∼7,000)ofLinuxofficialPOSIXfilesystem
60
testsuite[13],demonstratingP2CACHE’sPOSIXcompliance.
30 WehaveevaluatedtheeffectivenessofP2CACHE.Results
20 Digestion time frommicrobenchmarksdemonstratethat(1)P2CACHEaccel-
eratesmetadataoperationsby∼200xagainstkernelfilesys-
10 tems(e.g.,Ext4withfsync)and3.5xagainstPM-specialized
100B 1 KB 4 KB 16 KB 64 KB 256 KB 1 MB
filesystems(e.g.,NOVA).(2)P2CACHEyieldsmuchhigher
IO Size writeperformance,particularlyforsmall,partialwrites–e.g.,
Figure6:P2CACHEfilling-uptime:P2CACHEoperatesona
by6.8xthanNOVAand1,000xthanExt4(withfdatasync)
512-GBPM,whilethekernelfilesystem(Ext4)runsupon for1KBwrites.(3)P2CACHEcanleveragetheDRAM-based
one2-TBSSD.A(sequential)write-intensiveworkloadfrom
pagecachetoachievehigherreadperformance–by1.5xthan
Filebench[6]with8threadscontinuouslyissuesI/Orequests NOVA.TheperformancebenefitsbroughtbyP2CACHEfur-
ofvarious sizes atmaximum speed. The PM’s speeddeter-
thercontributetotheimprovedapplication-levelperformance
minesthecachefill-uptime(thesolidline),whiletheSSD’s
–e.g.,by72%toNOVAforRocksDB’sinsertoperations.
speeddeterminesthedigestiontime(thedashedline). The
Experimentalsetup:Theexperimentswereconductedonan
digestprocesscanmergeadjacentwriterequestsintheper-
ASUSRS700-E10-RS12Userverequipped,withtwo12-core
sistentcacheandcreatelargesequentialI/OswritingtoSSD.
IntelXeonGold5317processors(3.0GHzand18MCache)
ofPMprovidesmoreflexibilitytoP2CACHEbypreventingthe with2NUMAnodeseachwith256GBDRAM.Hyperthread-
ingwasdisabledwhileturboboostwasenabled.Weinstalled
contentionbetweenthedigestprocessandthenormalworking
process.P2CACHEdigestsoperationsduringsystemidleness four128GB(totaling512GB)IntelOptane200seriespersis-
tentmemoryforeachNUMAnodeandone2-TBSamsung
upontwoconditions:theusageofPMspaceishigh(e.g.,more
PM883SSD.SinceourfocusisnotontheNUMAeffect,all
than80%)orthenumberoflogentriesislarge(e.g.,more
than10million).Duringthedigestprocess,P2CACHErelies experimentswereconductedononeNUMAnode.
onthereturnoffsync(aftereachoperation)toensurethat
WeevaluatedP2CACHEontheLinuxkernel5.4,compar-
ingitwith(1)twokernelfilesystems,Ext4andXFS,both
metadata/datahasbeenpersistedandcommitted.Asystem
crash may also occur during digest; P2CACHE simply re- operatingontheSSDwiththedefaultmetadatajournaling
appliesuncommittedoperations.Similarto[28],P2CACHE modeandthedatajournalingmodeforExt4(i.e.,Ext4-DJ);
(2)twoPM-enhancedfilesystems,Ext4-DAX[5]andXFS-
appliesoptimizationstocoalescemultipleupdatestothesame
DAX [25], operating on PM; and (3) one PM-specialized
file/directoryduringthedigestprocess.
file system,NOVA [43] (in strict mode) also operating on
Filling cache: Given that (1) PM is generally faster than
PM.WetestedP2CACHEatopExt4astheunderlyingkernel
thestoragedevicesonwhichtheunderlyingkernelfilesys-
file system,though P2CACHE can run atop any kernel file
temsoperate(e.g.,HDD/SSD)and(2)thespeedofthedigest
system.WeevaluatedP2CACHEwithbothmicrobenchmarks
processismainlylimitedbythekernelfilesystem’sstorage
andreal-worldapplications.Wehavedevelopedourownmi-
devices,thepersistentcacheofP2CACHEcanreachitsfull
crobenchmarkstodelicatelygeneratedesiredI/Orequestsand
capacity. As a concrete example, Figure6 shows the time
patternstotestvariousdesignaspectsof P2CACHE.Wese-
requiredtofillupthepersistentcache.Whenthepersistent
lectedthreerepresentativereal-worldapplicationsfortesting:
cacheisfull,P2CACHE’scurrentstrategyistothrottlefore-
Filebench[6],RocksDB[1],andMinIO[14].
ground I/O threads till the digest process reclaims enough
spacefromPM(e.g.,20%).Wenotethataslongastheaver- 4.1 Microbenchmarks
ageI/Orateislowerthanthespeedofthekernelfilesystem’s Metadataoperations:WefirstshowhowP2CACHEbenefits
storagedevices–orthefill-uptime(thesolidlineinFigure6) metadata operations. We chose the six mostcomplex ones
exceedsthedigestiontime(thedashedline)–thedigestpro- inFigure1,i.e.,create,link,mkdir,rename,rmdir,and
cesscanwritebackdatatimely.Inpractice,theoccurrence unlink. For each type of metadata, our micro-benchmark
of P2CACHE reaching PM’sfullcapacityis expectedtobe keptissuingtheoperationssequentially–i.e.,thesubsequent
lessfrequentbecause(1)PMcouldbelarge(furtherCXLcan onewasissueduponthecompletionofthepreviousone.
aggregateevenlargerPM),and(2)I/Orequestsinaproduc- Figure7a shows that P2CACHE significantly accelerates
tionenvironmentarriveatmoderaterates[38],typicallylower thespeedofallsixmetadataoperationscomparedtoallother
thanthespeedofthekernelfilesystem’sstoragedevices. cases,exceptfortmpfs.Forexample,forthemostcomplex
USENIX Association 2023 USENIX Annual Technical Conference 809
)setuniM(
emiT
pu-lliF

<!-- PAGE 11 -->
TMPFS EXT4-DAX XFS NOVA TMPFS EXT4-DAX XFS NOVA
EXT4 EXT4-DJ XFS-DAX P2CACHE EXT4 EXT4-DJ XFS-DAX P2CACHE
1 1
0.5 0.5
0.2 0.2
0.1 0.1
0.05 0.05
0.01 0.01
0.005 0.005
0.001 0.001
CREATE LINK MKDIR RENAME RMDIR UNLINK CREATE LINK MKDIR RENAME RMDIR UNLINK
(a)Withoutfsync. (b)Withfsync.
Figure7:P2CACHEsignificantlyacceleratesmetadataoperationsasagainstothercasesexceptforTMPFS.
EXT4 EXT4-DJ XFS-DAX P2CACHE EXT4 EXT4-DJ XFS-DAX P2CACHE
EXT4-DAX XFS NOVA EXT4-DAX XFS NOVA
4 4
2 2
1 1
0.5 0.5
0.2
0.2
0.1 0.1
0.05
0.05
0.01
0.01 0.005
0.005
0.001
0.001
100B 1KB 2KB 4KB 16KB 64KB 100B 1KB 2KB 100B 1KB 2KB 4KB 16KB 64KB 100B 1KB 2KB
(1) Append (2) Overwrite (1) Append (2) Overwrite
(a)Withoutfdatasync. (b)Withfdatasync.
Figure8:P2CACHEacceleratesdataoperations,especiallyforsmall,partialwrites,asagainstothercases.
EXT4 XFS P2CACHE EXT4 EXT4-DJ XFS-DAX P2CACHE
EXT4-DAX XFS-DAX P2CACHE (1K holes on PM) EXT4-DAX XFS NOVA
EXT4-DJ NOVA P2CACHE (2K holes on PM)
7 2
1
3
1 0.1
0.5
0.3
0.01
0.2
0.1
0.05 0.001 Thread #
100B 1KB 2KB 4KB 16KB 64KB 1 2 4 6 8 10 12
Figure9:Comparisonsofperformanceforreads. Figure10:Scalabilitytestwith4KBappendoperations.
operationrename(i.e.,involvingmultipleinodes),P2CACHE systemthatworksuponDRAM.P2CACHEismostlywithin
achieves∼4xtheperformanceofNOVAandExt4(interms
80%theperformanceoftmpfs;P2CACHEevenoutperforms
ofoperations/second).ItisbecauseP2CACHEkeepsthecriti- tmpfsforcreate(1.3x)andmkdir(1.25x).Themainrea-
calpath(involvingPM)extremelyshortbysimplystoringa sonliesinthat,insteadofusingthedefaultheavyweight“in-
logentrythatrepresentstherenameoperationinthedWAL. ode_init_always” function, P2CACHE implements its opti-
Incontrast,NOVArequiresthecreationofmultiplelogsand mizedonebyinitializing(fewer)neededfields.Again,asa
updatestomultiplelogentries,whileExt4involvesmoreoper-
cachingmechanism,P2CACHEcanbelighterthanfull-fledged
ations(i.e.,firstunlinkandthenlink).Asanotherexample, filesystems,evenincludingtmpfs.
P2CACHE enhances the performance of mkdir by a factor Figure7bshowsastrongconsistencyscenariobyissuing
of12xand6xcomparedtoExt4andExt4-DAX. Figure7a fsync after each metadata operation. Note that P2CACHE
alsoshowsthattheperformancegapbetweenP2CACHEand and NOVA provide strong consistency in nature; they re-
tmpfsisnarrow–tmpfsisanextremelysimplekernelfile turnfsyncwithoutanyaction.Withstrongconsistency,ex-
810 2023 USENIX Annual Technical Conference USENIX Association
dnoces
rep
snoitarepO
dnoces
rep
snoitarepO
dnoces
rep
snoitarepO
)ceS/spoM(
)ceS/spoM(
)ceS/spoM(
dnoces
rep
snoitarepO
dnoces
rep
snoitarepO
)ceS/spoM(
)ceS/spoM(
dnoces
rep
snoitarepO
)ceS/spoM(

<!-- PAGE 12 -->
EXT4 EXT4-DAX EXT4-DJ XFS XFS-DAX NOVA P2CACHE
1 2 0.005
1
0.003
0.4 0.4
0.2 0.002
0.2 0.1
0.001
0.1
0.01
0.05
0.0004
0.03
0.001
Fileserver Webproxy Varmail Insert(100B) Insert(1KB) Read(100B) Read(1KB) Put Get Mixed
(a) Filebench (b) RocksDB (c) MinIO
Figure11:Performancecomparisonsofusingreal-worldapplications(a)Filebench,(b)RocksDB,and(c)MinIO.
ceptfor P2CACHE,NOVA,andtmpfs,the performance of Metadata/dataops Initialstate Steadystate Steady/initial
allotherapproachesdropssignificantly,whereP2CACHEout- CREATE 259,697 300,778 +15.8%
performsthembyupto200x.Noticeably,theperformance LINK 290,852 276,509 -4.9%
MKDIR 274,165 308,090 +12.4%
ofP2CACHEandNOVAdropswithfsync(Figure7b)com-
RENAME 273,929 250,650 -8.5%
paredtothecasewithoutfsync(Figure7a).Itisbecausethe
RMDIR 422,855 376,619 -10.9%
fsyncsystemcall(thoughano-op)incurshighersoftware UNLINK 544,964 513,720 -5.7%
overhead. As allthe approaches relyon VFS’s dCache for Append(100B) 1,417,632 1,428,365 +0.8%
Append(64KB) 114,357 128,625 +12.5%
caching metadata, they achieve the same performance for
Overwrite(100B) 2,266,327 2,297,884 +1.4%
read-relatedmetadataoperations(notlisted).
Overwrite(64KB) 118,416 132,006 +11.5%
Dataoperations:Next,wedemonstratehowP2CACHEben- Table 3: Performance comparisons between the initial and
efits data operations. Figure8a shows that in most cases steadystates:metadata(Mops);data(IOPS).
P2CACHE significantly outperforms other PM-based ap-
(2)highoverheadoffilesystemjournaling(Section2.2).
proaches in write performance – under both append (i.e.,
ForP2CACHE’sreadperformance,wetestedCase1and5,
sequentially writing to the end of a file) and overwrite
aslistedinFigure5.ForCase1,wherealldatawascachedin
(i.e.,sequentiallyoverwritingexistingcontent)–duetoits
thepagecache,wemeasuredtheperformanceofsequential
lightweightdesignforthewritepath.Particularly,P2CACHE
readswithvariousI/Osizesrangingfrom100Bto64KB.For
achieves high performance for partial writes (e.g.,for 100
Case5,wherepartialdatawasstoredinDRAMandpartial
bytes, 1 KB, and 2 KB) due to its fined-grained, highly-
datawasinPM,werandomlycreatednumerous1KBor2KB
efficientdataloggingmechanism(Section3.2.3).Forexam-
“holes”inthedatablocksofthepagecache(averagingone
ple,theperformanceofappend(for1KB)underP2CACHE
holeper4KB)andmeasuredtheperformanceofsequential
is 7.8x, 3.7x, and 3.9x as high as NOVA, Ext4-DAX, and
readswiththeI/Osizeof4KB.
XFS-DAX. Note that, only P2CACHE and NOVA provide
Figure9 shows that, for case 1, P2CACHE achieves the
strongconsistency,whileExt4-DAXandXFS-DAXonlypro-
same(orslightlybetter)performanceas(than)thosewhich
videmetadataconsistency.Evenwithstrongconsistency,in
canleveragetheDRAM-basedpagecache,e.g.,Ext4,Ext4-
manycases(exceptforthe100Bcaseforappendand1KB
DJ,andXFS.However,thedifferenceisthatP2CACHEalso
&2KBcasesforoverwrite),P2CACHEachieveshigherper-
providesstrongconsistency,whileothersdonot.Incontrast,
formance than kernel file systems (Ext4 and XFS),where
P2CACHEoutperformsotherPM-relatedapproachesthatby-
theappendandoverwriteoperationsaredirectlyappliedto
passthepagecache,e.g.,by1.5xcomparedtoNOVA(for4
DRAM-basedpagecache.ItindicatesthatP2CACHEgreatly
KBreads).Forcase5,P2CACHEquicklyassembledeach4
reducessoftwareoverhead.Thereasonthatthe100Bappend
KBreadfrombothDRAMandPM(Section3.3.2).However,
casedoesnotperformaswellasotherpartial-writecases(e.g.,
thereadperformancewaslimitedbytheslowerdevice–e.g.,
1KBand2KB)liesinthattheI/Osizeof100bytesisnot
PM.Forexample,P2CACHEachievesthesamereadperfor-
alignedwithPM’sphysicalmediaaccessgranularity,i.e.,256
manceasNOVA,Ext-DAX,andXFS-DAX–thePM’sspeed
bytes,causingwriteamplificationandinefficiency[44].
limitedthereadperformance.
Similarly,Figure8bshowsastrongconsistencyscenario Steady-state performance: We studied the steady-state
byissuingfdatasyncaftereachappendoroverwriteop- performance by first simulating a steady-state scenario of
eration.TheperformancegapbetweenP2CACHEandothers P2CACHEthroughrunningamixofmetadata/dataoperations
(exceptNOVA)widenssignificantly–e.g.,P2CACHEoutper- untilthepersistentcachegraduallyreachesits60%capacity
formsExt4/XFSbymorethan1,000xandExt4-DAX/XFS- with around 1 million files. We then measured the perfor-
DAX by more than 10x for small writes. The poor perfor- mance by running the above six metadata operations and
manceofthekernelfilesystemsisdueto(1)slowSSDand append/overwrite data operations with strong consistency
USENIX Association 2023 USENIX Annual Technical Conference 811
dnoces
rep
snoitarepO
)ceS/spoM(

<!-- PAGE 13 -->
(fsync or fdatasync after each operation) and compared benchmarktool–toevaluateP2CACHEforRocksDB(akey-
thesteady-stateperformancewiththatofthe“initialstate”, valuestore).RocksDB’sarchitectureishighlyconcurrentfor
wherethepersistentcacheisempty.Table3demonstratesthat readsbutnotforwrites[8].Therefore,forwrites,wefocused
theperformancevariationmostlyfallswithin15%. onasingle-threadedsynchronouscasebyrandomlyinserting
Concurrencyandscalability:Wemeasuredthescalability 10millionrecordstoRocksDB;forreads,wefocusedona
ofP2CACHEbyrunninganincreasingnumberofconcurrent multi-threadedrandomcasewith8threadstorandomlyread
threadsaccessingdifferentfilesonseparatecores(upto12as 10million key-value recordsfrom RocksDB. Weprepared
oneNUMAnodehas12cores).TheresultsinFigure10show a datasetwith10 million records. We fixedthe keysize to
thatbothP2CACHEandNOVAscalewellasthenumberof 20bytesandevaluatedtwovaluesizes–100Band1KB–a
threadsincreasesuntiltheyreachthepeakPMperformance commoncaseinRocksDB.
(for4KBappends). P2CACHEachievespeakperformance Figure11(b)showsthatP2CACHEoutperformsallother
muchfasterthanNOVAdueto,again,itslightweightdesign. approachesforsmallwrites(i.e.,insert)–e.g.,by∼72%to
Consistencychecks: We developeda consistency checker NOVA,∼33xtoExt4-DAX,and∼200xtoExt4.Notethat,the
to empirically generate test cases to examine whether the extremelypoorperformanceofExt4(thoughusingthenative
strongconsistencypropertyprovidedbyP2CACHEholds.The pagecache)isdueto(1)synchronousinsertoperations,which
checkeradded“crashpoints”alongP2CACHE’spersistence persistdataonslowSSD;and(2)read-modify-writecaused
path(Algorithm 1) withthree cases (1) inserting the crash byunalignedwrites(e.g.,100Bor1KBarenotalignedwith4
pointbeforethefirstsfence;(2)betweenthetwosfences; KBblocksize).Aswepurposelyconductedthetestsofreads
and(3)afterthesecondsfence. ForCase1,theoperation afterinserttohaveallrecordsstoredinthepagecache,all
shouldnotbe atomicallypersistedas the log tailis notup- theapproaches(e.g.,P2CACHE,Ext4,Ext4-DJ,andXFS)that
dated; for Case 3,the operation should be persisted as the canleveragethepagecacheachievethesameperformance–
log tail is updated; for Case 2, the operation may or may higherthanPM-basedapproachesthatbypassDRAM.
notbepersisted.Thecheckerexaminesthatiftheoperation MinIO:Last,weevaluated P2CACHE usinganobjectstor-
is persisted,the finalstate shouldmatchthe expectedstate age,MinIO[14].Comparedtotheaboveapplications(e.g.,
(aprioriknowledge),whileiftheoperationisnotpersisted, RocksDBandFilebench),MinIO’ssoftwareI/Opathismuch
nothingshouldberecorded(i.e.,noneornothing).Forallthe longer with extra data management (e.g., data checksum
microbenchmarktests,wealsousedthecheckertoperform and placement). We used MinIO’s official benchmark tool
consistencycheckswithoutobservinganyviolations.Wenote warp[16]withthreeworkloads:put,get,andmixed(45%
thatsuchconsistency checks are incomplete andunable to get,30%stat,15%put,and10%deletionoperations).Weused
exploreallpossibletestcases.Weleavetheinvestigationofa log2todistributeobjectsizes–i.e.,objectsaredistributedin
morecomprehensivemethodinfuturework. equalnumbersforeachdoublingofthesize.
4.2 Real-worldApplications
Figure11(c)showsthatP2CACHEandNOVAachievethe
Filebench:Toevaluatetheperformanceof P2CACHE with sameperformanceunderallcasesandoutperformotherap-
proachesbyarangebetween5%(overExt4-DAX/XFS-DAX
real-world applications, we first selected three Filebench
forget)and10x(overExt4/Ext4-DJforget).Weobserved
workloads[6]:(1)awrite-intensiveworkload,fileserver(1:2
thatsoftwareoverheadfromMinIObecamedominant;neither
read/write ratio); (2) a read-intensive workload,webproxy
(5:1read/writeratio);and(3)aread/writebalancedworkload,
P2CACHEnorNOVAcanexploitthefullcapacityofPM.
varmail(1:1read/writeratio).Forallcases,theaverageread 5 Conclusions
sizewas1MB,andtheaveragewritesizewas16KB.We We have presented P2CACHE,an in-kernelcaching mecha-
added anothertype of write with the I/O size of 1 MB for nism,whichharnessesperformancebenefitsanduniquechar-
fileserver.Wefixedthethreadnumberto8forallcases. acteristicsoffast,byte-addressablePMforlegacykernelfile
Figure11 (a) shows that P2CACHE consistently outper- systems.P2CACHEworksuponaread/write-distinguishable
formsotherPM-basedapproaches(e.g.,NOVA,Ext4-DAX, memory hierarchy that leverages PM to persist writes and
andXFS-DAX),especiallyforread-intensivetestcases,e.g., DRAMtohandlereads,thusequippingkernelfilesystems
webproxyandvarmail,duetoP2CACHE’sread/writedistin- with the key properties similar to PM-specialized file sys-
guishablememoryhierarchywhichleveragesbothPMand tems, including instant data durability, strong consistency,
DRAM.Forexample,P2CACHEoutperformsNOVAby60% highconcurrency,andhighperformance.Ourevaluationwith
forwebproxyand20%forvarmail.P2CACHEachieveslower bothmicrobenchmarksandapplicationsshowsthatP2CACHE
performancethanExt4forfileserverwithintensivewriteop- significantlyincreasestheperformanceoflegacykernelfile
erations,asExt4leveragesfasterDRAM-basedpagecache systems,andevenhigherthanPM-specializedfilesystems.
whileP2CACHEpersistsdatainslowerPMforwrites.How- 6 Acknowledgments
ever, Ext4 does not provide strong consistency. P2CACHE We thank our shepherd Mike Mesnier and the anonymous
outperformsExt4-DJ(withdatajournalingenabled)by10x. reviewersfortheirhelpfulfeedback.Thisworkwassupported
RocksDB:Wethenuseddb_bench[1]–RocksDB’sofficial byNSFunderAwardsCCF-1845706andCNS-2237966.
812 2023 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 14 -->

## References
[24] HELLWIG,C.Xfsforlinux.InProceedingsofLinux2003Conference
andTutorials,Edinburgh,Scotland(2003).
[1] Benchmarking rocksdb. https://github.com/EighteenZi/
rocksdb_wiki/blob/master/Benchmarking-tools.md. [25] INTERNATIONAL.,S.G. Xfs:Ahigh-performancejournalingfilesys-
tem.Inhttp://oss.sgi.com/projects/xfs.
[2] Buildultrahigh-performancestorageapplicationswiththestorage
performancedevelopmentkit.https://spdk.io/. [26] JUNG,M.Hellobytes,byeblocks:Pciestoragemeetscomputeexpress
linkformemoryexpansion(cxl-ssd).HotStorage’22,Associationfor
[3] Cephfsdynamicmetadatamanagement. https://docs.ceph.com/
ComputingMachinery,p.45–51.
en/latest/cephfs/dynamic-metadata-management/.
[27] KADEKODI,R.,LEE,S.K.,KASHYAP,S.,KIM,T.,KOLLI,A.,AND
[4] Compute express link™: The breakthrough cpu-to-device inter-
connect. https://www.computeexpresslink.org/download-the-
CHIDAMBARAM,V. Splitfs:Reducingsoftwareoverheadinfilesys-
temsforpersistentmemory.InProceedingsofthe27thACMSympo-
specification.
siumonOperatingSystemsPrinciples(NewYork,NY,USA,2019),
[5] Direct access for files. "https://www.kernel.org/doc/html/ SOSP’19,AssociationforComputingMachinery,p.494–508.
latest/filesystems/dax.html".
[28] KWON,Y.,FINGLER,H.,HUNT,T.,PETER,S.,WITCHEL,E.,AND
[6] Filebench.https://github.com/filebench/filebench. ANDERSON,T. Strata:Acrossmediafilesystem. InProceedings
[7] How windows ntfs finally made it into linux. ofthe26thSymposiumonOperatingSystemsPrinciples(NewYork,
https://www.theregister.com/2021/10/13/ NY,USA,2017),SOSP’17,AssociationforComputingMachinery,
how_ntfs_finally_made_it/. p.460–477.
[8] Improving rocksdb’s write scalability counting things at smyte. [29] LEE,C.,SIM,D.,HWANG,J.,ANDCHO,S.F2FS:Anewfilesystem
https://www.heavybit.com/library/article/improving- forflashstorage.In13thUSENIXConferenceonFileandStorageTech-
rocksdbs-write-scalability-counting-things-at-smyte. nologies(FAST15)(SantaClara,CA,Feb.2015),USENIXAssociation,
[9] Intel optane dc ssd series. https://www.intel.com/content/ pp.273–286.
www/us/en/products/details/memory-storage/data-center- [30] LEE,E.,BAHN,H.,ANDNOH,S.H. Unioningofthebuffercache
ssds/optane-dc-ssd-series.html. andjournalinglayerswithnon-volatilememory. InProceedingsof
[10] Intel optane dimm. https://www.intel.com/content/www/us/ the11thUSENIXConferenceonFileandStorageTechnologies(USA,
en/architecture-and-technology/optane-dc-persistent- 2013),FAST’13,USENIXAssociation,p.73–80.
memory.html.
[31] LI,S. block:Aniopsbasedioscheduler.LWN.net.
[11] Intel optane is winding down. what’s that mean for you your
[32] LIU, J., REBELLO, A., DAI, Y., YE, C., KANNAN, S., ARPACI-
customers? https://www.techproviderzone.com/cloud-and-
DUSSEAU,A. C.,AND ARPACI-DUSSEAU,R. H. Scaleandper-
data-centers/intel-optane-is-winding-down-what-s-
formanceinafilesystemsemi-microkernel.InProceedingsoftheACM
that-mean-for-you-your-customers.
SIGOPS28thSymposiumonOperatingSystemsPrinciples(NewYork,
[12] Intel® optane™ ssd p5800x series. https://www.intel.com/ NY,USA,2021),SOSP’21,AssociationforComputingMachinery,
content/www/us/en/products/docs/memory-storage/solid- p.819–835.
state-drives/data-center-ssds/optane-ssd-p5800x-
p5801x-brief.html.
[33] LU,H.,SALTAFORMAGGIO,B.,XU,C.,BELLUR,U.,ANDXU,D.
Bass: Improvingi/operformanceforcloudblockstorageviabyte-
[13] Linux posix file system test suite. https://lwn.net/Articles/ addressablestoragestack.InProceedingsoftheSeventhACMSympo-
276617/. siumonCloudComputing(2016),pp.169–181.
[14] Multi-cloudobjectstorage.https://min.io/.
[34] MA,A.,DRAGGA,C.,ARPACI-DUSSEAU,A.C.,ARPACI-DUSSEAU,
[15] TheLinuxJournallingAPI. https://www.kernel.org/doc/html/ R.H.,ANDMCKUSICK,M.K. Ffsck:Thefastfile-systemchecker.
latest/filesystems/journalling.html. ACMTrans.Storage10,1(jan2014).
[16] Warp.https://github.com/minio/warp. [35] MATHUR,A., CAO,M., BHATTACHARYA,S., DILGER,A., AND
[17] BJØRLING,M.,AXBOE,J.,NELLANS,D.,ANDBONNET,P. Linux VIVIER,L. Thenewext4filesystem:currentstatusandfutureplans.
blockio:Introducingmulti-queuessdaccessonmulti-coresystems.In [36] PARK,D.,ANDSHIN,D. iJournaling:Fine-Grainedjournalingfor
Proceedingsofthe6thInternationalSystemsandStorageConference improvingthelatencyoffsyncsystemcall.In2017USENIXAnnual
(NewYork,NY,USA,2013),SYSTOR’13,AssociationforComputing TechnicalConference(USENIXATC17)(SantaClara,CA,July2017),
Machinery. USENIXAssociation,pp.787–798.
[18] CHEN,Y.,SHU,J.,OU,J.,ANDLU,Y. Hinfs:Apersistentmemory
[37] RODEH,O.,BACIK,J.,AND MASON,C. Btrfs: Thelinuxb-tree
filesystemwithbothbufferinganddirect-access.ACMTrans.Storage
filesystem.ACMTransactionsonStorage(TOS)9,3(2013),1–32.
14,1(apr2018).
[38] SONG,H.,KIM,S.,KIM,J.H.,PARK,E.J.,ANDNOH,S.H.Firstre-
[19] CONDIT,J.,NIGHTINGALE,E.B.,FROST,C.,IPEK,E.,LEE,B.,
sponder:Persistentmemorysimultaneouslyashighperformancebuffer
BURGER,D.,ANDCOETZEE,D. Betteri/othroughbyte-addressable,
cacheandstorage. In2021USENIXAnnualTechnicalConference
persistentmemory.InProceedingsoftheACMSIGOPS22ndSympo-
(USENIXATC21)(2021),pp.839–853.
siumonOperatingSystemsPrinciples(NewYork,NY,USA,2009),
SOSP’09,AssociationforComputingMachinery,p.133–146. [39] VALENTE,P.,ANDANDREOLINI,M. Improvingapplicationrespon-
sivenesswiththebfqdiski/oscheduler. InProceedingsofthe5th
[20] CORBET,J. Themultiqueueblocklayer.LWN.net.
AnnualInternationalSystemsandStorageConference(NewYork,NY,
[21] CORBET,J. Twonewblocki/oschedulersfor4.12.LWN.net. USA,2012),SYSTOR’12,AssociationforComputingMachinery.
[22] CORBET,J. Thefutureofdax.LWN.net.
[40] VOLOS,H.,NALLI,S.,PANNEERSELVAM,S.,VARADARAJAN,V.,
[23] DULLOOR,S.R.,KUMAR,S.,KESHAVAMURTHY,A.,LANTZ,P., SAXENA,P.,ANDSWIFT,M.M.Aerie:Flexiblefile-systeminterfaces
REDDY,D.,SANKARAN,R.,ANDJACKSON,J. Systemsoftwarefor tostorage-classmemory.InProceedingsoftheNinthEuropeanCon-
persistentmemory.EuroSys’14,AssociationforComputingMachin- ferenceonComputerSystems(NewYork,NY,USA,2014),EuroSys
ery. ’14,AssociationforComputingMachinery.
USENIX Association 2023 USENIX Annual Technical Conference 813

<!-- PAGE 15 -->
A.3 Evaluation
[41] WU,K.,GUO,Z.,HU,G.,TU,K.,ALAGAPPAN,R.,SEN,R.,PARK,
K.,ARPACI-DUSSEAU,A.C.,ANDARPACI-DUSSEAU,R.H. The
storagehierarchyisnotahierarchy:Optimizingcachingonmodern A.3.1 MajorClaims
storagedeviceswithorthus.In19thUSENIXConferenceonFileand
StorageTechnologies(FAST21)(2021),pp.307–323. Wesummarizethemajorclaims(Cx)inthepaperasfollows.
[42] WU,X.,QIU,S.,ANDNARASIMHAREDDY,A.L. Scmfs:Afile
system forstorage class memory andits extensions. ACM Trans. • (C1): P2CACHE acceleratesmetadataoperations,e.g.,by
Storage9,3(aug2013). ∼200xagainstkernelfilesystems(e.g.,Ext4)and∼3.5x
[43] XU,J.,ANDSWANSON,S. NOVA:Alog-structuredfilesystemfor againstPM-specializedfilesystems(e.g.,NOVA).
hybridVolatile/Non-volatilemainmemories.In14thUSENIXConfer-
enceonFileandStorageTechnologies(FAST16)(SantaClara,CA, • (C2):P2CACHEachievesmuchhigherwriteperformance
Feb.2016),USENIXAssociation,pp.323–338. especiallyforsmall,partialwrites,e.g.,by6.8xthanNOVA
[44] YANG, J., KIM, J., HOSEINZADEH, M., IZRAELEVITZ, J., AND and1,000xthanExt4(withfdatasync)for1KBwrites.
SWANSON,S. Anempiricalguidetothebehavioranduseofscalable
persistentmemory. In18thUSENIXConferenceonFileandStor- • (C3):P2CACHEcanleverageDRAM-basedpagecacheto
ageTechnologies(FAST20)(SantaClara,CA,Feb.2020),USENIX achievehighreadperformance,e.g.,by1.5xthanNOVA.
Association,pp.169–182.
[45] ZHONG,Y.,LI,H.,WU,Y.J.,ZARKADAS,I.,TAO,J.,MESTER- • (C4):TheperformancebenefitsbroughtbyP2CACHEfur-
HAZY,E.,MAKRIS,M.,YANG,J.,TAI,A.,STUTSMAN,R.,AND thercontributetoimprovedapplication-levelperformance–
CIDON,A. XRP:In-KernelstoragefunctionswitheBPF. In16th e.g.,by72%toNOVAforRocksDB’sinsert.
USENIXSymposiumonOperatingSystemsDesignandImplementation
(OSDI22)(Carlsbad,CA,July2022),USENIXAssociation,pp.375–
393. A.3.2 Experiments
Toreproducetheresultspresentedinthispaper,pleasereferto
A ArtifactAppendix
the“README.md”fileandfollowtheinstructionsprovided
inthe“Reproduceresultsfromthepaper”section.
Abstract
Experiment(E1):MetadataOperations(withoutfsync)
TheartifactcontainsthesourcecodeofP2CACHErequiredto
Expected outcome. E1 produces the results as shown
reproducetheresultsandfigurespresentedinthepaper.The inFigure7a,whichillustratesthatP2CACHEsignificantlyac-
codeisdesignedtoworkuponIntelOptanePMem200series. celeratesthespeedofallsixmetadataoperations(i.e.,create,
Tofacilitatethereproductionoftheresults,weprovideacol- link,mkdir,rename,rmdir,andunlink)whencompared
lectionofscriptsforcompilingandinstallingP2CACHE,exe- toallotherapproaches(i.e.,Ext4,Ext4-DJ,XFS,Ext4-DAX,
cutingtheexperiments,collectinglogs,andcreatinggraphs. XFS-DAX,andNOVA),exceptfortmpfs.
Moredetailsareavailableinthe“README.md”file.
Experiment(E2):MetadataOperations(withfsync)
Expected outcome. E2 creates the results of Figure7b. It
A.1 Description&Requirements demonstratesastrongconsistencycasebyissuingfsyncafter
each metadata operation. Except for P2CACHE, NOVA, and
A.1.1 Howtoaccess
tmpfs,the performance ofallotherapproaches (i.e.,Ext4,
• Link:https://github.com/YesZhen/P2CACHE.git Ext4-DJ,XFS,Ext4-DAX,XFS-DAX)dropssignificantly.
• Artifactlicense:GNUGPLV3.0 Experiment(E3):WriteOperations(nofdatasync)
• Artifactversion:v0.0 Expected outcome. E3 generates the results as depicted
inFigure8a.Itshowsthatinmostcases(acrossvariousI/O
sizes), P2CACHE outperforms other PM-based approaches
A.1.2 Dependencies
(i.e.,NOVA,Ext4-DAX,andXFS-DAX)fortwowriteoperations:
For information on the hardware/software requirements appendandoverwrite.
neededtorunP2CACHE,pleasereferto“README.md”.
Experiment(E4):WriteOperations(withfdatasync)
Expected outcome. E4 produces the results as depicted
A.1.3 Benchmarks inFigure8b. Itdemonstratesastrongconsistencyscenario
byissuingfdatasyncaftereachappendoroverwriteop-
The experiments are carried out using several third-party
eration.P2CACHEoutperformsallotherapproachesinterms
benchmarking tools and applications, including FxMark,
ofhigherappendandoverwriteperformance.
Filebench,db_bench/RocksDB,andwarp/MinIO.
Experiment(E5):ReadOperations
Expected outcome. E5 creates the results as demonstrated
A.2 TestbedSetup
in Figure9. It shows that P2CACHE achieves the same (or
Forinstructionsonhowtosetupandconfigurethetestma- slightlybetter)performanceas(than)thosewhichcanlever-
chine,pleaserefertothe“README.md”file. agetheDRAM-basedpagecache(i.e.,Ext4,Ext4-DJ,and
814 2023 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 16 -->
XFS).Further,P2CACHEoutperformsallotherPM-basedap-
proaches(i.e.,NOVA,Ext4-DAX,XFS-DAX)intermsofhigher
readperformance.
Experiment(E6):Scalability
Expected outcome. E6 generates the results in Figure10,
showingthatbothP2CACHEandNOVAscalewellasthenum-
berofthreadsincreasesuntilreachingthepeakperformance,
whereasP2CACHEachievesthepeakfasterthanNOVA.
Experiment(E7):Application:Filebench
Expected outcome. E7 produces the results as shown
inFigure11(a).ItrunsthreeworkloadswithFilebench,which
arefileserver,webproxy,andvarmail.Theresultsshow
thatP2CACHEconsistentlyoutperformsotherPM-basedap-
proaches (i.e., NOVA, Ext4-DAX, and XFS-DAX) in terms of
higherapplication-levelperformance(operations/second).
Experiment(E8):Application:RocksDB
Expectedoutcome.E8createstheresultsinFigure11(b).It
shows that forthe insert operations (with sizes of 100 B
and1KB),P2CACHEoutperformsallotherapproaches.All
theapproaches(i.e.,P2CACHE,Ext4,Ext4-DJ,andXFS)that
canleveragepagecacheachievesimilarreadperformance–
slightlyhigherthanotherPM-basedapproachesthatbypass
DRAM(i.e.,NOVA,Ext4-DAX,andXFS-DAX).
Experiment(E9):Application:MinIO
Expectedoutcome. E9producestheresultsinFigure11(c).
The results show that P2CACHE and NOVA achieve the
same performance under all test cases and outperform
otherapproaches(e.g.,Ext4,Ext4-DJ,Ext4-DAX,XFS,and
XFS-DAX).
USENIX Association 2023 USENIX Annual Technical Conference 815