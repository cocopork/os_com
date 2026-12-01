# Figures & Tables

### Figure 2 (Page 11) ![fig-02](figures/fig-02.png)

**Caption:** Corundum’sscalableperformancewithregardto

<details>
<summary>Surrounding context</summary>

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
updatethecountersandwec

</details>

---

### Table 1 (Page 5)

**Caption:** summarizesCorundum’spersistentsmartpointertypes.
14 ^ `p2` is alive and durable here because it
With the exception of VWeak, they mirror Rust’s volatile smart
15 is reachable from the root object.
pointers(SeeSection2).Theinterfacediffersintwoways:First,each
typetakesapooltypeasatypeparameter,sopointersthatreside
Listing2:Reachabilitythoughlifetimeandtypebounding indifferentpoolshavedifferenttypes.Second,theirconstructors
andmutatingaccessorstakeajournalobjectasanargument.
Three of the methods listed ś PRefCell::borrow(),
variablescanbecreatedandmodifiedwithinthetransaction.Pre-
PRefCell::borrow_mut(),andPMutex::lock()śreturnobjects
existingvolatiledatacanberead.
thatbehavelikereferences.Theseobjectsareallstranded.
TxOutSafeboundsthevaluesatransactioncanreturn.Allref- VWeakistheonlywaytoholdavolatilepointertopersistent
erencesandpointersare!TxOutSafe,sotransactionscanreturn data.Itisłweakžinthesensethatitdoesnotaffectreferencecounts.
dataonlybyvalue.Line9ofListing2showshowthecompiler Thepromote()methodgrantsaccesstothedataaVWeakrefers
complainswhenauserattemptstosendoutapersistentobject. tobyprovidingaParcthatreferstothesamedata.Promotingis
433

<!-- PAGE 6 -->
ASPLOS’21,April19–23,2021,Virtual,USA MortezaHoseinzadehandStevenSwanson

---

### Table 1 (Page 6)

**Caption:** Corundum’ssmartpointersandtypewrappersforpersistentdatacorrespondingcloselyRust’spointersandwrappers
forvolatiledata.ThekeydifferencesarethattheCorundumtypestakespooltypeasatypeparameter,bindingthemtoa
particularpool.
Corundumtype API Description
PMEMSmartPointersforDynamicAllocation
Pbox<T,P> Statically scoped, unshared pointer to PMEM. Deallocates
whenitgoesoutofscope.
new(value: T, j: &Journal<P>) AllocatePMEMinPandinitializeit.
Prc<T,P> DynamicPMEMallocationwiththread-unsafereferencecount-
ing.
Parc<T,P> DynamicPMEMwiththread-safereferencecounting.
new(value: T, j: &Journal<P>) AllocatePMEMinPandinitializeit.
pclone(j: &Journal<P>) Createanewreferencetothedata.
downgrade()->PWeak Returnapersistentweak(PWeak<T,P>).
demote()->VWeak Returnavolatileweakpointer(VWeak<T,P>).
PWeak<T,P> upgrade(j: &Journal<P>)->Prc/Parc ConverttoaOption<Prc/Parc<T,P>>ifitisavailable
VWeak<T,P> promote(j: &Journal<P>)->Prc/Parc ConverttoaOption<Prc/Parc<T,P>>ifitisavailable
PMEMWrappersforInteriorMutability
PCell<T,P> InteriormutabilityviacopyingdatatoandfromPMEMusing
get()andset()functions.
PRefCell<T,P> Interiormutabilityviareferenceswithdynamicborrowcheck-
ing.
new(value: T, j: &Journal<P>) Createnewinstanceonthestackandinitializeit.
borrow() Returnanimmutablereferencetovalueitcontains.
burrow_mut(j: &Journal<P>) Returnamutablereferenceobject(RefMut)forthevalueinside.
PMutex<T,P> Thread-safeinteriormutabilityviareferences.
new(value: T, j: &Journal<P>) Createnewinstanceonthestackandinitializeit.
lock(j: &Journal<P>) Lockandreturnamutablereference(PMutexGuard).
onlypossiblewithinatransaction.Parc::demote()createsVWeak First,accessingapointertoaclosedpoolfromwithinatransac-
pointers. tionisnotpossible,sinceP::transaction()willpanic!()ifPis
DesignGoal2(Ptrs-Are-Safe)Holds:Thepresenceofmultiple closed,andapoolwillnotclosewhileatransactionisinprogress.
poolsofPMalongsidethevolatileheapandstackmeansthepo- Second,considerareference(otherthanaVMWeak),A,thatexists
tentialforseveraldifferentkindsofpointers,complicatingpointer outsideatransaction.Rust’sborrowcheckerrequiresthatachain
safety. ofin-scopereferencesexistsfromtherootofthepooltoA.This
PointerswithinapoolThesepointersareallowedandCorundum includestherootpointer,whoselivenesspreventsPfromclosing.
reliesonRust’ssafetypropertiesandmechanismstoensuretheir Finally,VWeakpointersfromvolatilememoryintothepoolcan
safety. existafterthepoolcloses.However,VWeak::promote()requiresa
PointersbetweenpoolsInter-poolpointersareinherentlyunsafe. journalobjecttoretrieveausablereference,soitcanonlybecalled
TheyarenotpossibleinCorundum,becausepointerstodifferent frominsideatransaction,whichisonlypossibleif Pisopen(see
poolshavedifferenttypes,andassignmentbetweentypesisnot above).
allowedinRust.
PointersfromapooltovolatilememoryThesepointersare 3.5 Transactions:MutabilityandIsolation
alsoinherentlyunsafe.Theyarealsodisallowed:Poolsonlycontain
Corundumallowsmodificationofpersistentdataonlyviainterior
PSafeobjects(Only-Persistent-Objects)andpointerstovolatile
mutabilityandonlyinsideatransaction.Twowrappertypesin
memoryare!PSafe.

---

### Table 1 (Page 6)

**Caption:** provideinteriormutabilityforpersistentdata:PMutexand
PointersfromvolatilememoryintoapoolVWeakistheonly
PRefCell.
waystoreapointertoPMEMinvolatilememory.Theobjecta
PMutex::lock()returnsamutablereferencetothedatawhile
VWeakreferstocandisappearifthelastPrc/Parcreferingtothe
acquiringalock.Thelockisautomaticallyreleaseattheendofthe
objectgoesoutofscope,deallocatingthememory.Inthiscase,
transaction.
promote()willreturnNone,whichissafeinRust.
PRefCell returns mutable and immutable references via
PointersintoclosedheapsIfaheapcloses,dereferencingany PRefCell::borrow_mutandPRefCell:borrow(),respectively.It
pointersintotheheapbecomesunsafe.Corundumcombinesthree
dynamicallyenforcesRust’smutabilityinvariantsfortheserefer-
approachestopreventthis.
ences.
434

<!-- PAGE 7 -->
Corundum:Statically-EnforcedPersistentMemorySafety ASPLOS’21,April19–23,2021,Virtual,USA
1 P1::transaction(|j1| { Sincetransactionscannotmodifysharedvolatiledata(TX-No-
Volatile-Mutability),weonlyneedtoconsiderchangestopersistent
2 let p1 = LogCell::new(
objects.
3 Pbox::new(1, j1), j1);
A thread must hold a lock before reading or writing shared
4 P2::transaction(|j2| {
persistentstateandthiscanonlyoccurinsideatransaction(TX-
5 ^^^^^^^^^^^ `j1` is not `TxInSafe`
Journal-Only).Onceathreadholdsthemutex,nootherthreadcan
6 let p2 = Pbox::new(1, j2); readthedataitprotectsuntilthetransactioncommitsandthelock
7 p1.set(p2, j1); isreleased,sootherthreadsareisolatedfromthosechanges.
8 ^^ expected P1, found P2
9 }).unwrap(); 3.6 MemoryManagement
10 }).unwrap();
Corundumconstrainswhereprogramscanallocateanddeallocate
persistentmemoryandprovidesanallocatorthatcanatomically
Listing4:Cross-Poolreferencingpreventionviatypesystem
commitorrollbackalltheallocationsanddeallocationthatoccur
inatransaction.
CorundumadoptsRust’sreferencecountinggarbagecollection
mechanism.ParcandPrcsmartpointersprovidepersistentrefer-
Invariant3(Mutable-In-Tx-Only):Mutablereferencestopersistent encecounting.Corundum(andRust)alsosupportweakreferences
datainPcanonlyexistinsidetransactionsonP. toallowforcyclicdatastructures.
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

---

### Table 2 (Page 9)

**Caption:** CorundummorestaticchecksthanotherPMEMlibraries,usingthemtomeetmostofitsdesigngoals.(’S’=Static,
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

---

### Table 2 (Page 9)

**Caption:** summarizeshowCorundumandotherPMlibrariesde-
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

---

### Table 4 (Page 10)

**Caption:** Microbenchmarks.Thefirstthreeareusedtocom- Table 5: Corundum’s basic operation latency for durabil-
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

---

