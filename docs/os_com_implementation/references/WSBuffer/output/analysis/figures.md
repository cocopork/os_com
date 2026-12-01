# Figures & Tables

### Figure 1 (Page 2) ![fig-01](figures/fig-01.png)

**Caption:** MaximumperformanceofdirectI/OviaaRAID0
and save memory used for writes,while ensuring the data
arraywith8 PCIe4.0 SSDs [51] (about55GB/s totalband-
consistencybetweenscrapbuffer,pagecache,andSSDs.Fi-
width)andbufferedI/Ovia8DDR4DRAM(about200GB/s
nally,WSBufferdevisesanopportunistictwo-stagedirty-data
totalbandwidth)underdifferentthreadcounts.
flushingmechanism(OTflush)(§3.4)andaconcurrentpage
managementmechanism(§3.5)toachievefluentdirty-data flushing dirty pages to the underlying disks. Buffered I/O
flushingandminimizetheblockageunderintensivewrites, supports file access requests with diverse offsets and sizes
while further exploiting SSD bandwidth. In addition,WS- withoutconsideringtheI/Osizeandalignmentconstraintsof
Bufferenablespagecachetofocusonitsstrengthsinserving theunderlyingstoragedevices.
reads,thusretainingbufferedI/O’shighefficiencyforreads. WithcontinuousadvancementofSSDs,thebandwidthgap
Furthermore,thememorysavedbyWSBuffercanbeusedby between memory and fast SSD has gradually narrowed to
pagecachetofurtheracceleratereads. withinoneorderofmagnitude,incontrasttothetwotothree
WeimplementtheWSBufferarchitecturebasedonXFS ordersofmagnitudesofdifferencebetweenmemoryandolder
under Linux kernel 6.8, and evaluate it under a variety of generationsofSATASSDsandHDDs.Deployingmultiple
workloads.Theexperimentalresultsshowthat,comparedto SSDscanfurtherincreasetheaggregatedbandwidth.Toeffec-
representativefilesystems(EXT4[8],F2FS[34],BTRFS[50] tivelyexploitthehighbandwidthofSSDs,somecustomized
andXFS[58])andthestate-of-the-artbufferedI/Ooptimiza- systems[12,15,21,46]adoptdirectI/O,whichbypassespage
tion (ScaleCache [45]), WSBuffer gains up to 3.91× and cache and transfers data between user buffers and storage
82.80×improvementsinthroughputandlatencyrespectively. devicesdirectly.Forexample,theDeepSeek’sfire-flyerfile
Themajorcontributionsofthisworkare: system(3FS)instance[15]includes180storagenodes,each
• Weexperimentallyanalyzetherootcausesofpoorwrite equippedwith16NVMeSSDs,achieving6.6TB/saggregate
performanceofbufferedI/Oonhigh-bandwidthSSDs. throughputviadirectI/O.
• WeproposetheWSBufferarchitectureandpresentseveral However,using direct I/O imposes strict alignment con-
novelenablingtechniquestoenhancebufferedI/O. straints on the request’s offset, size, and user-buffer ad-
• WeimplementaWSBufferprototypeinLinuxkerneland dress. Furthermore, the access latency of the memory is
evaluateitagainstrepresentativefilesystemsandthestate- still far lower than that of SSDs. Many page cache op-
of-the-artbufferedI/Ooptimizationunderavarietyofwork- timizations through long-term development and iteration
loadsandreal-worldapplications. [24,25,39,53,62] have been integrated into buffered I/O
to accelerate user accesses. In particularly, the folio mod-
2 BackgroundandMotivation ule [14,63] of Linux kernel improves page management
efficiency,e.g.,supporting batch page allocation,which is
2.1 High-BandwidthSSDs
particularlyfriendly to reads. Therefore,bufferedI/O with
Inrecentyears,thebandwidthofNVMeSSDscontinuesto attractiveuser-friendlinessandperformanceisstilldominant
expandexponentially,due to increasinglyscalable I/O par- inapplicationsintheeraofhigh-bandwidthSSDs.
allelismamongmultiplechannels,chipsanddieswithinan
SSD.Specifically,fromthePCIe3.0eratothecurrentPCIe5.0 2.3 WritePerformanceofBufferedI/O
era, the write bandwidth of SSDs has increased from less Comparedtothewell-optimizedreadprocess,thewritepro-
than3GB/stoover10GB/s,andtheirreadbandwidthfollows cess of buffered I/O is significantly more complex. In this
thetrendclosely[52,61].Itisreasonabletoanticipatethat section,wecomprehensivelyandexperimentallyanalyzethe
thebandwidthofPCIe6.0SSDswillfurtherdouble.Howto writeperformanceofbufferedI/Oonhigh-bandwidthSSDs.
improvethesoftwarestacktoadapttoincreasinglyhigher-
bandwidthSSDshasbecomeacrucialresearchtopic,espe- 2.3.1 LimitedMaximumWriteBandwidth
ciallyforgeneraloperatingsystemkernels. WefirstassessthemaximumwritethroughputofbufferedI/O
anddirectI/Oinidealcase.WeuseFIO[4]toperformsequen-
2.2 BufferedI/OandDirectI/O
tial 2MB-sized writes via buffered I/O and direct I/O with
As the default mode of I/O operations offered by most op- unlimitedmemory.Wealsodisablebackgroundpageflushing
erating systems,buffered I/O leverages the in-kernel page forbufferedI/Otoavoiditspotentialinterferencewithfore-
cachetoeffectivelyabsorbuserreads/writeswhileinternally groundwrites.AsshowninFigure1,thebandwidthofdirect
mergingdata,handlingI/Oalignment,prefetchingpages,and I/O outperforms that of buffered I/O via page cache in all
)s/BG(
tuphguorhT

<!-- PAGE 3 -->
EXT4 F2FS BTRFS XFS Full-Page Buffered I/O Writes Partial-Page Buffered I/O Writes
20 3500 3000
15 2500
2000
10 1500
1000
5 500
0
10 20 30 40 50 60 70 80 90 100
0 4KB 16KB 64KB 256KB 1MB 4MB 4KB 16KB 64KB 256KB 1MB 4MB 4KB 16KB 64KB 256KB 1MB 4MB 4KB 16KB 64KB 256KB 1MB 4MB
EXT4 F2FS XFS BTRFS
Memory Supply (%) Figure3:Full-pagewritesvs.partial-pagewrites.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 2 -->
overthewritebufferhandlingfrompagecacheandachieve Sequential 2MB Buffered I/O Writes Sequential 2MB Direct I/O Writes
50
efficientpartial-pagewrites(§3.2).Second,WSBufferpro-
40
posesabuffer-minimizeddataaccessmechanism(§3.3)to 30
partiallybufferuserwritesviathescrapbufferanddirectly 20
10
sendSSD-friendlylargeandalignedpartsofwritestoSSDs
0 1 2 4 8 16 1 2 4 8 16 1 2 4 8 16 1 2 4 8 16
toproactivelyandeffectivelyleveragetheirhighbandwidth EXT4 F2FS XFS BTRFS
Figure1:MaximumperformanceofdirectI/OviaaRAID0
and save memory used for writes,while ensuring the data
arraywith8 PCIe4.0 SSDs [51] (about55GB/s totalband-
consistencybetweenscrapbuffer,pagecache,andSSDs.Fi-
width)andbufferedI/Ovia8DDR4DRAM(about200GB/s
nally,WSBufferdevisesanopportunistictwo-stagedirty-data
totalbandwidth)underdifferentthreadcounts.
flushingmechanism(OTflush)(§3.4)andaconcurrentpage
managementmechanism(§3.5)toachievefluentdirty-data flushing dirty pages to the underlying disks. Buffered I/O
flushingandminimizetheblockageunderintensivewrites, supports file access requests with diverse offsets and sizes
while further exploiting SSD bandwidth. In addition,WS- withoutconsideringtheI/Osizeandalignmentconstraintsof
Bufferenablespagecachetofocusonitsstrengthsinserving theunderlyingstoragedevices.
reads,thusretainingbufferedI/O’shighefficiencyforreads. WithcontinuousadvancementofSSDs,thebandwidthgap
Furthermore,thememorysavedbyWSBuffercanbeusedby between memory and fast SSD has gradually narrowed 

</details>

---

### Figure 2 (Page 3) ![fig-02](figures/fig-02.png)

**Caption:** ThewritethroughputoffilesystemsviabufferedI/O
underdifferentmemorysupplies(i.e.,theratioofavailable maintenance.Thehigh-intensivewritesunderlimitedmem-
memorycapacitytotheamountofwrittendata).Pageflushing ory fast use up the available memory and lead to frequent
isenabledthroughouttheentireprocess. page replacements, where the XArray of page cache [45]
isfrequentlyupdated(e.g.,freepageinsertandcleanpage
cases(1.10×-4.46×).Thisresultrevealsthatthebandwidth
delete).ToavoidconflictsbetweenmultipleXArrayupdates,
advantageofthememoryoverSSDsisinsufficienttooffset,
thenon-scalablespinlockofXArray(i.e.,xa_lock)[38]lim-
muchlessovershadow,thecostofpagecachemanagement,
its the concurrency of tree updates. Meanwhile, each tree
suchaspageallocation,lookingup,pagestatemaintenance,
nodeofXArraymaintainstagfieldstomarkwhetherthecor-
and LRU list management for aging and reclaiming. The
respondingsubtreecontainsanydirtypagesorpagesunder
managementcostofpagecachegenerallywasignoredinthe
flushing [64]. Due to the demand of acquiring the XArray
slow-storageera.Nowadays,thestoragebandwidthcontin-
spinlockforanypage-stateupdate(i.e.,modifyingtagfields),
uestoscalebyincreasingboththeinter-SSDandintra-SSD
the page flushing process for each dirty page necessitates
I/Oparallelism.Therefore,overusedpagecachebecomesthe
multipleacquisitionsoftheXArrayspinlock,i.e.,transition-
writebottleneckofbufferedI/Oonhigh-bandwidthSSDs.
ing the tag field from dirty to writeback, and finally to
Overall,thewritebandwidthofbufferedI/Oviapagecache clean,whichfurtherexacerbatesthelockcontention.Simply
islimitedandunabletodirectlyscalewiththerisingstorage
introducing multiple flushers cannotaddress this issue,be-
performanceduetothefullbufferingdesignthatputsbuffered
causetherootcauseofthisissueliesinthenon-scalablelock
I/Oonthewritecriticalpath.DirectI/Obypassespagecache
mechanism,whichhinderspage-levelconcurrentupdates.
andeffectivelyunleashesthefullbandwidthoftheunderlying
Overall,bufferedI/Ounderhigh-intensitywritesdegrades
storage.However,directI/Odemandsstrictalignmentamong
theoverallthroughputoftheforegroundwriteprocessand
theIOsize,offset,andmemory-bufferaddress[1,46,73].
thebackgroundflushprocessduetolimitedconcurrencyof
pagemanagement,andfreezesalargeamountofmemory.
2.3.2 HighMemoryDependencyunderHeavyWrites
Pagecachefirstbuffersuserwritestodirtypages,andthen 2.3.3 ProhibitivelyExpensivePartial-PageWrites
strategically flushes them into the underlying storage and Applicationssendwriterequestswithdiverseoffsetsandsizes
finallyreclaimscleanpages.Tobetterunderstandtheperfor- to file systems. File systems via bufferedI/O can transpar-
mancebehaviorofbufferedI/Owithpageflushing,weuse entlyutilizepagecachetohandlethesewrites.However,for
FIOtoperformfull-page4KB-sizedwritesunderdifferent a partialpage write missedin page cache,page cache first
memory capacity limits and enabling page flushing at the triggersapagefaulttoperformaslowSSD-readtofillthis
beginning(i.e.,settingdirty_background_ratioto0).We page,i.e.,aread-before-write[36],andthenupdatesit.
use16userthreadstorepresentawrite-intensivescenarioand Tobetterunderstandthepenaltyofsuchpartial-pagewrites,
let each thread exclusively access a dedicated file to avoid we use FIO (thread=1,ioengine=psync and with sufficient
lockcontentioncausedbyconcurrentfileaccesses[42].Fig- memory) to compare the latencies of full-page writes and
ure2showsthat,exceptforBTRFS,whichislimitedbyits partial-pagewritesunderfourrepresentativefilesystemsvia
ownconcurrencyissues[41,50],thewritethroughputoffile bufferedI/O.Figure3showsthatthelatencyofthepartial-
systemsviabufferedI/Oishighlydependentonthememory pagewritesis1.51×-84.37×thatofthecorrespondingfull-
utilizations,despite enabling page flushing throughout the page writes. The additional penalty of partial-page writes
entireprocess.Inparticular,thewritethroughputofthecase issignificant,evenforlargewrites,anditisalmostentirely
withsuppliedmemorybeing70%amountofwrittendatais attributed to the slow SSD-reads. This is because, despite
significantlylowerthanthatofthe100%casebyupto54.0%. modern SSDs being capable ofproviding sufficiently high
ThisindicatesthatbufferedI/Oneedsalargeamountofmem- bandwidth,theystillexhibitlongaccesslatencies,especially
orytosustainahighwritethroughputevenonhigh-bandwidth for small accesses, which cannot benefit from the internal
SSDs. parallelismofSSDs.
We further find that, the high memory dependency of Overall,forcommon partial-page writes missedin page
bufferedI/O’swriteprocesswithflushingismainlycausedby cache,bufferedI/Osuffersfromprohibitivelyexpensiveread-
severelockcontentionofpagemanagementbetweenconcur- before-write processes. Its efficiency relies on the small-
rentfreepageinsertions,cleanpagedeletions,andpage-state accessperformanceofSSDs,whichisnotSSD’sforte.
)s/BG(tuphguorhT
)sμ(
ycnetaL
X73.48 X80.12 X24.7 X63.3
X78.1
X86.1
X83.75 X49.52 X65.8 X45.3
X19.1
X45.1
X64.26 X62.23 X45.11 X28.2 X80.2
X08.1
X18.64 X72.22 X70.01 X74.3
X20.2
X15.1

<!-- PAGE 4 -->
2.4 MotivationandGoals Design goals. Ourexperimentalobservations andanaly-
sis,alongwithandtheweaknessesandproblemsofexisting
OurexperimentsandanalysesrevealthatbufferedI/O’swrite
solutions,motivateustorethinkwhetherandhowbuffered
processcannoteffectivelyexploittheperformancepotentials
I/OfullyexploitsSSDbandwidthandovercomesthethree
ofhigh-bandwidthSSDsduetopagecachingwiththreemain
challengesofbufferedI/Oinitswriteprocesswhileretain-
challenges:C1costlypagecachingoverusedforbufferingall
ingthebenefitsinitsreadprocess.Therefore,weproposea
incomingwrites,C2limitedconcurrencyofpagemanagement
write-scrapbuffering(WSBuffer)torearchitectbufferedI/O
causingmemory-inefficiency,andC3highread-before-write
toachievethefollowingdesigngoals(Gs).
penaltyforpartial-pagewrites.
Priorstudieshavealsoreportedthatpagecachehasbecome • Minimizing buffered user-writes (G1). The maximum
aperformancebottleneckofdata-intensiveapplicationsrun- writeperformanceofbufferedI/Oisactuallyconstrainedby
ningonfastSSDs[38,45,46,73].Existingsolutionscanbe thecomplexpagecachemanagement,andcannotscalewith
roughlygroupedintotwocategories:optimizingpagecache, theincreasingaggregatebandwidthofSSDs.Moreover,a
andbypassingpagecachepartiallyorcompletely. largenumberofbufferedpagesfurtherincreasethemem-
Optimizingpagecache.ScaleCache[45]proposesacon- ory footprint,page management overhead,and potential
currentdata structure (ccXArray) forpage managementto lockcontention.Therefore,WSBuffershouldstrategically
perform page indexing,updating,and flushing in a higher partiallybufferuserwritesanddirectlyaccesstheunder-
parallelism.StreamCache[38]improvespagemanagement lying SSDs for user-writes as much as possible,thereby
efficiencyandconcurrencyforhigh-intensityfilescanning, minimizingbuffereddatawhilebenefitingfromthehigh
includingpage-statemaintenance,pagereclaiming,andpage bandwidthofSSDs,to fundamentally overcome C1 and
allocation.UncachedbufferedI/O[5]reclaimsthetouched- indirectlyalleviateC2.
• Fluentdirty-dataflushing(G2).Limitedconcurrencyof
rangesmemory-pagesimmediatelyaftertheaccessoperation
the foreground write process, background flush process,
iscompletedwhileperformingdirty-pageflushingandsubse-
andpagereclaimingcanleadtointermittentandslowdirty-
quentreclaimingimmediatelyafterpagewriting.Uncached
dataflushingandalargenumberofdirtypagesstagnating
bufferedI/Ourgentlyreclaimsmemorytomitigatethepres-
in memory,which furtherblocks foreground user-writes
sureofpagecache.Overall,theseeffortseffectivelyenhance
andencroachescachingcapacityforreads,especiallyunder
theperformanceofpagecachebutwithalimitedpotential
memorypressure.Therefore,WSBuffershouldachieveflu-
duetothenarrowingbandwidthgapbetweenmainmemory
entdirty-dataflushingtoovercomeC2,removethiswrite
andfaststorage.Moreimportantly,theexistingfullbuffering
blocking,andreclaimmemoryusedforwritesquickly.
architectureofbufferedI/Ooverusespagecacheonthewrite
• Efficientpartial-pagewrites(G3).LegacybufferedI/O
critical path, which causes the high bandwidth of modern
supports any-pattern useraccesses butmusttriggerslow
SSDstobeunderutilized(C1).
read-before-writeprocessestofillpagesbeforeperforming
Bypassing page cache partially or completely. Some
common and ubiquitous partial-page writes. Simply re-
works introduce hybrid modes of I/O operations in which
movingtheread-before-writeprocesstoacceleratepartial-
runtimedecisionsaremadetostrategicallyswitchbetween
pagewriteswouldsignificantlycomplicatepage-dataman-
bufferedI/OanddirectI/O.BeeGFS[7]supportsswitching
agementandpageflushing.Therefore,WSBuffershould
betweenbufferedI/OanddirectI/Obasedonafixedthresh-
overcomethepenaltyofread-before-writeprocesseswhile
oldvalue.LustreAutoIO[46]makesitsswitchingdecision
maintainingefficientpage-datamanagementtoaddressC3.
dynamicallybasedontheI/Osize,filelockcontention,and
memoryconstraints.Theyeffectivelycombinetheadvantages Differentfromtheexistingsolutionsthatattempttoeither
ofbothbufferedI/OanddirectI/Otopartiallybypasspage optimizeorbypasspagecache,ourdesignofWSBufferaims
cache.Furthermore,someworksoutrightabandonbuffered torearchitectthedatapathofbufferedI/Obymovingmost
I/Oforwritestocompletelybypasspagecache.UserspaceOr- ofthebufferingprocessoutofthewritecriticalpathforin-
chFS[73]utilizesnon-volatilememory(NVM)viamemory- comingwritestoproactivelyleverageSSDperformanceto
semanticdata-pathtohandleunalignedwritesandprocesses enhance bufferedI/O while retaining allof the advantages
SSD-pagealignedwritesviadirectI/Oonly.Someuserspace of buffered I/O without changing the I/O programming in-
I/Oengines[27,60,71],suchasSPDK[71],furtherbypass terfaceorrequiringapplicationmodifications.Furthermore,
theentirekerneltohandleI/Os,therebysignificantlyreduc- WSBuffer is orthogonal to and can integrate with existing
ingsoftwareoverhead.Overall,theseeffortspartiallyorcom- pagecacheoptimizations.
pletelyabandontheadvantagesofbufferedI/Otobypasspage
3 DesignandImplementationofWSBuffer
cache,whileincurringthecostofadditionalprogrammodi-
ficationsandmaintenance.Therefore,thesesolutionspoten- We propose WSBuffer, a novel write-scrap buffering to
tiallysacrificeapplicabilityandportability,becausebuffered rearchitectbufferedI/O.WSBufferproactivelyutilizeshigh-
I/Ohasbeenextensivelyemployedinamultitudeofvarious bandwidthSSDsandachievesthethreedesigngoalstoen-
applicationsandlegacycodes. hancebufferedI/Operformanceonhigh-bandwidthSSDs.

<!-- PAGE 5 -->
handlepartial-pagewritesbyasynchronouslyperformingthe
POSIX Application
read-before-writeprocessesviaOTflush(§3.4),thushiding
Buffered I/O interface
andreducingthepenaltyofpartial-pagewrites(C3).
WSBuffer Architecture Scrap-pages. Different from page cache, where all its
Data access memory-pages are always full,the scrap buffer presents a
Read mechanism Write mechanism
(§3.3) scrap-pagestructuretomanagepartial-pagewriteswithdi-
Aligned
Concurrent page Large verseoffsetsandsizes.Inadditiontoadata-zoneforplacing
Management Writes thepagedata,ascrap-pagealsohasaheaderforefficiently
… (§3.5) …
maintainingthemetadata(i.e.,partial-pagedata-segmentin-
P Pa 0g Pe 1 C Pa 2che Pn Sc Sr 0ap S B 1uff Se 2r (§3.2 S) n formation)ofthispage.Specifically,theheaderis128B-sized
Stage-1 Stage-2 bydefault,includinga4B-sizedcounterfieldforrecordingthe
Caching OTflush
Read-only Partial-page Q1 Q2 Full-page
for reads (§3.4) bytecountofvaliddatawithinthispage,a1B-sizednumber
Reads Write back
fieldforrecordingthenumberofdata-segmentswithinthis
High-bandwidth storage …
page,a2B-sizedSSD-idfieldforidentifyingtheunderlying

<details>
<summary>Surrounding context</summary>

<!-- PAGE 3 -->
EXT4 F2FS BTRFS XFS Full-Page Buffered I/O Writes Partial-Page Buffered I/O Writes
20 3500 3000
15 2500
2000
10 1500
1000
5 500
0
10 20 30 40 50 60 70 80 90 100
0 4KB 16KB 64KB 256KB 1MB 4MB 4KB 16KB 64KB 256KB 1MB 4MB 4KB 16KB 64KB 256KB 1MB 4MB 4KB 16KB 64KB 256KB 1MB 4MB
EXT4 F2FS XFS BTRFS
Memory Supply (%) Figure3:Full-pagewritesvs.partial-pagewrites.
Figure2:ThewritethroughputoffilesystemsviabufferedI/O
underdifferentmemorysupplies(i.e.,theratioofavailable maintenance.Thehigh-intensivewritesunderlimitedmem-
memorycapacitytotheamountofwrittendata).Pageflushing ory fast use up the available memory and lead to frequent
isenabledthroughouttheentireprocess. page replacements, where the XArray of page cache [45]
isfrequentlyupdated(e.g.,freepageinsertandcleanpage
cases(1.10×-4.46×).Thisresultrevealsthatthebandwidth
delete).ToavoidconflictsbetweenmultipleXArrayupdates,
advantageofthememoryoverSSDsisinsufficienttooffset,
thenon-scalablespinlockofXArray(i.e.,xa_lock)[38]lim-
muchlessovershadow,thecostofpagecachemanagement,
its the concurrency of tree updates. Meanwhile, each tree
suchaspageallocation,lookingup,pagestatemaintenance,
nodeofXArraymaintainstagfieldstomarkwhetherthecor-
and LRU list management for aging and reclaiming. The
respondingsubtreecontainsanydirtypagesorpagesunder
managementcostofpagecachegenerallywasignoredinthe
flushing [64]. Due to the demand of acquiring the XArray
slow-storageera.Nowadays,thestoragebandwidthcontin-
spinlockforanypage-sta

</details>

---

### Figure 4 (Page 5) ![fig-04](figures/fig-04.png)

**Caption:** WSBufferoverview. SSDcorrespondingtothispage(forOTflush),a1B-sizedtag
3.1 Overview fieldforrecordingpageflushingstate,and158B-sizedindex
entries,eachofwhichrecords the offsetofa data-segment

<details>
<summary>Surrounding context</summary>

<!-- PAGE 5 -->
handlepartial-pagewritesbyasynchronouslyperformingthe
POSIX Application
read-before-writeprocessesviaOTflush(§3.4),thushiding
Buffered I/O interface
andreducingthepenaltyofpartial-pagewrites(C3).
WSBuffer Architecture Scrap-pages. Different from page cache, where all its
Data access memory-pages are always full,the scrap buffer presents a
Read mechanism Write mechanism
(§3.3) scrap-pagestructuretomanagepartial-pagewriteswithdi-
Aligned
Concurrent page Large verseoffsetsandsizes.Inadditiontoadata-zoneforplacing
Management Writes thepagedata,ascrap-pagealsohasaheaderforefficiently
… (§3.5) …
maintainingthemetadata(i.e.,partial-pagedata-segmentin-
P Pa 0g Pe 1 C Pa 2che Pn Sc Sr 0ap S B 1uff Se 2r (§3.2 S) n formation)ofthispage.Specifically,theheaderis128B-sized
Stage-1 Stage-2 bydefault,includinga4B-sizedcounterfieldforrecordingthe
Caching OTflush
Read-only Partial-page Q1 Q2 Full-page
for reads (§3.4) bytecountofvaliddatawithinthispage,a1B-sizednumber
Reads Write back
fieldforrecordingthenumberofdata-segmentswithinthis
High-bandwidth storage …
page,a2B-sizedSSD-idfieldforidentifyingtheunderlying
Figure4:WSBufferoverview. SSDcorrespondingtothispage(forOTflush),a1B-sizedtag
3.1 Overview fieldforrecordingpageflushingstate,and158B-sizedindex
entries,eachofwhichrecords the offsetofa data-segment
Figure4showstheoverviewofWSBuffer.First,WSBuffer
withinthepage(4B)andthesegment’ssize(4B).Alarger
introducesascrapbuffer(§3.2)totakeoverthewritebuffer
headermeansmoreindexe

</details>

---

### Figure 4 (Page 5) ![fig-04](figures/fig-04.png)

**Caption:** showstheoverviewofWSBuffer.First,WSBuffer
withinthepage(4B)andthesegment’ssize(4B).Alarger
introducesascrapbuffer(§3.2)totakeoverthewritebuffer
headermeansmoreindexentries,i.e.,accommodatingmore
handlingfrompagecachewhileallowingpagecachetofo-
discontinuousdata-segments,whichappliestoworkloadspri-
cus on its strengths in reads. Then, WSBuffer utilizes the
marilycomposedofsmallwrites.Inourevaluations,thenum-
scrapbuffertoefficientlybuffersmallwritesandpartial-page
berofindexentriesusedwithinascrap-pageislessthan15
writes by asynchronously performing their corresponding
inmorethan95%cases.
read-before-write processes and efficiently managing their
To maximize the internal parallelism of SSDs,the data-
datainamerge-friendlymanner,therebyachievingG3.
zonesizeshouldalsobeanintegralmultipleofthenumberof
Further,WSBufferdesignsabuffer-minimizeddataaccess
channels×theSSD-pagesize[22,73].Further,thesmaller
mechanism (§ 3.3) to handle user requests by combining
the size, the more flexible the memory allocation. In con-
scrap buffer,page cache and SSDs while efficiently main-
trast,largersizemeansmoreefficientOTflush(itshandling
taining data consistency. WSBuffersplits large writes into
granularityisdata-zone-sized)andpageindexing,andless
partial-scrap-page parts and scrap-page-aligned parts, and
management overhead. Therefore,for our evaluated SSDs
thendirectlysendsthelargeandalignedpartstotheunderly-
(§4.1,8channelsand16KB-sizedSSD-page),thedata-zone
ingSSDstoachieve(G1),whileutilizingthescrapbufferto
sizeissetto256KB(2×128KB)bydefault.
buffersmallwritesandthepartial-scrap-pagepartsoflarge
Scrap-pageallocation.Memoryallocationisoftenbased
writes.Thisalsoeffectivelyreducesthenumberofdirtypages
on4KBpages,thusthe128B-sizedheadercanleadtosignif-
thatneedto be bufferedin memory andthe corresponding
icantmemoryfragmentation.Moreover,simplyplacingthe
managementoverhead(G1),andfurtherrelievesthepressure
header and data-zone together can result in a single cross-
ofdirty-pageflushing(G2).
scrap-pageaccessbeingsplitintomultiplescatteredmemory
Furthermore,WSBufferdevisesanopportunistictwo-stage
accesses,therebyreducingaccessefficiency.Therefore,WS-
flushingmechanism(OTflush)(§3.4)tohandletheseasyn-
Bufferallocates32scrap-pageseachtime,andplacesheaders
chronous read-before-write processes to fill scrap-pages
and data-zones separately in a data layout format of 4KB-
(Stage-1)andperformdirty-pagewritebackatalargegranu-
sizedheaderarea+8MB-sizeddata-zonearea.
larity(Stage-2),inanopportunisticload-awareandparallel
Scrapbufferwrites.Straightforwardlyplacingwritesto
manner,thusexploitingSSDperformancetoachieveG2and
thescrapbufferinarrivalordercanleadtocomplexdatain-
enhanceG3.Finally,WSBufferproposesaconcurrentpage
dexing,leadingtopotentiallyreducedreadperformanceand
managementmechanism(§3.5)toseparatelymanagescrap-
lowmemoryutilization.Therefore,WSBufferplaceswritesin
pagesandread-onlymemory-pagesandminimizethelock
amerge-friendlymanner.Specifically,ascrapbufferwriteis
contentionbetweenfreescrap-pageinsertions,invalidscrap-
firstsplittocorrespondingoneormorescrap-pagesaccording
pagedeletions,andpageflushingofOTflush,toenhanceG2.
toitsoffset.Foreachsplitsub-write,WSBufferfirstperforms
the(partial-page)writeinthescrap-pagedirectlywithoutthe
3.2 ScrapBuffer
read-before-write process. Then,WSBuffermerges itwith
To efficiently bufferSSD-I/O unfriendly writes andexpen- existingaddress-overlappingdata-segmentsbyqueryingand
sivepartial-pagewrites(§2.3.3),WSBufferfirstpresentsa updatingthecorrespondingscrap-pageheader.Finally,ifthe
memory-pagestructure,scrapbuffer.Thescrapbufferisde- pagestateischanged(e.g.,fromunfilledtofull),WSBuffer
signedto strategically buffers smallwrites (§ 3.3) andfast updatesthetagfieldintheheader,andnotifiesOTflushac-

<!-- PAGE 6 -->
Algorithm1Buffer-MinimizedDataAccessMechanism
A scrap buffer write
Counter field: 92KB 186KB Input: UserRequestOffsetandSize:reqoffset,reqsize
（TN SS au D gm - fib id ee l r f di :ef i le dl :d: 2 4 1 SHcrap-page #1113K1 B31KB H 70KB407K SB crap-page #2 2 3 1 1: procedureWRITEMECHANISM(reqoffset,reqsize)
E on ft fr si ee ts ,: size) (( 12 16 3K KB… B, ,6 71 2K KB B) ) 02S 6e Kg Bmen 8t 7 # K1 BSegmen 18t 5# K2 B 256KB0Se 4g 1m KBent # 101 5KBSegment #2 256KB(1( 04 51 KK BB… ,, 12 59 1K KB B) ) 2 3: : ifre Pq es riz foe r< mR ine gq _u Se cs rt a-s pi _z Be uT fh fere r_sh wo rl id tint gh (e ren qoffset,reqsize)
Header (128B) Data-zone (256KB) Data-zone (256KB) Header (128B) 4: Reclaiming_Obsolete_memory-pages(reqoffset,reqsize)
5: else
Counter field: 204KB 256KB
Number field: 2 1 6: (poff[],psize[],aoff,asize)=Splitting_Write(reqoffset,reqsize)
（TSS aD g - fi id e lf die : ld: 4 1 SHcrap-page #1113KB H Scrap-page #2 3 2 7: Performing_Scrap_Buffer_writing(poff[],psize[])
E on ft fr si ee ts ,: size) (1(2 16 3K KB B…, , 6 11 4K 3KB) B) 02S 6e Kg Bment 8 # 7K1 B Segment #2 256KB0 Segment #1 256KB (0KB,… 256KB) 8: Performing_SSD_writing(aoff,asize)
9: Reclaiming_Obsolete_memory-pages(poff[],psize[])
Header
(F 12i 8g B)ure5:DAata-zsocner (a25p6KbB)ufferwrDitaeta-zeoxnea (2m56pKBl)e.
Header (128B) 10: Reclaiming_Obsolete_Scrap-pages(aoff,asize)
11: Reclaiming_Obsolete_memory-pages(aoff,asize)
cordinglybyfastinsertingtheaddressofthispageheaderto
12: procedureREADMECHANISM(reqoffset,reqsize)
thecorrespondingqueueofOTflush. 13: Looking_up_Scrap_Buffer(reqoffset,reqsize)
Example. Figure 5 shows a scrap buffer write example 14: ifAlldatarequestedbytherequestisfoundonscrapbufferthen
15: Performing_Scrap_Buffer_reading(reqoffset,reqsize)
withoffset=131KBandsize=276KB.Thiswritecorresponds
16: else
totwoexistingscrap-pages.Afterthepartial-pagewrite,the 17: Performing_Scrap_Buffer_reading(reqoffset,reqsize)
data-segment #2 of the scrap-page #1 is merged with the 18: Performing_legacy_page_cache_reading(reqoffset,reqsize)
131KB-256KBaddress-rangeofthewrite.Thescrap-page#1
requestissufficientlylargetobenefitfromtheSSDbandwidth,
isstillunfilledwithoutrequiringtoupdateitstagfield.The
based on a predefined request-size threshold (line 2), and
data-segments#1and#2ofthescrap-page#2aremergedwith
utilizesthescrapbuffertofastabsorballsmallwriteswith
the256KB-407KBaddress-rangeofthewrite.Thenumberof
anyoffsets(line3).Bydefault,therequest-sizethresholdis
data-segmentsinthescrap-page#2ischangedto1,andthe
1MB,becauseonourevaluationplatform(§4.1),usingSSDs
pagebecomesfull.Therefore,inscrap-page#2header,the
tohandle writesof1MBeachorlargercan providehigher
numberfieldisupdatedto1,andthetagfieldisupdatedto2,
performancethanusingthescrapbuffer.Ahigherthreshold
whilethispageisinsertedintothequeueofOTflushStage-2.
meansbufferingmorewritesviathescrapbuffer.Then,for
Overall,the scrap buffer overcomes C3 and utilizes the
large writes,WSBuffer splits them into partial-scrap-page
customizedheadertoachieveefficientpage-datamanagement,
partsandlargealignedparts(line6),andutilizesthescrap
whileitsimplifiesthedesignofOTflush.
buffer to buffer the partial-scrap-page parts,while directly
sendslargeandalignedpartsofwritestoSSDs(line7-8).
3.3 Buffer-MinimizedDataAccess
Thealignmentgranularityisthescrap-page-data-zonesize
Legacy buffered I/O utilizes page cache to handle all user (e.g.,256KB)ratherthanthememory-pagesize(e.g.,4KB).
accesses,resultinginlimitedmaximumwriteperformance ThisdesignaimstoensurethatallSSD-writesizesaremulti-
(§2.3.1)andhighmemorydependency(§2.3.2).WSBuffer plesofscrap-page-data-zonesize,therebyachieving1)file
introducesthescrapbuffertotakeoverthewritebufferhan- fragmentationresistanceand2)OTflushfriendliness.For1),
dlingfrompagecachewhileretainsitsreadprocess.Further, it is because,in this way,the storage space of SSDs is or-
WSBufferaimstopartiallybufferuserwritesviathescrap chestratedasmultiplelargeandaligneddatablocksthatwill
buffer and proactively send writes to underlying SSDs di- neverbefurtherfragmented,i.e.,theminimumstorageunitof
rectlytoimprovemaximumwriteperformanceofbuffered SSDsisscrap-page-data-zone-sized.Further,thescrap-page-
I/O(overcomingC1)andreducememoryfootprintusedfor data-zonesizeisamultipleofthenumberofchannels×the
dirty-data(indirectlyalleviatingC2).However,introducing SSD-pagesize(§3.2).Thesedesignsfundamentallyprevent
thescrapbuffercomplicatesuseraccessesanddataconsis- thefragmentation-inducedperformancedegradation[22].For
tency.Therefore,WSBufferpresentsabuffer-minimizeddata 2),itisbecauseascrap-pageshouldcorrespondtoasingle
access mechanism to handle various user access requests contiguous address space on SSDs (if any), instead of be-
acrossscrapbuffer,pagecacheandSSDs,whilemaintaining ing scattered across multiple locations, thereby enhancing
dataconsistency,asshowninAlgorithm1. OTflushefficiency.
Writemechanism.WSBufferutilizesthescrapbufferand Inaddition,aportionoftheSSD-writeaddressrangemay
SSDstohandlewriteswithoutpagecachewrites.Figure1 havealreadybeenallocatedwithscrap-pagestobufferwrit-
demonstrateshowSSDscanachievefasterwritesthanmain tendataandmemory-pagestocachereaddata.Thesepages
memoryviabufferedI/O.However,thisrequiresthewrites becomeobsoleteaftertheSSD-writeiscompleted,thusWS-
to be aligned and sufficiently large. Therefore, WSBuffer Bufferreclaimsthesepagesdirectly(line10-11).Similarly,
utilizesthescrapbuffertobuffersmallwritesandunaligned aportionofthescrap-buffer-writeaddressrangemayhave
partsoflargewrites,andproactivelysendsalignedpartsof alreadybeenallocatedwithmemory-pagestocachereaddata,
largewritestoSSDsdirectly,tobenefitfromtherespective thusWSBufferreclaimsthesepagesafterthewrite(line4and
strengthsofbothmainmemoryandSSDs. 9).Thesereclaimingoperationsareperformedintheback-
Specifically,WSBufferfirstdetermineswhetherthewrite groundwithoutinterferingwithforegroundwrites(§3.5).

<!-- PAGE 7 -->
Algorithm2OTflushProcess
1: procedureSTAGE-1
Application Application
2: whileQueue-1isnotemptydo
write() read() 3: page=TakingouttheheadofQueue-1
PPaPagagegee VFS PPP aaa ggg eee VFS PPaPagagegee 4 5: : ifpa cg oe nti is nf uu ellthen
ScrapBuffer 6: ifThecorrespondingSSDisnotbusythen
ScrapPage 1 Write 3 Page 1 ScrapPage 7: PerformingthecorrespondingSSD-read
8: InsertingpageintothetailofQueue-2
9: else
Block Layer Block Layer
… … 10: InsertingpageintothetailofQueue-1
2 2
(a)write operation (b)read operation 11: procedureSTAGE-2

<details>
<summary>Surrounding context</summary>

<!-- PAGE 5 -->
handlepartial-pagewritesbyasynchronouslyperformingthe
POSIX Application
read-before-writeprocessesviaOTflush(§3.4),thushiding
Buffered I/O interface
andreducingthepenaltyofpartial-pagewrites(C3).
WSBuffer Architecture Scrap-pages. Different from page cache, where all its
Data access memory-pages are always full,the scrap buffer presents a
Read mechanism Write mechanism
(§3.3) scrap-pagestructuretomanagepartial-pagewriteswithdi-
Aligned
Concurrent page Large verseoffsetsandsizes.Inadditiontoadata-zoneforplacing
Management Writes thepagedata,ascrap-pagealsohasaheaderforefficiently
… (§3.5) …
maintainingthemetadata(i.e.,partial-pagedata-segmentin-
P Pa 0g Pe 1 C Pa 2che Pn Sc Sr 0ap S B 1uff Se 2r (§3.2 S) n formation)ofthispage.Specifically,theheaderis128B-sized
Stage-1 Stage-2 bydefault,includinga4B-sizedcounterfieldforrecordingthe
Caching OTflush
Read-only Partial-page Q1 Q2 Full-page
for reads (§3.4) bytecountofvaliddatawithinthispage,a1B-sizednumber
Reads Write back
fieldforrecordingthenumberofdata-segmentswithinthis
High-bandwidth storage …
page,a2B-sizedSSD-idfieldforidentifyingtheunderlying
Figure4:WSBufferoverview. SSDcorrespondingtothispage(forOTflush),a1B-sizedtag
3.1 Overview fieldforrecordingpageflushingstate,and158B-sizedindex
entries,eachofwhichrecords the offsetofa data-segment
Figure4showstheoverviewofWSBuffer.First,WSBuffer
withinthepage(4B)andthesegment’ssize(4B).Alarger
introducesascrapbuffer(§3.2)totakeoverthewritebuffer
headermeansmoreindexe

</details>

---

### Figure 6 (Page 7) ![fig-06](figures/fig-06.png)

**Caption:** Thedataflowofbuffer-minimizeddataaccess. 12: whileQueue-2isnotemptydo
13: page=TakingouttheheadofQueue-2

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
Algorithm2OTflushProcess
1: procedureSTAGE-1
Application Application
2: whileQueue-1isnotemptydo
write() read() 3: page=TakingouttheheadofQueue-1
PPaPagagegee VFS PPP aaa ggg eee VFS PPaPagagegee 4 5: : ifpa cg oe nti is nf uu ellthen
ScrapBuffer 6: ifThecorrespondingSSDisnotbusythen
ScrapPage 1 Write 3 Page 1 ScrapPage 7: PerformingthecorrespondingSSD-read
8: InsertingpageintothetailofQueue-2
9: else
Block Layer Block Layer
… … 10: InsertingpageintothetailofQueue-1
2 2
(a)write operation (b)read operation 11: procedureSTAGE-2
Figure6:Thedataflowofbuffer-minimizeddataaccess. 12: whileQueue-2isnotemptydo
13: page=TakingouttheheadofQueue-2
Figure6(a)showsthedataflowofatypicalwriteopera- 14: ifpageisinvalidthen
15: continue
tion.Thewriteisfirstpartiallybufferedbyscrap-pages(⃝1),
16: ifThecorrespondingSSDisNULLthen
andthenthelargeandscrap-page-sizealignedsub-writeis 17: SelectingtheleastbusySSDtoallocatestoragespace
handledbySSDsdirectly(⃝2). 18: PerformingthepagewritebacktotheSSD
19: Reclaimingthispage
Readmechanism.Unlikewrites,whichcanbeproactively
20: elseifThecorrespondingSSDisnotbusythen
determinedintheirplacement,readrequestsdependonthe 21: PerformingthepagewritebacktothecorrespondingSSD
location where the data is placed. File data may be placed 22: Reclaimingthispage
23: else
onscrap-pages,memory-pagesandSSDs,causingpotentially
24: InsertingpageintothetailofQueue-2
complexreads.Fortunately,theWSBufferwritemechanism
has ensured that the data in the scrap bu

</details>

---

### Figure 6 (Page 7) ![fig-06](figures/fig-06.png)

**Caption:** (a)showsthedataflowofatypicalwriteopera- 14: ifpageisinvalidthen
15: continue
tion.Thewriteisfirstpartiallybufferedbyscrap-pages(⃝1),
16: ifThecorrespondingSSDisNULLthen
andthenthelargeandscrap-page-sizealignedsub-writeis 17: SelectingtheleastbusySSDtoallocatestoragespace
handledbySSDsdirectly(⃝2). 18: PerformingthepagewritebacktotheSSD
19: Reclaimingthispage
Readmechanism.Unlikewrites,whichcanbeproactively
20: elseifThecorrespondingSSDisnotbusythen
determinedintheirplacement,readrequestsdependonthe 21: PerformingthepagewritebacktothecorrespondingSSD
location where the data is placed. File data may be placed 22: Reclaimingthispage
23: else
onscrap-pages,memory-pagesandSSDs,causingpotentially
24: InsertingpageintothetailofQueue-2
complexreads.Fortunately,theWSBufferwritemechanism
has ensured that the data in the scrap buffer is always the rectlyproportionaltotheamountofI/Odatabeinghandled
latest,andtheremainingdataisonSSDswhilepagecache bytheSSD,OTflushmaintainsthecountofbytesofallwrites
mayhave cacheda partofthe data ofSSDs. Therefore,as senttoeachSSD(Bcount).Specifically,OTflushincreases
shown in Figure 6 (b), WSBuffer first looks up the scrap BcountbythesizeoftheI/ObeforesubmittingeachI/O(e.g.,
buffertoreadrequesteddata(line13-15and⃝1),andreads submit_bio),anddecreases BcountaftereachI/O is com-
the remaining requested data (if any) via page cache and pleted(e.g.,bi_end_io). OTflushuses per-SSDBcountto
possibleSSDaccessescausedbypagefault(line16-18and separatelyidentifythebandwidthusageofeachSSD.Further,
⃝2⃝3)tobenefitfrommaturepagecachereadoptimizations. OTflush senses whether an SSD is busy by comparing its
Dataconsistency.Intuitively,thedataconsistencyofthe Bcountwitha predefinedthreshold. In ourevaluation,this
threesourcescouldbeparticularlycomplex.Fortunately,WS- threshold is set to 4MB by default, because a 4MB write
Buffer utilizes the scrap buffer and SSDs to handle writes can nearly saturate the bandwidth of the SSD [51]. Note
whilealwayskeepingscrap-pagesandmemory-pagesvalid. that,sinceSSDperformancebehaviorsarecomplexanddy-
Thelatestdataareplacedonscrap-pagesorstoredtoSSDsdi- namic[20,29,75],Bcountaimstoprovideacoarse-grained
rectly.Memory-pagesarealwayscleanandusedforcaching buteffectiveSSDbandwidthawarenessatalowcost.Bcount
data for reads only. Therefore,the data access mechanism canbeadjustedtostrikeapropertradeoffbetweenforeground-
simplifiesandensuresdataconsistencybyseparatingdirty writesandbackgroundOTflush.
scrap-pagesfromcleanmemory-pages. Stage-1. OTflush Stage-1 is designed to read data from
SSDstoasynchronouslyfillscrap-pagesofwhichmanyare
3.4 OpportunisticTwo-stageFlushing
duetopartial-pagewritesperformeddirectlybyWSBuffer
Manyscrap-pagesareunfilled,andcannotbewrittenbackto upon their arrivals. Specifically,OTflush maintains a dedi-
SSDsdirectly,toavoidscrap-pagedata-zone-sizeunaligned catedringqueue(Queue-1)forreads.Wheneveranunfilled
SSD-writes(§3.3).Further,theunderlyingSSDswithhigh pageisgenerated,thescrapbuffer(§3.2)insertsittoQueue-1.
bandwidthmayexperiencedifferinglevelsofbusyness,be- Toacceleratepageinsertionandpagefieldquery,thescrap
cause WSBuffer strategically sends a part of foreground bufferonlyinsertstheaddressofthescrap-pageheaderinto
writestoSSDsdirectly.Inappropriatepageflushingsentto Queue-1,and the same for Stage-2. When a scrap-page is
busy SSDs may be slow andblockotherpage flushing op- takenoutfromQueue-1,OTflushfirstidentifieswhetheritis
erationscorrespondingtoidleSSDs. Therefore,WSBuffer full.Ifitisfull,OTflushwilldiscarditdirectly(line4-5).This
devises an opportunistictwo-stage dirty-data flushing (OT- isbecauseascrap-pagemayhavebeenfilledbyforeground
flush)todynamicallyutilizeidleSSDstoperformfluentpage writesbeforeitisfetched(e.g.,Figure5).Then,OTflushiden-
fillingandwriteback(C2andC3),asshowninAlgorithm2. tifieswhetherthescrap-pagecorrespondingSSD(recordedin
SSDbusynessawareness.Toavoidtheinappropriatepage theSSD-idfieldofitsheader)isbusy.Ifthecorresponding
flushingsenttobusySSDs,OTflushisdesignedtoidentify SSDisnotbusy,OTflushperformsthecorrespondingSSD-
theSSDbusynessbysensingthebandwidthusageofeach read,andinsertsthispagetoStage-2queueafterreading(line
SSD. Since the bandwidth usage of an SSD is almost di- 6-8)whileupdatingthetagfieldofthispage.Otherwise,the

<!-- PAGE 8 -->
readisnotexecuted,andthescrap-pageisinsertedintothe
tailofQueue-1again(line9-10)tofilllater.
Read-only Page insertion Page state maintenance
Stage-2.OTflushStage-2isdesignedtowritefullscrap-
pages back to SSDs. Similarly,OTflush maintains another Clean Dirty or under OTflush
…
dedicatedringqueue(Queue-2)forwritingback.Whenever
XArra…y SXArray
afullpageisgenerated,thescrapbufferinsertsittoQueue- S0 S1 S2 Sn
2. When a scrap-page is taken outfrom Queue-2,OTflush MP0emP1orPy2-pagPen Page Sdcerlaetpi-opnage PMear-nsacrgaepm-peangte lock
Management
first checks its validity. Because the scrap-page may have

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
Algorithm2OTflushProcess
1: procedureSTAGE-1
Application Application
2: whileQueue-1isnotemptydo
write() read() 3: page=TakingouttheheadofQueue-1
PPaPagagegee VFS PPP aaa ggg eee VFS PPaPagagegee 4 5: : ifpa cg oe nti is nf uu ellthen
ScrapBuffer 6: ifThecorrespondingSSDisnotbusythen
ScrapPage 1 Write 3 Page 1 ScrapPage 7: PerformingthecorrespondingSSD-read
8: InsertingpageintothetailofQueue-2
9: else
Block Layer Block Layer
… … 10: InsertingpageintothetailofQueue-1
2 2
(a)write operation (b)read operation 11: procedureSTAGE-2
Figure6:Thedataflowofbuffer-minimizeddataaccess. 12: whileQueue-2isnotemptydo
13: page=TakingouttheheadofQueue-2
Figure6(a)showsthedataflowofatypicalwriteopera- 14: ifpageisinvalidthen
15: continue
tion.Thewriteisfirstpartiallybufferedbyscrap-pages(⃝1),
16: ifThecorrespondingSSDisNULLthen
andthenthelargeandscrap-page-sizealignedsub-writeis 17: SelectingtheleastbusySSDtoallocatestoragespace
handledbySSDsdirectly(⃝2). 18: PerformingthepagewritebacktotheSSD
19: Reclaimingthispage
Readmechanism.Unlikewrites,whichcanbeproactively
20: elseifThecorrespondingSSDisnotbusythen
determinedintheirplacement,readrequestsdependonthe 21: PerformingthepagewritebacktothecorrespondingSSD
location where the data is placed. File data may be placed 22: Reclaimingthispage
23: else
onscrap-pages,memory-pagesandSSDs,causingpotentially
24: InsertingpageintothetailofQueue-2
complexreads.Fortunately,theWSBufferwritemechanism
has ensured that the data in the scrap bu

</details>

---

### Figure 7 (Page 8) ![fig-07](figures/fig-07.png)

**Caption:** Concurrentpagemanagementmechanism.
been deleted due to being obsolete (§ 3.3). If it is invalid,
discardingit(line14-15).Then,OTflushidentifiestheSSD otherreadthreads.Further,comparedtotheslowSSD-read
correspondingtothispagebyqueryingtheSSD-idfieldofits triggeredbyapagefault,theoverheadofnon-concurrenttree
header.IfSSD-idfield=0,thismeansthatthestoragespace structureupdatesisnegligible.
correspondingtothispagehasnotbeenallocated,because SXArrayforscrap-pages.Thescrapbufferfaceslockcon-
WSBufferusesadelayedallocationapproach[8,26,50]forthe tentionbetweenfreescrap-pageinsertions,invalidscrap-page
storagespacecorrespondingtoanewscrap-page.Thisallows deletions,andscrap-pagestatemaintenance.Therefore,WS-
OTflushtoflexiblyselecttheleastbusySSDtoallocatethe BufferutilizesaslightlymodifiedXArray,calledSXArray,to
correspondingspaceandperformsthepagewriteback(line16- indexandmanagescrap-pages.SXArraymanagestheinser-
18).Otherwise,OTflushidentifieswhetheritscorresponding tionsanddeletionsofscrap-pages,butdoesnotmanagescrap-
SSD is busy ornot,andperforms the page writeback(line pagestatestoavoidtherequiredmultiplelock-acquisitions
20-21) or inserts this page into the tail of Queue-2 again forstatemaintenance.Further,concurrentoperationsofscrap-
(line 23-24) towritebacklater. Afterthe pagewritebackis pageinsertionsanddeletionscanalsoleadtolockcontention.
completed,WSBufferreclaimsthecorrespondingscrap-page Therefore,SXArrayperformsinsertionoperationsnormally,
immediatelytoreducememoryusage(line19and22). butfordeletionoperations,SXArrayonlychangesthecorre-
Duetotheabsenceofdependenciesbetweenscrap-pages, spondingindexentriestoNULLbyintroducingextraindex-
OTflush,combinedwith§3.5,caneffectivelyenableconcur- entry-levellocks(ratherthanusingxa_lock),andexecutes
rentpageflushingbysimplysplittingQueue-1/2intomultiple delayedtreestructureupdates(e.g.,cascadedtreenodedele-
sub-queuesandallocatingathreadtoeachsub-queue,atthe tions).Hence,theseindex-entry-levellocksarelightweight.
costofCPUresource.Forafaircomparison,inourevaluation, SXArrayexecutesthetreestructureupdatesinanoppor-
WSBuffersetsonlytwoqueue-threadpairsbydefault,one tunistic manner,i.e.,executing when the load of the corre-
for Stage-1 and the other for Stage-2. It should be empha- spondingfileislightorthefileisclosed.Thisdesigncould
sizedthat,duetohighSSDbandwidth,scrap-pagesexistonly leadtoapotentiallylargertreestructure,butitisacceptable.
withinashorttimewindow,andarequicklyflushedtoSSDs Becausethescrap-pagegranularityislarge,andmostdataof
withoutoccupyingexcessivememory. largewritesaredirectlystoredonSSDs,sothatthenumberof
scrap-pagesofafileissmall.Moreover,thedelayed-deleted
3.5 ConcurrentPageManagement
nodescanbereuseddirectlyfornewlyinsertedscrap-pages.
InthelegacybufferedI/O,theXArrayofpagecacheisused Per-pagelocksforscrap-pagestatemaintenance.Both
tounifythemanagementofcleanpages,dirtypagesandpage scrap bufferwrites and OTflush need to acquire a lock,re-
flushingviaannon-scalablespinlock,resultinginhighlock sulting in potential lock contention. Therefore, WSBuffer
contention andblockedforegroundwrites andbackground introducesafine-grainedper-scrap-pagelocktomanagethe
flushing.Thescrapbufferisusedtotakeoverthewritebuffer scrap-pagestates.Inthisway,multiplescrap-pagesareableto
handlingfrompagecache,thusitfacessimilarlockcontention performwritesandOTflushconcurrently.Specifically,scrap-
andfurthercomplicatespagemanagement.Therefore,WS- pageupdatesandOTflushStage-1canbeperformedbyacquir-
Bufferpresentsaconcurrentpagemanagementmechanism ingtheper-scrap-pagelockwithoutacquiringtheSXArray
tomanagepagesandminimizelockcontentionbetweencon- lock,becausetheseoperationsdonotchangethetreestructure.
currentpageoperations(C2),asshowninFigure7. OTflushStage-2acquirestheper-scrap-pagelocktoperform
XArray for read-only memory-pages. The buffer- page writebackandonly needs to acquire a corresponding
minimized data access mechanism (§ 3.3) ensures that all index-entry-levellockofSXArraytomodifytheindexentry
memory-pages of page cache are clean and used for reads afterflushing. Although scrap-page insertions still need to
only.Inthisway,theXArrayofpagecachenolongerneedsto acquirethenon-scalablexa_lock,largerscrap-pagessuffer
maintainpagestates,butmerelymanagepagereplacements. muchlessfromlockcontentionthanmemory-pages,andno
Therefore,WSBuffer continues to use the XArray to man- lockcontentionatallwithpageflushing.
agememory-pagesforread-onlyworkloads.Thisdesignis Moreover,scrap-page insertions and read-only memory-
efficient,becausepage-fault-inducedtreestructureupdates pagemanagementcanbenefitfromexistingXArrayoptimiza-
willonlyhinderitscorrespondingthread,anddonotblock tions(e.g.,ccXArray[45])tofurtherenhanceconcurrency.

<!-- PAGE 9 -->
EXT4 F2FS BTRFS XFS ScaleCache-XFS WSBuffer
4 8
3 6
2 4
1 2
0 0
4KB 16KB 64KB 256KB 512KB 1MB 2MB 4MB 4KB 16KB 64KB 256KB 512KB 1MB 2MB 4MB
Write Request Size Average Write Request Size (±10%)
(a) Full-pagewrites (b) Partial-pagewrites

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
readisnotexecuted,andthescrap-pageisinsertedintothe
tailofQueue-1again(line9-10)tofilllater.
Read-only Page insertion Page state maintenance
Stage-2.OTflushStage-2isdesignedtowritefullscrap-
pages back to SSDs. Similarly,OTflush maintains another Clean Dirty or under OTflush
…
dedicatedringqueue(Queue-2)forwritingback.Whenever
XArra…y SXArray
afullpageisgenerated,thescrapbufferinsertsittoQueue- S0 S1 S2 Sn
2. When a scrap-page is taken outfrom Queue-2,OTflush MP0emP1orPy2-pagPen Page Sdcerlaetpi-opnage PMear-nsacrgaepm-peangte lock
Management
first checks its validity. Because the scrap-page may have
Figure7:Concurrentpagemanagementmechanism.
been deleted due to being obsolete (§ 3.3). If it is invalid,
discardingit(line14-15).Then,OTflushidentifiestheSSD otherreadthreads.Further,comparedtotheslowSSD-read
correspondingtothispagebyqueryingtheSSD-idfieldofits triggeredbyapagefault,theoverheadofnon-concurrenttree
header.IfSSD-idfield=0,thismeansthatthestoragespace structureupdatesisnegligible.
correspondingtothispagehasnotbeenallocated,because SXArrayforscrap-pages.Thescrapbufferfaceslockcon-
WSBufferusesadelayedallocationapproach[8,26,50]forthe tentionbetweenfreescrap-pageinsertions,invalidscrap-page
storagespacecorrespondingtoanewscrap-page.Thisallows deletions,andscrap-pagestatemaintenance.Therefore,WS-
OTflushtoflexiblyselecttheleastbusySSDtoallocatethe BufferutilizesaslightlymodifiedXArray,calledSXArray,to
correspondingspaceandperformsthepagewriteback(line16

</details>

---

### Figure 8 (Page 9) ![fig-08](figures/fig-08.png)

**Caption:** Averagewritelatencyoffilesystemsunderdifferentwriteoffsetsandsizes.
3.6 Implementation 4 Evaluation
WSBufferImplementation.WeimplementedaWSBuffer Inthissection,weevaluatetheefficacyofWSBufferundera
prototype on XFS [58] with ~4500 lines of code (LoC) in widevarietyofworkloadsandreal-worldapplications.
Linuxkernel6.8forevaluation.TheWSBufferprototypewith
4.1 ExperimentalSetup
XFSiscompiledasakernelfilesystemmodule.Theinter-
actionlogicbetweenthescrapbufferandthefilesystemis Environment.OurevaluationmachinehastwoIntelXeon
similartothatofpagecacheandthefilesystem.Therefore, Gold6348processors(2.60GHz,28CPUs)and256GBof
introducingtheWSBufferarchitecturedoesnotcompromise DDR4DRAM.Forstorage,themachinehas8PCIe4.0Sam-
theintegrityofthefilesystem.Allfileaccessesviabuffered sung990PROSSDs[51],with7GB/sreadand6.9GB/swrite
I/OarehandledbyWSBufferdataaccessmechanism(§3.3), bandwidths.WeconfiguretheseSSDsasRAID0usingLinux
whichisimplementedinthereadandwritefunctions.WS- softwareRAID(mdRAID[3])andusethedefaultstripesize
Bufferimplementsseveralnewfunctionsforthescrapbuffer (512KB)forevaluation.WerunmostexperimentsonUbuntu
structure(§3.2),OTflush(§3.4)andconcurrentpageman- 22.04LTSwithLinuxkernel6.8,exceptforScaleCache[45],
agement(§3.5).Further,theWSBufferprototypeinheritsand which is implemented on Linux kernel 5.4. For all experi-
expandsthemetadatamaintenanceprocessesusedforpage ments,wepinthreadstothecores,disableCPUfrequency
cachewritestoadapttoWSBufferwrites. scaling,andclearthekernelcachebeforeeachrun.Allexper-
fsync().MostmetadataoperationsintheWSBufferproto- imentalresultsaretheaverageofatleastfiveruns.
typearesimilartothoseinXFS,exceptforfsync().Whenan Baseline file systems. We use fourpopularfile systems:
fsync()isissued,WSBufferfirstlooksuprelevantscrap-pages EXT4 [8], F2FS [34], BTRFS [50], and XFS [58], as the
onlywithoutmemory-pages.Then,WSBufferwakesupaded- baselines. Further, we configure ScaleCache [45] on XFS
icatedfsyncthreadtoperformflushingforthesescrap-pages, (ScaleCache-XFSorSC-XFS)torepresentthestate-of-the-art
similartotheOTflushprocess.DuetoscalableefficientOT- bufferedI/Ooptimization.Notethat,ScaleCache-XFSbased
flushandhighSSDbandwidth,mostscrap-pagesareoften onLinuxkernel5.4isinferiortoXFSbasedonLinuxkernel
alreadyfilledandevencompletedflushing,thustheremaining 6.8insomeexperiments,duetovariousXFS-optimizations
scrap-pagescanbequicklywrittenbacktoSSDstoachieve thathavebeenincorporatedintotheLinuxkernelmainline,
fastfsync.Thisalsoappliestoothersync-likeoperations. suchasfoliomodule[14,63],delayedlogging[68],andbatch
DurabilityandCrashConsistency.Similartopagecache inodeactivations[69].StreamCache[38]isnotopen-source
ofthelegacybufferedI/O,WSBufferdelegatestheunderlying anditisdesignedforfilescanning.Inaddition,sinceAutoIO
file system to ensure data durability and crash consistency [46] is implemented on the distributed Lustre parallel file
(e.g.,journalingmechanisms[44,54,74]). system,weimplementtheAutoIOprincipleinuserspaceand
GeneralityandPortability.TheWSBufferarchitectureis deploy it on XFS (XFS-AutoIO) for a fair comparison,to
independentofXFS-specificfeaturesandcanbedeployedto representthestate-of-the-arthybridmodesofI/Ooperations.
otherfilesystems.Thescrapbufferstructureandconcurrent
4.2 Microbenchmark
page-managementcanbedirectlyappliedtootherfilesystems
aswell.However,duetothedatastructuresandhandlinglogic Inthissection,weevaluatetheWSBufferperformanceunder
specifictoindividualexistingfilesystems,theimplementation variousrequestsizesandoffsets.TofairlydemonstrateWS-
ofdata-accessmechanismandOTflushrequiresengineering Bufferperformance,wefirstdisablepageflushingforallfile
effortstocarefullyintegrateWSBufferintothelogicbetween systemsandprovidesufficientmemory.
thefilesystemandthepagecache. Full-pagewriteperformance.WeusetheFIObenchmark
Additionally,theWSBufferprototypecanoffersignificant withasinglethreadtoperformrandomfull-pagewriteswith
performanceimprovementstoXFSwiththebestbufferedI/O offsetsalignedtoscrap-pageboundary,andmeasuretheav-
performance,detailedin§4.Filesystemswithlowerbuffered eragewritelatency.AsshowninFigure8(a),theWSBuffer
I/OperformancecanbenefitmorefromWSBuffer. performanceis1.03×-3.29×higherthanthatofthebaseline
ycnetaL
dezilamroN sμ76.1 sμ64.4 sμ91.61 sμ55.74 sμ04.19 sμ14.922 sμ99.233 sμ31.746
ycnetaL
dezilamroN
xx4411..1166 xx4400..3366 x08.28 x59.27 x51.92
sμ70.2
xx8877..1133 xx7799..7722 x76.83 x91.62 x89.31
sμ92.5
xx7711..2211 xx3399..99 x07.11 x00.21
sμ41.71 sμ33.95 sμ98.011 sμ68.332 sμ10.593 sμ58.157

<!-- PAGE 10 -->
XFS XFS-Direct I/O XFS-AutoIO WSBuffer 5 EXT4 F2FS BTRFS XFS SC-XFS WSBuffer
30 80
4
60
3 20 40 2 10
20
1
0 0 12345678910 12 14 16 0 12345678910 12 14 16
4KB 16KB 64KB 256KB512KB 1MB 2MB 4MB
User Threads User Threads
Write Request Size (±10%) (a) FIOresults (b) Fileserverresults

<details>
<summary>Surrounding context</summary>

<!-- PAGE 9 -->
EXT4 F2FS BTRFS XFS ScaleCache-XFS WSBuffer
4 8
3 6
2 4
1 2
0 0
4KB 16KB 64KB 256KB 512KB 1MB 2MB 4MB 4KB 16KB 64KB 256KB 512KB 1MB 2MB 4MB
Write Request Size Average Write Request Size (±10%)
(a) Full-pagewrites (b) Partial-pagewrites
Figure8:Averagewritelatencyoffilesystemsunderdifferentwriteoffsetsandsizes.
3.6 Implementation 4 Evaluation
WSBufferImplementation.WeimplementedaWSBuffer Inthissection,weevaluatetheefficacyofWSBufferundera
prototype on XFS [58] with ~4500 lines of code (LoC) in widevarietyofworkloadsandreal-worldapplications.
Linuxkernel6.8forevaluation.TheWSBufferprototypewith
4.1 ExperimentalSetup
XFSiscompiledasakernelfilesystemmodule.Theinter-
actionlogicbetweenthescrapbufferandthefilesystemis Environment.OurevaluationmachinehastwoIntelXeon
similartothatofpagecacheandthefilesystem.Therefore, Gold6348processors(2.60GHz,28CPUs)and256GBof
introducingtheWSBufferarchitecturedoesnotcompromise DDR4DRAM.Forstorage,themachinehas8PCIe4.0Sam-
theintegrityofthefilesystem.Allfileaccessesviabuffered sung990PROSSDs[51],with7GB/sreadand6.9GB/swrite
I/OarehandledbyWSBufferdataaccessmechanism(§3.3), bandwidths.WeconfiguretheseSSDsasRAID0usingLinux
whichisimplementedinthereadandwritefunctions.WS- softwareRAID(mdRAID[3])andusethedefaultstripesize
Bufferimplementsseveralnewfunctionsforthescrapbuffer (512KB)forevaluation.WerunmostexperimentsonUbuntu
structure(§3.2),OTflush(§3.4)andconcurrentpageman- 22.04LTSwithLinuxkernel6.8,exceptforScaleCache[45],
agement(§3.5

</details>

---

### Figure 9 (Page 10) ![fig-09](figures/fig-09.png)

**Caption:** ComparisonwithdirectI/OandhybridI/O.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
XFS XFS-Direct I/O XFS-AutoIO WSBuffer 5 EXT4 F2FS BTRFS XFS SC-XFS WSBuffer
30 80
4
60
3 20 40 2 10
20
1
0 0 12345678910 12 14 16 0 12345678910 12 14 16
4KB 16KB 64KB 256KB512KB 1MB 2MB 4MB
User Threads User Threads
Write Request Size (±10%) (a) FIOresults (b) Fileserverresults
Figure9:ComparisonwithdirectI/OandhybridI/O.
Figure10:Multi-threadedperformance.(a)Randomwrites
filesystems.Forwritessmallerthan1MB,WSBufferutilizes withbsrange=4k-4m.(b)Fileserverloadwithread/write=1/2.
thescrapbuffertobufferallwrites.Theperformanceadvan-
Multi-threaded performance. Further,we use the FIO
tage(1.03×-2.84×)ofWSBufferstemsfromthedesignsof
benchmarkwithrandomwriteswhosesizerangesfrom4KB
batchallocationanddatalayoutformatof32scrap-pagesin
to4MB(i.e.,bsrange=4k-4m)toevaluatethemulti-threaded
batch,and the large-size page management of scrap-pages
writeperformanceofWSBuffer.AsshowninFigure10(a),
(§3.2).Thesedesignsreducethenumberofmemoryalloca-
WSBuffer exhibits a faster throughput growth with the in-
tionsandimprovetheefficiencyofmemorycopying(dueto
crease of thread count,and its throughput is 1.21×-3.91×
morecontinuous-addresscopying)andpageindexing(dueto
higherthanthatofthebaselinefilesystems.Wefurtheruse
smallerindexstructure).Forwritesgreaterthanorequalto
theFileserverworkloadwithread/write=1/2[59](detailedin
1MB,WSBuffersendsallwritestoSSDs,anditsperformance
Table1),toevaluatethemulti-threadedmixedreadandwrite
is1.14×-3.29×thatofthebaselinefilesystems.Thisdemon-
perf

</details>

---

### Figure 10 (Page 10) ![fig-10](figures/fig-10.png)

**Caption:** Multi-threadedperformance.(a)Randomwrites
filesystems.Forwritessmallerthan1MB,WSBufferutilizes withbsrange=4k-4m.(b)Fileserverloadwithread/write=1/2.
thescrapbuffertobufferallwrites.Theperformanceadvan-
Multi-threaded performance. Further,we use the FIO
tage(1.03×-2.84×)ofWSBufferstemsfromthedesignsof
benchmarkwithrandomwriteswhosesizerangesfrom4KB
batchallocationanddatalayoutformatof32scrap-pagesin
to4MB(i.e.,bsrange=4k-4m)toevaluatethemulti-threaded
batch,and the large-size page management of scrap-pages
writeperformanceofWSBuffer.AsshowninFigure10(a),
(§3.2).Thesedesignsreducethenumberofmemoryalloca-
WSBuffer exhibits a faster throughput growth with the in-
tionsandimprovetheefficiencyofmemorycopying(dueto
crease of thread count,and its throughput is 1.21×-3.91×
morecontinuous-addresscopying)andpageindexing(dueto
higherthanthatofthebaselinefilesystems.Wefurtheruse
smallerindexstructure).Forwritesgreaterthanorequalto
theFileserverworkloadwithread/write=1/2[59](detailedin
1MB,WSBuffersendsallwritestoSSDs,anditsperformance

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
XFS XFS-Direct I/O XFS-AutoIO WSBuffer 5 EXT4 F2FS BTRFS XFS SC-XFS WSBuffer
30 80
4
60
3 20 40 2 10
20
1
0 0 12345678910 12 14 16 0 12345678910 12 14 16
4KB 16KB 64KB 256KB512KB 1MB 2MB 4MB
User Threads User Threads
Write Request Size (±10%) (a) FIOresults (b) Fileserverresults
Figure9:ComparisonwithdirectI/OandhybridI/O.
Figure10:Multi-threadedperformance.(a)Randomwrites
filesystems.Forwritessmallerthan1MB,WSBufferutilizes withbsrange=4k-4m.(b)Fileserverloadwithread/write=1/2.
thescrapbuffertobufferallwrites.Theperformanceadvan-
Multi-threaded performance. Further,we use the FIO
tage(1.03×-2.84×)ofWSBufferstemsfromthedesignsof
benchmarkwithrandomwriteswhosesizerangesfrom4KB
batchallocationanddatalayoutformatof32scrap-pagesin
to4MB(i.e.,bsrange=4k-4m)toevaluatethemulti-threaded
batch,and the large-size page management of scrap-pages
writeperformanceofWSBuffer.AsshowninFigure10(a),
(§3.2).Thesedesignsreducethenumberofmemoryalloca-
WSBuffer exhibits a faster throughput growth with the in-
tionsandimprovetheefficiencyofmemorycopying(dueto
crease of thread count,and its throughput is 1.21×-3.91×
morecontinuous-addresscopying)andpageindexing(dueto
higherthanthatofthebaselinefilesystems.Wefurtheruse
smallerindexstructure).Forwritesgreaterthanorequalto
theFileserverworkloadwithread/write=1/2[59](detailedin
1MB,WSBuffersendsallwritestoSSDs,anditsperformance
Table1),toevaluatethemulti-threadedmixedreadandwrite
is1.14×-3.29×thatofthebaselinefilesystems.Thisdemon-
perf

</details>

---

### Figure 10 (Page 10) ![fig-10](figures/fig-10.png)

**Caption:** (b),WS-
strates that WSBuffereffectively exploits the performance
Bufferoutperformsthebaselinefilesystemsby1.19×-2.51×
potentialsofSSDstoaccelerateforegroundwrites(C1).
inthroughput.ThesefurtherdemonstratethatWSBufferef-
Partial-pagewriteperformance.Similarly,Figure8(b)
fectivelyexploitsSSDperformance,especiallybandwidth,to
showstheaveragewritelatencyofpartial-pagewriteswith
enhancebufferedI/Operformance(C1).Inaddition,thepeak
diverseoffsetsandsize±10%.TheWSBufferperformance
throughputofWSBufferismainlyconstrainedbythetotal
is1.70×-82.80×higherthanthatofthebaselinefilesystems.
SSDbandwidth(about55GB/s)andtheunavoidablememory
Forwritessmallerthan1MB,WSBufferexhibitssignificant
copy,i.e.,copying the alignedpartofa write requestfrom
performanceadvantages(2.11×-82.80×)overthebaseline
the(unaligned)userbuffertothein-kerneladdress-aligned
filesystems,demonstratingWSBuffer’sabilitytoremovethe
memory-spaceforsubmit_bio().IncreasingthetotalSSD
read-before-writepenaltyofpartial-pagewrites(C3)viathe
bandwidthorenhancingtheefficiencyofmemorycopying
scrapbuffer(§3.2).For1MB,2MB,and4MBwrites,inWS-
candirectlyimprovethepeakthroughputofWSBuffer.
Buffer,respectively32.4%,82.3%,and91.1%ofthedataare
Reads.Forread-onlyworkloads,theperformanceofWS-
directlywrittenintotheSSDs,whileachieving1.70×-4.06×
BufferandXFSisalmostidentical,asWSBufferretainsthe
performance advantages over the baselines,demonstrating
original read process of page cache. Figure 10 (b) demon-
WSBuffer’scapabilitytoovercomeC1andC3.
stratesthatWSBufferperformswell(upto2.51×)underthe
ComparisonwithdirectI/OandhybridI/O.Toanswer workloadwitharead-writeratioof1:2.Wewillfurtherassess
the natural question of what the effect of using direct I/O WSBufferunderread-heavyworkloadsin§4.3and§4.4.
onlyorthehybriddirect-bufferedI/Ois,weuseaFIO-like
benchmark to perform random write experiments to com- 4.3 Macrobenchmark
pare WSBuffer with XFS-direct I/O (direct I/O only) and Inthissection,weuseFilebench[59]withthreerepresentative
XFS-AutoIO(hybridI/O).Weuse1MBastherequest-size workloadsofFileserver,WebproxyandVarmailtoevaluate
threshold for XFS-AutoIO. We use the read-modify-write theoverallperformanceofWSBufferundermixedreadsand
(RMW)process[55,73]toexecuteI/OsforXFS-directI/O, writes of metadata and file data. Table 1 summarizes the
i.e.,readingthecorrespondingunalignedpagesfromSSDs, characteristicsofthesethreeworkloads.
thenupdatingtheuserbuffer,andfinallywritingthealigned
4.3.1 EvaluationunderSufficientMemorySupply
data ofthe userbufferto SSDs. As shown in Figure 9,the
WSBufferperformanceis1.59×-231.28×higherthan that First,weevaluateWSBufferundersufficientmemorywith
ofthebaselines.BecauseXFS-directI/Osuffersfromslow pageflushingdisabled. Figure11showsthethroughputre-
andunavoidableRMWsinallcasesandXFS-AutoIOsuffers sultsofasinglethreadand16threads(atthispoint,theper-
fromslowpartial-pagewritesforsmall-writecasesandslow formanceofthesefilesystemshasreachedtheirpeaks).
RMWs for large-write cases. This demonstrates that even Fileserver.WSBufferoutperformsthebaselinefilesystems
without considering the additional programming costs,the by1.23×-2.51×inthroughputforthewrite-heavyFileserver.
performanceofexistingsolutionsthatbypasspagecacheis XFSrankssecondonlytoWSBufferandsignificantlyoutper-
stillinferiortoWSBuffer. formsotherbaselinefilesystemsduetoitsvariousoptimiza-
ycnetaL
dezilamroN
x86.141 x82.132 x86.141
sμ51.1
x83.55 x62.77 x83.55
sμ64.3
x76.21 x76.81 x76.21
sμ30.21
x85.6 x03.01 x85.6
sμ52.44
x34.6
sμ46.48 sμ08.771 sμ07.333 sμ80.736
)s/BG(
tuphguorhT s/spoK

<!-- PAGE 11 -->

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
XFS XFS-Direct I/O XFS-AutoIO WSBuffer 5 EXT4 F2FS BTRFS XFS SC-XFS WSBuffer
30 80
4
60
3 20 40 2 10
20
1
0 0 12345678910 12 14 16 0 12345678910 12 14 16
4KB 16KB 64KB 256KB512KB 1MB 2MB 4MB
User Threads User Threads
Write Request Size (±10%) (a) FIOresults (b) Fileserverresults
Figure9:ComparisonwithdirectI/OandhybridI/O.
Figure10:Multi-threadedperformance.(a)Randomwrites
filesystems.Forwritessmallerthan1MB,WSBufferutilizes withbsrange=4k-4m.(b)Fileserverloadwithread/write=1/2.
thescrapbuffertobufferallwrites.Theperformanceadvan-
Multi-threaded performance. Further,we use the FIO
tage(1.03×-2.84×)ofWSBufferstemsfromthedesignsof
benchmarkwithrandomwriteswhosesizerangesfrom4KB
batchallocationanddatalayoutformatof32scrap-pagesin
to4MB(i.e.,bsrange=4k-4m)toevaluatethemulti-threaded
batch,and the large-size page management of scrap-pages
writeperformanceofWSBuffer.AsshowninFigure10(a),
(§3.2).Thesedesignsreducethenumberofmemoryalloca-
WSBuffer exhibits a faster throughput growth with the in-
tionsandimprovetheefficiencyofmemorycopying(dueto
crease of thread count,and its throughput is 1.21×-3.91×
morecontinuous-addresscopying)andpageindexing(dueto
higherthanthatofthebaselinefilesystems.Wefurtheruse
smallerindexstructure).Forwritesgreaterthanorequalto
theFileserverworkloadwithread/write=1/2[59](detailedin
1MB,WSBuffersendsallwritestoSSDs,anditsperformance
Table1),toevaluatethemulti-threadedmixedreadandwrite
is1.14×-3.29×thatofthebaselinefilesystems.Thisdemon-
perf

</details>

---

### Figure 11 (Page 11) ![fig-11](figures/fig-11.png)

**Caption:** Filebenchthroughputsunderunlimitedmemory. 0 0
10 20 50 10 20 50
Memory Supply (%) Memory Supply (%)
tionsforbothmetadataanddataaccesses.Thisdemonstrates (c) Read-heavyWebproxy:1thread (d) Webproxy:16threads
thattheperformanceadvantageofWSBufferremainssignifi- Figure12:Filebenchthroughputsunderlimitedmemory.
cantundermixedmetadataanddataaccesseswithoutreducing
ofWSBuffer,therateofmemoryconsumptionbypartially
theefficiencyoffilesystemmetadataoperations.
bufferedforegroundwritesstillsurpassesthespeedatwhich
Webproxy.Inread-heavyWebproxy,WSBufferisslightly
OTflushreleasesmemory.Therefore,asthememorysupply
inferiortoXFSandsignificantlyoutperformsotherbaseline
increases,theperformanceofWSBuffercontinuestoincrease.
filesystemsby1.08×-1.65×inthroughput.Thisisattributed
Moreover,enablingmoreOTflushthreadscanacceleratepage
to the increasing usage of scrap pages due to the disabled
flushingtofurtherenhanceWSBufferperformance.
pageflushing(i.e.,OTflush§3.4),whichresultsinfrequent
Webproxy.Figure12(c)(d)showthat,even underread-
twicepageindexing(i.e.,lookingupSXArrayfirstandthen
heavyworkloads,WSBufferoutperformsthebaselinefilesys-
XArray)andtwicetreestructureupdates.EnablingOTflush
temsby1.07×-4.37×inthroughput.Thebaselinefilesystems
can mitigate this issue,and the more OTflush threads,the
underread-heavyWebproxysufferfromlesslockcontention
closertheperformanceofWSBufferapproachesthatofXFS.
(§2.3.2)comparedtounderFileserver,especiallyXFS,which
Varmail.WSBufferoutperformsthebaselinefilesystems
fullybenefitsfrombatchpageallocationandflushingoffered
by 1.06×-2.84× in throughput for the metadata-intensive
byfolio[14,63].TheperformanceadvantageofWSBuffer
Varmail. In these file systems,more than 60% of the time
stemsfromtwofactors.1)WSBuffer’ssignificantsavingsin
isspentonfsyncoperations.Forfsync()calls,WSBuffer
memoryusedforwritesfreeupmorememoryforpagecache
achievesfasterpagelocating,bioassembly,andpageflushing
toacceleratereads,whichisespeciallysignificantforthe10%
due to the large scrap-page granularity (§ 3.2), as well as
and20%cases.2)WSBuffer’sconcurrentpagemanagement
moreefficientpage-statemaintenance(§3.5),especiallyfor
furtherminimizesthelockcontention.Therefore,WSBuffer
multipleuserthreads.F2FSrankssecondonlytoWSBuffer
canenablemorememoryforreadsundermemorypressure.
andsignificantlyoutperformsotherbaselinefilesystemsdue
toitsmultipleoptimizationsforfsync[2,34,72].
4.4 Real-WorldApplications
4.3.2 EvaluationunderLimitedMemorySupply Inthissection,weevaluatetheWSBufferperformanceunder
Then,weusedata-intensiveFileserverandWebproxytoeval- threereal-worldrepresentativeapplications:key-valuestore
uateWSBufferunderlimitedmemorysupplyandenabling [19],graphprocessing[78],andscientificcomputing[17].
pageflushingforallfilesystems.Forafaircomparison,we Key-value store. We use LevelDB [19] as a representa-
onlyenabletwoOTflushthreads,oneforStage-1andtheother tive key-value store,and utilize YCSB [13] as a workload
forStage-2.ScaleCache-XFSisunabletorununderstrictly generator. We set the SSTable size to 64MB to follow the
limitedmemorysupply.WewillfurtherevaluateScaleCache- recommendedconfiguration[16].Weset1million,3million
XFSunderlessstrictlylimitedmemorysupplyin(§4.4).
EXT4 F2FS BTRFS XFS ScaleCache-XFS WSBuffer
Fileserver.Figure12(a)(b)showthatWSBuffersignifi- 2.0
2.0 cantlyoutperformsthebaselinefilesystemsby1.23×-4.48× 1.5
1.5 inthroughput.ThisdemonstratesthatWSBuffereffectively
1.0
improvesbufferedI/Operformanceunderheavywritesand 1.0
limited memory supply (C1 and C2) by utilizing buffer- 0.5 0.5
minimized data access mechanism (§ 3.3) to reduce mem- 0.0 0.0
1 Million 3 Million 5 Million 1 Million 3 Million 5 Million
oryfootprintandusingOTflush(§3.4)andconcurrentpage Number of operations Number of operations
management(§3.5)toachievefluentdirty-dataflushingand (a) RunA (b) RunF

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
Table1:Filebenchworkloadcharacteristics.
EXT4 F2FS BTRFS XFS WSBuffer
Workload #Files Avg.Filesize Avg.I/Osize(r/w) Threads R/W 15 60
Fileserver 10K 2MB 2MB/1MB 1/16 1:2 12 50
Webproxy 10K 2MB 2MB/1MB 1/16 5:1 9 40
Varmail 10K 1MB 1MB/64KB 1/16 1:1 6 30
20
EXT4 F2FS BTRFS XFS ScaleCache-XFS WSBuffer 3 10
3.0 2.5 0 0
2.5 2.0 10 Memory 2 S0 upply (%) 50 10 Memory 2 S0 upply (%) 50 2.0 1.5 (a) Write-heavyFileserver:1thread (b) Fileserver:16threads 1.5 30 240
1.0 1.0 25
180
0.5 0.5 20
15 120
0.0 0.0
FileserverWebproxy Varmail FileserverWebproxy Varmail 10
(a) 1thread (b) 16threads 5 60
Figure11:Filebenchthroughputsunderunlimitedmemory. 0 0
10 20 50 10 20 50
Memory Supply (%) Memory Supply (%)
tionsforbothmetadataanddataaccesses.Thisdemonstrates (c) Read-heavyWebproxy:1thread (d) Webproxy:16threads
thattheperformanceadvantageofWSBufferremainssignifi- Figure12:Filebenchthroughputsunderlimitedmemory.
cantundermixedmetadataanddataaccesseswithoutreducing
ofWSBuffer,therateofmemoryconsumptionbypartially
theefficiencyoffilesystemmetadataoperations.
bufferedforegroundwritesstillsurpassesthespeedatwhich
Webproxy.Inread-heavyWebproxy,WSBufferisslightly
OTflushreleasesmemory.Therefore,asthememorysupply
inferiortoXFSandsignificantlyoutperformsotherbaseline
increases,theperformanceofWSBuffercontinuestoincrease.
filesystemsby1.08×-1.65×inthroughput.Thisisattributed
Moreover,enablingmoreOTflushthreadscanacceleratepage
to the increasing usage of scrap pages due to the disabled
f

</details>

---

### Figure 13 (Page 11) ![fig-13](figures/fig-13.png)

**Caption:** YCSB+Leveldbthroughputs.
minimize the lock contention. Due to the high throughput
SPO dezilamroN s/spoK 66.6 s/spoK 97.52 s/spoK 99.0 SPO dezilamroN s/spoK 40.55 s/spoK 00.332 s/spoK 69.8
s/spoK
s/spoK
SPO
dezilamroN
s/spoK
20.952
s/spoK
27.302
s/spoK
70.581
s/spoK
s/spoK
SPO
dezilamroN
s/spoK
67.861
s/spoK
76.921
s/spoK
99.221

<!-- PAGE 12 -->

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
Table1:Filebenchworkloadcharacteristics.
EXT4 F2FS BTRFS XFS WSBuffer
Workload #Files Avg.Filesize Avg.I/Osize(r/w) Threads R/W 15 60
Fileserver 10K 2MB 2MB/1MB 1/16 1:2 12 50
Webproxy 10K 2MB 2MB/1MB 1/16 5:1 9 40
Varmail 10K 1MB 1MB/64KB 1/16 1:1 6 30
20
EXT4 F2FS BTRFS XFS ScaleCache-XFS WSBuffer 3 10
3.0 2.5 0 0
2.5 2.0 10 Memory 2 S0 upply (%) 50 10 Memory 2 S0 upply (%) 50 2.0 1.5 (a) Write-heavyFileserver:1thread (b) Fileserver:16threads 1.5 30 240
1.0 1.0 25
180
0.5 0.5 20
15 120
0.0 0.0
FileserverWebproxy Varmail FileserverWebproxy Varmail 10
(a) 1thread (b) 16threads 5 60
Figure11:Filebenchthroughputsunderunlimitedmemory. 0 0
10 20 50 10 20 50
Memory Supply (%) Memory Supply (%)
tionsforbothmetadataanddataaccesses.Thisdemonstrates (c) Read-heavyWebproxy:1thread (d) Webproxy:16threads
thattheperformanceadvantageofWSBufferremainssignifi- Figure12:Filebenchthroughputsunderlimitedmemory.
cantundermixedmetadataanddataaccesseswithoutreducing
ofWSBuffer,therateofmemoryconsumptionbypartially
theefficiencyoffilesystemmetadataoperations.
bufferedforegroundwritesstillsurpassesthespeedatwhich
Webproxy.Inread-heavyWebproxy,WSBufferisslightly
OTflushreleasesmemory.Therefore,asthememorysupply
inferiortoXFSandsignificantlyoutperformsotherbaseline
increases,theperformanceofWSBuffercontinuestoincrease.
filesystemsby1.08×-1.65×inthroughput.Thisisattributed
Moreover,enablingmoreOTflushthreadscanacceleratepage
to the increasing usage of scrap pages due to the disabled
f

</details>

---

### Figure 15 (Page 12) ![fig-15](figures/fig-15.png)

**Caption:** TheloadcharacteristicsandresultsofNek5000.
1.5
1.0 Table3:AverageCPUutilization.Performingrandomwrites
0.5 ofsizerangingfrom4KBto4MBundersufficientmemory.
0.0 Thenumberofthreads
LiveJournal Twitter Friendster
FileSystems 1 2 4 8 16

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Table2:Workloadcharacteristicsofgraphprocessing.
Dataset |V| |E| Da St ia zeset Writes Reads oN fu wm rb ite er s N ofu rm eab de sr 679 050 KKK 84533 R 5e 4a 9d
61
Write 89 E F2X FT S4 B XFT SRFS S WC S- BX uFS ffer
LiveJournal 4.85M 69.0M 539MB 1.8GB 13.1GB 14402 773 7
Twitter 61.6M 1.5B 11.5GB 35.4GB 18.8GB 34577 5582 45K 32136 6
30K 5
Friendster 68.3M
E
F2 2X. FT6 SB
4
28.2GB
B XFT
SR8 F6 S.8GB 67.2
S
WG cB
Sa Ble uC
f6
fa
e7 c0 rh6 e7 -9
XFS
10072 15K
0 8 00
-1KB
1K1
B46 -0 10
0
10
K 0B
K4
B43 -0 10
0
15
0 0K
0B4
KB-1 1M
MB3
B2 -0 10 106
0M
MB0
B-100MB
01234
2.0 (a) I/Orequestsizedistribution. (b) Nek5000throughputs.
Figure15:TheloadcharacteristicsandresultsofNek5000.
1.5
1.0 Table3:AverageCPUutilization.Performingrandomwrites
0.5 ofsizerangingfrom4KBto4MBundersufficientmemory.
0.0 Thenumberofthreads
LiveJournal Twitter Friendster
FileSystems 1 2 4 8 16
Figure14:Fileoperationspersecondofgraphprocessing.
XFS 78.79% 166.67% 324.54% 644.12% 1417.65%
and5millionrecordandoperationcountswithan1KBrecord ScaleCache-XFS 87.88% 178.79% 353.52% 732.39% 1475.65%
WSBuffer 76.30% 154.55% 253.06% 541.18% 1273.53%
sizerespectivelyforevaluation.Wedisablepageflushingand
providesufficientmemorysupplyforafaircomparison. WSBufferandoutperformsotherbaselines,becauseitreduces
Figure 13 shows the results of YCSB workload RunA the lock contention between foreground writes and back-
(50%/50% read/write) and RunF (read/read-modify-write) groundflushing.However,thecostlypagecaching

</details>

---

### Figure 14 (Page 12) ![fig-14](figures/fig-14.png)

**Caption:** Fileoperationspersecondofgraphprocessing.
XFS 78.79% 166.67% 324.54% 644.12% 1417.65%
and5millionrecordandoperationcountswithan1KBrecord ScaleCache-XFS 87.88% 178.79% 353.52% 732.39% 1475.65%
WSBuffer 76.30% 154.55% 253.06% 541.18% 1273.53%
sizerespectivelyforevaluation.Wedisablepageflushingand
providesufficientmemorysupplyforafaircomparison. WSBufferandoutperformsotherbaselines,becauseitreduces

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Table2:Workloadcharacteristicsofgraphprocessing.
Dataset |V| |E| Da St ia zeset Writes Reads oN fu wm rb ite er s N ofu rm eab de sr 679 050 KKK 84533 R 5e 4a 9d
61
Write 89 E F2X FT S4 B XFT SRFS S WC S- BX uFS ffer
LiveJournal 4.85M 69.0M 539MB 1.8GB 13.1GB 14402 773 7
Twitter 61.6M 1.5B 11.5GB 35.4GB 18.8GB 34577 5582 45K 32136 6
30K 5
Friendster 68.3M
E
F2 2X. FT6 SB
4
28.2GB
B XFT
SR8 F6 S.8GB 67.2
S
WG cB
Sa Ble uC
f6
fa
e7 c0 rh6 e7 -9
XFS
10072 15K
0 8 00
-1KB
1K1
B46 -0 10
0
10
K 0B
K4
B43 -0 10
0
15
0 0K
0B4
KB-1 1M
MB3
B2 -0 10 106
0M
MB0
B-100MB
01234
2.0 (a) I/Orequestsizedistribution. (b) Nek5000throughputs.
Figure15:TheloadcharacteristicsandresultsofNek5000.
1.5
1.0 Table3:AverageCPUutilization.Performingrandomwrites
0.5 ofsizerangingfrom4KBto4MBundersufficientmemory.
0.0 Thenumberofthreads
LiveJournal Twitter Friendster
FileSystems 1 2 4 8 16
Figure14:Fileoperationspersecondofgraphprocessing.
XFS 78.79% 166.67% 324.54% 644.12% 1417.65%
and5millionrecordandoperationcountswithan1KBrecord ScaleCache-XFS 87.88% 178.79% 353.52% 732.39% 1475.65%
WSBuffer 76.30% 154.55% 253.06% 541.18% 1273.53%
sizerespectivelyforevaluation.Wedisablepageflushingand
providesufficientmemorysupplyforafaircomparison. WSBufferandoutperformsotherbaselines,becauseitreduces
Figure 13 shows the results of YCSB workload RunA the lock contention between foreground writes and back-
(50%/50% read/write) and RunF (read/read-modify-write) groundflushing.However,thecostlypagecaching

</details>

---

### Figure 13 (Page 12) ![fig-13](figures/fig-13.png)

**Caption:** shows the results of YCSB workload RunA the lock contention between foreground writes and back-
(50%/50% read/write) and RunF (read/read-modify-write) groundflushing.However,thecostlypagecachingoverused
on LevelDB. WSBuffer utilizes the scrap buffer to handle forbufferingallincomingwrites(C1)significantlylimitsits
thelargenumberofsmallaccessesandsendsthesmallnum- performance and prevents it from directly benefiting from
beroflarge andasynchronous compaction writes to SSDs. highSSDbandwidth.ThisdemonstratesthatWSBuffercan
Specifically,WSBufferachieves1.32×-2.02×higherperfor- beeffectivelyusedtoenhancetheperformanceofHPCappli-
mancethanthebaselinefilesystems.Thisdemonstratesthat cations,especiallyforhighlymemory-intensivescenarios.
theWSBufferarchitecturecanbeeffectivelyusedtoenhance
theperformanceofpopularkey-valuestoreapplications. 4.5 CPUUtilizationAnalysis
Graph processing. We employ GridGraph [78], which Here,wedetailtheCPUutilizationofWSBuffer.
isapplicationforprocessinglarge-scalegraphsonasingle WemeasuretheCPUutilizationofXFS,ScaleCache-XFS,
machine,toexecutethePagerank[18]algorithmunderthe andWSBufferunderdifferentthreadcounts.AsshowninTa-
Livejournal[57],Twitter[23],andFriendster[56] datasets ble3,WSBufferinduces3.2%to28.4%lowerCPUutilization
respectively,andrun20iterationsoneachgraph.Table2sum- thanbaselines.Thisislargelybecausemorethan80%ofthe
marizestheworkloadcharacteristics.Similarly,wedisable writtendatainWSBufferaresenttoSSDsdirectly,thereby
pageflushingandprovidesufficientmemorysupply. benefitingfromtheDMAtransferandsavingCPUresources.
Wemeasurethefileoperationspersecond(OPS).Asshown ThisalsodemonstratesthattheintroducedCPUoverheadof
inFigure14,WSBufferoutperformsthebaselinefilesystems WSBufferissmall,stemmingmainlyfrommaintainingdata
by1.09×-4.37×.TheperformanceadvantagesofWSBuffer structures,e.g.,scrap-pageheadersandOTflushQueues.
stem not only from writes but also from reads that are in-
directlyenhancedbythelargeandalignedwritepatternfor 4.6 MemoryConsumptionAnalysis
SSDs(§3.3).ThisdemonstratesthattheWSBufferarchitec- WediscussthememoryconsumptiondetailsofWSBuffer.
turecanbeeffectivelyusedtoenhancetheperformanceof Analysisofmicrobenchmarkwrites.Table4showsthe
applicationswithvariousmixturesofreadsandwritesand percentage of data written to memory of the baseline file
diverserequestsizesandoffsets. systemsandWSBufferwithdifferentrequest-sizethreshold,
Scientific computing. The Nek5000 application [17] is whichis1MB-sizedbydefault.Thebaselinefilesystemsuse
usedforcomputationalfluiddynamics,andweuseitasarep-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Table2:Workloadcharacteristicsofgraphprocessing.
Dataset |V| |E| Da St ia zeset Writes Reads oN fu wm rb ite er s N ofu rm eab de sr 679 050 KKK 84533 R 5e 4a 9d
61
Write 89 E F2X FT S4 B XFT SRFS S WC S- BX uFS ffer
LiveJournal 4.85M 69.0M 539MB 1.8GB 13.1GB 14402 773 7
Twitter 61.6M 1.5B 11.5GB 35.4GB 18.8GB 34577 5582 45K 32136 6
30K 5
Friendster 68.3M
E
F2 2X. FT6 SB
4
28.2GB
B XFT
SR8 F6 S.8GB 67.2
S
WG cB
Sa Ble uC
f6
fa
e7 c0 rh6 e7 -9
XFS
10072 15K
0 8 00
-1KB
1K1
B46 -0 10
0
10
K 0B
K4
B43 -0 10
0
15
0 0K
0B4
KB-1 1M
MB3
B2 -0 10 106
0M
MB0
B-100MB
01234
2.0 (a) I/Orequestsizedistribution. (b) Nek5000throughputs.
Figure15:TheloadcharacteristicsandresultsofNek5000.
1.5
1.0 Table3:AverageCPUutilization.Performingrandomwrites
0.5 ofsizerangingfrom4KBto4MBundersufficientmemory.
0.0 Thenumberofthreads
LiveJournal Twitter Friendster
FileSystems 1 2 4 8 16
Figure14:Fileoperationspersecondofgraphprocessing.
XFS 78.79% 166.67% 324.54% 644.12% 1417.65%
and5millionrecordandoperationcountswithan1KBrecord ScaleCache-XFS 87.88% 178.79% 353.52% 732.39% 1475.65%
WSBuffer 76.30% 154.55% 253.06% 541.18% 1273.53%
sizerespectivelyforevaluation.Wedisablepageflushingand
providesufficientmemorysupplyforafaircomparison. WSBufferandoutperformsotherbaselines,becauseitreduces
Figure 13 shows the results of YCSB workload RunA the lock contention between foreground writes and back-
(50%/50% read/write) and RunF (read/read-modify-write) groundflushing.However,thecostlypagecaching

</details>

---

### Figure 8 (Page 12) ![fig-08](figures/fig-08.png)

**Caption:** workloads.
resentativeHPCapplicationofscientificcomputing.Werun
aturbulencestatisticcalculationworkload[30],whichisused Baseline WSBuffer WSBuffer WSBuffer WSBuffer
filesystems threshold=1MB threshold=768KB threshold=512KB threshold=256KB
fornonlinearsimulationof3Dperiodicturbulentpipe.Inthis WriteSize Full-pagewrites:Thepercentageofdatawrittentomemory
<256KB 100% 100% 100% 100% 100%
experiment,Nek5000executes1,000timesteps(runningfor 256KB 100% 100% 100% 100% 0%
512KB 100% 100% 100% 0% 0%
about130minutes),andwritesabout585GBofdataintotal. 768KB 100% 100% 0% 0% 0%
1MB 100% 0% 0% 0% 0%

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Table2:Workloadcharacteristicsofgraphprocessing.
Dataset |V| |E| Da St ia zeset Writes Reads oN fu wm rb ite er s N ofu rm eab de sr 679 050 KKK 84533 R 5e 4a 9d
61
Write 89 E F2X FT S4 B XFT SRFS S WC S- BX uFS ffer
LiveJournal 4.85M 69.0M 539MB 1.8GB 13.1GB 14402 773 7
Twitter 61.6M 1.5B 11.5GB 35.4GB 18.8GB 34577 5582 45K 32136 6
30K 5
Friendster 68.3M
E
F2 2X. FT6 SB
4
28.2GB
B XFT
SR8 F6 S.8GB 67.2
S
WG cB
Sa Ble uC
f6
fa
e7 c0 rh6 e7 -9
XFS
10072 15K
0 8 00
-1KB
1K1
B46 -0 10
0
10
K 0B
K4
B43 -0 10
0
15
0 0K
0B4
KB-1 1M
MB3
B2 -0 10 106
0M
MB0
B-100MB
01234
2.0 (a) I/Orequestsizedistribution. (b) Nek5000throughputs.
Figure15:TheloadcharacteristicsandresultsofNek5000.
1.5
1.0 Table3:AverageCPUutilization.Performingrandomwrites
0.5 ofsizerangingfrom4KBto4MBundersufficientmemory.
0.0 Thenumberofthreads
LiveJournal Twitter Friendster
FileSystems 1 2 4 8 16
Figure14:Fileoperationspersecondofgraphprocessing.
XFS 78.79% 166.67% 324.54% 644.12% 1417.65%
and5millionrecordandoperationcountswithan1KBrecord ScaleCache-XFS 87.88% 178.79% 353.52% 732.39% 1475.65%
WSBuffer 76.30% 154.55% 253.06% 541.18% 1273.53%
sizerespectivelyforevaluation.Wedisablepageflushingand
providesufficientmemorysupplyforafaircomparison. WSBufferandoutperformsotherbaselines,becauseitreduces
Figure 13 shows the results of YCSB workload RunA the lock contention between foreground writes and back-
(50%/50% read/write) and RunF (read/read-modify-write) groundflushing.However,thecostlypagecaching

</details>

---

### Figure 15 (Page 12) ![fig-15](figures/fig-15.png)

**Caption:** (a)showstheworkload’sI/Orequestsizedistribu- 2MB 100% 0% 0% 0% 0%
4MB 100% 0% 0% 0% 0%
tion.Weprovideallthememoryofourevaluationmachine
WriteSize Partial-pagewrites:Thepercentageofdatawrittentomemory
(256GBintotal)toNek5000,andenablepageflushing. <256KB 100% 100% 100% 100% 100%
256KB 100% 100% 100% 100% 100%
WemeasuretheI/OthroughputofNek5000.Asshownin 512KB 100% 100% 100% 92.2% 65.5%
768KB 100% 100% 77.8% 45.2% 44.9%

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Table2:Workloadcharacteristicsofgraphprocessing.
Dataset |V| |E| Da St ia zeset Writes Reads oN fu wm rb ite er s N ofu rm eab de sr 679 050 KKK 84533 R 5e 4a 9d
61
Write 89 E F2X FT S4 B XFT SRFS S WC S- BX uFS ffer
LiveJournal 4.85M 69.0M 539MB 1.8GB 13.1GB 14402 773 7
Twitter 61.6M 1.5B 11.5GB 35.4GB 18.8GB 34577 5582 45K 32136 6
30K 5
Friendster 68.3M
E
F2 2X. FT6 SB
4
28.2GB
B XFT
SR8 F6 S.8GB 67.2
S
WG cB
Sa Ble uC
f6
fa
e7 c0 rh6 e7 -9
XFS
10072 15K
0 8 00
-1KB
1K1
B46 -0 10
0
10
K 0B
K4
B43 -0 10
0
15
0 0K
0B4
KB-1 1M
MB3
B2 -0 10 106
0M
MB0
B-100MB
01234
2.0 (a) I/Orequestsizedistribution. (b) Nek5000throughputs.
Figure15:TheloadcharacteristicsandresultsofNek5000.
1.5
1.0 Table3:AverageCPUutilization.Performingrandomwrites
0.5 ofsizerangingfrom4KBto4MBundersufficientmemory.
0.0 Thenumberofthreads
LiveJournal Twitter Friendster
FileSystems 1 2 4 8 16
Figure14:Fileoperationspersecondofgraphprocessing.
XFS 78.79% 166.67% 324.54% 644.12% 1417.65%
and5millionrecordandoperationcountswithan1KBrecord ScaleCache-XFS 87.88% 178.79% 353.52% 732.39% 1475.65%
WSBuffer 76.30% 154.55% 253.06% 541.18% 1273.53%
sizerespectivelyforevaluation.Wedisablepageflushingand
providesufficientmemorysupplyforafaircomparison. WSBufferandoutperformsotherbaselines,becauseitreduces
Figure 13 shows the results of YCSB workload RunA the lock contention between foreground writes and back-
(50%/50% read/write) and RunF (read/read-modify-write) groundflushing.However,thecostlypagecaching

</details>

---

### Figure 15 (Page 12) ![fig-15](figures/fig-15.png)

**Caption:** (b),WSBufferoutperforms the baseline file sys- 1MB 100% 67.6% 34.7% 34.2% 34.2%
2MB 100% 17.7% 17.7% 17.7% 17.7%
temsby1.74×-3.09×.ScaleCache-XFSrankssecondonlyto 4MB 100% 8.9% 8.9% 8.9% 8.9%
SPO
dezilamroN
s/spoK
99.5
s/spoK
78.1
s/spoK
42.71
snoitarepO
O/I
)s/BG(stuphguorhT

<!-- PAGE 13 -->

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Table2:Workloadcharacteristicsofgraphprocessing.
Dataset |V| |E| Da St ia zeset Writes Reads oN fu wm rb ite er s N ofu rm eab de sr 679 050 KKK 84533 R 5e 4a 9d
61
Write 89 E F2X FT S4 B XFT SRFS S WC S- BX uFS ffer
LiveJournal 4.85M 69.0M 539MB 1.8GB 13.1GB 14402 773 7
Twitter 61.6M 1.5B 11.5GB 35.4GB 18.8GB 34577 5582 45K 32136 6
30K 5
Friendster 68.3M
E
F2 2X. FT6 SB
4
28.2GB
B XFT
SR8 F6 S.8GB 67.2
S
WG cB
Sa Ble uC
f6
fa
e7 c0 rh6 e7 -9
XFS
10072 15K
0 8 00
-1KB
1K1
B46 -0 10
0
10
K 0B
K4
B43 -0 10
0
15
0 0K
0B4
KB-1 1M
MB3
B2 -0 10 106
0M
MB0
B-100MB
01234
2.0 (a) I/Orequestsizedistribution. (b) Nek5000throughputs.
Figure15:TheloadcharacteristicsandresultsofNek5000.
1.5
1.0 Table3:AverageCPUutilization.Performingrandomwrites
0.5 ofsizerangingfrom4KBto4MBundersufficientmemory.
0.0 Thenumberofthreads
LiveJournal Twitter Friendster
FileSystems 1 2 4 8 16
Figure14:Fileoperationspersecondofgraphprocessing.
XFS 78.79% 166.67% 324.54% 644.12% 1417.65%
and5millionrecordandoperationcountswithan1KBrecord ScaleCache-XFS 87.88% 178.79% 353.52% 732.39% 1475.65%
WSBuffer 76.30% 154.55% 253.06% 541.18% 1273.53%
sizerespectivelyforevaluation.Wedisablepageflushingand
providesufficientmemorysupplyforafaircomparison. WSBufferandoutperformsotherbaselines,becauseitreduces
Figure 13 shows the results of YCSB workload RunA the lock contention between foreground writes and back-
(50%/50% read/write) and RunF (read/read-modify-write) groundflushing.However,thecostlypagecaching

</details>

---

### Figure 16 (Page 13) ![fig-16](figures/fig-16.png)

**Caption:** (a)showstheWSBuffer
In addition to memory,NVM is also widely used forSSD
performanceunderdifferentRAIDstripesizes,indicatingthat
caching.AFCM[11]utilizesNVMtospeedupsynchroniza-
theperformanceadvantagesofWSBufferareindependentof
tionoperationsforSSDs.P2Cache[40]leveragesNVMto
theRAIDstripesize.
cache all write requests for underlying kernel file systems.
DifferentnumberofSSDs.Figure16(b)showsthatthe
Furthermore,some tiering file systems [32,47,66,76] use
WSBuffer performance improves with the increase in the
theupper-layerNVMsasacachetothelower-layerSSDsto
numberofSSDs,directlydemonstratingthatWSBuffereffec-
absorbmostworkloads.Inaddition,CSAL[77]leveragesa
tivelyutilizesthebandwidthofSSDs.Incomparison,theXFS
high-performanceSSDaswritebuffersforalarge-capacity
performancecannotbenefitfromincreasedSSDbandwidth.
QLCSSD.Incomparison,WSBufferfocusesonbufferedI/O
5 RelatedWorks whileitsinsightscanbeappliedtothesesystemsbasedona
hierarchicalarchitecture.
DifferentfromexistingsolutionsthatenhancebufferedI/Oby
eitheroptimizingorbypassingpagecache(detailedin§2.4),
6 Conclusion
WSBuffer,designedtofullyadapttohigh-bandwidthSSDs,
proactivelyleveragesSSDperformancetoenhancebuffered This paper identifies and analyzes the root causes for the
I/O.Next,wefurtherdiscussotherrelatedworks. failureofthecurrentbufferedI/Oarchitecturetoeffectively
utilizehigh-bandwidthSSDs.WefurtherproposeWSBuffer
XFS-1 thread XFS-16 threads to rearchitect the data path of buffered I/O to proactively
WSBuffer-1 thread WSBuffer-16 threads leverage SSD performance to enhance buffered I/O while
30 30
retaining all its advantages,achieving higher performance,
20 20
lessmemoryconsumption,andlowerCPUutilization.
10 10
0 6 4 K B 1 2 8 K B 2 5 6 K B 5 1 2 K B 1 M B 0 4 5 6 7 8 Acknowledgement
Stripe size The number of SSDs WethankourshepherdSarahNeuwirthandtheanonymous
(a) Variousstripesizes. (b) DifferentnumberofSSDs.
reviewersfortheirinsightfulcomments.Thisworkwassup-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
Table5:MemoryconsumptionofWSBufferwriteswithde- StorageI/Ostackoptimizations.Falcon[31]optimizes
faultthreshold=1MBunderreal-worldapplications. theblocklayerofstorageI/Ostackbyaper-driveI/Opro-
Evaluation Graphprocessing Scientificcomputing cessing to parallelize I/O serving. AIOS [35] presents an
Workload LiveJournal Twitter Friendster Nek5000
asynchronousstorageI/OstacktooverlapI/O-relatedCPU
Writememory
consumption(%) 0.59% 1.45% 0.34% 1.67% operations,andreducingthesojourntimeintheblocklayer.
λ-IO[70]presentsaunifiedI/Ostacktomanagebothcompu-
pagecachetohandleallwrites.ForWSBuffer,thelargerthe
tationandstorageresourcesacrossthehostandthedevice.In
thresholdvalue,themoredataiswrittentomemory.Never-
addition,someworksfocusonensuringthestorageorderwith
theless,WSBuffer sends most of large-write data to SSDs
lowoverheadforI/Ostack[28,65].Incomparison,WSBuffer
directly,thussignificantlyreducingmemoryconsumption.
focusesonrearchitectingthedatapathofbufferedI/O.
Analysis of real-world applications. For the KV store
ProactivelyexploitingSSDperformance.NHC[67]redi-
experiment,all foreground writes are buffered by memory
rects excess load to the underlying storage to proactively
due to small accesses. We focus on the graph processing
exploit the bandwidth of the lower layer in storage hierar-
andscientificcomputingapplications,asshowninTable5.
chies.OrchFS[73]utilizesNVMtoabsorbunalignedI/Os
Surprisingly,WSBuffer’sforegroundwritesconsumeonlya
andproactivelyexploitsS

</details>

---

### Table 1 (Page 10)

**Caption:** ),toevaluatethemulti-threadedmixedreadandwrite
is1.14×-3.29×thatofthebaselinefilesystems.Thisdemon-
performanceofWSBuffer.AsshowninFigure10(b),WS-
strates that WSBuffereffectively exploits the performance
Bufferoutperformsthebaselinefilesystemsby1.19×-2.51×
potentialsofSSDstoaccelerateforegroundwrites(C1).
inthroughput.ThesefurtherdemonstratethatWSBufferef-
Partial-pagewriteperformance.Similarly,Figure8(b)
fectivelyexploitsSSDperformance,especiallybandwidth,to
showstheaveragewritelatencyofpartial-pagewriteswith
enhancebufferedI/Operformance(C1).Inaddition,thepeak
diverseoffsetsandsize±10%.TheWSBufferperformance
throughputofWSBufferismainlyconstrainedbythetotal
is1.70×-82.80×higherthanthatofthebaselinefilesystems.
SSDbandwidth(about55GB/s)andtheunavoidablememory
Forwritessmallerthan1MB,WSBufferexhibitssignificant
copy,i.e.,copying the alignedpartofa write requestfrom
performanceadvantages(2.11×-82.80×)overthebaseline
the(unaligned)userbuffertothein-kerneladdress-aligned
filesystems,demonstratingWSBuffer’sabilitytoremovethe
memory-spaceforsubmit_bio().IncreasingthetotalSSD
read-before-writepenaltyofpartial-pagewrites(C3)viathe
bandwidthorenhancingtheefficiencyofmemorycopying
scrapbuffer(§3.2).For1MB,2MB,and4MBwrites,inWS-
candirectlyimprovethepeakthroughputofWSBuffer.
Buffer,respectively32.4%,82.3%,and91.1%ofthedataare
Reads.Forread-onlyworkloads,theperformanceofWS-
directlywrittenintotheSSDs,whileachieving1.70×-4.06×
BufferandXFSisalmostidentical,asWSBufferretainsthe
performance advantages over the baselines,demonstrating
original read process of page cache. Figure 10 (b) demon-
WSBuffer’scapabilitytoovercomeC1andC3.
stratesthatWSBufferperformswell(upto2.51×)underthe
ComparisonwithdirectI/OandhybridI/O.Toanswer workloadwitharead-writeratioof1:2.Wewillfurtherassess
the natural question of what the effect of using direct I/O WSBufferunderread-heavyworkloadsin§4.3and§4.4.
onlyorthehybriddirect-bufferedI/Ois,weuseaFIO-like
benchmark to perform random write experiments to com- 4.3 Macrobenchmark
pare WSBuffer with XFS-direct I/O (direct I/O only) and Inthissection,weuseFilebench[59]withthreerepresentative
XFS-AutoIO(hybridI/O).Weuse1MBastherequest-size workloadsofFileserver,WebproxyandVarmailtoevaluate
threshold for XFS-AutoIO. We use the read-modify-write theoverallperformanceofWSBufferundermixedreadsand
(RMW)process[55,73]toexecuteI/OsforXFS-directI/O, writes of metadata and file data. Table 1 summarizes the
i.e.,readingthecorrespondingunalignedpagesfromSSDs, characteristicsofthesethreeworkloads.
thenupdatingtheuserbuffer,andfinallywritingthealigned
4.3.1 EvaluationunderSufficientMemorySupply
data ofthe userbufferto SSDs. As shown in Figure 9,the
WSBufferperformanceis1.59×-231.28×higherthan that First,weevaluateWSBufferundersufficientmemorywith
ofthebaselines.BecauseXFS-directI/Osuffersfromslow pageflushingdisabled. Figure11showsthethroughputre-
andunavoidableRMWsinallcasesandXFS-AutoIOsuffers sultsofasinglethreadand16threads(atthispoint,theper-
fromslowpartial-pagewritesforsmall-writecasesandslow formanceofthesefilesystemshasreachedtheirpeaks).
RMWs for large-write cases. This demonstrates that even Fileserver.WSBufferoutperformsthebaselinefilesystems
without considering the additional programming costs,the by1.23×-2.51×inthroughputforthewrite-heavyFileserver.
performanceofexistingsolutionsthatbypasspagecacheis XFSrankssecondonlytoWSBufferandsignificantlyoutper-
stillinferiortoWSBuffer. formsotherbaselinefilesystemsduetoitsvariousoptimiza-
ycnetaL
dezilamroN
x86.141 x82.132 x86.141
sμ51.1
x83.55 x62.77 x83.55
sμ64.3
x76.21 x76.81 x76.21
sμ30.21
x85.6 x03.01 x85.6
sμ52.44
x34.6
sμ46.48 sμ08.771 sμ07.333 sμ80.736
)s/BG(
tuphguorhT s/spoK

<!-- PAGE 11 -->

---

### Table 1 (Page 11)

**Caption:** Filebenchworkloadcharacteristics.
EXT4 F2FS BTRFS XFS WSBuffer
Workload #Files Avg.Filesize Avg.I/Osize(r/w) Threads R/W 15 60
Fileserver 10K 2MB 2MB/1MB 1/16 1:2 12 50
Webproxy 10K 2MB 2MB/1MB 1/16 5:1 9 40
Varmail 10K 1MB 1MB/64KB 1/16 1:1 6 30
20
EXT4 F2FS BTRFS XFS ScaleCache-XFS WSBuffer 3 10
3.0 2.5 0 0
2.5 2.0 10 Memory 2 S0 upply (%) 50 10 Memory 2 S0 upply (%) 50 2.0 1.5 (a) Write-heavyFileserver:1thread (b) Fileserver:16threads 1.5 30 240
1.0 1.0 25
180
0.5 0.5 20
15 120
0.0 0.0
FileserverWebproxy Varmail FileserverWebproxy Varmail 10
(a) 1thread (b) 16threads 5 60

---

### Table 2 (Page 12)

**Caption:** Workloadcharacteristicsofgraphprocessing.
Dataset |V| |E| Da St ia zeset Writes Reads oN fu wm rb ite er s N ofu rm eab de sr 679 050 KKK 84533 R 5e 4a 9d
61
Write 89 E F2X FT S4 B XFT SRFS S WC S- BX uFS ffer
LiveJournal 4.85M 69.0M 539MB 1.8GB 13.1GB 14402 773 7
Twitter 61.6M 1.5B 11.5GB 35.4GB 18.8GB 34577 5582 45K 32136 6
30K 5
Friendster 68.3M
E
F2 2X. FT6 SB
4
28.2GB
B XFT
SR8 F6 S.8GB 67.2
S
WG cB
Sa Ble uC
f6
fa
e7 c0 rh6 e7 -9
XFS
10072 15K
0 8 00
-1KB
1K1
B46 -0 10
0
10
K 0B
K4
B43 -0 10
0
15
0 0K
0B4
KB-1 1M
MB3
B2 -0 10 106
0M
MB0
B-100MB
01234
2.0 (a) I/Orequestsizedistribution. (b) Nek5000throughputs.

---

### Table 3 (Page 12)

**Caption:** AverageCPUutilization.Performingrandomwrites
0.5 ofsizerangingfrom4KBto4MBundersufficientmemory.
0.0 Thenumberofthreads
LiveJournal Twitter Friendster
FileSystems 1 2 4 8 16

---

### Table 2 (Page 12)

**Caption:** sum- thanbaselines.Thisislargelybecausemorethan80%ofthe
marizestheworkloadcharacteristics.Similarly,wedisable writtendatainWSBufferaresenttoSSDsdirectly,thereby
pageflushingandprovidesufficientmemorysupply. benefitingfromtheDMAtransferandsavingCPUresources.
Wemeasurethefileoperationspersecond(OPS).Asshown ThisalsodemonstratesthattheintroducedCPUoverheadof
inFigure14,WSBufferoutperformsthebaselinefilesystems WSBufferissmall,stemmingmainlyfrommaintainingdata
by1.09×-4.37×.TheperformanceadvantagesofWSBuffer structures,e.g.,scrap-pageheadersandOTflushQueues.
stem not only from writes but also from reads that are in-
directlyenhancedbythelargeandalignedwritepatternfor 4.6 MemoryConsumptionAnalysis
SSDs(§3.3).ThisdemonstratesthattheWSBufferarchitec- WediscussthememoryconsumptiondetailsofWSBuffer.
turecanbeeffectivelyusedtoenhancetheperformanceof Analysisofmicrobenchmarkwrites.Table4showsthe
applicationswithvariousmixturesofreadsandwritesand percentage of data written to memory of the baseline file
diverserequestsizesandoffsets. systemsandWSBufferwithdifferentrequest-sizethreshold,
Scientific computing. The Nek5000 application [17] is whichis1MB-sizedbydefault.Thebaselinefilesystemsuse
usedforcomputationalfluiddynamics,andweuseitasarep-

---

### Table 4 (Page 12)

**Caption:** MemoryconsumptionunderFigure8workloads.
resentativeHPCapplicationofscientificcomputing.Werun
aturbulencestatisticcalculationworkload[30],whichisused Baseline WSBuffer WSBuffer WSBuffer WSBuffer
filesystems threshold=1MB threshold=768KB threshold=512KB threshold=256KB
fornonlinearsimulationof3Dperiodicturbulentpipe.Inthis WriteSize Full-pagewrites:Thepercentageofdatawrittentomemory
<256KB 100% 100% 100% 100% 100%
experiment,Nek5000executes1,000timesteps(runningfor 256KB 100% 100% 100% 100% 0%
512KB 100% 100% 100% 0% 0%
about130minutes),andwritesabout585GBofdataintotal. 768KB 100% 100% 0% 0% 0%
1MB 100% 0% 0% 0% 0%

---

### Table 5 (Page 13)

**Caption:** MemoryconsumptionofWSBufferwriteswithde- StorageI/Ostackoptimizations.Falcon[31]optimizes
faultthreshold=1MBunderreal-worldapplications. theblocklayerofstorageI/Ostackbyaper-driveI/Opro-
Evaluation Graphprocessing Scientificcomputing cessing to parallelize I/O serving. AIOS [35] presents an
Workload LiveJournal Twitter Friendster Nek5000
asynchronousstorageI/OstacktooverlapI/O-relatedCPU
Writememory
consumption(%) 0.59% 1.45% 0.34% 1.67% operations,andreducingthesojourntimeintheblocklayer.
λ-IO[70]presentsaunifiedI/Ostacktomanagebothcompu-
pagecachetohandleallwrites.ForWSBuffer,thelargerthe
tationandstorageresourcesacrossthehostandthedevice.In
thresholdvalue,themoredataiswrittentomemory.Never-
addition,someworksfocusonensuringthestorageorderwith
theless,WSBuffer sends most of large-write data to SSDs
lowoverheadforI/Ostack[28,65].Incomparison,WSBuffer
directly,thussignificantlyreducingmemoryconsumption.
focusesonrearchitectingthedatapathofbufferedI/O.
Analysis of real-world applications. For the KV store
ProactivelyexploitingSSDperformance.NHC[67]redi-
experiment,all foreground writes are buffered by memory
rects excess load to the underlying storage to proactively
due to small accesses. We focus on the graph processing
exploit the bandwidth of the lower layer in storage hierar-
andscientificcomputingapplications,asshowninTable5.
chies.OrchFS[73]utilizesNVMtoabsorbunalignedI/Os
Surprisingly,WSBuffer’sforegroundwritesconsumeonlya
andproactivelyexploitsSSDbandwidthtohandlelargeand
small amount of memory. This is mainly because that,for
SSD-page alignedI/Os. SPDK [71] bypasses the kernelto
largewrites,mostdataarewrittentoSSDsdirectly;andfor
directly submit I/O requests to NVMe SSDs in userspace,
smallwrites(mostoftheirsizesarerangingfromafewKB
therebyreducingsoftwareoverheadandmaximizingSSDper-
to tens of KB),although they are buffered on scrap-pages,
formance,butatthecostofreducedgeneralityandincreased
they often become obsolete and are reclaimed (§ 3.3) due
CPU overhead. In addition,many GPU-centric storage so-
to subsequent large overwrites. This demonstrates that the
lutions [43,48,49] enable direct access from GPU to the
WSBufferarchitecture is particularly memory-efficient for
storagedeviceviaNVMequeuestoexpandGPUmemory.In
moderndata-intensiveapplications.Thesavedmemorycan
comparison,WSBufferenablesmainstreambufferedI/Oto
beeffectivelyutilizedbypagecachetoacceleratereads.
directlybenefitfromhighSSDbandwidth,whileretainingall
4.7 SensitivityStudy advantagesofbufferedI/O.
CachesystemsforSSDs.Moststoragesystemsemploy
Finally,weexploretheimpactofRAIDstripesizeandthe
memory as a cache for SSDs to speedup data accesses by
numberofSSDsonWSBufferperformance.
bufferedI/Oorvariouscustomizedsolutions[6,9,10,33,37].
Variousstripesizes.Figure16(a)showstheWSBuffer
In addition to memory,NVM is also widely used forSSD
performanceunderdifferentRAIDstripesizes,indicatingthat
caching.AFCM[11]utilizesNVMtospeedupsynchroniza-
theperformanceadvantagesofWSBufferareindependentof
tionoperationsforSSDs.P2Cache[40]leveragesNVMto
theRAIDstripesize.
cache all write requests for underlying kernel file systems.
DifferentnumberofSSDs.Figure16(b)showsthatthe
Furthermore,some tiering file systems [32,47,66,76] use
WSBuffer performance improves with the increase in the
theupper-layerNVMsasacachetothelower-layerSSDsto
numberofSSDs,directlydemonstratingthatWSBuffereffec-
absorbmostworkloads.Inaddition,CSAL[77]leveragesa
tivelyutilizesthebandwidthofSSDs.Incomparison,theXFS
high-performanceSSDaswritebuffersforalarge-capacity
performancecannotbenefitfromincreasedSSDbandwidth.
QLCSSD.Incomparison,WSBufferfocusesonbufferedI/O
5 RelatedWorks whileitsinsightscanbeappliedtothesesystemsbasedona
hierarchicalarchitecture.
DifferentfromexistingsolutionsthatenhancebufferedI/Oby
eitheroptimizingorbypassingpagecache(detailedin§2.4),
6 Conclusion
WSBuffer,designedtofullyadapttohigh-bandwidthSSDs,
proactivelyleveragesSSDperformancetoenhancebuffered This paper identifies and analyzes the root causes for the
I/O.Next,wefurtherdiscussotherrelatedworks. failureofthecurrentbufferedI/Oarchitecturetoeffectively
utilizehigh-bandwidthSSDs.WefurtherproposeWSBuffer
XFS-1 thread XFS-16 threads to rearchitect the data path of buffered I/O to proactively
WSBuffer-1 thread WSBuffer-16 threads leverage SSD performance to enhance buffered I/O while
30 30
retaining all its advantages,achieving higher performance,
20 20
lessmemoryconsumption,andlowerCPUutilization.
10 10
0 6 4 K B 1 2 8 K B 2 5 6 K B 5 1 2 K B 1 M B 0 4 5 6 7 8 Acknowledgement
Stripe size The number of SSDs WethankourshepherdSarahNeuwirthandtheanonymous
(a) Variousstripesizes. (b) DifferentnumberofSSDs.
reviewersfortheirinsightfulcomments.Thisworkwassup-

---

