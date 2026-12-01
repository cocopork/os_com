# Figures & Tables

### Figure 1 (Page 2) ![fig-01](figures/fig-01.png)

**Caption:** , the relatively slower
diskfilesystems,designedtotransparentlyharnessthehigh speedofNVMcanmakethesefilesystemslessefficientthan
performanceofNVMwithinthelegacystoragestack.NVLog pagecacheinmanyscenarios.
provideson-demandbyte-granularitysyncabsorption,reserv- Therearealsocross-mediafilesystems[21,43]designedto
ingthefastDRAMpathforasynchronousoperations,mean- exploittheheterogeneousperformanceandcapacitycharac-
whileoccupyingNVMspaceonlytemporarily.Toaccomplish teristicsofdifferentstoragetiers,typicallyincludingDRAM,
this,wedesignedahighlyefficientlogstructure,developed NVM,andblockstorage.However,duetotheircomplexde-
mechanismstoaddressheterogeneouscrashconsistency,op- signs,thesesystemstendtobelessmatureandrobustthan
timizedforsmallwrites,andimplementedrobustcrashrecov- widelyused,time-testedfilesystemslikeExt-4.Furthermore,
eryandgarbagecollectionmethods.Comparedtoprevious theredesignedarchitectureforeachmediatierrendersthem
solutions,NVLogislighter,morestable,anddelivershigher incompatiblewithcurrentfilesystemsusedbyonlinesystems,
performance,allwhileleveragingthematurekernelsoftware leadingtohighdatamigrationcostsforpotentialusers.
stackandavoidingdatamigrationoverhead.Experimentalre- ThelatesttrendinutilizingNVMfocusesonaccelerating
sultsdemonstratethatNVLogcanacceleratediskfilesystems existingblockdevicefilesystems.SPFS[37]andP2CACHE
byupto15.09xandoutperformNOVAandSPFSinvarious [26]aretwoexamplesofNVMfilesystemslayeredontop
scenariosbyupto3.72xand324.11x,respectively. oftraditionaldiskfilesystems,aimingtoenhancediskfile
systemsbyleveragingNVM.Generally,theseapproachesuse
1 Introduction NVM to speed up the slow persistence processes of disks.
However,thespeedimprovementsoftencomewithcertain
Non-volatile memory (NVM),with its persistent and byte- sideeffects.Forinstance,SPFSintroducesasecondindexing
addressablecharacteristics,isemergingasanewtierinthe overheadduetoitsoverlaydesignandsuffersfromreduced
memoryhierarchy,poisedtoacceleratelowerstoragedevices re-accessspeedoncedataisabsorbedbyitsNVMcomponent.
whileensuringdataconsistency.However,theuniqueproper- P2CACHEemploysNVMtoabsorbnotonlysynchronous
tiesofNVM,combinedwithtraditionalDRAManddisk,cre- writes but also asynchronous ones to ensure strong consis-
ateacomplexheterogeneoussystem.Thecomplexitypresents tency,whichunnecessarilyslowsdownasynchronouswrites.
bothopportunitiesandchallengesforsoftwaredesign. Thesedrawbacksarisefromtheirmulti-tiered,stackeddesign,
ToleverageNVM,variousNVM-specificfilesystemshave whichfailstoplaceNVMinitsoptimalposition.
beenproposed. Amongthem,NVM-specializedkernelfile This poses a complexproblem: howto fullyutilize the
systems[1,16,40]arethemostpopularduetotheircompatibil- attractivecharacteristicsofNVMwhilemaintainingthe
itywiththeexistingkernelsoftwarestack,allowingexisting advantagesofthetraditionalsoftwarestack,ensuringcom-
applicationstotransitiontoNVMfilesystemswithminimal patibility and transparency for current user programs,
cost. Unlike traditionalblock-basedfile systems,these file and avoiding performance degradation and migration
systemsprioritizethebyte-addressableandpersistentnature costs? To address this, we propose NVLog, a transparent
ofNVMandachievehigherperformance.However,thesig- NVMwrite-aheadlogdesignedtoacceleratetheperformance
nificantlylowercapacityofNVMcomparedtoblockstorage of current disk file systems. Like SPFS and P2CACHE,
deviceslimitsthewidespreadadoptionofNVM-specialized NVLog aims to optimize the performance of existing ma-
filesystems.Additionally,manywell-knownandwidelyac- turediskfilesystemswithNVMtransparently.Theunique
ceptedNVMfilesystems,suchasNOVA,utilizedirectaccess contributionofNVLogliesintwoaspects:(1)NVLogfully
USENIX Association 23rd USENIX Conference on File and Storage Technologies 19

<!-- PAGE 3 -->
preservestheadvantagesoftheDRAMpagecache,ensuring RAM[4,18,22,36].IntelOptane[4]hasbeenthemostpopular
thattheuseofNVMdoesnotcauseperformancedegradation NVM(NVDIMM-P)technologyinrecentyears.Although
inanyusecase;(2)NVLogisimplementedasalogliesaside IntelhasdiscontinuedOptane,alternativetechnologieshave
currentVFSpagecache,ratherthananoverlayfilesystem, emergedinthemarket[8,11],andweanticipatevarioussub-
makingitmoreefficientandcompatiblecomparedtoprevious stitutes in the future. In our work, NVM mainly refers to
work. NVDIMM-P,whichisthemostwidelyusedtechnology,but
Thoughusingfastermediatoacceleratesloweroneshas ourmethodscanalsobeappliedtoNVDIMM-Nmodules.
been a common practice in computer systems, things be- Typically,NVMoffersintermediateperformance,capacity,
comedifferentwhenitcomestoNVM.Theheterogeneityof andpricecharacteristicsbetweenDRAMandSSDs[16,19,
DRAM,NVM,anddisks[38]presentssignificantchallenges. 38,39],whichpresentsbothopportunitiesandchallengesfor
First,thesediversedevicesdifferinaccessgranularity,speed, interestedsoftware[38,41]. EffortstoutilizeNVMcanbe
capacity,andprice.Achievingoptimalperformanceacross broadlycategorizedintothreeapproaches.
allusecasesrequiresleveragingthestrengthsandmitigating ThemostefficientmethodistoexposeNVMdirectlyto
theweaknessesofeachdevice,ataskproventobedifficult user-spaceprograms,allowingthemtomanipulateNVMwith
bypreviouswork[26,37].Second,tofullyexploittheperfor- minimalsoftwarestacklatency[12,14,15,20,28,32–34,44].
manceofNVM,ameticulousdesignandimplementationare This approach is ideal for new programs designed to fully
necessarytopreventthesoftwarestackfrombecomingthe leverageNVM.However,forexistingprograms,particularly
primarybottleneck[24].Finally,ensuringconsistencyacross large and complex ones, migrating to new hardware with
heterogeneousdevicescanbechallenging,especiallywhen anewaccesspatternrequiressubstantialeffort,whichcan
writesareperformedondifferentdeviceswithvaryingtiming sometimesbeimpractical.
andgranularity. A simpler concept is to use NVM as a slow second-tier
NVLogrecords,andonlyrecords,synchronouswritesinto memory for caching relatively cold data [7,17,29–31,35].
its NVM log structure,while preserving the DRAM cache ThismethodtakesadvantageofNVM’spriceandcapacity
to ensure that the performance of other normal operations benefits,butdoesnotleverageitspersistencecharacteristics.
remainunaffected.Tomaintaineventualconsistencyonthe AmorebalancedapproachistoincorporateNVMfilesys-
diskfilesystem,thesequenceofNVMsyncsanddiskwrite- temswithinthekernel.Sinceapplicationstypicallyinteract
backsisstrictlydefined.Additionally,NVLogoptimizesthe withpersistentstoragedevicesthroughkernelfilesystems,
triggermechanismofsynchronousoperationstoavoidwrite integratingNVMfilesystemscanbeseamlesslyappliedto
amplificationcausedbyscatteredsmallwrites.Furthermore, existingapplications.
unlikepreviouswork,NVLog’sefficientwrite-aheadlogde-
signonlyrequiresasmallportionoftheNVMspace,sothe
2.2 FileSystemsforNVM
remainingfreespacecanbeutilizedtosupporttieredcaching
ortoserveapplicationsthatwishtouseNVMdirectly.
Variousfilesystemshavebeenproposedtoexploittheper-
Theremainderofthepaperisorganizedasfollows.Section formance of NVM devices. Previous work can be broadly
2describesthecharacteristicsofNVMandreviewsrelated categorizedintotwotypes:NVM-specializedfilesystemsand
workonNVM.Section3presentsourinsightsonheteroge- cross-mediafilesystems.
neous storage system and the design principles ofNVLog.
NVM-specialized file systems: Unlike traditional file sys-
Section 4 provides the detailed design of NVLog. Section
temsdesignedforslowerblockstoragedeviceslikeSSDsand
5discussestheimplementationdetails.Section6evaluates
HDDs,NVM-specializedfilesystemsaretailoredtoleverage
theperformanceofNVLog.Finally,Section7concludesthe
theuniquecharacteristicsofNVM.DirectAccess(DAX)[1]
paper.
wasanearlyattempttobypasstheDRAMpagecacheintra-
ditionalfilesystems.ByusingDAX,blockfilesystemscan
2 Background operatedirectlyonNVMwithoutadditionalDRAMcopies.
DAX can be appliedto various blockfile systems,suchas
Ext-4andXFS. However,asapatchonblockfilesystems,
2.1 Non-volatileMemory
DAX does not fully exploit the byte-addressable nature of
Non-volatilememory(NVM)isatypeofbyte-addressable NVM.Itstillincursunnecessarysoftwareoverheadandlacks
memory that can persist data. According to the JEDEC properconsistencyguarantees.Despitetheselimitations,the
specification [5], NVM can be categorized into three conceptofDAXhasinfluencedsubsequentwork.
types: NVDIMM-F,which uses flash storage on a DIMM; Forsomelaterefforts,NOVA[40]isadedicatedfilesys-
NVDIMM-N,whichcombinesflashandDRAMonthesame tem for NVM, designed to leverage its fast and persistent
module,typicallywithabackuppowersource;andNVDIMM- characteristics. NOVA introduces a specially designed log
P,whichisinherentlypersistentasthecomputer’smainmem- structureonNVMtoprovidestrongconsistencyandhighper-
ory,includingtechnologiessuchasPCM,RRAM,andSTT- formance.However,asshowninFigure1,NOVAsometimes
20 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 4 -->
performs worse than traditional file systems with DRAM I/O costs associated with slower disks, while other writes
pagecacheduetotherelativelylowerspeedofNVM.Addi- arehandledbythelowerfilesystem.Sincethepagecacheis
tionally,itscopy-on-write(CoW)designdoesnotfullycap- maintainedinthelowerlayer,non-synchronousreadandwrite
italizeonNVM’sbyte-addressableaccesspattern.Besides, operationscanstillbenefitfromthespeedofDRAM.SPFS
high-performanceuser-space(oruser-kernelhybrid)filesys- takesintoaccountthedifferentperformancecharacteristics
tems[12,15,27,33,44]havealsobeenproposedtoreduce ofDRAMandNVM.However,SPFSreliesonpredictions
latencycausedbykerneltrapsbutarenotwidelyadopteddue toabsorbsynchronouswrites,withthesepredictionsbased
tocompatibilityissueswithexistingapplications.TheseNVM- on the access patterns ofprevious synchronous writes. Be-
specializedfilesystemsfocusonpersistingdataonNVMbut foreasuccessfulpredictionismade,thesystemstillsuffers
donotaddresstheintermediatespeedandcapacityofNVM from the low performance of synchronous I/O. This is an
comparedtoDRAMandSSDs. obviousproblemwhensynchronousoperationsoccurwithout
Cross-media file systems: Cross-media file systems intro- a regularpattern. Additionally,once data is directedto the
ducemonolithicfilesystemswithaholisticviewovermultiple upperNVMlayer,subsequentreadoperationsalsohaveto
heterogeneousstoragetiers.Thesefilesystemsaretypically beperformedonNVM,leadingtounnecessarilyhighlatency.
deployedacrossDRAM,NVM,SSD,andHDD.Strata[21] Moreover,thetwo-layerdesignofSPFSintroducesadouble-
usesauser-spaceLibFSwithper-processupdatelogstoac- indexingoverhead,whichlowerstheoverallperformanceof
celerate single-process access. Data is then digestedinto a thesystem.
sharedareaprotectedbythekernelandstrategicallyplaced P2CACHE[26]isanotheroverlayfilesystem.Thereare
intodifferentmedia.Ziggurat[43]aimstoaccelerateslower two key differences between P2CACHE and SPFS. First,
diskstoragewithNVM,providingafilesystemwiththespeed P2CACHEpositionstheDRAMcachetothesamelevelas
ofNVMandthecapacityoflargerdisks.Bypredictinguser theNVMlayer.AnydataiswrittentobothNVMandDRAM
writeoperations,Zigguratdynamicallydirectsoperationsto simultaneously,allowingP2CACHEtoservesubsequentread
theappropriatestoragetier.Thesecross-mediafilesystems operations from the fasterDRAM. Second,P2CACHE ab-
offeracomprehensivesolution forbalancingspeed,capac- sorbsnotonlysynchronousbutalsonormalwriteoperations
ity,andpricebyutilizingDRAM,NVM,anddisk.However, to its NVM layer to provide strong consistency. Although
themonolithicdesignofthesesystemsmakesthemdifficult P2CACHEclaimstobenefitfromoverlappingwritesbetween
totailoranddeploy.Additionally,duetotheircomplexity,a NVMandDRAM,fornormalwrites,writingtoNVMisstill
significantamountoftimemayberequiredforverification slower than writing to DRAM. Furthermore,as an experi-
andmodificationbeforetheyreachmaturity. mentalwork,P2CACHE fails to supportseveralnecessary
functions,suchaspagestatusmanagement,pagelocking,and
reclamationsupport,whichareindispensableforarealop-
2.3 EnhancingDiskFileSystemswithNVM
erating system. Additionally,implementing page cache as
non-volatilealsorequireschangesfromapplications,asthey
AnovelmethodtoutilizeNVMistoenhanceexistingdiskfile
previouslyassumedthatthepagecachewasvolatile.
systems.Theearliestattemptsinthisareainvolvedtransfer-
Overall,theseoverlayfilesystemsfailtoputNVMintothe
ringthejournalsofexistingdiskfilesystemstoNVM.Since
properpositionofthememoryhierarchyanddonotfullyex-
filesystemswithjournalingincur2.7timeshigherwritetraf-
ploititsadvantages,aswewillillustrateinSection3,resulting
ficthanthosewithoutjournals[23],someworks[6,42]utilize
inlimitedacceleration.
NVMtoabsorbthecommitandcheckpointoperationsofthe
journal,therebyreducingthewritetraffictothedisk.However,
suchapproachescanonlyacceleratethejournalingphase, 3 Motivation
anddatastillneedstobewrittentodisk.Therefore,insyn-
chronousscenarios,theoverheadofdirectdiskI/Oremains In current operating systems,storage devices are typically
unavoidable. managedbyfilesystems.Weevaluatedthebasicperformance
Anotherapproachis to use NVM to transparentlyaccel- ofatraditionaldiskfilesystem,Ext-4,withandwithoutpage
erate the synchronous writes of existing disk file systems, cache,andcompareditwithfilesystemsonNVM(NOVA,
whichareinherentlyslowduetotheirimmediatepersistence Ext-4,andExt-4-DAX).Thetestbedofthisevaluationisthe
requirementsandtheslowspeedofdiskI/O.Althoughsyn- sameasthatofSection6.Figure1showsthatoperationsper-
chronouswritesoccurlessfrequentlythannormalread/write formedontheDRAMpagecachecanalwaysachievehigher
operations,theyoftenbecomethemainbottleneckofdiskfile performancethanthoseonNVM.Themainlimitationofcur-
systems,especiallyunderworkloadswithstrictcorrectness rentdiskfilesystemsliesinsyncwritesandcache-missing
requirements,suchasdatabases. operations. We also performed a breakdown of the access
SPFS[37]isastackablefilesystemthatliesontopofa latency.Theresultsshowthattheslowdownofthesecache-
traditional disk file system. Small synchronous write oper- absent operations is primarily due to synchronous I/O and
ations are directedto the overlaidNVM layerto eliminate additionalsoftwarestackoverheads.Forcache-missingreads
USENIX Association 23rd USENIX Conference on File and Storage Technologies 21

<!-- PAGE 5 -->
4277.33 4198.66 purposessuchasextendingthepagecache.Wehencein-
3500 troduceNVLog,anNVM-basedwrite-aheadlogintegrated
NOVA Ext-4.NVM.W Ext-4.SSD.W
3000 E Ex xt t- -4 4- .ND VA MX .C Ext-4.SSD.C Ext-4.SSD.S withintheVFSpagecache,toefficientlyacceleratetheslow
2500 sync writes of current disk file systems while maintaining
2000 transparencytouserapplicationsandcompatibilitywiththe
1500 systemstoragesoftwarestack.
1000 NVLogisbasedontwoinsightsthatwereignoredbypre-
500 185.33 57.03 47.69 viousdiskfilesystemaccelerators(Section2.3):
0
SeqRead SeqWrite RandRead RandWrite I1: TheDRAMcacheissufficientandefficienttoserveappli-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 2 -->
Boosting File Systems Elegantly:
A Transparent NVM Write-ahead Log for Disk File Systems
GuoyuWang,XilongChe,HaoyangWei,ShuoChen,PuyiHe,andJunchengHu
JilinUniversity
Abstract (DAX)toreducetheneedforcopyingdatafromDRAMto
WeproposeNVLog,anNVM-basedwrite-aheadlogfor NVM. As we will show in Figure 1, the relatively slower
diskfilesystems,designedtotransparentlyharnessthehigh speedofNVMcanmakethesefilesystemslessefficientthan
performanceofNVMwithinthelegacystoragestack.NVLog pagecacheinmanyscenarios.
provideson-demandbyte-granularitysyncabsorption,reserv- Therearealsocross-mediafilesystems[21,43]designedto
ingthefastDRAMpathforasynchronousoperations,mean- exploittheheterogeneousperformanceandcapacitycharac-
whileoccupyingNVMspaceonlytemporarily.Toaccomplish teristicsofdifferentstoragetiers,typicallyincludingDRAM,
this,wedesignedahighlyefficientlogstructure,developed NVM,andblockstorage.However,duetotheircomplexde-
mechanismstoaddressheterogeneouscrashconsistency,op- signs,thesesystemstendtobelessmatureandrobustthan
timizedforsmallwrites,andimplementedrobustcrashrecov- widelyused,time-testedfilesystemslikeExt-4.Furthermore,
eryandgarbagecollectionmethods.Comparedtoprevious theredesignedarchitectureforeachmediatierrendersthem
solutions,NVLogislighter,morestable,anddelivershigher incompatiblewithcurrentfilesystemsusedbyonlinesystems,
performance,allwhileleveragingthematurekernelsoftware leadingtohighdatamigrationcostsforpotentialusers.
stackandavoidingdatamigrationove

</details>

---

### Figure 1 (Page 5) ![fig-01](figures/fig-01.png)

**Caption:** The throughputon differentfile systems anddif- cations.Therefore,whenpersistingsynchronizeddatato
ferent storage devices, tested with FIO. C and W suffixes NVM,thefocusshouldbeontheefficiencyofrecording,
indicate that the page cache is cold (cache miss) or warm ratherthandataretrieval.
(cachehit).Smeanssyncwrites.Readsarenotaffectedby
I2: Establishingawell-definedwritetimingbetweenNVM
sync.
anddiskiscrucialforensuringcrashconsistencywhile
minimizingtheamountofdatawrittentoNVM.
andsyncwrites,thedirectI/Orequirementisthemaincontrib- DuetoneglectingI1,bothP2CACHE[26]andSPFS[37]
utor(over90%)totheslowdown.Forcache-missingwrites, havetocreateanindexfordataonNVMforsubsequentreads,
althoughdatacanbewrittentotheDRAMcachewithoutI/O, andhavedifficultyreducingthespaceusageonNVM.Dueto
memoryallocationandindexbuildingfortheabsentpages neglectingI2,thesesystemsareforcedtoalsoredirectasync
becometheprimaryfactors(70%)ofperformancedegrada- writestoNVMwhenabsorbingsyncwrites,inordertoavoid
tion. inconsistenciesbetweenthedatafromsyncwrites(toNVM)
Theobservationissimpleandintuitive:performancedegra- andasyncwrites(todisk).
dationoccursonlywhenafasterstoragelayer,inthiscase,the Torespondtotheinsightsandachieveourgoals,NVLog
DRAMcache,ismissing.Therefore,webelievethatpreserv- isdesignedandimplementedwithfourprinciples:
inganefficient,high-speedDRAMcache,whileaccelerating
P1: Transparencytobothupperapplicationsandlower
cache-missing paths—sync writes and cache-absent opera-
file systems. NVLog shouldfunction as a transparent
tions—withNVM,presentsapromisingapproachtofurther
file system accelerator,requiring no changes to appli-
enhancingthecurrentstoragesoftwarestack.
cations to benefit from the acceleration. Additionally,
Syncwritesarecommoninstrong-consistencyworkloads,
NVLogshouldnotnecessitateanymodificationstothe
suchasdatabases,whichformthebackboneofmanyInternet
underlyingfilesystems,allowingalltime-testeddiskfile
applications. In such scenarios,we aim to provide acceler-
systemstobeacceleratedwithoutadditionalcost.This
ation similar to that of NVM file systems—by absorbing
downwardtransparencyalsomeansthatexpensivedata
foregroundsyncwritestofasterNVMinsteadofwritingto
migrationisnotrequiredforusers.
disk—therebyoptimizingthroughputandlatency.However,
incaseswheresyncwritesareinfrequent,NVMfilesystems P2: No consistency change to the current I/O stack.
are less competitive than disk-based file systems because NVLogshouldnotalterthecurrentconsistencymodel.
theyfailtoefficientlyutilizeDRAM.Inthesesituations,we Increasing the consistency level would incur higher
strive to maintain the fast DRAM path while also acceler- costs without necessarily benefiting existing applica-
atingslowsyncwrites,thusprovidingfurtherperformance tions,whiledecreasingitcouldcompromisetheseman-
improvementsratherthandegradation. ticsofcurrentfilesystems.NVLogadherestothebelief
Forcache-missingasyncoperations,extendingthesizeof that the existing consistency level represents the best
thepagecachecanbebeneficial.Methods[7,17,29–31,35] practiceforcurrentapplications.
havebeenproposedtoextendtheDRAMcachewithlarge
P3: Noperformancedowngradetocurrentfilesystems.
and cheap NVM,known as tiered memory; however,they
ThegoalofNVLogistoaddressthelimitationsofdisk
usuallydonotintegratewellwithNVMfilesystems,asthese
filesystemsratherthanprovideunbalancedperformance
file systems often require a large NVM space. We aim to
likepreviousworks[16,26,37,40].Therefore,NVLog
furthersupporttieredmemorybyreducingourNVMusage.
shouldensurethatitdoesnotdegradetheperformance
Insummary,thegoalofthisworkistouseNVMtoaccel-
ofunderlyingfilesystemsunderanycircumstances.
eratethecurrentstoragesystemefficientlyandtranspar-
ently,withoutanyperformancedowngradeordata/code P4: Lightweight design, minimal persistence footprint.
migration,whilerequiringonlyminimalNVMpersistent Toensurestability,thedesignofNVLogiskeptassim-
space,allowingtheremainingspacetobeusedforother pleaspossible.Additionally,NVLogoccupiesonlythe
22 23rd USENIX Conference on File and Storage Technologies USENIX Association
)s/BM(
tuphguorhT

<!-- PAGE 6 -->
① Copy
APP
Page Cache
read / write / sync ... Data Page Data Page Data Page Data Page Data Page
syv si ca a ll VFS B C (Exist, B Old Ver.) (NewB V' er.) (NC EW )
② Point
File Systems DRAMsync via NVM NVLog
data r/w vfs_fsync_range() Entry 0 (IP) data="abcdef" Next Page Page
Ext-4 XFS via SuperLog0 @ Page 0 Entry 1 (OOP) Entry 2 (OOP) inode X
F2FS ... genfi ele rm ic a r/p w.c A PI Page Cache NVLog Other Usage i in no od de e X Y L Lo og g En Etr ny t r3 y ( 4IP) data .= .."ef" TranL so :g write(
wra its ey -bn ac c k rec cra os vh e r ... inode X Log 0 o bf uf f= =4 "0 a9 b0 c, d ef...abcdef",
Next SuperLog Page Page len=8200
BIO → Disk ) O_SYNC

<details>
<summary>Surrounding context</summary>

<!-- PAGE 5 -->
4277.33 4198.66 purposessuchasextendingthepagecache.Wehencein-
3500 troduceNVLog,anNVM-basedwrite-aheadlogintegrated
NOVA Ext-4.NVM.W Ext-4.SSD.W
3000 E Ex xt t- -4 4- .ND VA MX .C Ext-4.SSD.C Ext-4.SSD.S withintheVFSpagecache,toefficientlyacceleratetheslow
2500 sync writes of current disk file systems while maintaining
2000 transparencytouserapplicationsandcompatibilitywiththe
1500 systemstoragesoftwarestack.
1000 NVLogisbasedontwoinsightsthatwereignoredbypre-
500 185.33 57.03 47.69 viousdiskfilesystemaccelerators(Section2.3):
0
SeqRead SeqWrite RandRead RandWrite I1: TheDRAMcacheissufficientandefficienttoserveappli-
Figure 1: The throughputon differentfile systems anddif- cations.Therefore,whenpersistingsynchronizeddatato
ferent storage devices, tested with FIO. C and W suffixes NVM,thefocusshouldbeontheefficiencyofrecording,
indicate that the page cache is cold (cache miss) or warm ratherthandataretrieval.
(cachehit).Smeanssyncwrites.Readsarenotaffectedby
I2: Establishingawell-definedwritetimingbetweenNVM
sync.
anddiskiscrucialforensuringcrashconsistencywhile
minimizingtheamountofdatawrittentoNVM.
andsyncwrites,thedirectI/Orequirementisthemaincontrib- DuetoneglectingI1,bothP2CACHE[26]andSPFS[37]
utor(over90%)totheslowdown.Forcache-missingwrites, havetocreateanindexfordataonNVMforsubsequentreads,
althoughdatacanbewrittentotheDRAMcachewithoutI/O, andhavedifficultyreducingthespaceusageonNVM.Dueto
memoryallocationandindexbuildingfortheabsentpages neglectingI2,t

</details>

---

### Figure 2 (Page 6) ![fig-02](figures/fig-02.png)

**Caption:** NVLogArchitecture.Figureshowsthepositionand Figure3:LogStructure.Thedetaileddesignofthedataar-
dataflowofNVLoginsidetheLinuxkernel. rangementandthebehaviorofsyncwrites.Theyellowparts
aredatapagesinDRAMcache,thegreenpartsarepersistent
datalogsinNVM,andthebluepartsarepersistentmetadata
minimumnecessaryNVMspace,allowingtheremaining thathelpsNVLogtopersistdata.
portiontobeusedfortieredcachingorotheroptimiza-
tionmethodstofurtherenhancesystemperformance.
4.1.2 LogType
TherearetwotypesoflogsinNVLog.Thefirsttypeisthe
4 NVLogDesign
superlog,whichcontainspointersthatlinktothelogheads
ofalltheinodesmanagedbyNVLog.Thesecondtypeoflog
NVLogisdesignedasawrite-aheadlogthatexclusivelyab- istheinodelog.EachfilemanagedbyNVLoghasitsown
sorbssyncwrites,whileallothernormalread/writeoperations inode log,where all sync writes and metadata updates are
arestillservedbytheDRAMpagecache.Figure2illustrates recorded.Forexample,inFigure3,thefirstentryinthesuper
thepositionanddataflowofNVLoginsidetheLinuxkernel. log,markedasinode X Log,maintainsapointertothehead
Inthissection,wefirstpresentthelogstructuredesignand logpageofinodeX,whichisinode X Log 0.Subsequent
thewriteprocessofNVLog.Second,weintroducesyncse- log pages for inode X are linked together via a linked list.
manticoptimizationtoreducewriteamplificationinsmall, EachinodeXlogpagecontainsplentyofsynchronousupdate
scatteredsyncwrites.Then,wediscussthecrashconsistency events(greensquaresinthefigure)relatedtoinodeX.
challengesandsolutionsfacedbyNVLog.Finally,wecover ThereisonlyoneglobalsuperloginNVLog,anditsfirst
thecrashrecoveryandgarbagecollectionprocesses. logpage(loghead)islocatedatthephysical0addressofthe
NVMdevice.ThisplacementensuresthatNVLogcaneasily
locatethesuperlogdirectlyafterapowerfailure.Thesuper
4.1 LogStructure
log serves as the rootofalllogs,from whichallpersistent
domaindatacanbefoundandreplayed.
AsdepictedinFigure3,thefundamentaldesignofNVLog
consistsofaseriesoflogsonNVM.Thislog-baseddesign
4.1.3 LogEntry
offerstwomajorbenefitstoNVLog:First,iteliminatesthe
needforindexing,allowingforfastappend-onlywrites(recall
Eachentryinthesuperlogdescribesaninodelog.Thestruc-
I1), which ensures high performance. Second, out-of-date
tureofthesuperlogentrylooksasfollows:
datacanbeeasilyrecycled,enablingNVLogtotemporarily
useonlyasmallportionoftheNVMspace(recallP4).Both struct superlog_entry
oftheseadvantageshavenotbeenadoptedinpreviouswork {
[26,37],makingNVLoganovelapproachinleveragingNVM dev_t s_dev;
forfilesystemacceleration. unsigned long i_ino;
uint32_t head_log_page;
struct inodelog_entry *committed_log_tail;
4.1.1 MemoryArrangement }
Foreachlogseries(inodelog/superlog,introducedinSection Thes_devandi_inofieldsareusedtolocateaspecific
4.1.2),the64Blogentriesarefirstsequentiallyorganizedin file;thehead_log_pagepointerpointstothefirstlogpage
a4KBpage.Whenthelogexceedsthecurrentpage,another ofthisinodelog; thecommitted_log_tailfieldindicates
pageisallocated.Thisnewpageisthenlinkedtotheprevi- the current log tail of the inode. Whenever a new inode is
ouspagebyalinkedlist,creatingachainoflogpages.The delegatedtoNVLog,anewsuperlogentryiscreated,pointing
traversaloperationonthelogisacceleratedbyprefetching. tothenewinodelog.Thenwhenthisfilerequiresrecovery,
USENIX Association 23rd USENIX Conference on File and Storage Technologies 23

<!-- PAGE 7 -->
0 4096 8192 12288
0 4096 8192 12288
Trans: write( abcdef ... ... ... abcdef Trans:
off=4090, write(off=10, len=100) Dirty Dirty
buf="abcdef...abcdef", 4090 12290 write(9000, 10)
len=8200
len=8200 sync()
) O_SYNC IP "abcdef" OOP OOP IP "ef" Normal OOP OOP

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
① Copy
APP
Page Cache
read / write / sync ... Data Page Data Page Data Page Data Page Data Page
syv si ca a ll VFS B C (Exist, B Old Ver.) (NewB V' er.) (NC EW )
② Point
File Systems DRAMsync via NVM NVLog
data r/w vfs_fsync_range() Entry 0 (IP) data="abcdef" Next Page Page
Ext-4 XFS via SuperLog0 @ Page 0 Entry 1 (OOP) Entry 2 (OOP) inode X
F2FS ... genfi ele rm ic a r/p w.c A PI Page Cache NVLog Other Usage i in no od de e X Y L Lo og g En Etr ny t r3 y ( 4IP) data .= .."ef" TranL so :g write(
wra its ey -bn ac c k rec cra os vh e r ... inode X Log 0 o bf uf f= =4 "0 a9 b0 c, d ef...abcdef",
Next SuperLog Page Page len=8200
BIO → Disk ) O_SYNC
Figure2:NVLogArchitecture.Figureshowsthepositionand Figure3:LogStructure.Thedetaileddesignofthedataar-
dataflowofNVLoginsidetheLinuxkernel. rangementandthebehaviorofsyncwrites.Theyellowparts
aredatapagesinDRAMcache,thegreenpartsarepersistent
datalogsinNVM,andthebluepartsarepersistentmetadata
minimumnecessaryNVMspace,allowingtheremaining thathelpsNVLogtopersistdata.
portiontobeusedfortieredcachingorotheroptimiza-
tionmethodstofurtherenhancesystemperformance.
4.1.2 LogType
TherearetwotypesoflogsinNVLog.Thefirsttypeisthe
4 NVLogDesign
superlog,whichcontainspointersthatlinktothelogheads
ofalltheinodesmanagedbyNVLog.Thesecondtypeoflog
NVLogisdesignedasawrite-aheadlogthatexclusivelyab- istheinodelog.EachfilemanagedbyNVLoghasitsown
sorbssyncwrites,whileallothernormalread/writeoperations inode log,where all sync writes and met

</details>

---

### Figure 4 (Page 7) ![fig-04](figures/fig-04.png)

**Caption:** SyncWriteStep.ForO_SYNCwrites,eachwriteoperationisdividedintopartsbypageboundaries.Page-aligned(red)
partsarerecordedbyOOPentries,andtheunaligned(yellow)partsarerecordedbyIPentries.Fornormalwritesfollowedbyan
fsync,alldirtypagesarerecordedbyOOPentries.
NVLogretrievesitsinodelogbyfindingthecorresponding filethatthecurrententryiswritingto.Thedata_lenfield
super log entry. Note that the DRAM inode structure also specifies the length of the current write. The last_write
holdsapointertoitsNVLogloghead,eliminatingtheneed fieldisreservedforlocatingthepreviouswriteatthesame
tosearchforitssuperlogentry,sothere’snoextraoverhead positionduringbacktracking(seeSection4.6).Thetidfield
duringregularaccess. marksatransaction.Theflagfieldindicatesthestateofan
The inode log captures all synchronous operations per- entry.
formedontheinode.SinceNVLogmanagesNVMinpages, Apartfromthetwotypesofwriteentries,thereisalsoa
writes are naturally dividedinto segments no largerthan a metadataupdateentrytorecordchangestotheinode’smeta-
page.Consequently,ifawriteoperationspansacrossn−1 data,andawrite-backrecordentry,whichwillbediscussed
page boundaries,itmayneedto be recordedupto n times. inSection4.5.Theirstructuresarestraightforwardandcanbe
Eachentryintheinodelogcorrespondstoawritesegment, foundinouropen-sourcecode,sowewillnotlistthemhere.
andtheformatofeachentryisasfollows:
struct inodelog_entry 4.2 SystemModification
{
Let’s first examine the sync write steps of the Linux ker-
uint16_t flag;
nel. When a write is performed, the application first uses
uint64_t file_offset;
a syscall to invoke the file system. The file system then
uint16_t data_len;
writes the data to the DRAM page cache and marks the
uint32_t page_index;
relevant pages as dirty. Later, when a sync is performed,
uint64_t last_write;
vfs_fsync_rangeiscalledtosynchronouslywritethedirty
uint64_t tid;
pagesbacktothedisk.Ifnosyncisperformed,thedirtypages
}
willeventuallybewrittenbacktothediskasynchronouslyin
Therearetwotypesofinodelogentries:out-of-placelog thebackground.
entries(OOPentries)andin-placelogentries(IPentries).In Previous works intercept the syscall by overlaying an
anOOPentry,thedataisstoredinaseparatepagepointedby NVM file system, thereby achieving write absorption on
thepage_indexfield.Incontrast,anIPentrystoresthedata lower disk file systems. However, this approach separates
withinthelogzoneitself.Thetypeofentryisdistinguished theNVMacceleratorfromthesystempagecache,leadingto
bythepage_indexfield:ifpage_indexis0,theentryisan doubleindexingoverheadandinefficientredundantoperation
IPentry;otherwise,itisanOOPentry. redirection.Incontrast,NVLogabsorbssyncwriteswithin
NVLog uses the two types of entries to record data of vfs_fsync_range. This allows NVLog to focus solely on
differentlengths.Forwhole-pagedata,NVLogemploysOOP absorbingsyncwriteswhilemaintainingthebenefitsofthe
entriestoperformlarge,page-alignedshadow-pagingwrites. DRAMpagecacheprovidedbythesystem,resultinginhigher
Ontheonehand,thisapproachfacilitatesdatapageallocation performance(recallP3)andlowerresourceusage(recallP4).
and reclamation. On the other hand,as the new OOP data Itis importantto note thatNVLog does notalterthe ex-
pageisfilledwithfreshdata,there’snoneedtocopytheold istingfunctions oftheDRAM pagecache. Writingdata to
data in write process (e.g.,Entry 1 andData Page B’ in NVLogdoesnotclearthedirtyflagofthepage.NVLogsim-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
0 4096 8192 12288
0 4096 8192 12288
Trans: write( abcdef ... ... ... abcdef Trans:
off=4090, write(off=10, len=100) Dirty Dirty
buf="abcdef...abcdef", 4090 12290 write(9000, 10)
len=8200
len=8200 sync()
) O_SYNC IP "abcdef" OOP OOP IP "ef" Normal OOP OOP
Figure4:SyncWriteStep.ForO_SYNCwrites,eachwriteoperationisdividedintopartsbypageboundaries.Page-aligned(red)
partsarerecordedbyOOPentries,andtheunaligned(yellow)partsarerecordedbyIPentries.Fornormalwritesfollowedbyan
fsync,alldirtypagesarerecordedbyOOPentries.
NVLogretrievesitsinodelogbyfindingthecorresponding filethatthecurrententryiswritingto.Thedata_lenfield
super log entry. Note that the DRAM inode structure also specifies the length of the current write. The last_write
holdsapointertoitsNVLogloghead,eliminatingtheneed fieldisreservedforlocatingthepreviouswriteatthesame
tosearchforitssuperlogentry,sothere’snoextraoverhead positionduringbacktracking(seeSection4.6).Thetidfield
duringregularaccess. marksatransaction.Theflagfieldindicatesthestateofan
The inode log captures all synchronous operations per- entry.
formedontheinode.SinceNVLogmanagesNVMinpages, Apartfromthetwotypesofwriteentries,thereisalsoa
writes are naturally dividedinto segments no largerthan a metadataupdateentrytorecordchangestotheinode’smeta-
page.Consequently,ifawriteoperationspansacrossn−1 data,andawrite-backrecordentry,whichwillbediscussed
page boundaries,itmayneedto be recordedupto n times. inSection4.5.Theirstructuresarestraightforwarda

</details>

---

### Figure 3 (Page 7) ![fig-03](figures/fig-03.png)

**Caption:** ).Forsmaller,unalignedwritesegments,whichcan plyconvertssynchronousdiskwrite-backsintoasynchronous
havearbitrarysizes,NVLogusesIPentriestorecordthem ones,andusesNVMtoperformimmediatedatapersistence.
accordingtotheiractuallength(e.g.,Entry 0andEntry 3 Thisensuresthatalldatawilleventuallyappearonthedisk.
in Figure 3). By leveraging the byte-addressable nature of Meanwhile,anextraflagisaddedtotrackthedirtypagesthat
NVM,thismethodhelpstoavoidwriteamplification. havebeenabsorbedbyNVLog.Thisensuresthatthesame
Exceptforthedifferencesmentionedabove,OOPentries writewillnotenterNVLogmultipletimes.
andIP entries manipulate the remaining fields in the same By converting sync writes into periodical async writes,
way. The file_offset field indicates the position in the NVLogalsoprovidessomeadditionalbenefits.Forfsyncop-
24 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 8 -->
erations,eachwritetodisktypicallyinvolvesadatawriteand startofthenexttransactiontomaintainorderbetweentrans-
ametadatawrite.NVLogcanfirstconvertbothofthesewrites actions.
intoNVMwritesandlater,duringanasyncwrite-back,aggre-
gatethemultiplemetadataupdatescausedbythedataupdates, Algorithm1Activesyncmechanism.
writingthemtodiskinoneoperation.Thisreducesthewrite 1: globalvariables
pressureonthediskandextendsitslifespan(especiallyfor 2: should_active_cnt ▷Counterbeforeactivate.
SSDs). For fdatasync operations, if it’s an append write, 3: should_deact_cnt ▷Counterbeforedeactivate.
newdiskblocksalsoneedtobeallocatedthroughmetadata 4: endglobalvariables
operations.Similarly,NVLogcanoptimizeblockallocation 5: procedureMARKSYNC(file,written_bytes,
byaggregatingmultiplesynchronouswritesoveraperiodof dirty_pages,sensitivity)
timetoimprovecontiguousblockallocation. 6: ▷Thisiscalledoneachsync.
7: ifwritten_bytes<dirty_pages∗4096then
8: should_active_cnt←should_active_cnt+1
4.3 SyncWriteSteps 9: ifshould_active_cnt≥sensitivitythen
10: file.flags← file.flags|O_SYNC
Syncwritescanbecategorizedintotwotypes:O_SYNCwrites 11: should_deact_cnt←0
andfsync-likecalls(e.g.,fsyncandfdatasync).Thesetwo 12: endif
kindsofsyncleadstodifferentsystembehaviors,asshownin 13: endif

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
0 4096 8192 12288
0 4096 8192 12288
Trans: write( abcdef ... ... ... abcdef Trans:
off=4090, write(off=10, len=100) Dirty Dirty
buf="abcdef...abcdef", 4090 12290 write(9000, 10)
len=8200
len=8200 sync()
) O_SYNC IP "abcdef" OOP OOP IP "ef" Normal OOP OOP
Figure4:SyncWriteStep.ForO_SYNCwrites,eachwriteoperationisdividedintopartsbypageboundaries.Page-aligned(red)
partsarerecordedbyOOPentries,andtheunaligned(yellow)partsarerecordedbyIPentries.Fornormalwritesfollowedbyan
fsync,alldirtypagesarerecordedbyOOPentries.
NVLogretrievesitsinodelogbyfindingthecorresponding filethatthecurrententryiswritingto.Thedata_lenfield
super log entry. Note that the DRAM inode structure also specifies the length of the current write. The last_write
holdsapointertoitsNVLogloghead,eliminatingtheneed fieldisreservedforlocatingthepreviouswriteatthesame
tosearchforitssuperlogentry,sothere’snoextraoverhead positionduringbacktracking(seeSection4.6).Thetidfield
duringregularaccess. marksatransaction.Theflagfieldindicatesthestateofan
The inode log captures all synchronous operations per- entry.
formedontheinode.SinceNVLogmanagesNVMinpages, Apartfromthetwotypesofwriteentries,thereisalsoa
writes are naturally dividedinto segments no largerthan a metadataupdateentrytorecordchangestotheinode’smeta-
page.Consequently,ifawriteoperationspansacrossn−1 data,andawrite-backrecordentry,whichwillbediscussed
page boundaries,itmayneedto be recordedupto n times. inSection4.5.Theirstructuresarestraightforwarda

</details>

---

### Figure 4 (Page 8) ![fig-04](figures/fig-04.png)

**Caption:** Fornormalwrites,thebehaviorisstraightforward 14: endprocedure
forNVLog:recordalldirtypagestoNVM.Tobetterillustrate 15: procedureCLEARSYNC(file,written_bytes,
the NVLog write process,we will take the more complex dirty_pages,sensitivity)
O_SYNCwritesasanexample. 16: ▷Thisiscalledoneachwrite.
17: ifwritten_bytes≥dirty_pages∗4096then
To respect P2,each sync write operation is regarded as
18: should_deact_cnt←should_deact_cnt+1
atransactioninNVLog,andisassignedanauto-increment
19: ifshould_deact_cnt≥sensitivitythen
id.Thewritetransactionisbrokenintosegmentsaccording
20: file.flags← file.flags&∼O_SYNC
to the page boundaries it crosses. For each segment,a log
21: should_active_cnt←0
entryisappendedtotheendoftheinodelogofthecurrent
22: endif
file.Alignedwhole-pagesegmentsarerecordedbyOOPen-
23: endif
tries,withthedatacopiedfromtheDRAMcachetoanewly
24: endprocedure
allocatedNVMdatapage(e.g.,⃝1 inFigure3).Unaligned
segmentsarerecordedbyIPentries,withthedatacopiedto
the entry’s data zone. Entry bodies are filled according to
the definition in Section 4.1.3. Note that even if there is a
4.4 ActiveSyncOptimization
previousOOPNVMdatapagefoundforthesameoffset(e.g.,
Data Page BinFigure3),wecannotreuseit.Otherwise,it AsdepictedinFigure4,O_SYNCandfsyncexhibitdifferent
mightresultinthelossofdatafromtheprevioustransaction behaviors.O_SYNCisaflagindicatingthatafileoramount
ifacrashoccursbeforethecurrenttransactionends. point should always be written synchronously. Therefore,
TofurtherensureP2,severaltechniquesareapplied.First, sync can be performed within the write syscall, at which
thecommitted_log_tailoftheinodelogisonlyupdated point the exact range of data that needs to be recorded in
atomicallyafterallthesegmentsinatransactionhavefinished, NVLogisknown.Incontrast,thefsyncoperationisapost-
ensuring its integrity. Second,due to the presence of CPU write instruction, which means that at this point, we only
caches,writestoNVMmayreturnbeforetheyareeventually know the dirtied data in the granularity of page instead of
persistedtotheNVMdevice.Toeliminatethisinconsistency bytes.Consequently,ifsmall,scatteredwritesoccurbefore
risk,NVLogusescachelinewrite-back(e.g.,Intel’sclwb) an fsync,the sync operation will write all the dirtied full
to explicitly instruct the CPU to flush data back to NVM. pages to the NVM,resulting in severe write amplification.
If the system support eADR [2],the cache line write-back Forexample,inFigure4,thepinkfragmentswillcauseall
process can be omitted,allowing NVLog to achieve better contentsofthereddirtypagestobewrittentoNVM.
performance.Third,memorybarriers(sfence)areemployed Toaddressthewriteamplificationproblemoffsync,we
tomaintaintheorderingofstoreoperationsbeforeandafter introduce active sync. The main idea is to predict whether
consistency-criticalpoints.InNVLog,onlytwobarriersare subsequentsynchronouswriteswillbemoreefficientifper-
used. The first is placed after all transaction segments are formedonfullpagesoratthebytelevel.Sinceapplication
loggedandbeforethecommitted_log_tailisupdated,en- accesspatternstypicallyexhibittemporallocality,wecanuse
suringthatthetransactioniscompletebeforeitcanbeseen. pastaccesspatternstopredictfuturebehavior.Wetrackthe
Thesecondbarrierisplacedafterthecommitandbeforethe count of dirtied pages and the numberof written bytes be-
USENIX Association 23rd USENIX Conference on File and Storage Technologies 25

<!-- PAGE 9 -->
tweentwosyncoperations,andthencomparethemaccording t0 t1 t2 t3 t4 t5 t6 t7 t8 t9 t10 t11
O1: write(0, "abc", sync) O2: write(1, "317") O3: write(3, "xyz", sync)
toAlgorithm1.Basedonthiscomparison,wecandynami- Crash!
callyapplyorwithdrawtheO_SYNCflagonfilesthatarenot Page
Cache
originallymarkedasO_SYNC. V1 V2 V3 V4
write-back
------ write-back abc--- a317-- write-back a31xyz
TakingFigure4Normalasanexample,thetotalwritten
Disk
bytecountis110,andthedirtiedpagecountis2.InNormal
sync V1 sync V3 sync V4
mode,thesyncoperationresultsin4096*2bytesbeingwrit- ------ a317-- a31xyz
ten to NVLog. However, if it were in O_SYNC mode, only NVM
110byteswouldneedtobewritten.Basedonthisobserva- --V --1 - - last_write write(O 0,1 " abc") last_write write(O 3,3 " xyz")
tion,wecanpredictthattheperformanceofthisfilemaybe rebuild: abc--- rebuild: abcxyz
betterinO_SYNCmodeinthenearfuture,soweproactively

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
erations,eachwritetodisktypicallyinvolvesadatawriteand startofthenexttransactiontomaintainorderbetweentrans-
ametadatawrite.NVLogcanfirstconvertbothofthesewrites actions.
intoNVMwritesandlater,duringanasyncwrite-back,aggre-
gatethemultiplemetadataupdatescausedbythedataupdates, Algorithm1Activesyncmechanism.
writingthemtodiskinoneoperation.Thisreducesthewrite 1: globalvariables
pressureonthediskandextendsitslifespan(especiallyfor 2: should_active_cnt ▷Counterbeforeactivate.
SSDs). For fdatasync operations, if it’s an append write, 3: should_deact_cnt ▷Counterbeforedeactivate.
newdiskblocksalsoneedtobeallocatedthroughmetadata 4: endglobalvariables
operations.Similarly,NVLogcanoptimizeblockallocation 5: procedureMARKSYNC(file,written_bytes,
byaggregatingmultiplesynchronouswritesoveraperiodof dirty_pages,sensitivity)
timetoimprovecontiguousblockallocation. 6: ▷Thisiscalledoneachsync.
7: ifwritten_bytes<dirty_pages∗4096then
8: should_active_cnt←should_active_cnt+1
4.3 SyncWriteSteps 9: ifshould_active_cnt≥sensitivitythen
10: file.flags← file.flags|O_SYNC
Syncwritescanbecategorizedintotwotypes:O_SYNCwrites 11: should_deact_cnt←0
andfsync-likecalls(e.g.,fsyncandfdatasync).Thesetwo 12: endif
kindsofsyncleadstodifferentsystembehaviors,asshownin 13: endif
Figure4.Fornormalwrites,thebehaviorisstraightforward 14: endprocedure
forNVLog:recordalldirtypagestoNVM.Tobetterillustrate 15: procedureCLEARSYNC(file,written_bytes,
the NVLog write process,we will take the more comple

</details>

---

### Figure 5 (Page 9) ![fig-05](figures/fig-05.png)

**Caption:** Pageconsistencyonheterogeneousdevices.
markitasO_SYNC.Notethatwritten_bytesmaylargerthan
dirty_pages*4096becausetherecanberepeatedwritesto
asinglepage.
able to rebuild abcxyz from NVM,which does not reflect
Thesensitivityparameterisusedtotunethealgorithm
anyexpectedversion.ThedatahasbeenmesseduponNVM
fordifferentworkloadstopreventthrashing.Ourtestsshow
atthis point,yetthe diskonlyhas the previous versionV3
that,unlessthesyncaccesspatternoftheapplicationishighly
insteadofthelatestsyncversionV4.
irregular,settingthisvalueto2generallyenhancestheperfor-
Thekeytothesefrustratingproblemsisthatwedon’thave
manceofsmallsyncwritesformostdailyapplications.
theexacttimesequenceofdiskwritesandNVMwrites.To
addresstheseproblems,wepersistdiskwrite-backeventson
4.5 ConsistencybetweenNVMandDisk NVM(indicatedbythepurplebubblesontheNVMtimeline
inFigure5)tomaintainaglobalclock.Wheneveradiskwrite-
We now have two separate write paths to NVM and disk. backoccurs,if(andonlyif,forthesakeofperformance)a
SynchronouswritesarepersisteddirectlytoNVLogandmay valid previous entry exists,a write-back entry is appended
involve fewerbytes than afullpage. In contrast,anywrite to the inode log,marking the previous writes on this page
operation,whethersynchronizedornot,triggersasynchronous asexpired.Duringrecovery,onlyunexpiredoperationsare
whole-pagewrite-backsfromDRAMtodisk. replayed to the page version on the disk. For example, at
PagesontheunderlyingdiskofNVLogalwayscontainthe t10,we have O1 andO3 on the NVM,andV3 on the disk.
correctdatawiththeappropriateintra-pagewritesequences, The write-back entry (purple bubble) between O1 and O3
because a disk page is written as a checkpointof the page indicatesthatO1anditspredecessorsareexpired.Soweonly
inDRAMcache,andthefilesystemalwaysensuresthatthe replay O3 toV3,resulting in a31xyz,which is the correct
cachedpageisaccurate.However,sincewehaveconverted versionreflectingthelostV4.Thismechanismensuresthat
allsyncwritestoasynchronouswritesondisk,thereisarisk NVLogwillalwaysrebuildthelatestdatawithoutrollbackor
thatthediskpagemightpersistanolderversionofthedata errors.
ifapowerfailureoccursbeforeasynchronizeddirtypageis Itisworthmentioningthatthisalgorithmisakeyfactorin
writtenbacktothedisk.Fortunately,NVLogensuresthata enablingNVLog’sperformancetooutperformpreviousworks
fresherversionofthedataispersistedonNVM.Nevertheless, (recall I2 and P3). Without this algorithm,absorbing only
becauseweonlypersistthenecessarybytesforsyncwrites syncwritestoNVMwhilemaintainingtheDRAM-diskpath
and not all bytes of all dirty pages,there is a potential for forothernormalwrites wouldresultin confusion between
inconsistencyissues,whichcouldviolateP2. NVM and disk data versions. To avoid this confusion,for

<details>
<summary>Surrounding context</summary>

<!-- PAGE 9 -->
tweentwosyncoperations,andthencomparethemaccording t0 t1 t2 t3 t4 t5 t6 t7 t8 t9 t10 t11
O1: write(0, "abc", sync) O2: write(1, "317") O3: write(3, "xyz", sync)
toAlgorithm1.Basedonthiscomparison,wecandynami- Crash!
callyapplyorwithdrawtheO_SYNCflagonfilesthatarenot Page
Cache
originallymarkedasO_SYNC. V1 V2 V3 V4
write-back
------ write-back abc--- a317-- write-back a31xyz
TakingFigure4Normalasanexample,thetotalwritten
Disk
bytecountis110,andthedirtiedpagecountis2.InNormal
sync V1 sync V3 sync V4
mode,thesyncoperationresultsin4096*2bytesbeingwrit- ------ a317-- a31xyz
ten to NVLog. However, if it were in O_SYNC mode, only NVM
110byteswouldneedtobewritten.Basedonthisobserva- --V --1 - - last_write write(O 0,1 " abc") last_write write(O 3,3 " xyz")
tion,wecanpredictthattheperformanceofthisfilemaybe rebuild: abc--- rebuild: abcxyz
betterinO_SYNCmodeinthenearfuture,soweproactively
Figure5:Pageconsistencyonheterogeneousdevices.
markitasO_SYNC.Notethatwritten_bytesmaylargerthan
dirty_pages*4096becausetherecanberepeatedwritesto
asinglepage.
able to rebuild abcxyz from NVM,which does not reflect
Thesensitivityparameterisusedtotunethealgorithm
anyexpectedversion.ThedatahasbeenmesseduponNVM
fordifferentworkloadstopreventthrashing.Ourtestsshow
atthis point,yetthe diskonlyhas the previous versionV3
that,unlessthesyncaccesspatternoftheapplicationishighly
insteadofthelatestsyncversionV4.
irregular,settingthisvalueto2generallyenhancestheperfor-
Thekeytothesefrustratingprobl

</details>

---

### Figure 5 (Page 9) ![fig-05](figures/fig-05.png)

**Caption:** illustratesatypicalscenarioofinconsistencybe- example,P2CACHEabsorbsallwritestoNVM,thusleading
tweenthedataondiskandNVM.Attimet2,thepagecache, tounnecessaryperformancedegradationunderasynchronous
disk,andNVMareallinaconsistentstatewithversionV1. writes.
Bytimet7,thediskholdsthelatestversionV3,whileNVM
containsthepreviousversionV2,whichcanbereconstructed
4.6 CrashRecovery
fromV1andrecordedO1.ThediscrepancyarisesbecauseO2
isnotasyncwrite,andtherefore,itisnotpersistedtoNVM. TorecoverthedataonNVLogtothediskafterapowerfail-
Thefirstissueisthatifacrashoccursatt7,therecoverypro- ure,acrashreplayprocedureisintroduced.Thisprocedure
cesswillreconstructV2fromNVMandoverwritetheV3on involvesmultiplepassesthrougheachinodelogtorecover
thedisk,leadingtoanunexpecteddatarollback. eachfile.First,ittraversestheentireinodelog.Duringthis
Amorecriticalissuearisesatt10.Atthispoint,anewsync pass,logentriesassociatedwiththesamedatapageoffsetare
writeO3hasbeenperformedandsuccessfullyrecordedby linkedtogetherinsequenceviathelast_writefieldofeach
NVM,but the new data V4 has not yet been written back entry,andthelatestwriteentryforeachdatapageissaved
to the disk. In the eventofa crashhere,we wouldonlybe intoanindex.Afterthewholeindexisbuilt,thereplaystarts.
26 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 10 -->
Foreachpage,therebuilderwalksfromitslatestentryback 5 Implementation
totheearliestviathelast_writefield.Onceawrite-back
entryoranOOPentryisfound,thewalkhaltsbecausethe NVLogisimplementedintheLinuxkernel5.15(LTS)with
previousdataareeitherexpiredoroverwritten.Thedatafrom 7.3Klinesofkernelcodeandnomorethan1Klinesofcode
thetraversedentriesarethenreplayedtothedatapageonthe forauxiliarytools.Thechangestothekernelcodearelimited
disk. totheVirtualFileSystem(VFS)(0.3KLOC),thememory
managementsystem(6.2KLOC),andthedrivers(0.8KLOC).
Notethatourscanningendsatcommitted_log_tail,and
The VFS code is minimally modified to transfer neces-
anyuncommittedpartialwritesafterthispointwillbedropped.
sary events to NVLog without altering the current API se-
Thisensuresthateventhoughasinglewritemightspanmul-
mantics,thusmaintainingfullcompatibilityandtransparency
tiplepages,itwillberecoveredinanall-or-nothingmanner.
for existing applications and file systems (recall P1). The
AlsonotethatNVLogdoesnotconflictwiththejournaling
memory management system (MM) contains the majority
mechanism (e.g.,JBD) of the file system,as NVLog only
ofourwork. Allfunctions ofNVLog discussedin Section
recordsevents,notdatablocks.Afteracrash,aslongasthe
4 are implemented in MM. Meanwhile, extra page flags
underlying file system remains intact,NVLog enables the
areaddedtotrackpagestatus,andthemark/clear-dirtyand
filesystemtocatchuptotheexpectedstatus.Therefore,in
write-back functions are modified to handle the new flags.
suchcases,runningfsckshouldbethefirststep,followedby
A new drivermodule is addedto initialize DAX NVM de-
NVLogrecovery.Sincetherecoveryprocessonlyoccursafter
vicesandconfigureNVLog.Furthermore,someutilitiesare
acrashreboot,itdoesnotaffecttheperformanceofregular
providedtoinitialize,configure,andmonitorNVLogfrom
operations.Weconductedvariouscrashexperimentsonthe
userspace.Theprototypeisopensourceandcanbefoundat
experimentalplatformdescribedinSection6,andtheresults
https://github.com/BugJLU/NVLog.
showthattherecoverytimeisusuallyaround10seconds.
Aswecansee,NVLogpostponestheindex-buildingpro-
6 Evaluation
cesstotherecoveryperiod,whereaspreviousworksmaintain
theirindexduringregularruntime.Theeliminationofruntime
Inthissection,weevaluateNVLogusingmicro-andmacro-
indexingisanotherfactorcontributingtoourlightweightand
benchmarks,todemonstratetheperformanceadvantagesand
efficientdesign(recallI1).
limitationsagainstotherfilesystems.WecompareNVLog
withNOVAandSPFS,whichrespectivelyrepresentthestate-
of-the-artworkinNVMfilesystemsandNVMoverlayac-
celerators.WedidnotselectP2CACHEastherepresentative
4.7 GarbageCollection becauseitsopen-sourcecodeisincompletetorunproperly.
Unlessspecified,filesystemsandworkloadsusedefaultcon-
figurations(e.g.,ordered-journalingforExt4).
To reclaim NVM space from NVLog and respond to P4,
Alltheexperimentsareconductedonasystemequipped
a garbage collector is provided as a kernel thread. This
withIntelXeon5218R(20cores),128GBDRAM,256GBIn-
garbagecollectorperiodicallyrunsinthebackground,walk-
telOptanePMEM(128GBx2,interleaved),SamsungPM9A3
ingthroughthelogpagestocheckforanylogordatapages
1.92TBNVMeSSD,andUbuntu20.04.NotethattheSSD
thatarenolongerneeded.Alogentrybecomesobsoletewhen
usedin the evaluation has a highspeed,whereas the band-
itexpiresduetoasubsequentwrite-backorisoverwrittenby
widthoftheNVMislimitedbecauseonlytwomodulesare
alaterOOPentry.Adatapageisconsidereduselessifitsasso-
installed.Therefore,ourexperimentsroughlyrepresentthe
ciatedlogentryisobsolete.Auselessdatapageisreclaimed
lowerboundofaccelerationthatNVLogcanbring.Insystems
assoonasitisidentified,andalogpageisreclaimedonce
withslowerstorage(e.g.,SATASSDsorHDDs)andhigher
allitsentriesaredeemeduseless.Thewalkstopsbeforethe
bandwidthNVM(e.g.,morePMEMmodulesinstalled),the
latestlogpageofeachinode,asthelatestpageisobviously
performance improvement ratio of NVLog will be much
stillinuse.Thisscanningprocessdoesnotrequireanylocks,
higherthantheresultsreportedinthissection.
ensuringthatitdoesnotinterferewithforegroundoperations.
Note that emerging NVM technologies,such as RRAM
6.1 Microbenchmarks
andMRAM,mayhavesmallercapacitiescomparedtoPCM,
whichcouldleadtoNVLogencounteringsituationswhere We use multiple microbenchmarks to evaluate the perfor-
the NVM is full. In such cases, NVLog will fall back to manceofNVLogandotherfilesystems.Inthissection,we
performingsyncwritestodiskandwaitfortheGCtofree choosebothExt-4andXFSasbaselinestodemonstratethe
upavailableNVMpages.NVLogdoesnotneedtowaitfor flexible adaptability of NVLog. Similar to previous work,
GCtocomplete;aslongastherearefreepages,itcanresume NVLogdoesnotacceleratecoldI/Ofromdisk,asmostwork-
usingtheNVMsyncpath. loadsbenefitfromcaching.Therefore,tobetterdemonstrate
USENIX Association 23rd USENIX Conference on File and Storage Technologies 27

<!-- PAGE 11 -->
Ext-4 R/W = 0/10 Ext-4 R/W = 3/7 Ext-4 R/W = 5/5 Ext-4 R/W = 7/3
3000 Ext-4 3000 NVLog (AS) 3000 3000
NOVA NVLog
2000 SPFS 2000 2000 2000
1000 1000 1000 1000
0 0 0 0
0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100%
Sync percentage Sync percentage Sync percentage Sync percentage
XFS R/W = 0/10 XFS R/W = 3/7 XFS R/W = 5/5 XFS R/W = 7/3
3000 XFS 3000 NVLog (AS) 3000 3000
NOVA NVLog
2000 SPFS 2000 2000 2000
1000 1000 1000 1000
0 0 0 0
0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100%
Sync percentage Sync percentage Sync percentage Sync percentage

<details>
<summary>Surrounding context</summary>

<!-- PAGE 9 -->
tweentwosyncoperations,andthencomparethemaccording t0 t1 t2 t3 t4 t5 t6 t7 t8 t9 t10 t11
O1: write(0, "abc", sync) O2: write(1, "317") O3: write(3, "xyz", sync)
toAlgorithm1.Basedonthiscomparison,wecandynami- Crash!
callyapplyorwithdrawtheO_SYNCflagonfilesthatarenot Page
Cache
originallymarkedasO_SYNC. V1 V2 V3 V4
write-back
------ write-back abc--- a317-- write-back a31xyz
TakingFigure4Normalasanexample,thetotalwritten
Disk
bytecountis110,andthedirtiedpagecountis2.InNormal
sync V1 sync V3 sync V4
mode,thesyncoperationresultsin4096*2bytesbeingwrit- ------ a317-- a31xyz
ten to NVLog. However, if it were in O_SYNC mode, only NVM
110byteswouldneedtobewritten.Basedonthisobserva- --V --1 - - last_write write(O 0,1 " abc") last_write write(O 3,3 " xyz")
tion,wecanpredictthattheperformanceofthisfilemaybe rebuild: abc--- rebuild: abcxyz
betterinO_SYNCmodeinthenearfuture,soweproactively
Figure5:Pageconsistencyonheterogeneousdevices.
markitasO_SYNC.Notethatwritten_bytesmaylargerthan
dirty_pages*4096becausetherecanberepeatedwritesto
asinglepage.
able to rebuild abcxyz from NVM,which does not reflect
Thesensitivityparameterisusedtotunethealgorithm
anyexpectedversion.ThedatahasbeenmesseduponNVM
fordifferentworkloadstopreventthrashing.Ourtestsshow
atthis point,yetthe diskonlyhas the previous versionV3
that,unlessthesyncaccesspatternoftheapplicationishighly
insteadofthelatestsyncversionV4.
irregular,settingthisvalueto2generallyenhancestheperfor-
Thekeytothesefrustratingprobl

</details>

---

### Figure 6 (Page 11) ![fig-06](figures/fig-06.png)

**Caption:** Read,write,andsyncmixedtestsunder4KBrandomaccess.AS:allwritesareforcedtobesynchronized.
theadvantagesofNVLog’sdesignincommonusecases,our Ext-4 XFS
experimentsareconductedwithdatapre-loadedintothecache 103 E +x Nt V-4
M-j
X +F NS
VM-j
(byreadingthetestfileforonepass). NOVA NOVA
SPFS SPFS
102 NVLog NVLog
6.1.1 MixedOperationAccess 101
100B 1KB 4KB 16KB 100B 1KB 4KB 16KB
To comprehensively illustrate the performance advantages I/O size
ofNVLog’sdesign,wefirstdeploy4KBrandomread/write

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
Ext-4 R/W = 0/10 Ext-4 R/W = 3/7 Ext-4 R/W = 5/5 Ext-4 R/W = 7/3
3000 Ext-4 3000 NVLog (AS) 3000 3000
NOVA NVLog
2000 SPFS 2000 2000 2000
1000 1000 1000 1000
0 0 0 0
0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100%
Sync percentage Sync percentage Sync percentage Sync percentage
XFS R/W = 0/10 XFS R/W = 3/7 XFS R/W = 5/5 XFS R/W = 7/3
3000 XFS 3000 NVLog (AS) 3000 3000
NOVA NVLog
2000 SPFS 2000 2000 2000
1000 1000 1000 1000
0 0 0 0
0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100%
Sync percentage Sync percentage Sync percentage Sync percentage
Figure6:Read,write,andsyncmixedtestsunder4KBrandomaccess.AS:allwritesareforcedtobesynchronized.
theadvantagesofNVLog’sdesignincommonusecases,our Ext-4 XFS
experimentsareconductedwithdatapre-loadedintothecache 103 E +x Nt V-4
M-j
X +F NS
VM-j
(byreadingthetestfileforonepass). NOVA NOVA
SPFS SPFS
102 NVLog NVLog
6.1.1 MixedOperationAccess 101
100B 1KB 4KB 16KB 100B 1KB 4KB 16KB
To comprehensively illustrate the performance advantages I/O size
ofNVLog’sdesign,wefirstdeploy4KBrandomread/write
Figure7:SyncperformanceunderdifferentI/Osizes.+NVM-
testswithvaryingr/wratios(0/10,3/7,5/5,7/3)anddifferent
jreferstotheperformanceofplacingthebaselinefilesystem’s
syncwritepercentages(from0%to100%instepsof20%).
journalonNVM.
NVLog can absorb sync operations on demand due to its
consistencydesigndescribedinSection4.5.Tohighlightthe
impactofthisd

</details>

---

### Figure 7 (Page 11) ![fig-07](figures/fig-07.png)

**Caption:** SyncperformanceunderdifferentI/Osizes.+NVM-
testswithvaryingr/wratios(0/10,3/7,5/5,7/3)anddifferent
jreferstotheperformanceofplacingthebaselinefilesystem’s
syncwritepercentages(from0%to100%instepsof20%).
journalonNVM.
NVLog can absorb sync operations on demand due to its
consistencydesigndescribedinSection4.5.Tohighlightthe
impactofthisdesign,wealsotestNVLog(AS,always-sync)
6.1.2 PureSyncwithDifferentI/OSizes
inthisexperiment,representingperformancewithouttheaid
oftheconsistencydesign,whereallwritesmustbepersisted TodemonstrateNVLog’sperformancecharacteristicsunder
toNVMtoensureconsistency,similartothestrategyusedby puresyncscenarios,weevaluateddifferentsystemswithse-
P2CACHE. quentialsyncwritesacrossvariousI/Osizes.Theresultsare
TheexperimentalresultsareshowninFigure6.Thanksto showninFigure7.Inthesetests,NVLogconsistentlyaccel-
ourDRAM-NVMcooperativedesign,NVLogoutperforms erates its underlying diskFS across allsizes,achieving up
NVMFS,diskFS,andNVM-basedFSacceleratorsinmost to a 15.09x acceleration with Ext-4 and 13.54x with XFS.
cases.Innon-syncworkloads,byleveragingtheDRAMpage Wealsoevaluatedthemethodofplacingfilesystemjournal
cache, NVLog performs similarly to its baseline disk FS, onNVM,markedas"+NVM-j"inthefigure.Comparedto
achieving speeds up to 3.72x,2.93x,and 1.24x fasterthan theNVM-journalingmethod,NVLogcanstillprovideupto
NOVA,NVLog(AS),andSPFS,respectively.Inpartial-sync 7.73xaccelerationbecause(1)NVLogcanbypassboththeFS
workloads, NVLog outperforms the disk FS, NOVA, and journalinganddatawritephases,whereasNVM-journaling
SPFS by up to 4.44x,2.62x,and 324.11x,respectively. In onlyacceleratesthejournalingphase,and(2)NVLogisop-
thistest,SPFSdemonstratespoorperformance.Ourperfor- timized for small-granularity writes and has a shorter call
mance breakdown shows that 97% of its time is spent on stack.
indexing,indicatingthatitsindexingmechanismsuffersfrom Forsmallwrites,NVLogcanevenoutperformNOVAby
significantdegradationinrandomaccessscenarios.There- upto4.13x,thankstoitsarbitrary-lengthlogdesignthatelim-
sultsshowthatNVLogconsistentlymaintainsagoodbalance inateswriteamplification.However,NVLogfailstocompete
betweenDRAMandNVMaccessacrossvarioussynclevels. withNOVA(andSPFSinXFS)forlarge16KBsynchronous
Additionally,itisevidentthatNVLogistheonlysolutionthat writes.Thereasonsaretwofold:(1)NVLogcannoteliminate
doesnotintroduceanyslowdowntothelegacydiskFS. thesoftwareoverheadoftheunderlyingFSandpagecache,
28 23rd USENIX Conference on File and Storage Technologies USENIX Association
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT

<!-- PAGE 12 -->
Ext-4 XFS
7000 NOVA
NOVA NOVA Ext-4
NVLog (basic) NVLog (basic) 6000 SPFS/Ext-4 NVLog+ActiveSync NVLog+ActiveSync NVLog/Ext-4
NVLog (O_SYNC) NVLog (O_SYNC) 5000
102 XFS
4000 SPFS/XFS
NVLog/XFS
3000
101 2000
64B 256B 1KB 4KB 64B 256B 1KB 4KB 1000
I/O size
0
1 2 4 8 16

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
Ext-4 R/W = 0/10 Ext-4 R/W = 3/7 Ext-4 R/W = 5/5 Ext-4 R/W = 7/3
3000 Ext-4 3000 NVLog (AS) 3000 3000
NOVA NVLog
2000 SPFS 2000 2000 2000
1000 1000 1000 1000
0 0 0 0
0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100%
Sync percentage Sync percentage Sync percentage Sync percentage
XFS R/W = 0/10 XFS R/W = 3/7 XFS R/W = 5/5 XFS R/W = 7/3
3000 XFS 3000 NVLog (AS) 3000 3000
NOVA NVLog
2000 SPFS 2000 2000 2000
1000 1000 1000 1000
0 0 0 0
0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100% 0% 20% 40% 60% 80% 100%
Sync percentage Sync percentage Sync percentage Sync percentage
Figure6:Read,write,andsyncmixedtestsunder4KBrandomaccess.AS:allwritesareforcedtobesynchronized.
theadvantagesofNVLog’sdesignincommonusecases,our Ext-4 XFS
experimentsareconductedwithdatapre-loadedintothecache 103 E +x Nt V-4
M-j
X +F NS
VM-j
(byreadingthetestfileforonepass). NOVA NOVA
SPFS SPFS
102 NVLog NVLog
6.1.1 MixedOperationAccess 101
100B 1KB 4KB 16KB 100B 1KB 4KB 16KB
To comprehensively illustrate the performance advantages I/O size
ofNVLog’sdesign,wefirstdeploy4KBrandomread/write
Figure7:SyncperformanceunderdifferentI/Osizes.+NVM-
testswithvaryingr/wratios(0/10,3/7,5/5,7/3)anddifferent
jreferstotheperformanceofplacingthebaselinefilesystem’s
syncwritepercentages(from0%to100%instepsof20%).
journalonNVM.
NVLog can absorb sync operations on demand due to its
consistencydesigndescribedinSection4.5.Tohighlightthe
impactofthisd

</details>

---

### Figure 8 (Page 12) ![fig-08](figures/fig-08.png)

**Caption:** Activesyncoptimization. Thread number

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Ext-4 XFS
7000 NOVA
NOVA NOVA Ext-4
NVLog (basic) NVLog (basic) 6000 SPFS/Ext-4 NVLog+ActiveSync NVLog+ActiveSync NVLog/Ext-4
NVLog (O_SYNC) NVLog (O_SYNC) 5000
102 XFS
4000 SPFS/XFS
NVLog/XFS
3000
101 2000
64B 256B 1KB 4KB 64B 256B 1KB 4KB 1000
I/O size
0
1 2 4 8 16
Figure8:Activesyncoptimization. Thread number
Figure9:Scalabilityunderrandomr/wtest.
and(2)NVLogwritestobothDRAMandNVM,whileNOVA
andSPFS(aftersuccessfulprediction)writeonlytoNVM. 100
NVLog
ThehighperformanceofNOVAandSPFSinthisscenario 80 NVLog+GC
results from slowdowns in other scenarios, such as reads, 60
as confirmedin ourprevious experiments. In line withour 40
principlesandgoals,particularlyP1andP3,webelievethat 20
0
NVLog’smoderate,non-aggressiveaccelerationissufficient
1000
toenhancelowerdiskFSwhileprovidingbetterperformance
500
acrossabroadrangeofmixeddailyscenarios.
0
0 20 40 60 80 100 120 140
Time (sec)
6.1.3 ActiveSync
Figure10:Garbagecollectionperformance.Thefigureshows
To investigate the performance benefits of the active sync theNVMusageandthethroughputofNVLogwithorwithout
mechanism,wetestNVLogandNOVAwithsmallsyncwrites garbagecollection.
oflessthan4KB.Inthistest,synchronizationisenforcedby
issuingfsynccallsaftereachwriteoperation.Wealsomea-
suredtheperformanceoftheO_SYNCversionNVLogasan fails to scale over multiple threads,and its read-after-sync
slowdown.
upper bound. Figure 8 shows the result. With active sync
Note that there is a performance degradation from 8 to
enabled,NVLog’sp

</details>

---

### Figure 9 (Page 12) ![fig-09](figures/fig-09.png)

**Caption:** Scalabilityunderrandomr/wtest.
and(2)NVLogwritestobothDRAMandNVM,whileNOVA
andSPFS(aftersuccessfulprediction)writeonlytoNVM. 100
NVLog
ThehighperformanceofNOVAandSPFSinthisscenario 80 NVLog+GC
results from slowdowns in other scenarios, such as reads, 60
as confirmedin ourprevious experiments. In line withour 40
principlesandgoals,particularlyP1andP3,webelievethat 20
0
NVLog’smoderate,non-aggressiveaccelerationissufficient
1000
toenhancelowerdiskFSwhileprovidingbetterperformance
500
acrossabroadrangeofmixeddailyscenarios.
0
0 20 40 60 80 100 120 140
Time (sec)
6.1.3 ActiveSync

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Ext-4 XFS
7000 NOVA
NOVA NOVA Ext-4
NVLog (basic) NVLog (basic) 6000 SPFS/Ext-4 NVLog+ActiveSync NVLog+ActiveSync NVLog/Ext-4
NVLog (O_SYNC) NVLog (O_SYNC) 5000
102 XFS
4000 SPFS/XFS
NVLog/XFS
3000
101 2000
64B 256B 1KB 4KB 64B 256B 1KB 4KB 1000
I/O size
0
1 2 4 8 16
Figure8:Activesyncoptimization. Thread number
Figure9:Scalabilityunderrandomr/wtest.
and(2)NVLogwritestobothDRAMandNVM,whileNOVA
andSPFS(aftersuccessfulprediction)writeonlytoNVM. 100
NVLog
ThehighperformanceofNOVAandSPFSinthisscenario 80 NVLog+GC
results from slowdowns in other scenarios, such as reads, 60
as confirmedin ourprevious experiments. In line withour 40
principlesandgoals,particularlyP1andP3,webelievethat 20
0
NVLog’smoderate,non-aggressiveaccelerationissufficient
1000
toenhancelowerdiskFSwhileprovidingbetterperformance
500
acrossabroadrangeofmixeddailyscenarios.
0
0 20 40 60 80 100 120 140
Time (sec)
6.1.3 ActiveSync
Figure10:Garbagecollectionperformance.Thefigureshows
To investigate the performance benefits of the active sync theNVMusageandthethroughputofNVLogwithorwithout
mechanism,wetestNVLogandNOVAwithsmallsyncwrites garbagecollection.
oflessthan4KB.Inthistest,synchronizationisenforcedby
issuingfsynccallsaftereachwriteoperation.Wealsomea-
suredtheperformanceoftheO_SYNCversionNVLogasan fails to scale over multiple threads,and its read-after-sync
slowdown.
upper bound. Figure 8 shows the result. With active sync
Note that there is a performance degradation from 8 to
enabled,NVLog’sp

</details>

---

### Figure 10 (Page 12) ![fig-10](figures/fig-10.png)

**Caption:** Garbagecollectionperformance.Thefigureshows
To investigate the performance benefits of the active sync theNVMusageandthethroughputofNVLogwithorwithout
mechanism,wetestNVLogandNOVAwithsmallsyncwrites garbagecollection.
oflessthan4KB.Inthistest,synchronizationisenforcedby
issuingfsynccallsaftereachwriteoperation.Wealsomea-
suredtheperformanceoftheO_SYNCversionNVLogasan fails to scale over multiple threads,and its read-after-sync
slowdown.
upper bound. Figure 8 shows the result. With active sync
Note that there is a performance degradation from 8 to
enabled,NVLog’sperformanceisupto1.62xfasterthanthe
16 threads in both NOVA and NVLog. This is due to the
vanilla one,and up to 3.22x faster than NOVA under 64B
saturationofthelimitedNVMwritebandwidth,asourtestbed
smallwrites.ThesmallertheI/Osizes,themorepronounced
onlyhastwointerleavedPMmodules.Theperformancedrop
theeffectofactivesync,asitcanreducemorewriteamplifica-
tion.Theactivesyncmechanismhelpsfsyncachieve86.21% in NVLog is not related to our design,since NVLog does
to94.17%oftheperformanceofO_SYNC,demonstratingthe notintroduceanyadditionallocks.Thetestisstoppedat16
threadsbecauseourtestbedonlyhas20cores.
effectivenessofthisoptimization.
6.1.5 GarbageCollection
6.1.4 Scalability
We perform an 80GB sync write teston NVLog and track
TomeasurethescalabilityofNVLog,weconducta4KBran- boththeNVMusageandthroughputtodemonstratetheeffec-
domread/writetestwithmultiplethreadsaccessingdifferent tivenessandperformanceimpactofgarbagecollection.The
files,varyingthenumberofthreadsfrom1to16.Theread- resultsareshowninFigure10.Thegarbagecollectionscan
writeratioissetto1:1,withallwritesbeingsynchronized. intervalissetto10seconds,whichiswhythefigureshowsa
TheresultisshowninFigure9.Asthenumberofthreadsin- dropinNVMusageevery10seconds.Inthefirsttworounds,
creases,NVLogscaleswellandoutperformsallcompetitors. thespacereclamationisnotobviousbecausethewrite-back
ForExt-4-basedsystems,NVLogoutperformsNOVA,Ext- process has not yet been activated. Throughout the entire
4,andSPFSbyupto1.94x,3.11x,and8.87x,respectively. process,theNVMusageofthegarbagecollection-enabled
ForXFS-basedsystems,NVLogoutperformsNOVA,XFS, NVLogdoesnotexceed22GBandeventuallydropstonearly
and SPFS by up to 1.91x, 2.93x, and 28.18x, respectively. zero.Theperformancefluctuationsseeninthethroughputare
NVLogperformswellbecause(1)iteffectivelyusesDRAM causedbythepageallocator.Ourimplementationincludes
and NVM separately to serve reads and writes, and (2) it aper-CPUNVMpagepoolthathelpsimproveperformance.
doesnotintroduceanyadditionallockstothesoftwarestack. Theobservedperformancedropsindicatethattheper-CPU
SPFSshowspoorperformanceduetoitssecondaryindexthat poolisdrainedandisallocatingnewpages.Garbagecollec-
USENIX Association 23rd USENIX Conference on File and Storage Technologies 29
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT
)s/BM(
tuphguorhT
)BG(
egasU
MVN

<!-- PAGE 13 -->
1e5 1e4
Ext-4 3
104 S NP VF LS
og (AS)
E Sx Pt F- S4 3 E Nx Ot V-4 A
NOVA 2 NOVA NVLog NVLog NVLog 2
1
1
103
0 0
Fileserver Webserver Varmail Fillseq Readseq R.rand.w.rand A B C D E F

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Ext-4 XFS
7000 NOVA
NOVA NOVA Ext-4
NVLog (basic) NVLog (basic) 6000 SPFS/Ext-4 NVLog+ActiveSync NVLog+ActiveSync NVLog/Ext-4
NVLog (O_SYNC) NVLog (O_SYNC) 5000
102 XFS
4000 SPFS/XFS
NVLog/XFS
3000
101 2000
64B 256B 1KB 4KB 64B 256B 1KB 4KB 1000
I/O size
0
1 2 4 8 16
Figure8:Activesyncoptimization. Thread number
Figure9:Scalabilityunderrandomr/wtest.
and(2)NVLogwritestobothDRAMandNVM,whileNOVA
andSPFS(aftersuccessfulprediction)writeonlytoNVM. 100
NVLog
ThehighperformanceofNOVAandSPFSinthisscenario 80 NVLog+GC
results from slowdowns in other scenarios, such as reads, 60
as confirmedin ourprevious experiments. In line withour 40
principlesandgoals,particularlyP1andP3,webelievethat 20
0
NVLog’smoderate,non-aggressiveaccelerationissufficient
1000
toenhancelowerdiskFSwhileprovidingbetterperformance
500
acrossabroadrangeofmixeddailyscenarios.
0
0 20 40 60 80 100 120 140
Time (sec)
6.1.3 ActiveSync
Figure10:Garbagecollectionperformance.Thefigureshows
To investigate the performance benefits of the active sync theNVMusageandthethroughputofNVLogwithorwithout
mechanism,wetestNVLogandNOVAwithsmallsyncwrites garbagecollection.
oflessthan4KB.Inthistest,synchronizationisenforcedby
issuingfsynccallsaftereachwriteoperation.Wealsomea-
suredtheperformanceoftheO_SYNCversionNVLogasan fails to scale over multiple threads,and its read-after-sync
slowdown.
upper bound. Figure 8 shows the result. With active sync
Note that there is a performance degradation from 8 to
enabled,NVLog’sp

</details>

---

### Figure 11 (Page 13) ![fig-11](figures/fig-11.png)

**Caption:** Filebenchperformance. Figure12:RocksDBperformance. Figure13:YCSBbenchmarkonSQLite.
tionalleviatesthissituationbyreturningunusedpagesbackto Ext-4exhibitsimilarperformance,significantlyoutperform-
theper-CPUpool.Overall,thegarbagecollectoriseffective ingNOVAduetotheiruseofafastDRAMpagecache.For
anddoesnotnegativelyimpactperformance. example,NVLogdemonstrates3.55xand2.10xtheperfor-
manceofNOVAinthefileserverandwebserverwork-
6.1.6 CapacityLimit loads, respectively. NVLog (AS) requires all writes to be
synchronized,whichresultsinworseperformancethanstan-
We recognize that emerging NVM technologies may have dardNVLoginfileserver.Nonetheless,NVLog(AS)still
relatively small capacities, so we test the performance of outperformsNOVAby1.53x,primarilyduetotheDRAM-
NVLog under capacity-limited conditions. We restrict the enabledreads.Inthevarmailworkload,NVLogis2.84xand
availableNVMsizeto10GB(abouthalfofthepeakusage 2.65xfasterthanExt-4andSPFS,respectively,but25.98%
reported in Figure 10) and then use db_bench (will be in- slowerthanNOVA.SPFSfailstoeffectivelyaccelerateExt-
troducedinSection6.2.2)withitstypicalworkloadstotest 4 in varmail because it requires a prediction period be-
NVLog’s performance. For read (readseq) and uniformly foreabsorbingsyncwritestoNVM.However,varmailsyn-
random read-write (readrandomwriterandom) workloads, chronouslywritestoscatteredfilesonlytwiceperfile,pre-
limiting the NVM capacityhas no impacton performance. ventingSPFSfrompredictingandabsorbingmostofthese
Forthefullysynchronouswrite(fillseq)workload,perfor-
scatteredsync writes. The relatively lowerperformance of
mancedropsby57%comparedtotheunlimitedcaseshown NVLogcomparedtoNOVAinvarmailisduetothedouble-
inFigure12,butitisstill2.25xfasterthanExt-4. write to both DRAM and NVM. Nevertheless,we believe
thatretainingtheDRAMcachehelpstoprovideamorebal-
6.2 Macrobenchmarks ancedperformanceindailyworkloads,wheresyncoperations
constituteonlyasmallportion.
Duetothesimilarperformancetrendsobservedacrossdiffer-
entdiskFSbaselinesinthemicrobenchmarks,wewilluse
6.2.2 RocksDB
onlyExt-4asthebaselineinthemacrobenchmarks.
RocksDB [9] is an LSM-tree-based key-value database
6.2.1 Filebench for server workloads. Data written to RocksDB is first
recordedinawrite-aheadlog(WAL)andthenasynchronously
Filebench [3] provides 3 representative macrobenchmark
written to the LSM tree (SST files). Reading data from
scriptstosimulatedifferentserverworkloads:fileserver,
RocksDB involves reading from the SST files. RocksDB
a non-sync, write-intensive workload with a 1:2 r/w ratio;
includes db_bench as its testing suite. To demonstrate
webserver,aread-intensiveworkloadwitha10:1r/wratio;
NVLog’sperformanceunderdifferentconditions,weselected
andvarmail,abalancedread/sync-write1:1workloadwith
threetestsindb_bench:sequentialwrite(fillseq),sequen-
smallI/Osize.Thedetailedconfigurationsoftheseworkloads
tial read (readseq), and multi-threaded mixed read/write
arelistedinTable1.
(readrandomwriterandom). The value size is set to 4KB,
andthelevel1filesizeissetto512MB.Weinitiallyruna

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
1e5 1e4
Ext-4 3
104 S NP VF LS
og (AS)
E Sx Pt F- S4 3 E Nx Ot V-4 A
NOVA 2 NOVA NVLog NVLog NVLog 2
1
1
103
0 0
Fileserver Webserver Varmail Fillseq Readseq R.rand.w.rand A B C D E F
Figure11:Filebenchperformance. Figure12:RocksDBperformance. Figure13:YCSBbenchmarkonSQLite.
tionalleviatesthissituationbyreturningunusedpagesbackto Ext-4exhibitsimilarperformance,significantlyoutperform-
theper-CPUpool.Overall,thegarbagecollectoriseffective ingNOVAduetotheiruseofafastDRAMpagecache.For
anddoesnotnegativelyimpactperformance. example,NVLogdemonstrates3.55xand2.10xtheperfor-
manceofNOVAinthefileserverandwebserverwork-
6.1.6 CapacityLimit loads, respectively. NVLog (AS) requires all writes to be
synchronized,whichresultsinworseperformancethanstan-
We recognize that emerging NVM technologies may have dardNVLoginfileserver.Nonetheless,NVLog(AS)still
relatively small capacities, so we test the performance of outperformsNOVAby1.53x,primarilyduetotheDRAM-
NVLog under capacity-limited conditions. We restrict the enabledreads.Inthevarmailworkload,NVLogis2.84xand
availableNVMsizeto10GB(abouthalfofthepeakusage 2.65xfasterthanExt-4andSPFS,respectively,but25.98%
reported in Figure 10) and then use db_bench (will be in- slowerthanNOVA.SPFSfailstoeffectivelyaccelerateExt-
troducedinSection6.2.2)withitstypicalworkloadstotest 4 in varmail because it requires a prediction period be-
NVLog’s performance. For read (readseq) and uniformly foreabsorbingsyncwritestoNVM.However,varmailsyn

</details>

---

### Table 1 (Page 13)

**Caption:** (readrandomwriterandom). The value size is set to 4KB,
andthelevel1filesizeissetto512MB.Weinitiallyruna

---

