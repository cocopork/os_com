# References

1. datainPcanonlyexistinsidetransactionsonP. toallowforcyclicdatastructures.
Details:Theprogramcancreateamutablereferencetopersistent LikeRust’sRcandArc,PrcandParcprovideamethod,pclone(),
databycallingborrow_mut()orlock()onasmartpointer.Since tocreateanewreferencetotheshareddataandincrementtherefer-
bothofthesefunctionsrequireajournalobjectasaparameter,they encecount.Thereferencecountsarepersistentandmustbelogged,
canonlybecalledinsideatransaction(TX-Journal-Only). sopclone()takesajournalobjectargument.
Theresultingmutablereferenceobject(eitheraPRefMutora AllocationTheonlywaytoallocatepersistentmemoryisbycre-
PMutexGuard)isstranded,soitwillbedestroyedwhenitgoesout atingPbox,Prc,orParcinstances.Sincetheconstructorsforthese
ofscopeattheendofthetransaction. typesrequireajournalobject,allocationcannotoccuroutsidea
Thereferencethatopen()returnstotherootobjectisimmutable, transaction.
soinitially,therearenomutablereferencestopooldataavailable Deallocation When a reference count goes to zero (for Prc or
outsideatransaction. Parc)oraPboxgoesoutofscope,thevariableisłdroppedžsignify-
Since new mutable references that a transaction creates are ingthattheallocatorcanreclaimthememory.However,insteadof
stranded,thenumberofsuchreferencesoutsideatransactioncan- releasingitimmediately,Corundumlogsthereleaseandperforms
notincrease,sotherewillneverbesuchareference. itduringtransactioncommit.
Loggingoccursindrop()(i.e.,thedestructor)forPrc,Parcand
DesignGoal3(Tx-Are-Atomic)Holds:Forpersistentdata,Corun-
Pbox.Corundummustensurethatdeallocationonlyoccurswithin
dum’satomicityguaranteereliesontheatomicityofthememory
atransaction.
allocatorandonallmodificationstopersistentdatabeinglogged.
This guarantee holds since the destruction of an object only
Theallocatorandjournalobjectensurethatallocationsdonot
occursinresponsetoachangeinanotherpersistentobject(e.g.,
becomepersistentuntilthetransactioncommits.Therefore,ona
thedestructionofthelastreferencetothatobject).SinceCorun-
systemfailureorpanic!(),theallocationsrollbacktoreclaimthe
dumonlyallowschangestopersistentmemoryinsidetransactions
allocatedmemory.
(Mutable-In-Tx-Only),theresultingobjectdestructionwilloccurin
Corundum enforces logging by requiring a journal object to
thesametransaction.
make changes to data. To modify persistent data, the program
needsamutablereferenceobjectfromPRefCell::borrow_mut()
3.7 MemoryAllocation
orPMutex::lock().Thereferenceobjectperformsundologging
Corundum extends Rust’s reference-counting memory manage-
thefirsttimeitisdereferenced.
mentsystemtopreventpersistentmemoryleaks(intheabsenceof
Atomicityshouldincludeupdatestovolatilestateaswell,since
cycles)andmultiple-frees.Corundumprovidesanadditionalguar-
atransactioncanabortifitcallspanic!().Corundumtransactions
anteethatisnecessaryforpersistentmemory:Itensuresthat,by
aretriviallyatomicforvolatilestatebecausetheycannotmodify
theendoftheallocatingtransaction,thenewlyallocatedpersistent
volatilestate(TX-No-Volatile-Mutability).
memoryisreachablefromsomepreviouslyallocatedpersistent
DesignGoal4(No-Races)Holds:Rustpreventsdataracesand
memory.Thisensuresthatcrashes(whichinvalidateallvolatile
unsynchronizedaccessusingthemutabilityinvariant,theMutex
pointers)donotleakvolatilememory.
type,andmarkertypestorestrictdatamovementbetweenthreads.
DesignGoal6(No-Acyclic-Leaks)Holds:
Corundum takes the same approach by providing PMutex, and
CorundumaddsthreemechanismsextendingRust’sreference
achievesthesamesafetyguarantees.
countingmechanismtopreventmemoryleaksinacyclicpersistent
DesignGoal5(Tx-Are-Isolated)Holds:Isolationrequiresthat datastructures.First,theatomicityofmemoryallocationswithin
changesinanuncommittedtransactionarenotvisibletoconcur- a transaction prevents the creation of orphaned data if a trans-
rentlyexecutingcode. actiondoesnotcommit.Second,thetransactioncannotassigna
435

<!-- PAGE 8 -->
ASPLOS’21,April19–23,2021,Virtual,USA MortezaHoseinzadehandStevenSwanson
newly-allocatedPMEMregiontoacapturedvolatilevariable(TX- loggingonlyhappenswhen*tdereferencesthereferenceobject
No-Volatile-Mutability).Thispreventspersistentdatafrombeing (Line10).Forth,aswritten,Nodeandappendonlyworkonpool
keptalivesolelybyavolatilereference.Third,sincethepersis- typeP.AmorecompleteimplementationwouldmakePageneric
tentpointerstypesare!TxOutSafe,PMEMdatacannotescapethe typeparameter,sotheycouldworkonanypooltype.
transactionviathetransaction’sreturnvalue.
Asaresult,theonlywayanewPMEMallocationcanoutlive
3.9 LimitationsandPotentialImprovementsto
thetransactionistobecomereachablefromaregionofpersistent
Rust
memorythatwasallocatedinanearliertransaction.
Theargumentabovehingesontheinvariantthatareference Corundum’sdesignstaticallypreventsmanybutnotallbugsthat
toorphanedmemorycannotexistoutsideatransaction.However, mightoccurinpersistentprograms.ThedesigndecisionsofRust
Rust’smechanismforspawninganewthreadprovidesapotential alsoimpactCorundum’sdesignandplacesomelimitsonwhatit
escape.Considerthisexample: canachieve.
UncaughtBugsCorundumaimstoprotecttheprogrammerfrom
1 P::transaction(|j| {
errorsthatviolatethebasicrulesofpersistentmemoryprogram-
2 let a = Parc::new(j, 42);
mingasenshrinedinitsdesigngoals.However,Corundumdoes
3 thread::spawn(move |k| { notattempttoprotectagainsthigherlevelerrors(e.g.,whetherthe
4 let b = a; algorithminourexamplecorrectlyappendstoalinkedlist).
5 }); DynamicChecksInsomecases,Corundumprovidesdynamic,
6 }); ratherthanstatic,checks.Inthesecaseswecouldnotfindawayto
enforcethemwithRust’stypesystem.
Rust’s thread::spawn() function executes its argument
Corundumperformsdynamiccheckstoprotectagainstunsafe
(alambda)inanewthread.Inthecode,aisanorphanbutitmoves
dereferencing of VWeak pointers from DRAM into PM that can
tothethread’sscope.Thethread’sbodyisoutsidethetransaction,
arisewhenapoolcloses.Dereferencingthesepointersiscommon
soourinvariantdoesnothold.Topreventthis,Corundummakes
śimagineavolatileindexthatstorespointerstopersistentobjects
PboxandParc!Sendtopreventtheircapturebyortransmissionto
śsostaticcheckswouldbepreferable.AnenhancedversionRust’s
anotherthread.VWeakremainsSend,soitcanbeusedtotransmit
lifetimemechanismmightbeofuseinthiscase,sinceitmightbe
persistentstatebetweenthreads.
abletokeepthepoolopenuntilallpointersintoitwentoutof
scope.
3.8 Example
ThreadsinTransactionCorundumgoesthroughsomecontor-
Listing1implementsappend()forapersistentlinkedlistinCorun- tionstomakeitsafetospawnathreadinsideatransaction,since
dum. A Node contains an integer and a link to the next Node. thereisnowaytorestrictwherethreadspawningispossible.The
ThelinkisoftypePRefCell<Option<Pbox<Node,P>>,P>,which challengeisthatthread::spawn()mayleakanunreachableParc
mightseemdaunting,butthisistypicalforaRustpointerdeclara- whencalledinatransaction.Topreventthis,Parcis!Send,which
tion.Tobreakitdown:PBox<Node, P>ispointertoaNodeinpool requiresusingParc::VWeaktopasspersistentpointerstochild
P.Option<>allowsthepointertobeNone.WrappingtheOption threads,whichiscumbersome.
inPRefCellallowsformodificationviainteriormutability. AsolutionwouldbetogeneralizeRust’sabilitytoboundthevari-
Thefunctionappend()recursivelyfindstheendofthelistn, ablesthatatransactioncancapturetoincludefunctions.Wecould
andaddsaNode.Line7usesPRefCell::borrow_mut()togeta thenmakethread::spawn()!TxInSafetopreventthetransac-
mutablereference,t,totheOptionobjectthePRefCellcontains. tionfromcallingit.
Line8usesRust’smatchconstructtosafelyhandleallpossible DeadlockCorundumdoesnotpreventdeadlockdespiteseveral
valuesof t:NoneorSome.IntheSome(i.e.,non-null)case,itbinds demonstrationsthatthisispossibleinaTMsystem[6,15,32,38].
the content of the Option (which has type Node) to succ, and Weomitteddeadlockdetectionandrecoveryforsimplicityandto
recursivelycallsappend(). alignPMutex’sbehaviorwithMutex’s.
IftheOptionisNone,thecodehasreachedtheendofthelist. Log-FreeProgrammingCorundumismorerestrictivethanmost
Line10createsaPBoxtoallocateanewNodewithvaluevanda existingPMlibraries.Forinstance,manyhigh-performancePM
nextpointerequaltoNone.ItwrapsthePBoxinanon-nullvalue datastructuresarelog-freeandusecarefully-orderedupdatesto
oftypeOption,andassignsittothemutablereference. ensurecrashconsistency.Morepermissivelibrariesallowthis,but
Functiongo()opensłlist.poolžandbindsittopooltypeP.The such code would not compile under Corundum. Ideally, Corun-
rootpointerwillholdaNodestruct.Line19startsatransaction, dumcouldgrowtoincludeunsafefacilitiesthatallowforlog-free
whichprovidesajournalobject,whichLine20passestoappend(). programmingwithoutcompletelysacrificingitssafetyproperties.
Severalaspectsofthecodearenotable.First,headandnareboth CyclicReferencesLikeallreference-countingmemorymanage-
immutable,sochangesarenotpossibleuntilborrow_mut()uses mentsystems,Rust(andCorundum)canleakmemoryincyclic
interiormutabilitytoreturnamutablereferenceobject.Second, datastructures.TheconsequencesaremoresevereforCorundum,
wemustpassjintoappend()toensureitexecutesinatransac- sincethememoryispersistent.Severalsolutionsarepossible(e.g.,
tiontherebyallowingthecalltoborrow_mut()andthememory amoregeneralgarbagecollectionmechanism),buttheywould
allocation(Line10).Third,althoughwecreatecallborrow_mut() increasecomplexity,reduceperformance,andcreateamismatch
foreverylinkinthelist,Corundumonlylogsthelastone,since betweenCorundum’sbehaviorandRust’s.
436

<!-- PAGE 9 -->
Corundum:Statically-EnforcedPersistentMemorySafety ASPLOS’21,April19–23,2021,Virtual,USA
Table2:CorundummorestaticchecksthanotherPMEMlibraries,usingthemtomeetmostofitsdesigngoals.(’S’=Static,
’D’=Dynamic,’M’=Manual,’GC’=GarbageCollection,’RC’=ReferenceCounting)
System Only-P-Object InteP rptr os o-A lre- NS Vaf -e
to-V V-to-NV
AtoT mx i- cA itr ye-At Io som laic
tion
No-Leaks
NV-Heaps[11] M D S M S S M RC
Mnemosyne[36] M D S M S S M M
libpmemobj[33] M D M M M M M M
libpmemobj++[33] M D M M M S M M
NVMDirect[7] D D S D M S/M S/M M
Atlas[9] M M M M M S M GC
go-pmem[9] M M M M M S M GC
Corundum S S/D S D S S S RC
OtherLanguagesWechoseRustasthebasisforCorundumaf- Table3:AddingpersistencetodatastructureswithCorun-
terconsideringseveralalternatives.Cisnotoriouslyunsafe.Well- dumrequiresfewerchanges(measuredinlinesofcode)than
behaved C++ code is an improvement and NV-Heaps and the PMDK.
libpmemobj’sC++bindingsdemonstratethatC++smartpoint-
ersandlambdascanprovidesomeofCorundum’schecks,butthere App Rust Corundum C++ PMDK
areseveralsignificantgaps.Forinstance,thereisnowaytolimit
LinkedList 192 +19(9.9%) 146 +45(30.8%)
thetypesalambdacancapture.
Binarytree 256 +12(4.7%) 208 +41(19.7%)
Go[1]emphasizessimplicityandgo-pmem[14]providesbasic
HashMap 165 +10(6.1%) 137 +42(30.7%)
PMEMprogrammingfacilities.However,Godoesnotallowsmart
pointersorprovideasufficientlyexpressivetypesystemtostatically
enforcetheinvariantsthatCorundumprovides. 4.1 StaticChecking
Pony[2]isanewlanguagewithsimilardesigngoalstoRust.For
Corundumaimstomaketheprogrammer’slifeeasierbystatically
instance,ithasasophisticatednotionofmutabilityandstatically
enforcingPMsafetyatcompiletimeratherthanrelyingondynamic
preventsdataraces,justasRustdoes.However,Ponyislessmature
checksandtestingtoidentifybugs.Tomeasureitssuccessinthis
andmorecomplexthanRust.
regard,wecompareitwithotherPMEMprogrammingsystems.
Table2summarizeshowCorundumandotherPMlibrariesde-
tectviolationsofCorundum’ssixdesigngoals.Inthetable,łSž
3.10 WhatisEssentialandWhatIsRust?
(forłStaticž)meansthatthecompilereitherenforcestheinvariant
ThebiggestopenquestionforCorundumiswhataspectsofits automatically(e.g.,bygeneratingsafecode)ordetectsanyviola-
design(andourcorrectnessargument)arebyproductsofchoos- tionsandreportsthem,łDž(łDynamicž)meansthatthesystem
ingRustandwhichrepresentsomethingmorefundamentalabout willidentifytheproblematruntimeandexitappropriately,and
persistentmemorysafety. łMž(łManualž)meansthatthesystemdoesnotdetectviolations,
Forinstance,CorundumisuniqueamongPMEMlibrariesinsep- sotheywillmanifestasacrash,datacorruption,orothererror.For
aratingcodethatmodifiespersistentstatefromcodethatmodifies No-Leaks,łGCžmeansthesystemprovidesgarbagecollection,and
volatilestate.Ourcorrectnessargumentreliesonthispropertyin łRCžmeansthatreferencecountingisused.
severalplaces,butitisnotclearwhetherthisisafundamentally ThetableshowsthatCorundumenforcesalmostallitsinvariants
goodideaforPMEMprogrammingorsimplysomethingthatwas atcompiletime,comparedtotherelativelyfewcompile-timechecks
helpfulinensuringsafetyandwasimplementableinRust. othersystemsprovide.
ItwouldbeinstructivetotrytoreplicateCorundum’sfunctional- Insomecases,thisdifferencerepresentsadesigntrade-off.For
ityinanotherlanguage.C++seemslikethemostlikelymainstream instance,NVMDirectexplicitlysupportsunloggedstoresasperfor-
candidate,sinceithasaflexibletypesystem.RecreatingCorun- manceoptimization.Likewise,fourofthesystemsallowunsynchro-
dum’s approach in C++ would require first recreating the Rust nizedaccesswhichisfasterbutlesssafe.ACorundumprogrammer
memorysafetyguaranteesthatCorundumrelieson.Thisseems couldusesimilartechniquestoimproveperformancewithunsafe
challenging.Moreilluminatingwouldbetotrytoachievethesame blocks.
goalsusingamoreidiomaticC++approach.
4.2 EaseofUse
AkeygoalofCorundumistomakewritingsafepersistentmemory
4 EVALUATION
programseasier.Qualitatively,wewouldexpectthatthestronger
WeevaluateCorundumalongthreeaxes:itssuccessinstatically staticguaranteesthatCorundumprovidesshouldleadtolessde-
enforcingPMsafetyproperties,itseaseofuse,anditsperformance. bugging.Thisisespeciallyvaluablesincemanyofthebugsthat
437
secaR-oN

<!-- PAGE 10 -->
ASPLOS’21,April19–23,2021,Virtual,USA MortezaHoseinzadehandStevenSwanson
Table4:Microbenchmarks.Thefirstthreeareusedtocom- Table 5: Corundum’s basic operation latency for durabil-
paretheperformanceofCorundumwithPMDK.Wordcount ityandsafetysupportmeasuredonIntel’sOptaneDCand
measuresCorundum’sscalabilitywiththreadcount. Battery-BackedDRAM,with50Koperationspertest.
BST Atransaction-free(inPMDKandCorundum)and Operation OptaneDC DRAM
failure-atomicimplementationofaBinarySearch Avg(ns) Avg(ns)
Tree Deref 0.9 1.0
KVStore AsimpleKey-Valuestoredatastructureusinghash DerefMut(the1sttime) 467 235
map
DerefMut(notthe1sttime) 0.4 0.4
B+Tree Anoptimized,balancedB+Treewith8-wayfanout.
Alloc(8B) 734 241
wordcount Countstheoccurrencesofeachwordinacorpus
Alloc(256B) 706 264
oftextusingahashmapandproducer/consumer
Alloc(4kB) 1685 1907
threads
Dealloc(8B) 632 384
Dealloc(256B) 598 249
Dealloc(4kB) 675 248
Corundumprotectsagainstwouldmanifestduringafailure,mak- Pbox:AtomicInit(8B) 822 416
ingthemmoredifficulttotest.OurexperienceusingCorundum Prc:AtomicInit(8B) 2089 1210
bearsthisout:oncecodecompiles,itworksreliably.Gettingthe ParcAtomicInit(8B) 3508 2304
codetocompilecantakeawhile. TxNop 198 198
Quantitatively,wecanmeasureprogramingeffortbylinesof DataLog(8B) 574 253
code needed to add persistence to a conventional program. We
DataLog(1kB) 1070 500
implementedthreedatastructuresinC++andRustandthenadded
DataLog(4kB) 2463 1510
persistenceusingPMDKandCorundum.Table3showsthatCorun-
DropLog(8B) 29 28
dumrequiredaddingfewerlinesinbothrelativeandabsoluteterms.
DropLog(32kB) 28 28
Pbox::pclone(8B) 698 314
4.3 EvaluationPlatform
Prc::pclone 13 8
Ourtestplatformhasdual24-coreCascadeLakeprocessors.The Parc::pclone 333 170
CPUsareengineeringsampleswithspecssimilartotheXeonPlat- Prc::downgrade 6 6
inum 8160. In total, the system has 384 GB (2 socket × 6 chan- Parc::downgrade 335 174
nel × 32 GB/DIMM) of DRAM, and 3 TB (2 socket × 6 channel Prc::PWeak:upgrade 9 9
×256GB/DIMM)ofIntelOptaneDCDIMMs.Ourmachineruns
Parc::PWeak::upgrade 321 175
Fedora27withLinuxkernelversion4.13.0.
Prc::demote 42 43
CorundumusessomeunstablefeaturesofRust,soweuseRust
Parc::demote 75 75
Nightlyversion1.52.0builtwith‘release’profile.Wecompared
Prc::VWeak::promote 12 13
Corundum with PMDK 1.8, Atlas, Mnemosyne built with ‘-O2’.
Parc::VWeak::promote 352 175
Allofthemuse‘clflushopt’fordurabilitywithoutusingnon-
temporalstore.Thegocompilerappliesoptimizationstogo-pmem
bydefault.WeuseExt4-DAXtomountthepersistentmemoryand
createthepoolfiles. Formemoryallocation,Corundumusesabuddysystem[20]
whichperformssmallallocationsbysplittinglargefreeblocks,and
4.4 Performance coalescingsmall,freeadjacentblocksondeallocationtoyieldlarger
freeblocks.Therefore,smallfreeblocksaremoreavailablethan
WecomparedourlibrarywithPMDK’slibpmemobjandlibpmem-
largefreeblocks.Forexample,afreeblockofsize8192Bcanbe
obj++byportingsomePMDKdatastructurestoAtlas,Mnemosyne,
splitinto1024smallfreeblocksof8B,oronly2largeblockofsize
go-pmem,andCorundum.
4kB.Table5confirmsthisfact.Incontrasttoallocation,freeing
4.4.1 BasicOperationPerformance. Table5reportsthelatencyof memorytakesalmostconstanttime,becausemergingisrare.
basicoperationsmeasuredontheplatformdescribedinSection4.3. Thefailure-atomicinstantiationoperation(AtomicInit)allocates
Toevaluatetheimpactofstoragetechnology,wemeasurethese newmemoryandfillsitwithagivenvalueatomicallyusinglow-
operationsonbothOptaneDCpersistentmemoryandDRAM. levelredologgingintheallocator.Thisoperationisasfastasthe
Tomeasuredereferencingoperations,weuseaPbox<i32>.Deref- allocationbecausetheallocationistheonlymajorpartofit.
erencingapersistentpointerinvolvesaddresstranslationandmem- Corundumpreallocatesaper-threadjournalobject,sorunning
oryindirection.TheRustcompilertendstokeepthebaseandoffsets anemptytransaction(TxNop)doesnotwritetothePM.
foraddresstranslationinregisters.Asaresult,thedereferencing DataLogshowsthelatencyoftakinganundologforadatawith
operationperformslessthan1ns,forbothreadandwrite.How- 8B,2kB,and32kBsizes.Itrequiresallocatingmemoryandcopying
ever,writingforthefirsttimerequiresloggingwhichtakesaround datatotheloglocation.Therefore,thelargerthedata,theslower
470ns(DerefMut,the1sttime). theoperation,duetotheallocationprocess.However,creatinga
438

<!-- PAGE 11 -->
Corundum:Statically-EnforcedPersistentMemorySafety ASPLOS’21,April19–23,2021,Virtual,USA
18.0
16.0
7 14.0
6 12.0
5 10.0
4 8.0
3 6.0
2 4.0
1 2.0
0 0.0
INS CHK PUT GET INS CHK REM RAND
BST KVStore B+Tree Number of Threads (Producers:Consumers)
PMDK Atlas Mnemosyne go-pmem Corundum
Figure2: Corundum’sscalableperformancewithregardto
Figure 1: Performance comparison between Corundum, thenumberofthreads.Thebaselineisrunningoneproducer
PMDK,Atlas,Mnemosyne,andgo-pmem andoneconsumerobjectsequentially(seq).
DropLogwhichonlykeepstheinformationoftheallocation,and hardware[17,29,37,39].Table2highlightsthecheckssomeof
takesconstanttime. thesesystemsprovide.Thesystemsnotlistedintableprovidefewer
Pbox::pclone() creates a new instance of Pbox by allocat- checks(insomecasesthisisbydesign).
ing and copying data to a new location. Therefore, the latency In response, several projects provide testing [24, 25, 31] and
of Pbox::pclone combines PM allocation and memcpy(). How- debuggingtools[3,21,30]targetingPMsystems.Whileuseful,
ever,PrcandParcdonotallocatememory.Theyonlyupdatetheir thesetoolscannotprovidesafetyguaranteesandtheyrelyonthe
reference counters transactionally. Parc takes a log every time programmerusingthemreliablyandprovidingtestswithgood
itincrementsordecrementstoprovidecrash-consistentatomic coverage.
counters which explains its longer latency compared with Prc.
Thedowngrade()andupgrade()functionsalsotransactionally 5.1 PMProgramingLibraries
updatethecountersandwecanusethesameexplanationasfor AmongPMlibraries,PMDK[33]isthemostwidelyused.Itprovides
pclone().Althoughthedemote()functionusesimilarmechanism dynamiccheckstopreventinter-poolpointersinCandtheC++
asdowngrade()tocreatevolatileweakpointer,theyadditionally versionprovidesstaticenforcementforatomicity,butotherwise
update a reference list in Prc/Parc which makes them slightly theprogrammerisresponsibleforenforcingsafety.
slower.However,thelatencyofpromote()issimilartoupgrade() NV-Heaps[11]andMnemosyne[36]relyontheC++typesystem
becausetheyperformthesameoperation. andacustomcompiler,respectively,toavoiddataraces,atomic-
ityviolations,andpointersfromPMintovolatilememory.Both
4.4.2 Workloads. Table4summarizestheworkloadsweusedto
systemsgotosomepainshelpavoidbugs,buttheweaknessof
evaluatetheperformanceofCorundumanditsscalability.Thefirst
theC/C++typesystemsmaketheguaranteestheyprovideeasyto
threeapplicationsareusedtocompareperformancewithPMDK,
circumvent.NV-heapsaddressestheproblemofclosedpoolsśby
Atlas,Mnemosyne,andgo-pmem.ThePMDKversionofBST,KV-
notallowingpoolstoclose.
Store,andB+TreeareavailableinPMDKrepository.Wereimple-
NVMDirect[7]addsextensionstoC/C++viaacustomcompiler
mentedtheminCorundumandtheotherlibrariesusingthesame
thatgivestheprogrammerdetailedcontroloverlogging.Itis,by
algorithms.
design,łdangerouslyflexible-justlikeCž[8]toenableasmany
4.4.3 Results. Figure1showstheresultsofourexperimentscom- manualoptimizationsaspossible,soitreliesheavilyonthepro-
paringCorundum’sperformancewithPMDK,Atlas,Mnemosyne, grammertoenforcesafetyproperties.Corundumoptsforsafety
andgo-pmem.Corundum’sperformanceisalmostasfastasother overflexibilityanddoesnotrequirespecificcompilersupport.
libraries,andsometimessignificantlyfaster.
TheWordcountbenchmarkmeasuresscalability.Itusesasingle 5.2 OrthogonalPersistence
IOthreadtopulltextfrominputfilesanddistributesittoapool
Thefundamentalsofpersistentprogramminghavebeenstudied
ofworkerthreadsthatcountwords.Itisembarrassinglyparallel.
formanyyears,andthenotionoforthogonalpersistencehasbeen
Corundumprovidesaseparateallocatorandjournalobjectforevery
proposedasaguidingprincipleinPMEMsoftwaredesign[5].The
threadtoallowconcurrency.Figure2showsthattheperformance
principleholdsthatthepersistenceabstractionshouldallowthe
scaleswiththreadcount,demonstratingthatCorundumdoesnot
creationandmanipulationofdatainanidenticalmanner,regardless
limitscalability.
ofits(non)persistenceśthatisthatpersistenceshouldbeorthogonal
tootheraspectsofthelanguage.
5 RELATEDWORK
Despitetheattractivensessoforthogonalpersistence,Corun-
ManyprojectshaveaddressedthechallengesofPMprogramming dumandotherrecently-proposedsystemsarenotorthogonally
withsoftware[4,7,9,11,12,16,18,22,23,26,33,34,36?]and/or persistent.WemadethisdesigndecisioninCorundumbecauseall
439
)s(
emiT
noitucexE
7.31 4.12 8.41 5.21 8.21 6.8
)X(
pU
deepS
qes 1:1 2:1 3:1 4:1 5:1 6:1 7:1 8:1 9:1 01:1 11:1 21:1 31:1 41:1 51:1

<!-- PAGE 12 -->
ASPLOS’21,April19–23,2021,Virtual,USA MortezaHoseinzadehandStevenSwanson
threeprinciplesoforthogonalpersistencefacepracticalproblems, • Run-timeenvironment: Linux(testedinUbuntu20.04,Fedora
especiallywithrespecttoperformance,systemcomplexity,and 27,andNixOS).TheNVMMshouldbemountedin/mnt/pmem0
consistency. usingaDAX-enabledfilesystem(e.g.EXT4-DAX).Wealsoprovide
First,łpersistenceindependencež(i.e.,usingthesamecodefor adockerimagecontainingUbuntu20.04LTEwithpre-installed
dependencies.
transientandpersistentdata)isslowand/orcomplicated,especially
• Hardware: Amachinewitha16-coreIntelprocessorwith32GB
inlow-levellanguagelikeRust.Persistentoperationsrequiredif-
orlargerNVMM(e.g.OptaneDC).Thedockerdoesnotrequire
ferent(andslower)instructionsthanoperationsontransientdata,
NVMMandusesDRAMtoemulateNVMM.TheISAshouldpro-
andanorthogonalsystemwouldrequirearuntimemechanismto
videCL_FLUSHOPTsincewecustomizedAtlastouseitinsteadof
choosewhichversiontorunorwouldneedtoalwaysruntheslow CL_FLUSH.Otherlibrariesareadaptabletothesystemconfiguration.
persistentcode.Eitherchoicewillhurtperformance. • Metrics: Executiontime
Second, łdata type orthogonalityž (i.e., any data type can be • Output: Numericalresultsstoredinperf.csv,scale.csv,and
persistent)leadstoconsistencyproblemssincesometypes(e.g., micro.csvforperformance,scalability,andmicro-benchmarks,re-
networksocketsorfilehandles)areinherentlytransient spectively.Expectedresultsarealsoincludedinthetext.
Thefinalprincipleofłpersistenceidentificationž(i.e.,notex- • Experiments: Ascriptisprovidedtoruntheexperimentsand
generateresults.Althoughtheresultsmayvarydependingonthe
pressingpersistenceinthetypesystem)leadstocomplicationsin
buildandtheenvironment,thereshouldnotbeabigdifference.
systemswithmultiplepoolsofpersistentmemory,sincetheques-
• Howmuchdiskspacerequired(approximately)?: 32GB
tionisnotłtransientorpersistentžbutłtransientand,ifnot,in
• How much time is needed to prepare workflow
whichpoolž.Withouttypeinformation,itseemsverychallengingto
(approximately)?: 30minutes.
staticallypreventthecreationofinter-poolpointersasCorundum • Howmuchtimeisneededtocompleteexperiments(approx-
does. imately)?: ≤1hour.
Furthermore,whenorthogonalpersistencewasfirstformulated, • Publiclyavailable?: Code,unit-tests,documentation,examples,
persistencerequiredadisk,sotheperformancecostoforthogonality andevaluationscriptsarepubliclyavailable.
was not an issue. For persistent memory, those costs would be • Codelicenses(ifpubliclyavailable)?: Apachev2.0
prohibitive. • Archived(provideDOI)?: DOI:10.5281/zenodo.4539743
A.3 Description
6 CONCLUSION
A.3.1 HowtoAccess. TheartifactsarepubliclyavailablethroughZenodo
CorundumenforcesPMsafetyinvariantsmostlyusingstaticchecks.
archivalrepositoryandGitHub.YoucanaccessthecodebyusingitsDOIor
It,therefore,eliminatesmemorymanagement,pointerssafety,and
cloningtheGitHubrepositoryathttps://github.com/NVSL/Corundum/.We
loggingbugsandavoidstheattendantcostsoftesting,debugging,
also prepared a Docker image available at DockerHub
fixing,andrecoveringfromthem.ItaccomplishesthisusingRust’s (mhz88/corundum:latest).
typesystemtocarefullycontrolwhentheprogramcanmodifyper-
A.3.2 HardwareDependencies. Werecommendrunningtheexperiments
sistentandvolatilestateandwhenandwheremutablereferences
onamachinewithaphysicalpersistentmemorysuchasIntelOptaneDC
topersistentstatecanexist.OurexperienceshowsthatCorundum
withatleast32GBavailablespace.
isrelativelyeasytouseandourmeasurementsshowthatCorun-
Also,thescalabilitytestrequiresa16-coreprocessortomeasurethe
dum’sperformanceiscomparablewith(orbetterthan)existingPM executiontimewhilerunningthreadsinparallel.
libraries.
A.3.3 SoftwareDependencies.
ACKNOWLEDGEMENT • ToinstallCorundumwithoutrunningtheevaluations,installing
RustcompilerwithCargotool(1.52.0-nightly)wouldsuffice.
ThisworkwassupportedinpartbySemiconductorResearchCor- • Tomeasureperformance,weuseperf(>=4.9.215),alinux(ker-
poration(SRC)andbyNFSaward1629395.
nel>=3.10.0)builtinmonitoringtoolforanalyzingprograms(auto-
matedinstallationisincludedin‘eval/ubuntu-deps.sh’).
A ARTIFACTAPPENDIX • IfyouwishtouseDocker,pleaseinstallDockerandusetheprepared
A.1 Abstract dockerimagewithpre-installeddependencies.Otherwise,pleaserun
osspecificsetupscripts(e.g‘eval/ubuntu-deps.sh’onUbuntu
Thisappendixprovidesthenecessaryinformationforobtaining latestversion).
thesourcecode,building,andrunningperformanceandfunction- • ‘eval/build.sh’compilesandinstallsotherlibrariesandwork-
alitytestsofCorundum.Wedescribethehardwareandsoftware loadsforcomparison.Itinternallycalls‘build.sh’scriptsforeach
requirementstoruntheexperimentsandreproducetheresultsas individual library (can be found in ‘eval/pmdk’, ‘eval/atlas’,
theyappearinSection4. ‘eval/mnemosyne’,and‘eval/go’).
A.2 ArtifactCheck-List(Meta-Information) A.4 Installation
• Program: Corundumlibraryanditsunittests,Rust,Cargo,PMDK Thedockerimagealreadyhasthedependenciespre-installed.Ifyouwish
torunitonarealsystem,pleasefollowthestepsintherestofthissection.
v1.8,Atlas,Mnemosyne,andgo-mem.Inputfilesfortheexperiments
areincluded(74MB). A.4.1 InstallingRust. IfyoupreferinstallingRustmanuallyratherthan
• Compilation: Corundum:Rust1.52.0-nightly(publiclyavailable); running‘ubuntu-deps.sh’,pleasefollowthroughthesesteps.OnaUnix-
PMDK,Atlas,Mnemosyne:GNUC++11,CMake>=3.3;go-pmem:
likeOSmachine,thefollowingcommandsinstallRustcompiler,Cargo,and
Golang. rustup.
• Dataset: Datasetisincluded(Willbedownloadedautomatically)
440

<!-- PAGE 13 -->
Corundum:Statically-EnforcedPersistentMemorySafety ASPLOS’21,April19–23,2021,Virtual,USA
$ curl --proto '=https' --tlsv1.2 \ arestoredinperf.csvandshouldlooklikedatainFigure1.Pleasemodify
-sSf https://sh.rustup.rs | sh otherlibraryinstallationsasneededsincewedonotguaranteethem.
$ source $HOME/.cargo/env
A.7.2 Scalability. ToverifythatCorundumprovidesscalabilitywithre-
$ rustup default nightly
specttothenumberofthreads,weimplementedaMapReduceapplication
A.4.2 BuildingCorundum. CorundumispubliclyavailableinGitHub.Please calledgrep(referredaswordcountinthetext)whichcountsthefrequency
usethefollowingcommandstocloneandcompileit. ofeverywordinalistoftextdocuments.Theproducerthreadsfillup
$ git clone https://github.com/NVSL/Corundum.git asharedstack,andtheconsumerthreadspopasegmentfromthestack
$ cd Corundum andcountthenumberofappearanceofeverywordsinthesegmentlo-
$ cargo build --release --examples cally.Wedonotcollectthelocalrecordsbecauseitaddsafixedamount
ofexecutiontimetosequentiallyfetchdatafromthreads.Thisistobet-
A.4.3 VerifyingtheCompilation. Optionallyyoucanruntheteststoverify
terevaluatethescalabilityofthelibrary.Figure2showstheexpected
it.Sincetestsmaysharepoolfiles,werunthemsequentially.
speedupinexecutiontimeforvariousnumberofproducer(p)andcon-
$ cargo test --tests -- --test-threads=1 sumer(c)threads.WeuseLargeCanterburyCorpus(http://www.data-
compression.info/Corpora/CanterburyCorpus/)datasetastheinputfiles
A.5 ExperimentWorkflow (includedinthearchive).
Runningtheexperimentsisautomatedthoughthefollowingsetofcom-
A.7.3 Microbenchmarks. TherunscriptalsoreproducesTable5.Tomea-
mands:
surethelatencyofeachindividualoperation,weuseaRustprovidedmea-
$ sudo sysctl -w kernel.perf_event_paranoid=-1 surementtoolcalledInstantandDuration.OnLinux,itinternallyuses
$ git clone https://github.com/NVSL/Corundum.git clock_gettime()systemcall.Sincethistoolisnotzerocost,foroperations
$ cd Corundum/eval withlowlatencysuchasDeref,wemeasurerunningabatchof50kofthem
$ ./ubuntu-deps.sh # Install dependencies andthencalculatetheaveragenumber.Fortheseoperations,wecannot
$ ./build.sh # Build the libraries and workloads reportstandarddeviation.
$ ./run.sh -o # Run the tests with CLFLUSHOPT
$ ./results.sh # Display the results A.8 ExperimentCustomization
Theeval/ubuntu-deps.shdownloadsnecessarydependencies,and CorundumrequiresaDAX-enabledfilesystem.WerecommendEXT4-DAX.
eval/build.shcompilesthebenchmarkapplications.eval/run.shexe- Ifyouruntheexperimentsonarealmachine,usethefollowingcommands
cutesbenchmarksandcollectstheresults,andgeneratesthreefiles: toformatandmountthedrive(assumingthedevicenameis/dev/pmem0):
• perf.csv:ComparesCorundumwithotherlibraries(Figure1)
$ sudo mkdir /mnt/pmem0
• scale.csv:Evaluatesmulti-threadingscalability(Figure2)
$ sudo mkfs.ext4 /dev/pmem0
• micro.csv:Listsaveragelatencyforbasicoperations(Table5)
$ sudo mount -t ext4 -o dax /dev/pmem0 /mnt/pmem0
Finally,eval/results.shdisplaystheresultsonscreen. $ sudo chmod -R 777 /mnt/pmem0
Ifthereisnopmemdeviceavailable,youmayemulateitusingDRAM
A.6 EvaluationonDocker
thoughthefollowinginstructions:
Wealsopreparedadockerimagewithpre-installeddependencies,PMDK $ sudo mkdir /mnt/pmem0
(libpmemobjandlibpmemobj-cpp),Atlas,Mnemosyne,go-pmem,Corun- $ sudo mount -t tmpfs /dev/pmem0 /mnt/pmem0
dum,andtheinputdatasets.ToemulatePMusingDRAM,webind/dev/shm
ManyofthelatencycomponentsareoriginatedinHardware,suchasus-
toadirectoryinsidethedocker(i.e.‘-v /dev/shm:/mnt/pmem0’).Touse ingCL_FLUSHOPTinsteadofCL_FLUSHwhenavailable.Corundumdoesnot
realPM,youmaymountittoafolderasexplainedinSectionA.8,and
automaticallydetectthesecapabilities.However,itcomeswithsomebuiltin
thenreplace/dev/shminthecommandlineargumentswiththemount
features.In‘Cargo.toml’,underthe‘features’section,updatedefault=[]
pointdirectory(e.g.-v /mnt/pmem0:/mnt/pmem0).Wealsoneedtoenable
oruse‘--features="..."’argumentasrequired.Forexample,ifthesys-
perf_event_opensystemcalls.Pleaserunthefollowingcommandsonthe
temsupportsCLWBinstructions,youmayforceCorundumtousethatby
hostmachinetogivepermissionto,download,andrunthedockerimage.
changingthedefaultfeaturestothis:
$ sudo sysctl -w kernel.perf_event_paranoid=-1 default = ["use_clwb"]
$ wget https://raw.githubusercontent.com/NVSL/
Corundum/main/eval/docker-default.json A.9 Methodology
$ docker run --security-opt \
Submission,reviewingandbadgingmethodology:
seccomp=./docker-default.json \
-v /dev/shm:/mnt/pmem0 \ • https://www.acm.org/publications/policies/artifact-review-badging
-it mhz88/corundum:latest bin/bash • http://cTuning.org/ae/submission-20201122.html
• http://cTuning.org/ae/reviewing-20201122.html
Insidethedocker,usethefollowingcommandstoruntheexperiments:
$ cd ~/Corundum/eval REFERENCES
$ ./run.sh && ./results.sh

2. [1] [n.d.].TheGoProgrammingLanguage. https://golang.org/.

3. [2] [n.d.].Ponyprogramminglanguage. https://www.ponylang.io/.
A.7 EvaluationandExpectedResults

4. [3] 2015.Anintroductiontopmemcheck. https://pmem.io/2015/07/17/pmemcheck-
basic.html.
Wediscussperformanceevaluationintermsofexecutiontimecompared

5. [4] MohammadAlshboul,JamesTuck,andYanSolihin.2018. Lazypersistency:
withequivalentimplementationsinPMDK,Atlas,Mnemosyne,go-pmem, Ahigh-performingandwrite-efficientsoftwarepersistencytechnique.In2018
andexecutiontimeusingmultiplethreadstoshowitsscalability. ACM/IEEE45thAnnualInternationalSymposiumonComputerArchitecture(ISCA).
IEEE,439ś451.
A.7.1 Performance. TocompareCorundum’sperformancewithotherli-

6. [5] MalcolmAtkinsonandRonaldMorrison.1995.Orthogonallypersistentobject
braries,weusethreeapplications:BST,VKStore,andB+Tree.Theprovided systems.TheVLDBJournal4,3(1995),319ś401.
scriptrunstheseapplicationsautomaticallywithrandominputs.Theresults
441

<!-- PAGE 14 -->
ASPLOS’21,April19–23,2021,Virtual,USA MortezaHoseinzadehandStevenSwanson

7. [6] EmeryDBerger,TingYang,TongpingLiu,andGeneNovark.2009.Grace:Safe [23] SihangLiu,KorakitSeemakhupt,GennadyPekhimenko,AasheeshKolli,and
multithreadedprogrammingforC/C++.InProceedingsofthe24thACMSIGPLAN SamiraKhan.2019.Janus:OptimizingMemoryandStorageSupportforNon-
conferenceonObjectorientedprogrammingsystemslanguagesandapplications. VolatileMemorySystems.InProceedingsofthe46thInternationalSymposiumon
81ś96. ComputerArchitecture(Phoenix,Arizona)(ISCA’19).AssociationforComput-

8. [7] BillBridge.2015.NVMSupportforCApplications. Availableathttp://www. ingMachinery,NewYork,NY,USA,143ś156. https://doi.org/10.1145/3307650.
snia.org/sites/default/files/BillBridgeNVMSummit2015Slides.pdf. 3322206

9. [8] BillBridge.2020.personalcommunication. [24] SihangLiu,KorakitSeemakhupt,YizhouWei,ThomasWenisch,AasheeshKolli,

10. [9] DhruvaR.Chakrabarti,Hans-J.Boehm,andKumudBhandari.2014. Atlas: andSamiraKhan.2020.Cross-FailureBugDetectioninPersistentMemoryPro-
LeveragingLocksforNon-volatileMemoryConsistency.InProceedingsofthe grams.InProceedingsoftheTwenty-FifthInternationalConferenceonArchitectural
2014ACMInternationalConferenceonObjectOrientedProgrammingSystems SupportforProgrammingLanguagesandOperatingSystems.1187ś1202.
Languages&Applications(Portland,Oregon,USA)(OOPSLA’14).ACM,New [25] SihangLiu,YizhouWei,JishenZhao,AasheeshKolli,andSamiraKhan.2019.
York,NY,USA,433ś452. https://doi.org/10.1145/2660193.2660224 PMTest:Afastandflexibletestingframeworkforpersistentmemoryprograms.

11. [10] AndreasChatzistergiou,MarceloCintra,andStratisDViglas.2015. Rewind: InProceedingsoftheTwenty-FourthInternationalConferenceonArchitectural
Recoverywrite-aheadsystemforin-memorynon-volatiledata-structures.Pro- SupportforProgrammingLanguagesandOperatingSystems.411ś425.
ceedingsoftheVLDBEndowment8,5(2015),497ś508. [26] LeonardoMarmol,MohammadChowdhury,andRajuRangaswami.2018.PM:

12. [11] JoelCoburn,AdrianM.Caulfield,AmeenAkel,LauraM.Grupp,RajeshK.Gupta, SimplifyingApplicationUsageofPersistentMemory.ACMTrans.Storage14,4,
RanjitJhala,andStevenSwanson.2011.NV-Heaps:MakingPersistentObjects Article34(Dec.2018),18pages. https://doi.org/10.1145/3278141
FastandSafewithNext-generation,Non-volatileMemories.InProceedingsof [27] Micron.2017. 3DXPointTechnology. http://www.micron.com/products/
theSixteenthInternationalConferenceonArchitecturalSupportforProgramming advanced-solutions/3d-xpoint-technology.
LanguagesandOperatingSystems(NewportBeach,California,USA)(ASPLOS’11). [28] C.Mohan,DonHaderle,BruceLindsay,HamidPirahesh,andPeterSchwarz.1992.
ACM,NewYork,NY,USA,105ś118. https://doi.org/10.1145/1950365.1950380 ARIES:ATransactionRecoveryMethodSupportingFine-granularityLocking

13. [12] NachshonCohen,DavidTAksun,andJamesRLarus.2018. Object-oriented andPartialRollbacksUsingWrite-aheadLogging.ACMTrans.DatabaseSyst.17,
recoveryfornon-volatilememory. ProceedingsoftheACMonProgramming 1(1992),94ś162. https://doi.org/10.1145/128765.128770
Languages2,OOPSLA(2018),1ś22. [29] MatheusAlmeidaOgleari,EthanLMiller,andJishenZhao.2018.Stealbutno

14. [13] Subramanya R. Dulloor, Sanjay Kumar, Anil Keshavamurthy, Philip Lantz, force:Efficienthardwareundo+redologgingforpersistentmemorysystems.In
DheerajReddy,RajeshSankaran,andJeffJackson.2014. SystemSoftwarefor 2018IEEEInternationalSymposiumonHighPerformanceComputerArchitecture
PersistentMemory.InProceedingsoftheNinthEuropeanConferenceonComputer (HPCA).IEEE,336ś349.
Systems(Amsterdam,TheNetherlands)(EuroSys’14).ACM,NewYork,NY,USA, [30] KevinOleary.2018.Howtodetectpersistentmemoryprogrammingerrorsusing
Article15,15pages. https://doi.org/10.1145/2592798.2592814 IntelInspector-PersistenceInspector. https://software.intel.com/.

15. [14] JerrinShajiGeorge,MohitVerma,RajeshVenkatasubramanian,andPratapSub- [31] IsmailOukid,DanielBooss,AdrienLespinasse,andWolfgangLehner.2016.On
rahmanyam.2020.go-pmem:NativeSupportforProgrammingPersistentMem- testingpersistent-memory-basedsoftware.InProceedingsofthe12thInternational
oryinGo.In2020USENIXAnnualTechnicalConference(USENIXATC20).859ś872. WorkshoponDataManagementonNewHardware.1ś7.

16. [15] VincentGramoli,RachidGuerraoui,andVasileiosTrigonakis.2012. TM2C:a [32] VictorPankratiusandAli-RezaAdl-Tabatabai.2014.Softwareengineeringwith
softwaretransactionalmemoryformany-cores.InProceedingsofthe7thACM transactionalmemoryversuslocksinpractice.TheoryofComputingSystems55,
europeanconferenceonComputerSystems.351ś364. 3(2014),555ś590.

17. [16] JinyuGu,QianqianYu,XiayangWang,ZhaoguoWang,BinyuZang,Haibing [33] pmem.io.2017.PersistentMemoryDevelopmentKit. http://pmem.io/pmdk.
Guan,andHaiboChen.2019.Pisces:AScalableandEfficientPersistentTransac- [34] ThomasShull,JianHuang,andJosepTorrellas.2019. AutoPersist:AnEasy-
tionalMemory.In2019USENIXAnnualTechnicalConference(USENIXATC19). to-UseJavaNVMFrameworkBasedonReachability.InProceedingsofthe40th
USENIXAssociation,Renton,WA,913ś928. https://www.usenix.org/conference/ ACMSIGPLANConferenceonProgrammingLanguageDesignandImplementation
atc19/presentation/gu (Phoenix,AZ,USA)(PLDI2019).AssociationforComputingMachinery,New

18. [17] JungiJeong,ChangHyunPark,JaehyukHuh,andSeungryoulMaeng.2018. York,NY,USA,316ś332. https://doi.org/10.1145/3314221.3314608
Efficienthardware-assistedloggingwithasynchronousanddirect-updatefor [35] stackoverflow[n.d.]. https://insights.stackoverflow.com/survey/2019#most-
persistentmemory.In201851stAnnualIEEE/ACMInternationalSymposiumon loved-dreaded-and-wanted
Microarchitecture(MICRO).IEEE,520ś532. [36] HarisVolos,AndresJaanTack,andMichaelM.Swift.2011.Mnemosyne:Light-

19. [18] J.HyunKim,YoungJeMoon,HyunsubSong,JayH.Park,andSamH.Noh.2020. weightPersistentMemory.InASPLOS’11:Proceedingofthe16thInternational
OnProvidingOSSupporttoAllowTransparentUseofTraditionalProgramming ConferenceonArchitecturalSupportforProgrammingLanguagesandOperating
ModelsforPersistentMemory.J.Emerg.Technol.Comput.Syst.16,3,Article33 Systems(NewportBeach,California,USA).ACM,NewYork,NY,USA.
(June2020),24pages. https://doi.org/10.1145/3388637 [37] YuanchaoXu,ChenChengYe,YanSolihin,andXipengShen.2020.Hardware-

20. [19] SteveKlabnikandCarolNichols.[n.d.].TheRustProgrammingLanguage. https: BasedDomainVirtualizationforIntra-ProcessIsolationofPersistentMemory
//doc.rust-lang.org/book/. Objects.In2020ACM/IEEE47thAnnualInternationalSymposiumonComputer

21. [20] KennethC.Knowlton.1965.AFastStorageAllocator.Commun.ACM8,10(Oct. Architecture(ISCA).IEEE,680ś692.
1965),623ś624. https://doi.org/10.1145/365628.365655 [38] ZhenYu,YuZuo,andYongZhao.2020.Convoider:AConcurrencyBugAvoider

22. [21] PhilipLantz,SubramanyaDulloor,SanjayKumar,RajeshSankaran,andJeff BasedonTransparentSoftwareTransactionalMemory.InternationalJournalof
Jackson.2014.Yat:AValidationFrameworkforPersistentMemorySoftware.In ParallelProgramming48,1(2020),32ś60.
USENIXAnnualTechnicalConference(ATC). [39] JishenZhao,ShengLi,DoeHyunYoon,YuanXie,andNormanP.Jouppi.2013.

23. [22] QingruiLiu,JosephIzraelevitz,SeKwonLee,MichaelLScott,SamHNoh,and Kiln:ClosingthePerformanceGapBetweenSystemsWithandWithoutPersis-
ChangheeJung.2018.iDO:Compiler-directedfailureatomicityfornonvolatile tenceSupport.InProceedingsofthe46thAnnualIEEE/ACMInternationalSympo-
memory.In201851stAnnualIEEE/ACMInternationalSymposiumonMicroarchi- siumonMicroarchitecture(Davis,California)(MICRO-46).ACM,NewYork,NY,
tecture(MICRO).IEEE,258ś270. USA,421ś432. https://doi.org/10.1145/2540708.2540744
442

