# Figures & Tables

### Figure 1 (Page 3) ![fig-01](figures/fig-01.png)

**Caption:** ,illustratingtheuseofMutexforconcur-
rentlyupdatingshareddata. Line6isdetailedin Figure9,
KeyResults. WehaveappliedCONVEROStoASTERINAS
whileline7involvesdereferencingmutabledata,whichinter-
byverifying12criticalconcurrencymodulesincludingspin-
nallyusesunsafeasshowninFigure14. Rust’sownership
locks, mutexes, file locks, futex, SysV semaphore IPC, a
modelensuresproperresourcemanagement,suchasautomat-
lock-freeringbuffer,alockingprotocolforpagetables,and
icallyunlockingthemutexwhentheguardgoesoutofscope.
lockusage in TTY. We have detected20 new bugs in AS-
However,thesefeaturesdonoteliminateallconcurrencyis-
TERINAS: 9wereautomaticallydetectedbyCONVEROS,and
sues. Theycanstilloccurinunsafecodeorresultfromdesign
11weremanuallyfoundwhendiagnosingbugsreportedby
flawsandimproperuseoflow-levelsynchronizationprimi-
CONVEROS. All bugs have been confirmed, and 14 have
tives[66].Concurrencyissuesarestillfrequentlyreported[3],
beenfixed. Theeffortrequiredforwritingspecificationsand
particularlyincustomsynchronizationprimitivesdesigned
checkingconformancehasproventobemanageableandcost-
specificallyfortheOS. Thismotivatestheadoptionofformal
effective. Thespecification-to-coderatiorangesfrom0.3to
methodstorigorouslyverifytheconcurrencycorrectnessof
2.3, withapproximately43.5person-daysspentwritingall
thesemodulesandincreaseconfidenceintheirreliability.
specificationsand21.5person-daysonconformancechecks–
amountingtoatotalofaboutfourperson-months. 1 // Arc shares ownership across threads via atomic ref counting
2 let m = Arc::new(Mutex::new(0));
Summary. Thispaperpresentsfourmaincontributions: 3 for _ in 0..10 {
4 let c = Arc::clone(&m); // refcount++; `c` owns a reference
• We designed a practical model checking methodology, 5 thread::spawn(move || { // Ownership of `c` moves in
6 let mut guard = c.lock(); // Blocks until lock acquired
CONVEROS,forverifyingsafetyandlivenessofOSconcur- 7 *guard += 1; // Critical section: mutable access
rencymodules,featuringastructured,incrementalprocess 8 // `guard` dropped: lock released; `c` dropped: refcount--
9 });} // `m` dropped: refcount goes to zero, Mutex is dropped
forspecification,tracevalidation,andmodelchecking.
• Wedevelopedamulti-layered,multi-grainedspecification Figure1: Rustownershipandconcurrencyexample
approachthatimprovespracticalityandenablesincremen-
talmodelingandscalableverificationbycomposingmod- 2.2 TLA+ andPlusCal
ulesatdifferentgranularities.
• Weproposedanovelalgorithmtoenhancetracevalidation TLA+. TLA+[53]isaformalspecificationlanguagewidely
forspec-codeconformancebyautomaticallysearchingfor usedinbothacademiaandindustrytoverifyconcurrentand
missingevents,andimprovedautomationandusabilityfor distributedsystems[32,34,38,47,61,63].
1144 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 4 -->
1 CONSTANTS PS \* Process set VARIABLES locked, pc 1 struct RangeLockItem {lock: RangeLock, waitqueue: Arc<WaitQueue>}
2 (*--algorithm AbstractLock { \* Some variables are omitted 2 struct RangeLockList {inner: RwMutex<Vec<RangeLockItem>>}
3 variables locked = FALSE; vars == <<locked, pc>> 3 impl RangeLockList {
4 procedure acquire_lock() { lock(p) == 4 fn set_lock(&self, req_lock: &RangeLockItem) -> Result<()> {
5 lock: \* A label /\ pc[p] = "lock" 5 loop { // Loop until `req_lock` is inserted
6 await locked = FALSE; /\ locked = FALSE 6 let conflict_lock;
7 locked := TRUE; /\ locked' = TRUE 7 { let mut list=self.inner.write();// Access `list` for write
8 return; /\ pc' = [pc EXCEPT ![p]="cs"] 8 if let Some(existing_lock) = list
9 } acquire_lock(p) == lock(p) 9 .iter().find(|l| req_lock.conflict_with(l))
10 procedure release_lock() { start(p) == 10 { // Find a conflict lock, clone for waiting
11 unlock: /\ pc[p] = "start" 11 conflict_lock = existing_lock.clone();
12 locked := FALSE; /\ pc' = [pc EXCEPT ![p]="lock"] 12 } else { // No conflict lock, insert and return
13 return; /\ UNCHANGED locked 13 Self::insert_lock_into_list(&mut list, req_lock);
14 } \* Some actions are omitted 14 Ok(()) } // Implicit return
15 fair process (p \in PS) { Init == 15 } // `list` (write guard) is dropped at the end of the scope
16 start: /\ locked = FALSE 16 conflict_lock.waitqueue.wait_until(|| {// Wait: no conflicts
17 while (TRUE) { /\ stack = [p \in PS |-> <<>>] 17 let list = self.inner.read(); // Access `list` for read
18 call acquire_lock(); /\ pc = [p \in PS |-> "start"] 18 if list.iter().any(|l| req_lock.conflict_with(l)) {
19 cs: Next == \E p \in PS: 19 None // Continue waiting
20 skip; \/ acquire_lock(p) 20 } else { Some(()) } // Condition satisfied, break waiting
21 call release_lock(); \/ release_lock(p) 21 }); // `conflict_lock` is dropped at the end of loop
22 } \/ start(p) 22 }}}
23 }}*) \/ cs(p)

<details>
<summary>Surrounding context</summary>

<!-- PAGE 3 -->
Weuseamulti-grainedspecificationapproach[63]forlow- granularityalignmentanddiscrepancydebugging.
levelspecifications(§4.2),enablingincrementalverification • WeappliedCONVEROStoASTERINAS,modelingandver-
byverifyingmodulesseparatelyandcoarseningactionsifthe ifying12concurrencymodules. CONVEROSrevealed20
modulesdonotinteract. Tomakewritingspecificationsmore bugsandhelpedimprovecodecorrectness,demonstrating
accessible,CONVEROSadoptstheimperative-likelanguage itspracticalityforreal-worldOSverification.
PlusCal[54],whichiscompiledintoTLA+[53]. PlusCalof-
fersasyntaxsimilartoC,makingitfamiliartoprogrammers. 2 BackgroundandMotivation
WritingPlusCalspecificationsisapplicableacrossprogram-
minglanguages;inourcase,wemodelRustcode. 2.1 ASTERINAS
Forconformancechecking,weemploytracevalidation[34]
to check specification-code conformance (§5). Trace vali- ASTERINAS[2,64]isanopen-sourcecollaborativeprojectbe-
dation executes the implementation to generate traces and tweenacademicresearchersandindustrypractitionersaimed
checkswhetherthesetracesareallowedinthespecification’s atcreatingaproduction-gradeoperatingsystementirelyin
statespace(§5.1and§5.2). Weenhancedtracevalidationto Rust. Itaimstosupportgeneral-purposeusagescenariossuch
improveautomationandusabilitybyintroducinganewalgo- as data centers and trusted execution environments, where
rithmthatautomaticallyinfersmissingevents(§5.3). This threadsafetyisessential. Althoughstillintheearlystages,
improvementaddressesissuessuc

</details>

---

### Figure 3 (Page 4) ![fig-03](figures/fig-03.png)

**Caption:** Buggy range lock code causing lost wakeup.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
1 CONSTANTS PS \* Process set VARIABLES locked, pc 1 struct RangeLockItem {lock: RangeLock, waitqueue: Arc<WaitQueue>}
2 (*--algorithm AbstractLock { \* Some variables are omitted 2 struct RangeLockList {inner: RwMutex<Vec<RangeLockItem>>}
3 variables locked = FALSE; vars == <<locked, pc>> 3 impl RangeLockList {
4 procedure acquire_lock() { lock(p) == 4 fn set_lock(&self, req_lock: &RangeLockItem) -> Result<()> {
5 lock: \* A label /\ pc[p] = "lock" 5 loop { // Loop until `req_lock` is inserted
6 await locked = FALSE; /\ locked = FALSE 6 let conflict_lock;
7 locked := TRUE; /\ locked' = TRUE 7 { let mut list=self.inner.write();// Access `list` for write
8 return; /\ pc' = [pc EXCEPT ![p]="cs"] 8 if let Some(existing_lock) = list
9 } acquire_lock(p) == lock(p) 9 .iter().find(|l| req_lock.conflict_with(l))
10 procedure release_lock() { start(p) == 10 { // Find a conflict lock, clone for waiting
11 unlock: /\ pc[p] = "start" 11 conflict_lock = existing_lock.clone();
12 locked := FALSE; /\ pc' = [pc EXCEPT ![p]="lock"] 12 } else { // No conflict lock, insert and return
13 return; /\ UNCHANGED locked 13 Self::insert_lock_into_list(&mut list, req_lock);
14 } \* Some actions are omitted 14 Ok(()) } // Implicit return
15 fair process (p \in PS) { Init == 15 } // `list` (write guard) is dropped at the end of the scope
16 start: /\ locked = FALSE 16 conflict_lock.waitqueue.wait_until(|| {// Wait: no conflicts
17 while (TRUE) { /\ stack = [p \in PS |-> <<>>] 17 let list 

</details>

---

### Figure 2 (Page 4) ![fig-02](figures/fig-02.png)

**Caption:** Asimplelockspecification.ThePlusCalspeci-
When a waiter (line 16) is woken up, it checks for
fication(left)includestwoprocedures(e.g.,acquire_lock)
conflicts, and if found, it continues waiting (highlighted
andfouratomicactions/labels(e.g.,lock)withPSprocesses
code) on conflict_lock.waitqueue, which is shared with
executingtheprocessstatementconcurrently. Thelockac-
existing_lock’s(line11).Whenexisting_lockisremoved
tioncanbeexecutedonlywhentheawaitconditionistrue.
from list by anotherthread, thatthreadwakes waiters on
InthecompiledTLA+specification(right),pcisagenerated
existing_lock.waitqueue–theonlyopportunityforthemto
variablethatstoresthenextlabelstoexecuteforeachprocess.
bewokenup. Ifawaiterrechecksandwaitsagain,nothread
“\E”and“\A”representexistentialanduniversalquantifiers.
canwakeit,resultinginlostwakeup.
TLA+ models a system as a state machine comprising more productive to start with than TLA+ [61]. Since low-
variables,initialstates,andstatetransitions. Atypicalspec- levelspecificationsneedtocloselyreflectthecode’sstructure.
ificationfollowstheformInit /\ [Next]_vars /\ L. “/\” PlusCaloffersanimperativestylethatismoreintuitivefor
and“\/”representconjunctionanddisjunction. Initspeci- programmers, making writing, maintaining, andincremen-
fiestheinitialstatebyassigningvaluestoallvariables. Next tallyimprovingspecificationssignificantlyeasier.
specifiesstatetransitionsasadisjunctionofactions,model-
ingnondeterminismbyallowingmultiplepossiblenextsteps. 2.3 MotivationExample
varscontainsallvariablesinthespecification. [Next]_vars
expandstoNext \/ vars’ = vars,representingthateither Concurrencybugs,especiallyinOSkernels,aredifficulttode-
Nextholdsorallvariablesremainunchanged(i.e.,stuttering), tect,reproduceandfix. Addressingconcurrencybugsthrough
whereprimedvariablesrepresenttheirnextstate.Lisatempo- expertreviewsandCItestingisunreliableandmayoverlook
ralformulausedtoassertlivenessandfairnessassumptions. cornercases.Formalmethodsproviderigorousverificationof
safetyandlivenessproperties,helpingidentifybugs,generate
Toensurecorrectness,safetyproperties(assertingthatnoth-
violationtraces,andensurethecorrectnessoffixedcode.
ingbadeverhappens)andlivenessproperties(assertingthat
somethinggoodeventuallyhappens)mustalsobespecified.
WedemonstratetheeffectivenessofCONVEROSinidenti-
fyingahard-to-find,difficult-to-fixconcurrencybuginrange
PlusCal. PlusCalisaformalspecificationlanguagedesigned lockimplementation[8](Figure3). Thisbugwasintroduced
todescribealgorithmsusingimperative-likestructures,with byabugfix,butthefixwasstillincorrect[28]. Wefixedit
simplesyntaxandconstructssimilartowidely-usedprogram- correctlyaftermultiplefailedfixattempts.
minglanguages(e.g.,whileloopsandprocedurecalls),mak- Range locks (i.e., file record locks) allow processes to
ingitmoreaccessibletoprogrammers. PlusCalspecifications placemultiplereadandwritelocksondifferentregionsofthe
arecompiledintoTLA+andverifiedusingTLC[1]. samefileviathefcntlsystemcall. Thisinvolvescomplex
APlusCalspecificationconsistsofoneormoreprocesses, semantics formerging and splitting locks when new locks
declaredwiththeprocesskeyword. Eachprocessexecutes overlapwithexistingregions. Theimplementationmaintains
sequentially,whilemultipleprocessesrunconcurrentlyand alist(i.e.,RangeLockList)ofactivelocksforthefileinode
caninterleave. Intheprocessandprocedurebodies,labels associated with the file descriptor. When a requested lock
are defined to mark atomic actions. Figure 2 illustrates a conflictswithanexistingone(i.e.,theirrangesoverlapandat
simplelockspecificationinPlusCalanditscompiledTLA+. leastoneisawritelock),theprocesswaitsfortheconflictto
IndustrialexperiencesshowthatprogrammersfindPlusCal beresolved(lines16–21)beforeinsertingthenewlock.
USENIX Association 2025 USENIX Annual Technical Conference 1145

<!-- PAGE 5 -->
Process A Process B 1 fn set_lock(&self, req_lock: &RangeLockItem) -> Result<()> {
2 loop {
Requ b e y s t t e w s 0 ri t t e o l 1 o 0 ck on Requ b e y s t t e w s 0 ri t t e o l 1 o 0 ck on 3 4 l { et le ( t wa m i u t t er l , is w t a = k s e e r l ) f ; .in / n / er D . e w d r i i c t a e t ( e ) d ;/ w / ai A t c e c r e / s w s ake `l r is p t a ` ir for write
5 if let Some(existing_lock) = list
wait on conflict_lock 6 .iter().find(|l| req_lock.conflict_with(l))
Convert lock on bytes clone’s wait queue 7 { (waiter, waker) = Waiter::new_pair();
0 to 10 to read lock wake up 8 existing_lock.waitqueue.enqueue(waker);
(old conflict_lock find conflicts, continue 9 } else {
removed from list) waiting (lines 18-19) 10 Self::insert_lock_into_list(&mut list, req_lock);
11 Ok(()) }
12 } // `list` (write guard) is dropped at the end of the scope
13 waiter.wait(); // Upon wakeup, enter the next iteration
Unlock bytes 0 to 10 14 }}
(no waiters waiting on wait indefinitely
the new lock) Figure 5: Correct bug fix code for range lock. Uses a

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
1 CONSTANTS PS \* Process set VARIABLES locked, pc 1 struct RangeLockItem {lock: RangeLock, waitqueue: Arc<WaitQueue>}
2 (*--algorithm AbstractLock { \* Some variables are omitted 2 struct RangeLockList {inner: RwMutex<Vec<RangeLockItem>>}
3 variables locked = FALSE; vars == <<locked, pc>> 3 impl RangeLockList {
4 procedure acquire_lock() { lock(p) == 4 fn set_lock(&self, req_lock: &RangeLockItem) -> Result<()> {
5 lock: \* A label /\ pc[p] = "lock" 5 loop { // Loop until `req_lock` is inserted
6 await locked = FALSE; /\ locked = FALSE 6 let conflict_lock;
7 locked := TRUE; /\ locked' = TRUE 7 { let mut list=self.inner.write();// Access `list` for write
8 return; /\ pc' = [pc EXCEPT ![p]="cs"] 8 if let Some(existing_lock) = list
9 } acquire_lock(p) == lock(p) 9 .iter().find(|l| req_lock.conflict_with(l))
10 procedure release_lock() { start(p) == 10 { // Find a conflict lock, clone for waiting
11 unlock: /\ pc[p] = "start" 11 conflict_lock = existing_lock.clone();
12 locked := FALSE; /\ pc' = [pc EXCEPT ![p]="lock"] 12 } else { // No conflict lock, insert and return
13 return; /\ UNCHANGED locked 13 Self::insert_lock_into_list(&mut list, req_lock);
14 } \* Some actions are omitted 14 Ok(()) } // Implicit return
15 fair process (p \in PS) { Init == 15 } // `list` (write guard) is dropped at the end of the scope
16 start: /\ locked = FALSE 16 conflict_lock.waitqueue.wait_until(|| {// Wait: no conflicts
17 while (TRUE) { /\ stack = [p \in PS |-> <<>>] 17 let list 

</details>

---

### Figure 4 (Page 5) ![fig-04](figures/fig-04.png)

**Caption:** Rangelockbugtrace.ProcessArequestsawrite
dedicatedwaiter/wakerpairinsteadofcloningexisting_lock
(lines7–8),anduponwakeup,entersthenextloopiteration
lock,blockingProcessB’sconflictingwritelockrequest. Pro-
torecheckforconflicts(line13).
cessAthenconvertsitslocktypetoreadatomically,replacing
theoldwritelockwithanewreadlockinlistandwakingup
thewaitersontheoldwritelock. ProcessBiswokenupbut • Thirdfixattempt.Wethenattemptedtowaitonanempty
findsconflictswiththenewreadlockandre-enterswaiting. condition; once woken up, the process would start the
ProcessAunlocksthereadlockbutwakesnoprocessbecause nextloopforconflictdetection. Themodelcheckeriden-
nowaitersareonthereadlock’swaitqueue. tified a livelock scenario: at the end of each loop, the
conflict_lock clone would be dropped, waking up all
Themodelcheckerrevealedadeadlockbugcausebylost waitingprocesses. Theseprocesseswouldthendroptheir
wakeupofthewaitingprocess. Therootcauseliesin how conflict_lockclones,re-checkforconflicts,andre-enter
thecodemanageswaitqueuesforconflictinglocks. Whena thewaitstate,potentiallybeingawakenedbyaslowerdrop
requestedlockreq_lockconflictswithanexistingone(lines ofconflict_lockclones. Thisresultedinaninfiniteloop
8–9),thethreadclonesexisting_lockintoconflict_lock underspecific timing conditions, whichbecame increas-
(line 11), also cloning its Arc-wrapped waitqueue (line 1). inglylikelyunderhighcontention,causingtheexclusive
Thiscreatesasharedwaitqueuebetweenthreads. Thethread writeaccesstolisttobeheldalmostcontinuously.
then blocks on this waitqueue (line 16), expecting another • Finalfix.Finally,weabandonedcloningexisting_lock
threadoperatingonthesamequeuetowakeitupwhenthe toconflict_lockandinsteaddirectlyenqueuedthewaiter
conflictmayhavebeenresolved. However,ifalllocksasso- upondetectingaconflict(Figure5). Similartothethirdfix
ciatedwiththatwaitqueueareremovedfromthelistwhile attempt,theprocessstartsthenextloopuponwakingup,
somethreadsarestillwaitingonit,thosethreadswillblock butthistimeitwaitsdirectlyonadedicatedwaiter/waker
indefinitely. Figure4showshowthebugcanoccur. Several pair,whichwon’twakeupotherprocessesondrop.
attemptstofixthebuginthespecificationwereidentifiedas
All fix attempts were conducted using model checking,
incorrectthroughmodelchecking,highlightingthechallenge
whichquicklyverifiedeachmethodandprovidedcounterex-
ofcorrectlyfixingconcurrencybugs.
amplesforincorrectfixes. Oncethebugwascorrectlyfixed
inthespecification,weappliedthecorrespondingfixestothe
• Firstfixattempt.Thefixtransferredthewait_queuetothe
codeandverifiedspecification-codeconformance.
newlockwhenreplacingtheoldlock(scenarioinFigure4).
However,themodelcheckerrevealedanotherlostwakeup
scenario: when a conflict_lock is removed by unlock, 3 CONVEROS Overview
it wakes up the waiting process. But before the waiter
checksforconflicts,anotherprocessinsertsaconflicting WepresentCONVEROS,apracticalmethodologyformodel
lock,causingthewaitertore-enterthewaitstateevenwhen checkingOSconcurrencymodules. CONVEROSdrawsinspi-
theoldconflict_lockhasbeenremovedfromlist. rationfromrecentadvancementsinTLA+forwritingmulti-
• Secondfixattempt.Thepreviousattemptdemonstrated grainedspecs[63]andvalidatingtracesforconformance[34].
theneedtoensuretheconflict_lockremainsinthelist TheeffectivenessofCONVEROS liesinaddressingspec-
beforeenteringthewaitstate. Toavoidacostlyloopcheck, code discrepancies through conformance checking, which
wetriedoptimizingbycheckingifthereferencecountof enablesmodelcheckingtodetectrealcodebugs. Applying
the conflict_lock.waitqueue wouldreach0. However, CONVEROS involves three main steps: (1) formal specifi-
themodelcheckerrevealedthatmultipleprocessescould cation(§4),(2)conformancechecking(§5),and(3)model
bewaitingonthesameconflict_lock,causingmultiple checking. Figure6illustratestheoverallworkflowforver-
clonesandanon-zeroreferencecountevenwhenthelock ifying a concurrency module using CONVEROS. For step
wasnolongerinthelist. (1), developers write a PlusCal specification derived from
1146 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 6 -->
1 pub struct MutexModel;
2 impl TlaModel for MutexModel {
Test harness Trace validation Test case 3 fn run(&self, procs: usize, loops: usize) {
framework 4 let mutexlock = Arc::new(Mutex::new(0));
OS code 5 let proc_func = move || {
6 for _i in 0..loops {
Code traces Violation trace 7 TlaLogger::new("start").next_pc("lock").record();
8 let guard = mutexlock.lock();
9 TlaLogger::new("lock").next_pc("cs").record();
Trace 10 TlaLogger::new("cs").next_pc("unlock").record();
specification 11 drop(guard);
Model checker Pass 12 TlaLogger::new("unlock").record();
Specification 13 }
Discrepancy 14 };
15 run_procs(procs, proc_func); // Provided by trace framework
16 }}
Auto generated CONVEROS provided Manually instrumented

<details>
<summary>Surrounding context</summary>

<!-- PAGE 5 -->
Process A Process B 1 fn set_lock(&self, req_lock: &RangeLockItem) -> Result<()> {
2 loop {
Requ b e y s t t e w s 0 ri t t e o l 1 o 0 ck on Requ b e y s t t e w s 0 ri t t e o l 1 o 0 ck on 3 4 l { et le ( t wa m i u t t er l , is w t a = k s e e r l ) f ; .in / n / er D . e w d r i i c t a e t ( e ) d ;/ w / ai A t c e c r e / s w s ake `l r is p t a ` ir for write
5 if let Some(existing_lock) = list
wait on conflict_lock 6 .iter().find(|l| req_lock.conflict_with(l))
Convert lock on bytes clone’s wait queue 7 { (waiter, waker) = Waiter::new_pair();
0 to 10 to read lock wake up 8 existing_lock.waitqueue.enqueue(waker);
(old conflict_lock find conflicts, continue 9 } else {
removed from list) waiting (lines 18-19) 10 Self::insert_lock_into_list(&mut list, req_lock);
11 Ok(()) }
12 } // `list` (write guard) is dropped at the end of the scope
13 waiter.wait(); // Upon wakeup, enter the next iteration
Unlock bytes 0 to 10 14 }}
(no waiters waiting on wait indefinitely
the new lock) Figure 5: Correct bug fix code for range lock. Uses a
Figure4: Rangelockbugtrace.ProcessArequestsawrite
dedicatedwaiter/wakerpairinsteadofcloningexisting_lock
(lines7–8),anduponwakeup,entersthenextloopiteration
lock,blockingProcessB’sconflictingwritelockrequest. Pro-
torecheckforconflicts(line13).
cessAthenconvertsitslocktypetoreadatomically,replacing
theoldwritelockwithanewreadlockinlistandwakingup
thewaitersontheoldwritelock. ProcessBiswokenupbut • Thirdfixattempt.Wethenattemptedtow

</details>

---

### Figure 7 (Page 6) ![fig-07](figures/fig-07.png)

**Caption:** Simplifiedtestharnessforamutexlockmodel.
External Written by developer Manually fix/reproduce
ItimplementstherunmethodoftheTlaModeltrait,defines

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
1 pub struct MutexModel;
2 impl TlaModel for MutexModel {
Test harness Trace validation Test case 3 fn run(&self, procs: usize, loops: usize) {
framework 4 let mutexlock = Arc::new(Mutex::new(0));
OS code 5 let proc_func = move || {
6 for _i in 0..loops {
Code traces Violation trace 7 TlaLogger::new("start").next_pc("lock").record();
8 let guard = mutexlock.lock();
9 TlaLogger::new("lock").next_pc("cs").record();
Trace 10 TlaLogger::new("cs").next_pc("unlock").record();
specification 11 drop(guard);
Model checker Pass 12 TlaLogger::new("unlock").record();
Specification 13 }
Discrepancy 14 };
15 run_procs(procs, proc_func); // Provided by trace framework
16 }}
Auto generated CONVEROS provided Manually instrumented
Figure7: Simplifiedtestharnessforamutexlockmodel.
External Written by developer Manually fix/reproduce
ItimplementstherunmethodoftheTlaModeltrait,defines
Figure6: AnoverviewofCONVEROS’sworkflow a closure using Mutex’s public APIs, andlogs eachaction
correspondingtoaspecification’saction. run_procsexecutes
theclosureinparallelandpost-processesthelogoutput.
thecode(e.g.,Figure2). Forstep(2),Theymanuallyinstru-
mentthemoduleandcreateatestharnesstorunitfortrace
collection (e.g., Figure 7). When discrepancies are found Toensurepracticality,CONVEROSaddressestwokeychal-
during conformance checking, developers manually revise lenges. First,itmakesspecificationsincrementalandscalable
thespecificationorcode. Step(3)involvesmodelchecking throughamulti-layered,mu

</details>

---

### Figure 6 (Page 6) ![fig-06](figures/fig-06.png)

**Caption:** AnoverviewofCONVEROS’sworkflow a closure using Mutex’s public APIs, andlogs eachaction
correspondingtoaspecification’saction. run_procsexecutes
theclosureinparallelandpost-processesthelogoutput.
thecode(e.g.,Figure2). Forstep(2),Theymanuallyinstru-
mentthemoduleandcreateatestharnesstorunitfortrace
collection (e.g., Figure 7). When discrepancies are found Toensurepracticality,CONVEROSaddressestwokeychal-
during conformance checking, developers manually revise lenges. First,itmakesspecificationsincrementalandscalable
thespecificationorcode. Step(3)involvesmodelchecking throughamulti-layered,multi-grainedspecificationapproach
therevisedspecificationandmanuallywritingtestcasesto (§4). Second,itimprovesautomationoftracevalidationby
reproduce any reported violations. We automated the gen- introducinganewalgorithmthatallowsmissingevents(§5).
erationoftracespecifications,codetraces,anddiscrepancy
tracesforconformancechecking,whilewritingspecifications,
4 FormalSpecification
testharnesses,andtestcases,andfixingbugsremainmanual
tasks. Wesummarizetheoveralldeveloperburdenin§6.2.
Wedesignmulti-layeredandmulti-grainedspecificationsto
CONVEROS is designed to be practical by making each makethemeasytowrite,incremental,andscalableformodel
stepsmall,incremental,andquicktoexecute,ensuringrapid checking. Additionally,wedefinecorrectnesspropertiesto
feedbackthroughouttheprocess.Consideralockmodulethat verifywhetherthesystembehavesasrequired.
provideslockandunlockpublicAPIs. Theprocessbegins
with writing a simple specification that models the public
4.1 Multi-LayeredSpecifications
APIswhileabstractingawaycodedetails(Figure2). Next,a
correspondingtestharnessiswrittentousethelock’spublic Multi-layeredspecificationsservedistinctpurposesateach
APIs in a loop, recording logs for each action1 (Figure 7). layer. High-levelspecificationscapturethedesignintent(pri-
Eachlogcorrespondstoaspecification’saction. marilyforbasicsynchronizationprimitives)andarestraight-
CONVEROS’s trace validation framework then automat- forwardtowriteandverify(e.g.,Figure2). Low-levelspeci-
ically runs the test harness to generate code traces. Each ficationsaredevelopedfromthecodeandreflectimplementa-
tracelinerepresentsacodeaction,recordingtheactionname, tiondetails(e.g.,Figure8correspondstotheMutexmodule
processIDand(partial)variableupdates. CONVEROSauto- showninFigure9). Wedonotconstructformalrefinement
maticallygeneratesatracespecificationthatconstrainsthe mappings[5]betweenhigh-levelandlow-levelspecifications,
model-checkingstatetransitionsbythetrace’sactionname asthisimposessubstantialburdensondevelopers.Instead,we
and variable updates. For example, as logged on line 7 in directlycheckthepropertiesonthelow-levelspecification.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
1 pub struct MutexModel;
2 impl TlaModel for MutexModel {
Test harness Trace validation Test case 3 fn run(&self, procs: usize, loops: usize) {
framework 4 let mutexlock = Arc::new(Mutex::new(0));
OS code 5 let proc_func = move || {
6 for _i in 0..loops {
Code traces Violation trace 7 TlaLogger::new("start").next_pc("lock").record();
8 let guard = mutexlock.lock();
9 TlaLogger::new("lock").next_pc("cs").record();
Trace 10 TlaLogger::new("cs").next_pc("unlock").record();
specification 11 drop(guard);
Model checker Pass 12 TlaLogger::new("unlock").record();
Specification 13 }
Discrepancy 14 };
15 run_procs(procs, proc_func); // Provided by trace framework
16 }}
Auto generated CONVEROS provided Manually instrumented
Figure7: Simplifiedtestharnessforamutexlockmodel.
External Written by developer Manually fix/reproduce
ItimplementstherunmethodoftheTlaModeltrait,defines
Figure6: AnoverviewofCONVEROS’sworkflow a closure using Mutex’s public APIs, andlogs eachaction
correspondingtoaspecification’saction. run_procsexecutes
theclosureinparallelandpost-processesthelogoutput.
thecode(e.g.,Figure2). Forstep(2),Theymanuallyinstru-
mentthemoduleandcreateatestharnesstorunitfortrace
collection (e.g., Figure 7). When discrepancies are found Toensurepracticality,CONVEROSaddressestwokeychal-
during conformance checking, developers manually revise lenges. First,itmakesspecificationsincrementalandscalable
thespecificationorcode. Step(3)involvesmodelchecking throughamulti-layered,mu

</details>

---

### Figure 7 (Page 6) ![fig-07](figures/fig-07.png)

**Caption:** ,thestartactionconstrainsthenextvalueofpcto
High-LevelSpecifications. High-levelspecificationscapture
lock;ifitevaluatestoadifferentvalue,thestateispruned.
designrequirementsandarestraightforwardtowritefortheir
CONVEROSsubsequentlyrunsthemodelcheckerfortrace
publicAPIs. Thesespecificationsareprimarilyusedforbasic
validation(step2)andpropertyverification(step3). Ifthe
synchronizationprimitiveslikespinandmutexlocks,which
modelcheckerfindsdiscrepancies,developersaddresstheis-
aresimpletowriteandeasytoverify. Forexample,thePlus-
sueinthecodeorspecification,basedonwhetherthespecifi-
Calspecificationforanabstractlock,showninFigure2,mod-
cationreflectstheintendeddesign(asinthissimpleexample)
elstwopublicAPIs: acquire_lockandrelease_lock,writ-
ordetailedcodelogic. Forpropertyviolations,boththespec
teninastyleresemblingimperativeproceduralcode. These
andcodemustbefixedifthebugisconfirmedinthecode.
specificationsensuretheAPIssatisfycommonlockingprop-
1In thecode, weuse“action”and“event”interchangeably, whilein erties,suchasmutualexclusion,andabsenceofdeadlocks
PlusCalspecifications,“action”and“label”areusedinterchangeably. andlivelocks(asdiscussedin§4.3).
USENIX Association 2025 USENIX Annual Technical Conference 1147

<!-- PAGE 7 -->
1 variables locked = FALSE, has_woken_of_wakers = <<>>, 1 pub struct Waker { has_woken: AtomicBool } // has_woken_of_wakers
2 num_wakers = 0, wakers_lock = FALSE, wakers = <<>>; 2 pub struct Waiter { waker: Arc<Waker> }
3 procedure acquire_lock() 3 pub struct WaitQueue { num_wakers: AtomicU32, // num_wakers
4 variable waiter_ref; (* Local variable *) { 4 wakers: SpinLock<VecDeque<Arc<Waker>>>} // wakers_lock, wakers
5 fast_path: 5 pub struct Mutex<T> {lock: AtomicBool, queue: WaitQueue, val: T}
6 if (locked = FALSE) { locked := TRUE; return; }; 6 impl<T> Mutex<T> {
7 slow_path: 7 pub fn lock(&self) -> MutexGuard<T> { // acquire_lock in spec
8 has_woken_of_wakers := Append(has_woken_of_wakers, FALSE); 8 self.queue.wait_until(|| self.try_lock())
9 waiter_ref := Len(has_woken_of_wakers); 9 }}
10 loop: 10 impl WaitQueue {
11 while (TRUE) { 11 pub fn wait_until(&self, cond: ...) -> ... {
12 \*enqueue: skip; 12 if let Some(res) = cond() { return res; } // fast_path
13 acquire_wakers_lock: 13 let (waiter, _) = Waiter::new_pair(); // slow_path
14 await wakers_lock = FALSE; wakers_lock := TRUE; 14 let cond = || { self.enqueue(waiter.waker()); // enqueue
15 enqueue_waker: 15 cond() }; // try_lock
16 wakers := Append(wakers, waiter_ref); 16 loop { // loop
17 inc_num_wakers: 17 if let Some(res)=cond() {/* drop(waiter); */ return res;};
18 num_wakers := num_wakers + 1; 18 waiter.waker.do_wait(); // do_wait
19 release_wakers_lock: 19 }
20 wakers_lock := FALSE; 20 }
21 try_lock: 21 pub fn enqueue(&self, waker: Arc<Waker>) {
22 if (locked = FALSE) { locked := TRUE; goto drop_waiter; }; 22 let mut wakers = self.wakers.lock(); // acquire_wakers_lock
23 do_wait: 23 wakers.push_back(waker); // enqueue_waker
24 await has_woken_of_wakers[waiter_ref] = TRUE; 24 self.num_wakers.fetch_add(1); // inc_num_wakers
25 has_woken_of_wakers[waiter_ref] := FALSE; 25 /* drop(wakers); */ // release_wakers_lock
26 }; 26 }}
27 drop_waiter: 27 impl Drop for Waiter { // drop_waiter
28 has_woken_of_wakers[waiter_ref] := TRUE; return; } 28 fn drop(&mut self) { self.waker.has_woken.swap(true); }}

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
1 pub struct MutexModel;
2 impl TlaModel for MutexModel {
Test harness Trace validation Test case 3 fn run(&self, procs: usize, loops: usize) {
framework 4 let mutexlock = Arc::new(Mutex::new(0));
OS code 5 let proc_func = move || {
6 for _i in 0..loops {
Code traces Violation trace 7 TlaLogger::new("start").next_pc("lock").record();
8 let guard = mutexlock.lock();
9 TlaLogger::new("lock").next_pc("cs").record();
Trace 10 TlaLogger::new("cs").next_pc("unlock").record();
specification 11 drop(guard);
Model checker Pass 12 TlaLogger::new("unlock").record();
Specification 13 }
Discrepancy 14 };
15 run_procs(procs, proc_func); // Provided by trace framework
16 }}
Auto generated CONVEROS provided Manually instrumented
Figure7: Simplifiedtestharnessforamutexlockmodel.
External Written by developer Manually fix/reproduce
ItimplementstherunmethodoftheTlaModeltrait,defines
Figure6: AnoverviewofCONVEROS’sworkflow a closure using Mutex’s public APIs, andlogs eachaction
correspondingtoaspecification’saction. run_procsexecutes
theclosureinparallelandpost-processesthelogoutput.
thecode(e.g.,Figure2). Forstep(2),Theymanuallyinstru-
mentthemoduleandcreateatestharnesstorunitfortrace
collection (e.g., Figure 7). When discrepancies are found Toensurepracticality,CONVEROSaddressestwokeychal-
during conformance checking, developers manually revise lenges. First,itmakesspecificationsincrementalandscalable
thespecificationorcode. Step(3)involvesmodelchecking throughamulti-layered,mu

</details>

---

### Figure 8 (Page 7) ![fig-08](figures/fig-08.png)

**Caption:** Alow-levelMutexPlusCalspecification Figure9: SimplifiedMutexcodeinASTERINAS.try_lock
performscompare_exchangeandreturnsaguardonsuccess.
High-levelspecificationsaredesignedtoprovideaquick do_wait blocks until has_woken.swap(false) returns true.
startupforourapproach,enablingincrementaldevelopmentof CommentsinyellowcorrespondtolabelsinFigure8’sspec.
moredetailedlow-levelspecificationsbasedonthem. They
also support early conformance checking (§5), facilitating ones risk missing concurrency bugs. To address this, we
efficient application of CONVEROS (§3). Since our focus adoptthemethodologyofmulti-grainedspecificationsfrom
isonidentifyingrealcodebugsinspecifications,high-level Remix[63]. Multi-grainedspecificationsusedifferentlevels
specificationsmaybeomittediftheyaredifficulttodefine ofgranularityforcomposablemodules[6,7,35,50]. They
(e.g.,formoduleswithcomplexlockusage). includefine-grainedmodulesfordetailedcode-levelbehavior
andcoarse-grainedmodulesthatpreserveinteractionswhile
Low-LevelSpecifications. Unlikehigh-levelspecifications
omittinginternaldetailstoreducestatespace.
aimingtorepresentacorrectdesignspecification,low-level
Amixed-grainedspecificationcombinesfine-grainedand
specificationsshouldcloselyreflectthecodeimplementation.
coarse-grainedmodulesandaimstomitigatestateexplosion
Whenbugsexist,thelow-levelspecificationenablesdetection
byverifyingselectiveconcurrencyinterleavingswithoutcom-
throughmodelcheckingagainstcorrectnessproperties.
promisingtheabilitytodetectbugs. Thisisachievedthrough
Alow-levelspecificationcanbuildonitshigh-levelspeci-
theinteraction-preservingprinciple[63],i.e.,foreachmodule,
ficationandmodelcodedetailswithinthepublicAPIs. For
onlytheinternalpartcanbeomittedwhiletheinteractions
example,Figure8presentsthelockprocedureofamutex’s
withothermodulesmustbepreserved.Itenablesverifyingthe
specification,whileFigure9showsthecorrespondingcode.
complexconcurrencycodemodulebymoduleandabstract
TranslatingRustcodeinto a PlusCalspecification is rel-
fine-grained actions in verified modules to coarse-grained
ativelystraightforwardbecausePlusCalsupportsmanypro-
grammingconstructsandconcepts,suchaswhileloopsand
actions. Forexample,theacquire_lock()procedureinthe
Mutexmodule(Figure8)usesfivevariables.WhentheMutex
procedurecalls. However,someRust-specificcharacteristics
requirespecialhandling: (1)Rustautomaticallyinvokesdrop
isintegratedintoanothermodule,onlythelockedvariable,
whichrepresentsthelockguard,interactsexternallyandis
whenavariable’sgoesoutofscope,whichmustbeexplicitly
preserved,whileotherinternalvariablesareabstracted. Simi-
modeledinPlusCal(e.g.,line27inFigure8). (2)Closures
larly,theSpinLockmoduleiscoarsenedbypreservingonly
in Rust do not have direct support in PlusCal and must be
expanded into explicit steps (e.g., the closure on line 8 in
thewakers_lockvariable(Figure8),whichinteractswiththe
Mutexmodule,whileomittinginternaldetails.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
1 variables locked = FALSE, has_woken_of_wakers = <<>>, 1 pub struct Waker { has_woken: AtomicBool } // has_woken_of_wakers
2 num_wakers = 0, wakers_lock = FALSE, wakers = <<>>; 2 pub struct Waiter { waker: Arc<Waker> }
3 procedure acquire_lock() 3 pub struct WaitQueue { num_wakers: AtomicU32, // num_wakers
4 variable waiter_ref; (* Local variable *) { 4 wakers: SpinLock<VecDeque<Arc<Waker>>>} // wakers_lock, wakers
5 fast_path: 5 pub struct Mutex<T> {lock: AtomicBool, queue: WaitQueue, val: T}
6 if (locked = FALSE) { locked := TRUE; return; }; 6 impl<T> Mutex<T> {
7 slow_path: 7 pub fn lock(&self) -> MutexGuard<T> { // acquire_lock in spec
8 has_woken_of_wakers := Append(has_woken_of_wakers, FALSE); 8 self.queue.wait_until(|| self.try_lock())
9 waiter_ref := Len(has_woken_of_wakers); 9 }}
10 loop: 10 impl WaitQueue {
11 while (TRUE) { 11 pub fn wait_until(&self, cond: ...) -> ... {
12 \*enqueue: skip; 12 if let Some(res) = cond() { return res; } // fast_path
13 acquire_wakers_lock: 13 let (waiter, _) = Waiter::new_pair(); // slow_path
14 await wakers_lock = FALSE; wakers_lock := TRUE; 14 let cond = || { self.enqueue(waiter.waker()); // enqueue
15 enqueue_waker: 15 cond() }; // try_lock
16 wakers := Append(wakers, waiter_ref); 16 loop { // loop
17 inc_num_wakers: 17 if let Some(res)=cond() {/* drop(waiter); */ return res;};
18 num_wakers := num_wakers + 1; 18 waiter.waker.do_wait(); // do_wait
19 release_wakers_lock: 19 }
20 wakers_lock := FALSE; 20 }
21 try_l

</details>

---

### Figure 9 (Page 7) ![fig-09](figures/fig-09.png)

**Caption:** isexpandedinPlusCaltolines6and22inFigure8).
Followingthemixed-grainedspecificationapproach,we
analyzedependenciesforeachmoduleandadoptastepwise,
4.2 Multi-GrainedSpecifications
modularizedprocess. Wefirstspecifyandverifybasicsyn-
Akeychallengeinspecifyinglow-levelcodeisdetermining chronizationprimitives,suchasSpinLockandRwLock,using
theappropriatelevelofgranularity. Fine-grainedspecifica- fine-grainedspecifications. Formodulesbuiltontopofthese
tionscanleadtostate-spaceexplosion,whilecoarse-grained verifiedprimitives,wecoarsentheirspecificationstoabstract
1148 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 8 -->
awayinternaldetails,whilecontinuingtospecifyandverify 1 MutualExclusion == \* Safety
2 \A i, j \in Procs: (i /= j) => ~(pc[i] = "cs" /\ pc[j]="cs")
themodule’sownlogicwithfine-grainedactions. 3 DeadAndLiveLockFree == \* Liveness
Fine-grainedspecificationsarewrittenbasedonhigh-level 4 \E i \in Procs: pc[i]="lock" ~> (\E j \in Procs: pc[j]="cs")
5 StarvationFree == \* Liveness
specifications, capturing the low-level code logic. A key 6 \A i \in Procs: pc[i]="lock" ~> (pc[i]="cs")
challengeisdeterminingatomicactions. InPlusCal,labels

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
1 variables locked = FALSE, has_woken_of_wakers = <<>>, 1 pub struct Waker { has_woken: AtomicBool } // has_woken_of_wakers
2 num_wakers = 0, wakers_lock = FALSE, wakers = <<>>; 2 pub struct Waiter { waker: Arc<Waker> }
3 procedure acquire_lock() 3 pub struct WaitQueue { num_wakers: AtomicU32, // num_wakers
4 variable waiter_ref; (* Local variable *) { 4 wakers: SpinLock<VecDeque<Arc<Waker>>>} // wakers_lock, wakers
5 fast_path: 5 pub struct Mutex<T> {lock: AtomicBool, queue: WaitQueue, val: T}
6 if (locked = FALSE) { locked := TRUE; return; }; 6 impl<T> Mutex<T> {
7 slow_path: 7 pub fn lock(&self) -> MutexGuard<T> { // acquire_lock in spec
8 has_woken_of_wakers := Append(has_woken_of_wakers, FALSE); 8 self.queue.wait_until(|| self.try_lock())
9 waiter_ref := Len(has_woken_of_wakers); 9 }}
10 loop: 10 impl WaitQueue {
11 while (TRUE) { 11 pub fn wait_until(&self, cond: ...) -> ... {
12 \*enqueue: skip; 12 if let Some(res) = cond() { return res; } // fast_path
13 acquire_wakers_lock: 13 let (waiter, _) = Waiter::new_pair(); // slow_path
14 await wakers_lock = FALSE; wakers_lock := TRUE; 14 let cond = || { self.enqueue(waiter.waker()); // enqueue
15 enqueue_waker: 15 cond() }; // try_lock
16 wakers := Append(wakers, waiter_ref); 16 loop { // loop
17 inc_num_wakers: 17 if let Some(res)=cond() {/* drop(waiter); */ return res;};
18 num_wakers := num_wakers + 1; 18 waiter.waker.do_wait(); // do_wait
19 release_wakers_lock: 19 }
20 wakers_lock := FALSE; 20 }
21 try_l

</details>

---

### Figure 10 (Page 8) ![fig-10](figures/fig-10.png)

**Caption:** Commonsafetyandlivenessproperties
defineatomicactionsandcanbeplacedinanystatement. In
ourcase,theguidingprincipleisthateachmodificationtoa
sharedvariableshouldbetreatedasanatomicactionbecause 5 ConformanceChecking
suchmodifications maybe immediatelyobservedbyother
threads,andleadtointerleavings. Forexample,inFigure8, Verifyingconformancebetweenhigh-andlow-levelspecifica-
weinsertlabelssuchasenqueue_wakerandinc_num_wakers, tionsandcodeincreasesconfidenceinverificationcorrectness.
corresponding to the operations at lines 23 and 24 in Fig- InTLA+,conformancecheckingcanbeperformedusingtwo
ure9. Additionally,weabstractunrelatedlow-levelschedul- approaches:top-down[38,63,68]andbottom-up[34,38,47].
ingmechanisms. Forinstance,thedo_waitcodethatparks Thetop-downapproachgeneratesspecificationtraceswith
thekernelthread(line18inFigure9)isassumedcorrectand the modelcheckerandreplays them in the code, requiring
modeledasasingleatomicaction(line23inFigure8). deterministiccontrolovereventinterleaving. Incontrast,the
Oncefine-grainedspecificationsareverified,theiractions bottom-upapproachcapturescodeexecutiontracesandver-
canbecomposedintocoarse-grainedactions. Thistypically ifies whether these traces are allowed by the specification.
requiresminimalrewritingcomparedtoRemix[63],ashigh- ControllingthreadinterleavingsinOSkernelsischallenging,
levelspecificationactionscanoftenbereusediftheyfollow soweadoptandextendthebottom-uptracevalidationmethod
theinterface-preservingprinciple.PlusCalandTLA+natively outlinedin§3.Thissectiondescribesthetracevalidationtech-
supportactioncomposition,allowingmultiplefine-grained niqueusedtoincreaseconfidencethatimplementationtraces
actionstobecomposedintoasinglecoarse-grainedaction. conformtospecificationswithdifferentgranularities.
For example, in PlusCal, removing labels merges consec-
utive actions into one atomic action, while TLA+’s action
5.1 TraceValidation
composition[53]composesmultipleactionsinasinglestep.
Byemployingmulti-grainedspecifications,wecanachieve To increase confidence that the implementation’s behavior
incrementalmodelingandscalableverification,withoutmiss- conformstothespec,webuildontracevalidation[34]bycol-
ingbugsthankstotheinteraction-preservingprinciple. lectingtracelogsandcreatingatracespecificationthatreuses
actionsfromthehigh-levelorlow-levelspecificationtomatch
tracelogs. UnlikeCCF[47],whichcheckspropertiesduring
4.3 CorrectnessProperties
tracevalidation,wefocusonconformanceatthisstage,with
Wedefinecorrectnesspropertiestoverifywhetherthesystem propertycheckingasoptional. Figure11showsanexample
behavesasrequired. Thesepropertiesareclassifiedintotwo tracelogandthetracespecification. Tracelogsaregenerated
categories: safetyandliveness. Safetypropertiesspecifythat byinstrumentingthecodetologeachspecifiedaction,with
thesystemneverreachesundesirablestates(i.e.,“something eachlogrecordingatimestamp,eventname,processID,and
badneverhappens”),andlivenesspropertiesspecifythatthe optionalvariableupdates. Tovalidatetraces,thetracespec-
systemeventuallyreachesdesirablestates(i.e.,“something ificationsexecutethecorrespondingactions(SpecActions)
goodeventuallyhappens”). underconstraintssetbythetracelogandenforcedbyIsEvent.
Forconcurrencymodules, severalcorrectnessproperties IsEventadvancesthetracelinenumberl,enforceseventcon-
arecommonlychecked,asdemonstratedinFigure10. Safety straints, andappliesvariableupdateconstraints. Atraceis
propertiesincludemutualexclusionforlocks,whichasserts validoncelexceedsthetracelength.
thatnotwoprocessesareinthecriticalsectionsimultaneously.
Livenesspropertiesincludeabsenceofdeadlock,livelock,and
5.2 TraceCollection
starvation. Deadlock/livelockfreedomspecifieswhenevera
process is in the code attempting to acquire a lock, some To collect traces forconcurrency modules, we execute the
processmusteventuallyenterthecriticalsection. Starvation moduleswithlogginginsertedaftereachcoderegioncorre-
freedom specifies that any process attempting to acquire a spondingtoalabeledaction. Theexecutionsalignwiththe
lockwilleventuallysucceedinenteringthecriticalsection. processblocksdefinedinthespecification(e.g.,lines15–23
In addition to common properties, many modules re- inFigure2). Sinceexistingunittestsgenerallydonotmeet
quiredomain-specificcorrectnessproperties. Forexample, these requirements, we develop lightweight test harnesses
semaphoresmustensurethatthesemaphorecountneverdrops (similartounittests)torunconcurrencymodules. Oneexam-
belowzero. Thesespecificpropertiesaretypicallyfunctional pletestharnessisshowninFigure7. Therun_procsfunction
safetypropertiesthatrequiredomainknowledge. launchesaspecifiednumberofkernelthreads,eachpinned
USENIX Association 2025 USENIX Annual Technical Conference 1149

<!-- PAGE 9 -->
1 {"timestamp":100,"event":"start","p":2,"pc":[{"op":"Update", 1 MissingEvent(Actions(_)) == \* Actions: operator with 1 argument
(cid:44)→ "path":[2],"args":["lock"]}]} 2 /\ UNCHANGED l \* ps (below): allowed process set
2 {"timestamp":110,"event":"start","p":1,"pc":[{"op":"Update", 3 /\ \E p \in cur_line.ps: UpdateVariables(cur_line) /\ Actions(p)
(cid:44)→ "path":[1],"args":["lock"]}]} 4 IsNextEvent(e) ==
5 /\ l \in 1..(Len(Trace)-1) /\ l' = l + 2
1 \* Simplified actions of the high-level lock specification 6 /\ pc[next_line.p] = e
2 3 sta / r \ t( pc s [ e s l e f l ) f] == = "start" /\ pc' = [pc EXCEPT ![self] = "lock"] 7 8 Exe / c \ ut U e p E d v a e t n e t V ( a A r c i t a i b o l n e s s ( ( _ n ) e ) xt = _ = line)
4 /\ UNCHANGED locked 9 IF cur_line.event /= "MissingEvent"
6 5 7 loc / / k \ \ (s p l e c o l [ c f s k e e ) l d f = = = ] F = AL " S l E oc / k \ " l / o \ ck p e c d ' ' = = [ T p R c UE EXCEPT ![self] = "cs"] 1 1 1 0 1 2 T E H L E S N E I \ \ s / / Ev I M e s i n N s t e s ( x i c t n u E g r v E _ e v l n e i t n n ( t e n ( . e A e x c v t t e _ i n l o t i n ) n s e ) / . \ ev A e c n t t i ) on / s \ (c A u c r t _ i l o i n n s e ( . n p e ) xt_line.p)
8 \* Trace specification (below) 13 TraceNext == ExecuteEvent(SpecActions)
9 VARIABLES l \* Initialized to 1
10 Trace == LoadTrace("trace.ndjson") \* Loaded from trace file Figure12: Missingeventalgorithmintracespecification
11 cur_line == Trace[l]
12 UpdateVariables(line) ==
13 "pc" \in DOMAIN line => pc' = UpdateVar(pc, line.pc) /\ ... 1 TlaLogger::new_missing().cur_pc("lock").record();
14 IsEvent(e) == 2 let guard = mutexlock.lock();
15 /\ l \in 1..Len(Trace) /\ l' = l + 1 3 TlaLogger::new_missing().cur_pc("lock").record();
16 /\ pc[cur_line.p] = e \* Use PlusCal's `pc` as event constraint 4 TlaLogger::new("cs").next_pc("unlock").record();
17 /\ UpdateVariables(cur_line) 5 TlaLogger::new_missing().cur_pc("unlock").record();
18 SpecActions(p) == start(p) \/ lock(p) \/ ... 6 drop(guard);
19 TraceNext == IsEvent(cur_line.event) /\ SpecActions(cur_line.p) 7 TlaLogger::new_missing().cur_pc("unlock").record();

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
awayinternaldetails,whilecontinuingtospecifyandverify 1 MutualExclusion == \* Safety
2 \A i, j \in Procs: (i /= j) => ~(pc[i] = "cs" /\ pc[j]="cs")
themodule’sownlogicwithfine-grainedactions. 3 DeadAndLiveLockFree == \* Liveness
Fine-grainedspecificationsarewrittenbasedonhigh-level 4 \E i \in Procs: pc[i]="lock" ~> (\E j \in Procs: pc[j]="cs")
5 StarvationFree == \* Liveness
specifications, capturing the low-level code logic. A key 6 \A i \in Procs: pc[i]="lock" ~> (pc[i]="cs")
challengeisdeterminingatomicactions. InPlusCal,labels
Figure10: Commonsafetyandlivenessproperties
defineatomicactionsandcanbeplacedinanystatement. In
ourcase,theguidingprincipleisthateachmodificationtoa
sharedvariableshouldbetreatedasanatomicactionbecause 5 ConformanceChecking
suchmodifications maybe immediatelyobservedbyother
threads,andleadtointerleavings. Forexample,inFigure8, Verifyingconformancebetweenhigh-andlow-levelspecifica-
weinsertlabelssuchasenqueue_wakerandinc_num_wakers, tionsandcodeincreasesconfidenceinverificationcorrectness.
corresponding to the operations at lines 23 and 24 in Fig- InTLA+,conformancecheckingcanbeperformedusingtwo
ure9. Additionally,weabstractunrelatedlow-levelschedul- approaches:top-down[38,63,68]andbottom-up[34,38,47].
ingmechanisms. Forinstance,thedo_waitcodethatparks Thetop-downapproachgeneratesspecificationtraceswith
thekernelthread(line18inFigure9)isassumedcorrectand the modelcheckerandreplays them in the code, requiring
modeledasasingleatomicacti

</details>

---

### Figure 11 (Page 9) ![fig-11](figures/fig-11.png)

**Caption:** Tracelog(top)andtracespecification(bottom) Figure13: Loggingformissingevents
toaspecificCPUcore, executingthedefinedclosurefunc- bycomposingactionsinthetracespecificationandlogging
tions. Aftergeneration,logsaresortedbytimestamps,post- everycorrespondingspecificationlabel. Thisisburdensome,
processed(e.g.,addingcommonconstraints;improvements particularlyforlow-levelspecificationswithnumerouslabels
such as merging consecutive missing events are discussed (e.g.,theRwMutexspecificationcontains47labels).
in §5.3), and then output. Finally, the configuration (e.g., Weaddressedtheseissuesbyintroducinganewalgorithm
processset)andtracefilesrequiredbythetracespecification forinferringmissingevents,asillustratedinFigure12,with
areautomaticallyproducedbasedonthegeneratedlogs. usageshowninFigure13.Duringtheinstrumentationprocess
forlogging,missingeventsareinsertedbeforeandafterspe-
5.3 OurImprovements cificcoderegions,representingatimewindowduringwhich
someeventsmighthaveoccurred. Thesemissingeventscan
alsosetconstraints,suchasallowedeventsorexpectedvari-
Allow Missing Events. The success of trace validation
ableupdatestoguidestateexploration.Inlogpost-processing,
reliesontwokeyassumptions. First,theorderofconcurrent
consecutive missing events are merged into a single event.
eventsiseitherstrictlyloggedordoesnotimpacttheresults.
Thisensuresthatthenexteventafteramissingeventiseither
Second,thetracelengthpreciselymatchesthelengthofan
anormalevent(i.e.,non-missing)orEOF. Whenamissing
acceptedbehaviorinferredbythe modelchecker, asin the
eventisencountered,stateexplorationdiverges:
tracevalidationmethodproposedbyCirsteaetal.[34],which
advancesthetracelinenumberlaftermatchinganevent. • Onebranchattemptstomatchthenext(normal)eventfol-
However, the first assumption poses challenges in syn- lowing themissingevent, advancing lbytwo(skipping
chronizationwithsharedmemory. Modificationstoshared themissingeventandconsumingthematchedevent).
variables become immediatelyvisible to otherthreads, but • Theotherbranchexploresanyenabledactionsallowedby
timestampsmaynotaccuratelyreflecttheactualeventtimings. themissingeventwithoutadvancingl,sothatthemissing
Thismisalignmentcancausetheincorrectreorderingofcon- eventremainsactiveinthenextstep,enablingexploration
currentevents. Forinstance,inaspinlockscenario,ifthread ofadditionalpaths.
AunlocksandthreadBimmediatelylocksthespinlock,the Asaresult,amissingeventcancorrespondtozeroormore
correcttraceshouldshowthreadAunlockingbeforethread inferredactions. Figure13showshowmissingeventsaddress
Blocks. Duetotimestampinaccuracies,theordermightbe timestamp inaccuracies by replacing lines 8–12 in the test
reversedin the logs, making the trace invalid. Introducing harnessofFigure7. Toillustratehowmissingeventsreduce
a global lock to serialize events has been shown to cause loggingburdenforlow-levelspecifications,onecanomitthe
problems [38], as it changes system behaviorand is prone cur_pcconstraintthatlimitstheallowedeventsbasedonthe
todeadlock. Forexample,ifthreadAholdsthegloballock currentpc. This allows users to avoidlogging alllabels at
andexecutes the acquire_wakers_lock (Figure 8, line 13), onceandinsteadlogthemincrementally,asdiscussedin§5.4.
whichattemptstolockwakers_lock,whilethreadBalready Whilethisapproachallowsforgreaterflexibility,itsignifi-
holdswakers_lockandattemptstoacquirethegloballockin cantlyincreasesthestatespacetosearch,asmissingevents
inc_num_wakers(line17),thetwothreadscandeadlock. introduceadditionalnondeterminismduringexploration. To
Thesecondassumptionrequiresuserstoaligngranularity addressthis,weintroducedtwopruningconstraints:
1150 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 10 -->
• Maximumexplorationdepth.Aper-eventconstraintthat AutomaticGeneratingDebuggingTraceforDiscrepancies.
limitsexplorationdepthforinferredmissingevents. Incorrectlogging,unsoundpruning,orgenuinediscrepancies
• Convergencepoints.Asubsequenttracelineismarkedas cancausetracerejection,necessitatingdebuggingtoidentify
aconvergencepointduringpost-processing,instructingthe theissues. Thework[34,47]leveragestheTLA+debugger
modelcheckertostopexploringstatesforthecorrespond- to debug discrepancies by allowing users to step through
ing missing event (implemented by storing a constraint formula evaluations and generate all unsatisfied states for
globallyviaTLCSet). Betweenthedivergence(themissing tracecomparison,butitstillneedsmanualinterventionwhen
event)andtheconvergencepoint,allprocessesallowedby runningbatchesoftracevalidationsthatfrequentlyfail.
themissingeventmustmatchatleastonenormalevent. CONVEROSautomatesdiscrepancytracegenerationbyper-
formingasecondrunwiththelongestunmatchedtraceline
Theseconstraintscanleadtofalsepositivesbyprematurely
number. When the firstrun fails, the line numberis setas
pruningvalidpaths. Tomitigatethisrisk,Wesetthemaxi-
abreakpointintheimprovedtracespecificationforthenext
mumexplorationdepthslightlyabovetheestimatedlimit.For
run. WeusetheENABLEDoperatorinTLA+ todetermineif
convergence points, addingmoredetailedconstraints(e.g.,
aneventcanbematchedunderconstraintsbeforeapplying
more variable updates) for the normal event following the
undiscardableconstraints(whichassignthevariable’snext
missing event, helps improve the accuracy ofconvergence
state). Ifaneventcannotbematchedandthetracelinenum-
points. Thispreventsoverlyrelaxedconditionsfromcreating
berreachesorexceedsthebreakpoint,thetracespecification
falseconvergencepointsthatprunevalidtraces.
searchesforapossiblemissingeventwithoutapplyingtrace
Cirsteaetal.[34]implementeddepth-firstsearch(DFS)for
lineconstraintsandtriggersanassertionfailure. Thiscauses
tracevalidationinTLC,whichisordersofmagnitudefaster
TLCtoproduceacounterexampleconsistingofthelongest
thanbreadth-firstsearch(BFS). DFSprioritizesdeepening
inferredtracewiththeunsatisfiedstateasthefinalstate. Ad-
pathsthatadvancel,backtrackingonlywhennosuccessors
ditionally,weperiodicallyprintthelongestmatchedtraceline
are enabled. Consequently, convergence pruning offers no
numberandautomaticallyvisualizethefailedtracevalidation
performancegaininDFSmode,asDFSdoesnotbacktrack
statespacegraphwhenitissmall(e.g.,fewerthan100states).
ongenuinelyconvergedpaths. However,incorrectpruningat
Althoughwecanconstructmultipleunsatisfiedstatesafter
falseconvergencepointsmaydiscardvalidstatesandcause
thelongestmatchedtraceline,asingleconstructedunsatisfied
falsepositives. Toavoidthis,wedisableconvergencepruning
stateistypicallysufficientfordebugging. Thisisbecausethe
inDFSmode. Conversely,convergencepruningisbeneficial
missingeventlimitstheexplorationtotheprocessspecified
for BFS when inferring minimal traces. Without it, BFS
in the trace line, and within a single process, execution is
becomesimpractical,evenwithafewmissingevents.
usuallydeterministicwithnomultiplesuccessorstates.
ConstrainVariable’sCurrentState. InCirsteaetal.[34],
theUpdateVariablesoperatoronlysetsconstraintsforvari-
5.4 GranularityAlignment
ables’nextstates. Toconstrainthecurrentstateofavariable,
users previously had to manually modify the trace specifi-
Ourspecificationapproachismulti-layeredandmulti-grained,
cationbyaddingconjunctionsinIsEvent,asdemonstrated
producing specifications with varying granularities. Users
in [47]. We simplify this by incorporating supportforcur-
mustensurethateachlabelcorrespondstoaspecificcodelo-
rent state constraints directly into the logging mechanism
cationduringdevelopment. Tracevalidationrequiresadding
andtheTLA+tracelibrary. Theseconstraintscanchecknot
loggingforallthesecodelocations,whichsupportsallgranu-
only equality but also other conditions, such as inequality,
larities. However,loggingforlow-levelspecificationswith
greater-than,orsubsetrelationships. Ourtestframeworkau-
numerous labels can be burdensome and error-prone. To
tomaticallygeneratesmethodstosettheseconstraints,such
addressthis,weadoptedaniterativeandincrementalprocess.
ascur_pcinFigure13,whichconstrainsthecurrentpcstate.
High-levelspecificationsmodelpublicAPIsandabstract
AutomaticGeneratingTraceSpecifications. CONVEROS internalimplementations,allowinglogginginthetestharness
automaticallygeneratestracespecificationsbyparsingTLA+ withoutinstrumentingtheAPIsthemselves(Figure7). Due
specificationscompiledfromPlusCal. Thesespecifications totimestampinaccuracies,eventsinvolvingatomicvariables
followastandardizedformatwhereeachactionincludesan andconcurrentupdatesaremarkedasmissingtoletTLCinfer
eventnamestoredinpcandasingleargumentrepresenting avalidexecutionorder(Figure13).
theprocess,andeachvariableisdefinedusingconsistentkey- Forlow-levelspecifications,wecanreusethehigh-level
words. Theseelementsareeasilyextractedandincorporated testharnessforpreliminaryconformancechecksbymarking
intothetracespecification(e.g.,lines13and18inFigure11). publicAPIeventsasmissinginlogging. Forexample,inFig-
Byusingmissingeventsforaligninggranularities(§5.4)and ure7,thelockandunlock(i.e.,drop(guard))eventsneedto
settingcurrent-stateconstraintsduringtheloggingprocess, bemarkedasmissingwithoutconstrainingtheevent(i.e.,the
weeliminatetheneedtomanuallymodifytracespecifications, currentpc),enablingtracevalidationwithoutinstrumenting
enablingfullyautomaticgeneration. theseAPIs. Thishelpsdetectmajordiscrepanciesearly,such
USENIX Association 2025 USENIX Annual Technical Conference 1151

<!-- PAGE 11 -->
asmissingimplicitlogiclikedropinthespecification. We CaseStudy1: Mutex. Wefoundamutualexclusionbug
theniterativelyloginternalAPIlabels,usingmissingevents intheMutexmodulethatcausedseveredataraces,allowing
asplaceholdersforlabelsthatarenotyetfullylogged. As multiplethreadstoenterthecriticalsectionandobtainmul-
morelabelsarelogged,tracevalidationcanuncoverincreas- tiple mutable references throughunsafe. Figure 14 shows
inglysubtlediscrepancies,suchasincorrectconditionchecks, the buggy code. The root cause was an eagerly evaluated
asillustratedinFigure16anddiscussedin§6.3. MutexGuardinthethen_someargument,whichwasuninten-
Afterlogging,weaggregatetracelogstoassesseventcover- tionallydroppedwhenthelockwasnotacquired(line3). The
age. Foruncoveredlabels,weanalyzewhythecorresponding dropmethodforMutexGuardthenunlocksthemutex(line7).
codepathsarenottriggeredandaddassertionstothespecifi- Itwasintroducedfollowingacompilerlintersuggestionto
cationsothatifthosepathsarereached,TLCgeneratestraces replacethenwiththen_some.Tracevalidationusingthehigh-
thathelpdiagnoseandresolvetheissues. levelspecificationsuccessfullyfoundthisbug. Wefixedit
byrestoringthenandwrappingtheMutexGuardconstruction
usinganewmethodinsidealazilyevaluatedclosure(line4).
5.5 BugConfirmation
Aftertracevalidation,weconductmodelcheckingtodetect 1 impl<T> Mutex<T> {
2 pub fn try_lock(&self) -> Option<MutexGuard<T>> {
propertyviolations. Whenviolationsareidentified,wecreate 3 - self.acquire_lock().then_some(MutexGuard { mutex: self })
testcasestoreproducethebugs. Theviolationtraceprovides 4 + self.acquire_lock().then(|| MutexGuard::new(self))
5 }}
serialized sequence and event timing, making test case de- 6 impl<T> Drop for MutexGuard<T> {
velopmentstraightforward. Typically, thisinvolvesadding 7 fn drop(&mut self) { self.mutex.unlock(); }}
8 impl<T> DerefMut for MutexGuard<T> {
delaystoeventstoreconstructtheviolationpathinthecode. 9 fn deref_mut(&mut self) -> &mut T {
Ifatestcasefailstoreproducethebug,itindicatesadis- 10 unsafe { &mut *self.mutex.val.get() }
11 }}
crepancythatrequiresfurtherspecificationadjustments. Con- 12 impl bool {
versely,successfullyreproducingthebugconfirmsitsexis- 13 pub fn then_some<T>(self, t: T) -> Option<T> {
14 if self { Some(t) } else { None }
tence. Wethenfixthespecification,verifyit,applythefixto 15 }}
thecode,andreruntracevalidationtocheckconformance.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 9 -->
1 {"timestamp":100,"event":"start","p":2,"pc":[{"op":"Update", 1 MissingEvent(Actions(_)) == \* Actions: operator with 1 argument
(cid:44)→ "path":[2],"args":["lock"]}]} 2 /\ UNCHANGED l \* ps (below): allowed process set
2 {"timestamp":110,"event":"start","p":1,"pc":[{"op":"Update", 3 /\ \E p \in cur_line.ps: UpdateVariables(cur_line) /\ Actions(p)
(cid:44)→ "path":[1],"args":["lock"]}]} 4 IsNextEvent(e) ==
5 /\ l \in 1..(Len(Trace)-1) /\ l' = l + 2
1 \* Simplified actions of the high-level lock specification 6 /\ pc[next_line.p] = e
2 3 sta / r \ t( pc s [ e s l e f l ) f] == = "start" /\ pc' = [pc EXCEPT ![self] = "lock"] 7 8 Exe / c \ ut U e p E d v a e t n e t V ( a A r c i t a i b o l n e s s ( ( _ n ) e ) xt = _ = line)
4 /\ UNCHANGED locked 9 IF cur_line.event /= "MissingEvent"
6 5 7 loc / / k \ \ (s p l e c o l [ c f s k e e ) l d f = = = ] F = AL " S l E oc / k \ " l / o \ ck p e c d ' ' = = [ T p R c UE EXCEPT ![self] = "cs"] 1 1 1 0 1 2 T E H L E S N E I \ \ s / / Ev I M e s i n N s t e s ( x i c t n u E g r v E _ e v l n e i t n n ( t e n ( . e A e x c v t t e _ i n l o t i n ) n s e ) / . \ ev A e c n t t i ) on / s \ (c A u c r t _ i l o i n n s e ( . n p e ) xt_line.p)
8 \* Trace specification (below) 13 TraceNext == ExecuteEvent(SpecActions)
9 VARIABLES l \* Initialized to 1
10 Trace == LoadTrace("trace.ndjson") \* Loaded from trace file Figure12: Missingeventalgorithmintracespecification
11 cur_line == Trace[l]
12 UpdateVariables(line) ==
13 

</details>

---

### Figure 14 (Page 11) ![fig-14](figures/fig-14.png)

**Caption:** Mutex mutual exclusion bug and fix. Mutex-
Additionally,runningtestcasesmayuncoverby-product
Guardisincorrectlydroppedwhenacquire_lockfails.
bugs. Eachtestisexecutedrepeatedlyinadebuggingenvi-
ronment to confirm the fix, which can occasionally reveal
additionalissuessuchaskernelpanicsandhangs. Whensuch Case Study 2: RwLock. We found a livelock/starvation
by-productbugsareidentified,theyareaddressedtoenhance bugintheRwLockmodulethatcancausetemporarykernel
overallsystemrobustness. hangsunderhighcontention(Figure15). TheRwLockisa
spinninglockwithitsstaterepresentedbyanAtomicUsize,
encodingreaders,anupgradablereader,andawriter.Awriter
6 Evaluation
candowngradetoanupgradablereader,orviceversa. The
rootcausewasthatthetry_readmethodforacquiringaread
TodemonstrateCONVEROS’spracticality,weapplieditto12
lockwasnon-atomic. Thismethodusesfetch_add(line2)
concurrencymodulesinASTERINAS,evaluatingbugsdiscov-
toincreasethereadercount,andiffailedtoacquiretheread
ered,verificationeffort,anddiscrepancydetection. Wededi-
lock,itrevertswithfetch_sub(line6). Thetry_downgrade
cated4person-monthstomodelcheckingabout4,000lines
methodfailsattheintermediatestatecreatedbytry_read,as
ofASTERINAScodeandidentified20bugs. Thisincludes9
itrequiresthelockstatetomatchexactlythatofawriter.
bugsdiscoveredautomaticallythroughmodelcheckingand
11 by-product bugs discovered during diagnosis, and they 1 pub fn try_read(&self) -> Option<RwLockReadGuard<T>> {
wereallconfirmedbythedevelopers. Amongthese,8model- 2 let lock = self.lock.fetch_add(READER);
3 if lock & WRITER == 0 {
checking bugs and 6 by-product bugs were fixed, with the 4 Some(RwLockReadGuard { inner: self })
remainingunfixedduetolowpriority. Allbugsweredetected 5 } else {
6 self.lock.fetch_sub(READER);
underamodelcheckingconfigurationwith2-5processes,and 7 None
eachonewasdetectedwithin3minutesonalaptopequipped 8 }}
9 fn try_downgrade(mut self)->Result<RwLockUpReadGuard<T>,Self> {
witha16-coreCPU,32GBofRAM,and22parallelthreads. 10 let inner = self.inner.clone();
11 let res = self.inner.lock
12 .compare_exchange(WRITER, UPREADER);
6.1 CaseStudy 13 if res.is_ok() {
14 drop(self);
15 Ok(RwLockUpReadGuard { inner })

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
asmissingimplicitlogiclikedropinthespecification. We CaseStudy1: Mutex. Wefoundamutualexclusionbug
theniterativelyloginternalAPIlabels,usingmissingevents intheMutexmodulethatcausedseveredataraces,allowing
asplaceholdersforlabelsthatarenotyetfullylogged. As multiplethreadstoenterthecriticalsectionandobtainmul-
morelabelsarelogged,tracevalidationcanuncoverincreas- tiple mutable references throughunsafe. Figure 14 shows
inglysubtlediscrepancies,suchasincorrectconditionchecks, the buggy code. The root cause was an eagerly evaluated
asillustratedinFigure16anddiscussedin§6.3. MutexGuardinthethen_someargument,whichwasuninten-
Afterlogging,weaggregatetracelogstoassesseventcover- tionallydroppedwhenthelockwasnotacquired(line3). The
age. Foruncoveredlabels,weanalyzewhythecorresponding dropmethodforMutexGuardthenunlocksthemutex(line7).
codepathsarenottriggeredandaddassertionstothespecifi- Itwasintroducedfollowingacompilerlintersuggestionto
cationsothatifthosepathsarereached,TLCgeneratestraces replacethenwiththen_some.Tracevalidationusingthehigh-
thathelpdiagnoseandresolvetheissues. levelspecificationsuccessfullyfoundthisbug. Wefixedit
byrestoringthenandwrappingtheMutexGuardconstruction
usinganewmethodinsidealazilyevaluatedclosure(line4).
5.5 BugConfirmation
Aftertracevalidation,weconductmodelcheckingtodetect 1 impl<T> Mutex<T> {
2 pub fn try_lock(&self) -> Option<MutexGuard<T>> {
propertyviolations. Whenviolationsareidentified,wecreate 3 - self.acquire_lock().then_some(

</details>

---

### Figure 15 (Page 11) ![fig-15](figures/fig-15.png)

**Caption:** RwLocklivelock/starvationbug
1152 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 12 -->
ID Module Violation/Manifestation Description
FoundbyCONVEROS
#1 RangeLock[8] Deadlock-free Lostwakeupduetowaitingonanoutdatedwaitqueue
#2 Mutex[9] Mutualexclusion Incorrectguardconstructioninlockcausingunintendedunlockondrop
#3 RwLock[10] Livelock/Starvation-free Non-atomicread()operationracingwithdowngrade()
#4 RwMutex[11] Deadlock-free Wrongwakeupconditioncausingadroppedupreadertoneverwakeupawaiter
#5 Semaphore[12] Semaphorecount≥ 0 Semaphorecountdecreasesbelow0duetounhandledmulti-operationsemop()
#6 Futex[13] Deadlock-free Signalortimeoutleavingoutdatedfutexitemuncleared,causinglostwakeup
#7 Flock[14] Deadlock-free Incorrectwaitconditioncausingpermanentwait
#8 Pipe[15] Writeatomicity WritessmallerthanPIPE_BUFsizearenotguaranteedtobeatomic
#9 TTY[16] Deadlock-free CirculardependenciesfromincorrectlockingordercausingTTYhang
By-productbugs
#10 Semaphore[17] (Foundduringmodeling) Incorrectinitializationofthewaitercount,leadingtowronglookupresults
#11 Futex[18] (Foundduringmodeling) Poorhashalgorithmleadstounevenkeydistribution,overloadingafewbuckets
#12 Atomicmode[19] Kernelpanic Misuseofspinlock/mutexbreaksatomicmode
#13 IRQ[20] Stackoverflow ImproperIRQenablingduringthebottomhalfleadstonestedIRQs
#14 TLB[21] Kernelhang DeadlockcausedbyaspinlockusedinIRQwithoutdisablingIRQoutsideit
#15 Trap[22] Kernelpanicandhang Uncleareddirectionflag(rflags.DF)leadstomemorycorruptionontraps
#16 Taskswitch[23] Userprocesscrash MissingFPUstatesave/restorecausesmemorycorruptionontaskswitch
#17 Sendfilesyscall[24] Userdatatruncation Shortwritescausedatatruncationwheninputisreadbutnotfullywritten
#18 Kerneltests[25] Kerneltesthang Assertioninkerneltestthreadsleadstoinfiniteerrormessageunwraps
#19 Kernelthreads[26] Kernelpanic AnewschedulerfeaturebreaksCPUaffinitysetting
#20 Logging[27] Kernelhang Loggingallocatingmemoryduringlow-memoryrescuetriggersrecursiverescues

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
asmissingimplicitlogiclikedropinthespecification. We CaseStudy1: Mutex. Wefoundamutualexclusionbug
theniterativelyloginternalAPIlabels,usingmissingevents intheMutexmodulethatcausedseveredataraces,allowing
asplaceholdersforlabelsthatarenotyetfullylogged. As multiplethreadstoenterthecriticalsectionandobtainmul-
morelabelsarelogged,tracevalidationcanuncoverincreas- tiple mutable references throughunsafe. Figure 14 shows
inglysubtlediscrepancies,suchasincorrectconditionchecks, the buggy code. The root cause was an eagerly evaluated
asillustratedinFigure16anddiscussedin§6.3. MutexGuardinthethen_someargument,whichwasuninten-
Afterlogging,weaggregatetracelogstoassesseventcover- tionallydroppedwhenthelockwasnotacquired(line3). The
age. Foruncoveredlabels,weanalyzewhythecorresponding dropmethodforMutexGuardthenunlocksthemutex(line7).
codepathsarenottriggeredandaddassertionstothespecifi- Itwasintroducedfollowingacompilerlintersuggestionto
cationsothatifthosepathsarereached,TLCgeneratestraces replacethenwiththen_some.Tracevalidationusingthehigh-
thathelpdiagnoseandresolvetheissues. levelspecificationsuccessfullyfoundthisbug. Wefixedit
byrestoringthenandwrappingtheMutexGuardconstruction
usinganewmethodinsidealazilyevaluatedclosure(line4).
5.5 BugConfirmation
Aftertracevalidation,weconductmodelcheckingtodetect 1 impl<T> Mutex<T> {
2 pub fn try_lock(&self) -> Option<MutexGuard<T>> {
propertyviolations. Whenviolationsareidentified,wecreate 3 - self.acquire_lock().then_some(

</details>

---

### Figure 16 (Page 12) ![fig-16](figures/fig-16.png)

**Caption:** The try_upread method uses fetch_or to set
animperativestyle. Thesefactorsmakemodelingeachmod- theUPREADERbitandreturnsthepreviouslockvalue,retain-
ule cost-effective andrelatively straightforward, averaging ing only the WRITER and UPREADER bits. In our low-level
330linesofcodeand3.6person-dayspermodule. Variations specification, the lockstate was dividedinto variables like
ineffortaremainlyduetomodulecomplexityandrequired upreader_lock and writer_lock. We incorrectly modeled
domainknowledge;forexample,theSysVsemaphoremodule thereturnedlocktoretainonlythepreviousupreader_lock
took9person-daysbecauseofitsintricatesemantics. state(line4)andmistakenlycheckedthecurrentwriter_lock
Tracevalidation effortsbenefitedfrom improvementsto state(line8)todeterminethesuccesscondition.
ourvalidationframework,includingautomationandusability Tracevalidationidentifiedthisdiscrepancyinatracewhere
enhancementssuchasallowingmissingevents. Developing anotherprocessreleasedthewritelockbetweenthefetch_or
thetracevalidationframeworktook12person-days,which and check actions. In this trace, the check action reported
included 681 lines of Rust and 396 lines of Python code. unsuccessfullockacquisitionbecausetheWRITERbitwasset
Onaverage,tracevalidationtook2dayspermodule. Early inthepreviouslockvalue. However,thelastunmatchedstate
effortsrequiredmoretime(e.g.,SpinLocktook5days),aswe inthediscrepancytraceindicatedthattheupreadlockwas
debuggedandrefinedtheframework. Refiningtheapproach successfullyacquired,revealingthemodelingerror.
USENIX Association 2025 USENIX Annual Technical Conference 1153

<!-- PAGE 13 -->
Code Specification Est.Effort (e.g., stopping exploration prematurelydue to a maximum
depthconstraint). Toeasediagnosis,discrepancytracesare
Module #LOC #LOC #Var. #Act. Spec. Conf.
automaticallygenerated(§5.3). Falsenegativesmayresult
SpinLock 147 49 1 5 1.5 5
fromunmodeledcomponentsorincompleteexplorationofthe
Mutex 113 89 4 14 4 3
RwLock 404 261 5 19 5 2.5 statespace,whichareinherentlimitationsofmodelchecking.
RwMutex 202 460 9 47 3.5 2.5 Inaddition,CONVEROSmaymissbugs,astracevalidation
CondVar 238 199 6 25 3.5 1.5 doesnotproverefinementandmayaccepttracesthatdonot
Semaphore 622 490 10 37 9 2
PageCursor 468 297 10 21 5 -
conformtothespecification. CONVEROSmitigatestheseis-
Pipe 392 143 7 17 1.5 1 suesthroughmulti-layeredandmulti-grainedspecifications.
RangeLock 457 529 9 24 4 2 Writingspecificationsalsoenforcesclearthinking, precise
Flock 144 176 7 12 1.5 0.5
designs,andunambiguousdocumentation,increasingconfi-
Futex 469 201 5 21 4 1
denceincorrectness. Tofurtherreducetheriskofundetected
TTY 309 138 4 20 1 0.5
discrepancies,wecomputetraceeventcoverage(§5.4).
Total 3965 3032 77 262 43.5 21.5
Generalizability. ThedesignofCONVEROS,includingits

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
ID Module Violation/Manifestation Description
FoundbyCONVEROS
#1 RangeLock[8] Deadlock-free Lostwakeupduetowaitingonanoutdatedwaitqueue
#2 Mutex[9] Mutualexclusion Incorrectguardconstructioninlockcausingunintendedunlockondrop
#3 RwLock[10] Livelock/Starvation-free Non-atomicread()operationracingwithdowngrade()
#4 RwMutex[11] Deadlock-free Wrongwakeupconditioncausingadroppedupreadertoneverwakeupawaiter
#5 Semaphore[12] Semaphorecount≥ 0 Semaphorecountdecreasesbelow0duetounhandledmulti-operationsemop()
#6 Futex[13] Deadlock-free Signalortimeoutleavingoutdatedfutexitemuncleared,causinglostwakeup
#7 Flock[14] Deadlock-free Incorrectwaitconditioncausingpermanentwait
#8 Pipe[15] Writeatomicity WritessmallerthanPIPE_BUFsizearenotguaranteedtobeatomic
#9 TTY[16] Deadlock-free CirculardependenciesfromincorrectlockingordercausingTTYhang
By-productbugs
#10 Semaphore[17] (Foundduringmodeling) Incorrectinitializationofthewaitercount,leadingtowronglookupresults
#11 Futex[18] (Foundduringmodeling) Poorhashalgorithmleadstounevenkeydistribution,overloadingafewbuckets
#12 Atomicmode[19] Kernelpanic Misuseofspinlock/mutexbreaksatomicmode
#13 IRQ[20] Stackoverflow ImproperIRQenablingduringthebottomhalfleadstonestedIRQs
#14 TLB[21] Kernelhang DeadlockcausedbyaspinlockusedinIRQwithoutdisablingIRQoutsideit
#15 Trap[22] Kernelpanicandhang Uncleareddirectionflag(rflags.DF)leadstomemorycorruptionontraps
#16 Taskswitch[23] Userprocesscrash MissingFPUstatesave/restorecausesmemorycorrupti

</details>

---

### Figure 6 (Page 13) ![fig-06](figures/fig-06.png)

**Caption:** Corecomponentscanbereused,including
3 if lock == 0 {
4 Some(RwMutexUpReadGuard { inner: self }) themulti-layered,multi-grainedspecificationapproach,incre-
5 } mentaltracevalidationwithsupportformissingevents,and
(a)RwMutexcode automaticgenerationoftracespecificationsanddiscrepancy
1 procedure try_upread() traces. Incontrast,system-specificelementsmustbedevel-
2 variable prev_lock; { oped anew, including domain-specific specifications (e.g.,
3 fetch_or:
4 - prev_lock := upreader_lock; modelingbothintra-nodeandinter-nodeconcurrencysuch
5 + prev_lock := <<upreader_lock, writer_lock>>; as faults and messages as separate processes in PlusCal),
6 upreader_lock := TRUE;
7 check: logginginstrumentation,andtestharness.
8 - if (~prev_lock /\ ~writer_lock) {
9 + if (~prev_lock[1] /\ ~prev_lock[2]) {
10 success: 8 RelatedWork
11 role[self] := UPREADER;
12 return; CONVEROSmodel-checksASTERINAS’sconcurrencymod-
13 }
ulesusingmulti-layered,multi-grainedspecifications,build-
(b)DiscrepancyandfixintheRwMutexspecification
ing on recent advances in specification development [63]

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
Code Specification Est.Effort (e.g., stopping exploration prematurelydue to a maximum
depthconstraint). Toeasediagnosis,discrepancytracesare
Module #LOC #LOC #Var. #Act. Spec. Conf.
automaticallygenerated(§5.3). Falsenegativesmayresult
SpinLock 147 49 1 5 1.5 5
fromunmodeledcomponentsorincompleteexplorationofthe
Mutex 113 89 4 14 4 3
RwLock 404 261 5 19 5 2.5 statespace,whichareinherentlimitationsofmodelchecking.
RwMutex 202 460 9 47 3.5 2.5 Inaddition,CONVEROSmaymissbugs,astracevalidation
CondVar 238 199 6 25 3.5 1.5 doesnotproverefinementandmayaccepttracesthatdonot
Semaphore 622 490 10 37 9 2
PageCursor 468 297 10 21 5 -
conformtothespecification. CONVEROSmitigatestheseis-
Pipe 392 143 7 17 1.5 1 suesthroughmulti-layeredandmulti-grainedspecifications.
RangeLock 457 529 9 24 4 2 Writingspecificationsalsoenforcesclearthinking, precise
Flock 144 176 7 12 1.5 0.5
designs,andunambiguousdocumentation,increasingconfi-
Futex 469 201 5 21 4 1
denceincorrectness. Tofurtherreducetheriskofundetected
TTY 309 138 4 20 1 0.5
discrepancies,wecomputetraceeventcoverage(§5.4).
Total 3965 3032 77 262 43.5 21.5
Generalizability. ThedesignofCONVEROS,includingits
Table 2: Verification effort. “#Var.” and “#Act.” denote
formalspecificationapproachandtracevalidationtechniques,
the number of variables and actions respectively. “Spec.”
isgenericandcanbeextendedbeyondOSconcurrencymod-
and“Conf.”representspecificationandconformanceefforts
ules. Itissuitableforverifyingsystemswithclearc

</details>

---

### Table 1 (Page 11)

**Caption:** summarizesthebugswefound. Weexaminetwocase 16 } else {
studiestodemonstratehowweapplyCONVEROStoidentify 17 Err(self)
18 }}
andfixthesebugs. Analysesoftheotherbugsareprovided
inAppendixA. Figure15: RwLocklivelock/starvationbug
1152 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 12 -->
ID Module Violation/Manifestation Description
FoundbyCONVEROS
#1 RangeLock[8] Deadlock-free Lostwakeupduetowaitingonanoutdatedwaitqueue
#2 Mutex[9] Mutualexclusion Incorrectguardconstructioninlockcausingunintendedunlockondrop
#3 RwLock[10] Livelock/Starvation-free Non-atomicread()operationracingwithdowngrade()
#4 RwMutex[11] Deadlock-free Wrongwakeupconditioncausingadroppedupreadertoneverwakeupawaiter
#5 Semaphore[12] Semaphorecount≥ 0 Semaphorecountdecreasesbelow0duetounhandledmulti-operationsemop()
#6 Futex[13] Deadlock-free Signalortimeoutleavingoutdatedfutexitemuncleared,causinglostwakeup
#7 Flock[14] Deadlock-free Incorrectwaitconditioncausingpermanentwait
#8 Pipe[15] Writeatomicity WritessmallerthanPIPE_BUFsizearenotguaranteedtobeatomic
#9 TTY[16] Deadlock-free CirculardependenciesfromincorrectlockingordercausingTTYhang
By-productbugs
#10 Semaphore[17] (Foundduringmodeling) Incorrectinitializationofthewaitercount,leadingtowronglookupresults
#11 Futex[18] (Foundduringmodeling) Poorhashalgorithmleadstounevenkeydistribution,overloadingafewbuckets
#12 Atomicmode[19] Kernelpanic Misuseofspinlock/mutexbreaksatomicmode
#13 IRQ[20] Stackoverflow ImproperIRQenablingduringthebottomhalfleadstonestedIRQs
#14 TLB[21] Kernelhang DeadlockcausedbyaspinlockusedinIRQwithoutdisablingIRQoutsideit
#15 Trap[22] Kernelpanicandhang Uncleareddirectionflag(rflags.DF)leadstomemorycorruptionontraps
#16 Taskswitch[23] Userprocesscrash MissingFPUstatesave/restorecausesmemorycorruptionontaskswitch
#17 Sendfilesyscall[24] Userdatatruncation Shortwritescausedatatruncationwheninputisreadbutnotfullywritten
#18 Kerneltests[25] Kerneltesthang Assertioninkerneltestthreadsleadstoinfiniteerrormessageunwraps
#19 Kernelthreads[26] Kernelpanic AnewschedulerfeaturebreaksCPUaffinitysetting
#20 Logging[27] Kernelhang Loggingallocatingmemoryduringlow-memoryrescuetriggersrecursiverescues

---

### Table 1 (Page 12)

**Caption:** Bugsfound.“Violation”indicatesviolatedproperties,while“Manifestation”indicatesby-productbugmanifestations.
Bothtry_readandtry_downgradearerepeatedlyinvoked intomanageablestepssignificantlyspeduplatervalidations.
in surrounding loops, resulting in a livelock where neither Writingtestcasesforconfirmingandfixingbugstypically
operationsucceeds. Underhighcontention,theprobability tooklessthanaday. Overall,onedeveloperwithTLA+ ex-
ofencounteringthisissuerisessharply. Inourtestcase,the pertisecontributedfourfull-timeperson-monthstowriting
downgrademethodtook26secondstocompletewith30read- specifications,developingthetracevalidationframework,per-
ers. Thistypeoflivenessbugischallengingtodetectthrough formingtracevalidationandmodelchecking,anddebugging,
testingbutcanbeeffectivelyidentifiedbyCONVEROS. demonstratingCONVEROS’scost-effectiveness.
6.2 VerificationEffort
6.3 Discrepancies

---

### Table 2 (Page 12)

**Caption:** summarizes key verification effort metrics for the
modeledconcurrencymodules,includinglinesofcode,spec- Weidentifiedaround15modelingerrorsthatcauseddiscrep-
ificationsize,numberofvariablesandactions,andtheesti- anciesthroughouttheworkflow,especiallyduringtracevali-
matedeffortinperson-daysbasedonGithistory. dation. Tracevalidationprovedeffectiveinuncoveringsubtle
Ourmulti-grainedspecificationapproachallowscoarsen- issuesthatdidnottriggerobviouspropertyviolations. Other
ingofverifiedcomponents,andnon-essentialcodesuchas discrepancieswereeasiertodetect,astheycausedviolations
loggingisexcludedaswell,resultinginalowspecification-to- duringearlymodelcheckinginspecificationdevelopment.
coderatiorangingfrom0.3to2.3across12modules. Mean- Forexample,adiscrepancyinRwMutexisillustratedin
while,PlusCaleffectivelysupportsfine-grainedmodelingin Figure 16. The try_upread method uses fetch_or to set
animperativestyle. Thesefactorsmakemodelingeachmod- theUPREADERbitandreturnsthepreviouslockvalue,retain-
ule cost-effective andrelatively straightforward, averaging ing only the WRITER and UPREADER bits. In our low-level
330linesofcodeand3.6person-dayspermodule. Variations specification, the lockstate was dividedinto variables like
ineffortaremainlyduetomodulecomplexityandrequired upreader_lock and writer_lock. We incorrectly modeled
domainknowledge;forexample,theSysVsemaphoremodule thereturnedlocktoretainonlythepreviousupreader_lock
took9person-daysbecauseofitsintricatesemantics. state(line4)andmistakenlycheckedthecurrentwriter_lock
Tracevalidation effortsbenefitedfrom improvementsto state(line8)todeterminethesuccesscondition.
ourvalidationframework,includingautomationandusability Tracevalidationidentifiedthisdiscrepancyinatracewhere
enhancementssuchasallowingmissingevents. Developing anotherprocessreleasedthewritelockbetweenthefetch_or
thetracevalidationframeworktook12person-days,which and check actions. In this trace, the check action reported
included 681 lines of Rust and 396 lines of Python code. unsuccessfullockacquisitionbecausetheWRITERbitwasset
Onaverage,tracevalidationtook2dayspermodule. Early inthepreviouslockvalue. However,thelastunmatchedstate
effortsrequiredmoretime(e.g.,SpinLocktook5days),aswe inthediscrepancytraceindicatedthattheupreadlockwas
debuggedandrefinedtheframework. Refiningtheapproach successfullyacquired,revealingthemodelingerror.
USENIX Association 2025 USENIX Annual Technical Conference 1153

<!-- PAGE 13 -->
Code Specification Est.Effort (e.g., stopping exploration prematurelydue to a maximum
depthconstraint). Toeasediagnosis,discrepancytracesare
Module #LOC #LOC #Var. #Act. Spec. Conf.
automaticallygenerated(§5.3). Falsenegativesmayresult
SpinLock 147 49 1 5 1.5 5
fromunmodeledcomponentsorincompleteexplorationofthe
Mutex 113 89 4 14 4 3
RwLock 404 261 5 19 5 2.5 statespace,whichareinherentlimitationsofmodelchecking.
RwMutex 202 460 9 47 3.5 2.5 Inaddition,CONVEROSmaymissbugs,astracevalidation
CondVar 238 199 6 25 3.5 1.5 doesnotproverefinementandmayaccepttracesthatdonot
Semaphore 622 490 10 37 9 2
PageCursor 468 297 10 21 5 -
conformtothespecification. CONVEROSmitigatestheseis-
Pipe 392 143 7 17 1.5 1 suesthroughmulti-layeredandmulti-grainedspecifications.
RangeLock 457 529 9 24 4 2 Writingspecificationsalsoenforcesclearthinking, precise
Flock 144 176 7 12 1.5 0.5
designs,andunambiguousdocumentation,increasingconfi-
Futex 469 201 5 21 4 1
denceincorrectness. Tofurtherreducetheriskofundetected
TTY 309 138 4 20 1 0.5
discrepancies,wecomputetraceeventcoverage(§5.4).
Total 3965 3032 77 262 43.5 21.5
Generalizability. ThedesignofCONVEROS,includingits

---

### Table 2 (Page 13)

**Caption:** Verification effort. “#Var.” and “#Act.” denote
formalspecificationapproachandtracevalidationtechniques,
the number of variables and actions respectively. “Spec.”
isgenericandcanbeextendedbeyondOSconcurrencymod-
and“Conf.”representspecificationandconformanceefforts
ules. Itissuitableforverifyingsystemswithclearcorrect-
(in person-days). Conformance checking was skipped for
nessproperties,suchascrashsafetyinfilesystemsorfault
PageCursorasthemoduleisundergoingrefactoring.
toleranceindistributedsystems. Forexample,applyingCON-
1 pub fn try_upread(&self) -> Option<RwMutexUpReadGuard<T>> { VEROStoadistributedsystemfollowsasimilarworkflowas
2 let lock = self.lock.fetch_or(UPREADER) & (WRITER | UPREADER); showninFigure6.Corecomponentscanbereused,including
3 if lock == 0 {
4 Some(RwMutexUpReadGuard { inner: self }) themulti-layered,multi-grainedspecificationapproach,incre-
5 } mentaltracevalidationwithsupportformissingevents,and
(a)RwMutexcode automaticgenerationoftracespecificationsanddiscrepancy
1 procedure try_upread() traces. Incontrast,system-specificelementsmustbedevel-
2 variable prev_lock; { oped anew, including domain-specific specifications (e.g.,
3 fetch_or:
4 - prev_lock := upreader_lock; modelingbothintra-nodeandinter-nodeconcurrencysuch
5 + prev_lock := <<upreader_lock, writer_lock>>; as faults and messages as separate processes in PlusCal),
6 upreader_lock := TRUE;
7 check: logginginstrumentation,andtestharness.
8 - if (~prev_lock /\ ~writer_lock) {
9 + if (~prev_lock[1] /\ ~prev_lock[2]) {
10 success: 8 RelatedWork
11 role[self] := UPREADER;
12 return; CONVEROSmodel-checksASTERINAS’sconcurrencymod-
13 }
ulesusingmulti-layered,multi-grainedspecifications,build-
(b)DiscrepancyandfixintheRwMutexspecification
ing on recent advances in specification development [63]

---

