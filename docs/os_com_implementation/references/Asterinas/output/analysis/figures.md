# Figures & Tables

### Figure 1 (Page 3) ![fig-01](figures/fig-01.png)

**Caption:** Aframekernelcombinesthespeedofamonolithic
aminimalandsoundTCBforaRust-basedOS.Intheframek- kernelandthesecurityofamicrokernel.Thememory-safety
ernelarchitecture,theentireOSresidesinasingleaddress TCBofaframekernelisreducedtotheprivilegedOSframe-
space(asinamonolithickernel)andisimplementedinRust. work (akin to a microkernel) without any communication
Thekernelislogicallydividedintotwoparts:theprivileged overheadsduetoextrahardware-basedisolation(similartoa
OSframework(akintoamicrokernel)andthede-privileged monolithickernel).WedepicttheTCBportionofaframeker-
OS services. Only the privileged framework is allowed to nelasa“frame”tohighlightthefactalllow-levelinteractions
useunsafe,whilethede-privilegedservicesmustbewritten ofnon-TCBwiththehardware(beneaththe“frame”)andthe
insafeRustcompletely.AstheTCB,theprivilegedframe- userspace(abovethe“frame”)ismediatedbytheTCB.
workencapsulatesalllow-level,hardware-orientedunsafe
operationsbehindsafeAPIs.UsingthesesafeAPIs,thede-
privilegedOSservicescanimplementallkindsofOSfunc- subsetofLinuxfunctionality:itsupportsover210Linuxsys-
tionalities,includingdevicedrivers.Aframekernelminimizes temcalls,multiplefilesystemsandsockettypes,andavariety
theTCBsizewithoutincurringextraoverheadsduetohard- ofperipherals(e.g.,disksandNICs).Allthesefeaturesare
wareisolation.Thus,weclaimthataframekernelcombines writteninsafeRust,leveragingOSTD’sAPIs. ASTERINAS
the benefits ofbotha monolithic kernelanda microkernel hasbeenunderdevelopmentforthreeyears.Therepository
(seeFigure1). of ASTERINAS and OSTD isopensource[1,2],containing
Weenforcethislanguage-based,intra-kernelprivilegesep- over100KlinesofRustcodecontributedbymorethan 50
arationbysystematicallyidentifyingsensitiveOSresources, individuals.
namely those that can be mis-programmed or misused to Weconductathoroughevaluation(§6)ofASTERINASand
compromisememorysafety–evenwithsafeRust.Thus,the OSTDacrossthreedimensions:performance,TCBsize,and
designprincipleofaframekernelistokeepsensitiveOSre- soundness. ASTERINAS delivers performance on par with
sourceswithintheprivilegedframeworkforsoundness,while Linux: on LMbench, a syscall-intensive microbenchmark,
delegatinginsensitiveOSresourcestothede-privilegedOS ASTERINASachievesameannormalizedperformancescore
servicesforminimality. of 1.08 (relative to Linux, higher is better); for three I/O-
To realize the vision of framekernels, we develop intensiveapplications,Nginx,Redis,andSQLite,itdeliversa
OSTD (§4), the privileged OS framework required by a normalizedperformanceof1.17,1.31,and0.85,respectively.
framekernel. OSTD provides a small yet expressive set of TheframekerneldesignalsoyieldsaleanTCB:ASTERINAS’s
safeOSdevelopmentabstractions,coveringsafeuser-kernel TCBaccountsforjust14.0%ofitscodebase,versus43.8%
interactions,safekernellogic,andsafekernel-peripheralinter- inTock,62.4%inTheseus,and66.1%inRedLeaf.Finally,
actions.Ofparticularnoteistheuntypedmemoryabstraction, to strengthen our confidence in OSTD’s soundness,we de-
whichaddressesthechallengeofsafelyhandlingexternally- velopKERNMIRI,aretrofittedversionofMiri[48]forRust
modifiablememory(e.g.,MMIOorDMA-capablememory) OSes,whichisusedtodetectpotentialsafetyissuesinOSTD
–alongstandingobstacleinsafedriverdevelopment.Inad- systematically.
dition,we introduce safe policy injection,a technique that
Contributions.Insummary,thispapermakesthefollowing
separatespotentiallycomplex"policy"components(e.g.,task
contributions:
schedulers, page allocators, and slab allocators) from the
• Weproposeframekernel,anovelOSarchitecturethatcom-
core"mechanisms"ofOSTD,thuscontainingthegrowthof
binesthebenefitsofbothmonolithicandmicrokernelsby
OSTD’scomplexityovertime.Furthermore,wedefineaset
enforcingRust-basedintra-kernelprivilegeseparation.
ofkeysafetyinvariantsthatcollectivelyensurethesoundness
ofOSTD’sprivilegeseparation. • We develop OSTD,a small and sound OS framework to
Todemonstratethepracticalityandbenefitsofframeker- facilitateOSdevelopmentinsafeRust.
nels,wedevelopASTERINAS(§5),aLinuxABI–compatible • WedevelopASTERINAS,ahighly-optimized,LinuxABI-
framekernelbuiltonOSTD.ASTERINASimplementsarich compatibleOSbasedonOSTD.
308 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 4 -->
• Weconductextensiveevaluationstoshowtheperformance, RFLaimsatestablishingRustasthesecondofficiallan-
TCBsize,andsafetyofbothASTERINASandOSTD. guageoftheLinuxkernel,allowingdeveloperstowrite“leaf”
kernelmodulesinsafeRust.OfficiallymergedintoLinuxin
2022,RFLhaslaidthegroundworkforRustintegrationby
2 BackgroundandMotivation
2024[40].Notably,threeRust-writtendevicedrivers,albeit
basic,havealreadybeenaddedtothekerneltree[39].
2.1 TheRustyWaytoSafety Despitethisprogress,theunsafenatureofLinuxremains.
By design, RFL has to offer safe Rust abstractions over
Rustisanefficientsystemprogramminglanguagethatoffers
Linux’sextensivelegacyCAPIs,resultinginsubstantialuse
strongguaranteesformemory,type,andthreadsafetywithout
ofunsafeRust.Arecentstudy[39]notesthatRFLalready
compromisingruntimeperformance,thankstoitsstrongtype
has19KlinesofRustcodeupstream,withanadditional112K
systemanduniqueownershipmodel.
linesstagedforupstreaminclusion.AgreatportionofRFLis
Ownership,borrowing,andlifetime.InRust’sownership devotedtounsafeRustcodethatinteractswiththelegacyC
model, each value has a single owning variable, and the APIs.AsRFLexpandstocovermoresubsystemsandtheir
value’slifetimeistiedtotheowner’sscope[10].Whenthe CAPIs,weexpectitscodebasetogrowtohundredsofthou-
ownergoes out of scope,the value is dropped. Ownership sandsoflines.Therefore,theTCBsizeofRFLissubstantial,
canbeborrowedthroughreferences,subjecttolifetimecon- evennotconsideringLinux’shugeCcoreandthecountless
straintsenforcedbythecompile-timeborrowchecker. Ckernelmodulesaroundit.
Typesystem.TheRustcompilerimplementsatailoredtype LessonLearned:ConstructingsafeRustabstractionson
systemcoupledwithcomprehensivecompile-timechecks[7, alegacymonolithickernelinevitablyrequiresasubstantial
9].Utilizingtypeinformation,thecompilerensuresthatallac- useofunsafeRust.
cessesoccurwithinvalidlifetimes,generatescorrectmemory
InadditiontotheinflatedTCBsize,theburdenofahuge
offsets,andperformsboundschecking,therebyguaranteeing
legacycodebase-itsstatusquoandestablishedphilosophy-
bothtemporalandspatialmemorysafety.
constrainstheeffectivenessofRustandthesoundnessofRFL.
UnsafeRust.Toofferadditionalexpressivepower,Rustpro- Thisconstraintleavesknownsoundnessvulnerabilitiesunre-
videstheunsafekeyword,enablingprogrammerstobypass solvedinRFL.Forexample,Rustexplicitlyexcludesmemory
compile-timechecksandthusshiftingtheresponsibilityfor leaksfromitsmemorysafetyguarantees,permittingobjectsto
ensuringsafetytothoseusingunsafecodeblocks[8]. beforgotten.However,itwasdiscoveredthatforgettingRFL’s
mutexguardscantriggeruse-after-freevulnerabilities[55].
Undefinedbehaviors. Undefinedbehaviors (UBs) in Rust
ThisvulnerabilityarisesfromconflictingAPIcontractsbe-
referstooperationsthatcompromisethelanguage’scorrect-
tweenCandRustregardingmutexunlockingobligations,so
nessandsafetyguarantees,includingmemorysafety,thread
neithersideiswillingorcapabletofixit.Anotherexample
safety, and type safety. The Rust Reference book enumer-
ofasoundnessissuestemsfromLinux’s(andbyextension
atescommonUBs[6],e.g.,dataraces,memoryaccessbased
RFL’s)toleranceforsleepinginatomiccontextssuchasspin-
on dangling or misaligned pointers,out-of-bound memory
lockorRCU-lockheldregions.Sleep-in-atomic-contextbugs
access,breakingthepointeraliasingrules,andmutatingim-
maycausedataracesinRCU-protectedmemoryaccesses,un-
mutablebytes.However,thislistisneithercomprehensivenor
derminingRustAPIsafetyguarantees[31].Theseunresolved
preciseduetoRust’slackofaformalizedspecification.The
soundnessissuesreflecttheLinuxcommunity’straditional
RustlanguageteammaintainsanofficialUBdetectiontool
valueof"pragmatismoversafety"[31],creatingfundamental
calledMiri[48],which,aspartoftheRusttoolchain,serves
tensionswithRust’ssecurity-firstparadigm.
as a de-facto executable standard for UBs. Although Miri
caneffectivelydetectUBsinstandardRustapplications,Miri Lesson Learned: Achieving sound memory safety re-
isnotapplicabletoRust-basedOSesasitsdesigndoesnot quiresaclean-slateOSthatprioritizessafetyaboveallelse.
takeintoaccounttheneedsoflow-levelsystemprogramming,
particularlyinareasofmemorymanagementandhardware
2.3 Clean-SlateRustOSes
interaction.Thisworkaimsatsystematicidentificationand
preventionofUBsinthecontextofRustOSes.
Clean-slateRustOSeslikeTock[38],RedLeaf[49],and
Theseus [16] strive to fully leverage Rust’s features to im-
2.2 RustificationofMainstreamOSes proveOSsafetyandreliability.However,theyfaceanotable
limitation: inadequate supportforsafe driverdevelopment.
TheefficiencyandsafetyofRustmakeitanattractivechoice As shown in Table 2, device drivers in these systems fre-
fordevelopingOSes,leadingtoseveralmainstreamOSes[29, quentlyrelyonunsafecodetomanagelow-levelresources,
41,54] integrating Rust into their codebases. The Rust for suchasrawdatabuffers,MMIO,I/Oports,andDMAregions.
Linux(RFL)project[41]standsoutasaprominentexample. Giventhatdriverstypicallyconstitutethelargestportionof
USENIX Association 2025 USENIX Annual Technical Conference 309

<!-- PAGE 5 -->
theprivilegedOSframework(similartoamicrokernel)and

<details>
<summary>Surrounding context</summary>

<!-- PAGE 3 -->
kernel developers generally view unsafe as a “necessary
App App App
evil”,wequestionwhethersuchwidespreaduseofunsafeis
trulynecessary.Inparticular,wechallengethenecessityof
unsafeindevicedrivers(asseeninallexistingRust-based
OSes),whichaccountforthemajorityofthecodebaseofa
matureOS(70%inLinux[17]).Detailsaboutthepitfallsof
unsafehandlinginexistingRustOSeswillbepresentin§2.
Monolithic kernel Microkernel Framekernel
Giventhelimitationsofpriorwork,weposethequestion:
isitpossibletobuildafeature-rich,general-purpose,Rust-
TCB Non-TCB Slow path (e.g., syscall) Fast path (e.g., func call)
basedOSkernelalmostentirelyinsafeRust?Weintroduce
framekernel(§3),anovelOSarchitecturedesignedtoachieve Figure1:Aframekernelcombinesthespeedofamonolithic
aminimalandsoundTCBforaRust-basedOS.Intheframek- kernelandthesecurityofamicrokernel.Thememory-safety
ernelarchitecture,theentireOSresidesinasingleaddress TCBofaframekernelisreducedtotheprivilegedOSframe-
space(asinamonolithickernel)andisimplementedinRust. work (akin to a microkernel) without any communication
Thekernelislogicallydividedintotwoparts:theprivileged overheadsduetoextrahardware-basedisolation(similartoa
OSframework(akintoamicrokernel)andthede-privileged monolithickernel).WedepicttheTCBportionofaframeker-
OS services. Only the privileged framework is allowed to nelasa“frame”tohighlightthefactalllow-levelinteractions
useunsafe,whilethede-privilegedservicesmustbewritten ofnon-TCBwiththehardware(beneaththe“frame”)andthe
ins

</details>

---

### Figure 3 (Page 6) ![fig-03](figures/fig-03.png)

**Caption:** AnexampleofOSTDAPIs:systemcallhandling
Peripheral MMIO Peripheral Drivers
Peripheral Devices Peripheral PIO
Devices Peripheral Interrupts workorencapsulatedintohigh-level,insensitiveones.The
Interrupt Controller
Core Devices netresultisthattheprivilegedOSframeworkonlyexposes
IOMMU DMA Mappings
to the de-privileged OS services a small set of insensitive
Low-level, sensitive OS resources High-level, insensitive OS resources resourcesthatissufficienttosupportthethreeprimaryneeds

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
The OS framework The OS Services OSTD (TCB) OSTD client (Non-TCB)
Manages
User-Mode Registers the context Task Context
Registers Task
Kernel-Mode Registers Handle system calls
User-Mode Traps Uses
CPU Traps Kernel-Mode Traps User Space UserMode Execute in the user space until a trap
User Mappings Uses
MMU UserContext Parse system call arguments
Kernel Mappings
Tasks
Kernel Stack VmSpace Uses Copy user data from the user space
Sensitive Memory Heap Objects
Kernel Heap Kernel Logic Uses
And more APIs … Handle the system call
Memory
Untyped Memory
Insensitive Memory
Figure3:AnexampleofOSTDAPIs:systemcallhandling
Peripheral MMIO Peripheral Drivers
Peripheral Devices Peripheral PIO
Devices Peripheral Interrupts workorencapsulatedintohigh-level,insensitiveones.The
Interrupt Controller
Core Devices netresultisthattheprivilegedOSframeworkonlyexposes
IOMMU DMA Mappings
to the de-privileged OS services a small set of insensitive
Low-level, sensitive OS resources High-level, insensitive OS resources resourcesthatissufficienttosupportthethreeprimaryneeds
Figure 2: A blueprint forframekernel construction in a re- ofsafeOSdevelopment:(1)safeuser-kernelinteractions,(2)
source-centricview.ThenodesrepresentOSresources,while safekernellogic,and(3)safekernel-peripheralinteractions.
theedgesdepictclassificationandencapsulation.Theconcept ThisblueprintguidesthedesignofOSTD.
ofuntypedmemorywillbeintroducedin§4.2.
4 OSTD
Toanswerthis,weviewframekernelconstructionfroma
resource-centr

</details>

---

### Figure 2 (Page 6) ![fig-02](figures/fig-02.png)

**Caption:** A blueprint forframekernel construction in a re- ofsafeOSdevelopment:(1)safeuser-kernelinteractions,(2)
source-centricview.ThenodesrepresentOSresources,while safekernellogic,and(3)safekernel-peripheralinteractions.
theedgesdepictclassificationandencapsulation.Theconcept ThisblueprintguidesthedesignofOSTD.
ofuntypedmemorywillbeintroducedin§4.2.
4 OSTD
Toanswerthis,weviewframekernelconstructionfroma
resource-centric perspective,as shown in Figure 2. Funda- Inthissection,wepresentOSTD,whichisourimplementation
mentally,an OS manages three classes of resources: CPU, oftheframeworkrequiredbyaframekernel.First,weprovide
memory,anddevices.Atfirstglance,theseresourcesareall anoverviewofOSTD’sAPIs.Then,wedescribehowOSTD
sensitivebecausethekernelcodecouldmisusethem(evenin managesphysicalmemorypages(frames),akeyfoundation
safeRust)andbreakmemorysafety.However,deeperinspec- ofOSTD’ssoundness.Next,wedefinethekeysafetyinvari-
tionshowsthatsomesubsetsoftheseresourcesareactually ants for OSTD to achieve the language-based,intra-kernel
insensitive.Thus,wemustkeepsensitiveresourcesinsidethe privilege separation. Lastly,we introduce the technique of
framework(forsoundness)andshouldmoveinsensitiveones safepolicyinjection,whichconfinesthecomplexitygrowth
outside(forminimality). ofOSTDasitevolves.
All three classes of fundamental resources can be split
intosensitiveandinsensitivesubsets.CPUresourcesinvolve 4.1 ExpressiveAPIs
kernel-modeanduser-modecontrol;theformerisconsidered
sensitive,whilethelatter(e.g.,user-moderegisters,user-mode OSTDprovidesasmallsetofexpressiveabstractionstomeet
traps)isinsensitivebecauseitcannotdirectlyundermineker- theneedsofsafeOSdevelopment.Theseabstractionsareim-
nel state. Furthermore,the uservirtual address space is in- plementedasOSTDAPIs,whichareutilizedbyOSTDclients
sensitiveasmanipulatingtheuservirtualmemorydoesnot –safekernelcodethatinteractswiththeOSTD.Forsafeuser-
affectkernelmemorysafety.Memoryresourcesincludesen- kernelinteractions,itallowsan OSTD clienttojumpinto
sitive memory used for the kernel’s code,stack,heap,and the user space and execute until a trap occurs (UserMode),
pagetables,whereasmemorydedicatedtountrusteduserpro- manipulate user-mode CPU registers (UserContext), and
cesses or devices is insensitive because kernel safety does manageuseraddressspaces(VmSpace).Forsafekernellogic,
notdependonitsintegrity.Devicespresentasimilardivision, itincludessynchronizationprimitives(e.g.,SpinLock,Rcu,
as core devices (e.g.,APIC,IOMMU) are sensitive due to Mutex,WaitQueue,andCpuLocal)andefficientdatacollec-
theirmachine-widecontrol,butperipheraldevices(e.g.,NICs, tiontypes(e.g.,LinkedListandRbTree).Forsafekernel-
GPUs)aregenerallyinsensitive;amisconfiguredcoredevice peripheralinteractions,itoffersmechanismstoregisterin-
cancompromisetheentirekernel,butfailuresinaperipheral terrupthandlers(IrqLine),performMMIOandPIO(IoMem
devicearetypicallyconfinedtothatdeviceitself. andIoPort),andcreate coherentorstreaming DMA map-
Theseobservationsinformablueprintforframekernelcon- pings(DmaCoherentandDmaStream).AllthreeoftheseOS
struction(Figure2).TheblueprintclassifiesOSresourcesinto developmentaspectsmayallocateandaccessphysicalpages,
sensitiveandinsensitiveonesatafinegranularity,withlow- referred to as frames, via Frame (one frame) or Segment
level,sensitiveoneshiddeninsidetheprivilegedOSframe- (multiplecontiguousframes).
USENIX Association 2025 USENIX Annual Technical Conference 311

<!-- PAGE 7 -->
We illustrate a simplified workflow of how system calls twohandletrapsandregistersatuserprivilegelevel,while
maybehandledsafelywithOSTDinFigure3.Anotherexam- thethirdmanagesuser-modevirtualmemory.Kernel-mode
pleonhowdevicedataisrequestedwithOSTDisshownin registersarehidden,andonlysafeportionofuser-modeCPU

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
The OS framework The OS Services OSTD (TCB) OSTD client (Non-TCB)
Manages
User-Mode Registers the context Task Context
Registers Task
Kernel-Mode Registers Handle system calls
User-Mode Traps Uses
CPU Traps Kernel-Mode Traps User Space UserMode Execute in the user space until a trap
User Mappings Uses
MMU UserContext Parse system call arguments
Kernel Mappings
Tasks
Kernel Stack VmSpace Uses Copy user data from the user space
Sensitive Memory Heap Objects
Kernel Heap Kernel Logic Uses
And more APIs … Handle the system call
Memory
Untyped Memory
Insensitive Memory
Figure3:AnexampleofOSTDAPIs:systemcallhandling
Peripheral MMIO Peripheral Drivers
Peripheral Devices Peripheral PIO
Devices Peripheral Interrupts workorencapsulatedintohigh-level,insensitiveones.The
Interrupt Controller
Core Devices netresultisthattheprivilegedOSframeworkonlyexposes
IOMMU DMA Mappings
to the de-privileged OS services a small set of insensitive
Low-level, sensitive OS resources High-level, insensitive OS resources resourcesthatissufficienttosupportthethreeprimaryneeds
Figure 2: A blueprint forframekernel construction in a re- ofsafeOSdevelopment:(1)safeuser-kernelinteractions,(2)
source-centricview.ThenodesrepresentOSresources,while safekernellogic,and(3)safekernel-peripheralinteractions.
theedgesdepictclassificationandencapsulation.Theconcept ThisblueprintguidesthedesignofOSTD.
ofuntypedmemorywillbeintroducedin§4.2.
4 OSTD
Toanswerthis,weviewframekernelconstructionfroma
resource-centr

</details>

---

### Figure 10 (Page 7) ![fig-10](figures/fig-10.png)

**Caption:** inAppendixA.Foramoreconcreteexample,see registersareaccessible.Forinstance,onx86,UserContext
oursampleproject“WriteaHelloWorldOSKernelin∼100 exposesonlythenon-sensitivesubsetofRFLAGS,excluding
LinesofSafeRustwithOSTD”[23]. bitslikeIForIOPLthatcontrolinterruptsorI/Oprivilege.
Inv.3: Kernel-modeCPUstatescannotbetamperedwithby
4.2 FrameManagement peripheraldevices.
OSTDemploysaframemetadatasystemtotrackthestate Onx86hardware,devicescanspoofexceptions,traps,or
ofeachpage frame,including a reference countanda cus- inter-processorinterrupts[63].Toprotectagainstsuchattacks,
tomizablemetadatafield.Allper-framemetadataarestored OSTDconfigurestheIOMMUtoenableinterruptremapping,
inalargestaticarray,whichisallocatedandinitializedinan preventingroguedevicesfrominfluencingkernelcontrolflow.
earlybootstrapphase. Thereferencecountequalsthetotal
Inv.4: SensitivememorycannotbetamperedwithbyOSTD
number of Frame and Segment instances that refer to that
clients.
frame,enablingOSTDtomanageframelifetimescorrectly.
Inv.1: Anynewly-allocatedFrameorSegmentoriginates
AllFramesorSegmentsallocatedbyOSTDclientsorigi-
natefrominsensitivephysicalmemory.Sensitivepages,such
fromcurrentlyunusedmemory.
asthoseusedforkernelcode,stacks,orpagetables,remain
OSTDfurthersupportscustomper-framemetadatabytak-
fullywithinOSTD’scontrol.
ingatypeparameterMinFrame<M>(orSegment<M>). The
Each Task’s stack includes a guard page to detect stack
clientcanattachametadataobjectofMtoaFrame<M>object,
overflows.Ifthestackpointertouchestheguardpage,apage
enabling features like a page cache to efficiently maintain
faultistriggered,preventingfurtherexecutionandthwarting
someextraper-framestates(e.g.,thestatusofdatasynchro-
nizationbetweenmemoryanddisk).Thismechanismisalso
potentialmaliciousbehavior.Additionally,theOSTD-based
OSenforcesacompile-timestackusageanalysis,ensuring
usedinpageallocatorsandslaballocators(see§4.4).
eachfunction’sstackframeremainssmallerthantheguard
Both Frame and Segment can represent either sensitive
page.Thispreventsmaliciousattemptstobypasstheguard
or insensitive memory. Internally, OSTD uses them to al-
pageandexploitstackoverflows.
locate sensitive memory forkernel resources such as page

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
We illustrate a simplified workflow of how system calls twohandletrapsandregistersatuserprivilegelevel,while
maybehandledsafelywithOSTDinFigure3.Anotherexam- thethirdmanagesuser-modevirtualmemory.Kernel-mode
pleonhowdevicedataisrequestedwithOSTDisshownin registersarehidden,andonlysafeportionofuser-modeCPU
Figure10inAppendixA.Foramoreconcreteexample,see registersareaccessible.Forinstance,onx86,UserContext
oursampleproject“WriteaHelloWorldOSKernelin∼100 exposesonlythenon-sensitivesubsetofRFLAGS,excluding
LinesofSafeRustwithOSTD”[23]. bitslikeIForIOPLthatcontrolinterruptsorI/Oprivilege.
Inv.3: Kernel-modeCPUstatescannotbetamperedwithby
4.2 FrameManagement peripheraldevices.
OSTDemploysaframemetadatasystemtotrackthestate Onx86hardware,devicescanspoofexceptions,traps,or
ofeachpage frame,including a reference countanda cus- inter-processorinterrupts[63].Toprotectagainstsuchattacks,
tomizablemetadatafield.Allper-framemetadataarestored OSTDconfigurestheIOMMUtoenableinterruptremapping,
inalargestaticarray,whichisallocatedandinitializedinan preventingroguedevicesfrominfluencingkernelcontrolflow.
earlybootstrapphase. Thereferencecountequalsthetotal
Inv.4: SensitivememorycannotbetamperedwithbyOSTD
number of Frame and Segment instances that refer to that
clients.
frame,enablingOSTDtomanageframelifetimescorrectly.
Inv.1: Anynewly-allocatedFrameorSegmentoriginates
AllFramesorSegmentsallocatedbyOSTDclientsorigi-
natefrominsensitivephysicalmemory.Sensitivepages,such
fromcurren

</details>

---

### Figure 4 (Page 9) ![fig-04](figures/fig-04.png)

**Caption:** AnoverviewofAsterinas.
(FrameAlloc::alloc),whichreturnstheaddressoftheal-
located memory. Conversely, when a Frame (or Segment)
is dropped and its reference count is reduced to zero, the Inv.9: AHeapSlotoranyobjectderivedfromitmustnot
underlyingframeswillbereturnedtotheinjectedallocator outliveitsparentSlab.
(FrameAlloc::dealloc).
Additionally, when HeapSlot::into_box is called, the
A Frame (or Segment) must be created out of a valid
methodcheckscheaplywhethertheslot’saddressandsize
andunused range ofphysicalmemory. Butthis safety pre-
canfitarequestedobjectoftypeT:
condition may be violated by an injected frame allocator
Inv.10: AnobjectiscreatedfromaHeapSlotonlyifthe
due to potential logical bugs. To guard against such bugs,
slotmeetstheobject’ssizeandalignmentrequirements.
OSTDonlyturnsmemoryrangesobtainedfromtheinjected
allocator into Frames through a safe constructor method, Inpractice,manykernelcomponentsrelyonaglobalheap
Frame::from_unused(addr, size),whichenforcesInv.1 ratherthancreatingtheirownslabcaches.OSTDallowsin-
byleveragingtheframemetadatasystem(§4.2). jectingaslab-based,globalheapallocator,whichcandispatch
eachheapallocationtotheappropriateslabcache.
4.4.3 SlabAllocator
Overall,thesafepolicyinjectiontechniqueallowsOSTD
toenjoytheperformanceadvantageofadvancedimplementa-
WenowdescribehowOSTDsupportsacustomslaballoca- tionswithoutbloatingitsTCBsize.
tor[14,15]anditsinjectionastheheapallocator.Aslabis
one or more contiguous pages partitioned into an array of
fixed-sizeslots[14].Eachslotcanholdasingleobjectofa
5 ASTERINAS
particulartypeorsize.Aslabcachepoolstheseslotsforrapid
allocationandrelease.Typically,aper-CPUfreelisttracks WedevelopASTERINAS(seeFigure4),aframekernel-based
emptyslots,refilledfromaglobalpoolofslabswhenneeded. OS built on top of OSTD. ASTERINAS implements a sub-
Ifallslabsarefull,newslabsareallocatedfromfreepages. stantialsubsetofLinuxfeatures,includingvirtualmemory,
Conversely, the allocator can free unused slabs to reclaim userprocesses,preemptivescheduling,IPC,apagecache,a
memory.AnOStypicallymanagesmultipleslabcachesfor virtualfilesystem,andsockets,providingover210system
differentslotsizes,allgovernedbyaslaballocator. calls. Itsupportsvariousfilesystems(e.g.,Ext2,exFAT32,
We introduce two new abstractions in OSTD: Slab and OverlayFS,RamFS,ProcFS,andSysFS),sockettypes(e.g.,
HeapSlot,whose APIs are summarized in Table 6. These TCP,UDP,Unix,andNetlink),anddevices(e.g.,VirtioBlock,
VirtioNetwork,VirtioVsock,USBcontroller,andUSBHID).
APIs perform type conversions critical to memory safety:
fromanunusedmemorypagetoaslab(Slab::new),thento Two CPU architectures are supported: x86-64 (tier-1) and
a free slot (Slab::alloc),and ultimately to a heap object RISC-V(tier-2).AllthefunctionalityiswritteninsafeRust
(HeapSlot::into_box).Withtheseabstractions,developers byleveragingOSTD’sAPIs.ASTERINAShasbeenunderde-
velopmentforthreeyears(seeFigure7).Therepositoryof
canimplementslabcachesandtheslaballocatorinASTERI-
NASusingonlysafeRust.
ASTERINASandOSTDisopen-sourced[1,2],containsover
100KlinesofRustcontributedbyover50individuals.
Theseabstractionsmaintainsomekeyinvariants.Forex-
ample,a Slab owns its underlying pages,so dropping the TowardssmallerTCB.InpursuitofasmallerTCB,ASTER-
Slab should free those pages – unless some slots are still INAS(ratherthanOSTD)implementsmuchoftheOSinfras-
occupiedbyactiveobjects.Toavoiduse-after-free,eachSlab tructure that Linux considers part of its core. Forinstance,
tracksthenumberofactiveHeapSlotsitspawned.Apanicis ASTERINAS manages all interrupt bottom halves, such as
triggeredifaSlabisdroppedwhileanyslotremainsactive: softirq,tasklets,andworkqueues,byusinganinterrupthan-
314 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 10 -->
dlinghookprovidedbyOSTD.OSTDenforces“atomicmode” BoththeLinuxandASTERINASkernelsaretestedwithin
topreventclient-providedcallbacksfromsleepingininterrupt QEMUvirtualmachines(VMs)configuredasfollows:SMP
context.ASTERINASalsomaintainssystemtime,monotonic setto 1,machine type setto q35 withthe kernelIRQ chip
time,andwallclocksbyregisteringtimerinterruptsandread- in split mode, CPU specified as Icelake-Server, PCID dis-
ingthetimestampcounter(TSC)throughOSTD. abled,andx2APICandKVMenabled.EachVMisattached
ASTERINAStakesadvantageofOSTD’ssafepolicyinjec- withavirtio-blkdevice(havingasinglequeuewithalength
tionfeature.ItincorporatesaLinux-styletaskschedulerwith of64)andavirtio-netdevice(atapdevicewithvhostsup-
multipleschedulingclasses—includingareal-timescheduler portenabled),whichwillbeusedforblockandnetworkI/O
andarudimentaryCFS[5].ASTERINASprovidesanefficient benchmarks,respectively.
and scalable buddy system frame allocator, with per-CPU
caching.ASTERINASalsofeaturesaslaballocatorfollowing
6.1.1 Micro-benchmarks
theoriginaldesign[14].Ourprimaryfocushasbeenestablish-
ingtheinjectionmechanismratherthanextensivelyrefining We run LMbench [46], a series of system call-intensive
each scheduling or allocation policy; we plan to continue microbenchmarks. Specifically,the benchmarks are classi-
improvingthesecomponentsforgreatermaturity. fied into five categories: process-related (Proc), memory-
Performanceoptimization.Manyperformancebottlenecks related(Mem),Inter-processcommunication-related(IPC),
inASTERINASandOSTDhavebeenidentifiedandaddressed. filesystem-related (FS), and network-related benchmarks
Due to space constraints,we cannot cover every optimiza- (Net). The last column (Norm) of Table 7 shows the nor-
tionindetail.Inmanyinstances,wehaveadaptedstrategies malizedperformance—forthroughputitshowsresultsofAs-
fromLinux’soptimizedCimplementationstoalignwiththe terinas/Linux;forlatencyitshowsresultsofLinux/Asterinas—
framekernelphilosophyandtheconstraintsofsafeRust. andhencehigherresultssuggestbetterperformanceofAS-
One optimization in ASTERINAS is a pooling mecha- TERINAS. ASTERINAS is evaluated with IOMMU enabled
nismforDMA-ablememoryregions(akintopersistentmap- and all reported results are averaged over ten runs of the
ping [61]), which may be requested frequently by device benchmarks.
drivers.ThisapproachminimizestheneedforDMAmapping AsshowninTable7,thegeometricmeanofthenormalized
setup,requiringitonlyduringinitialization,therebypreserv- performanceis1.08,whichmeansASTERINASslightlyout-
ingIOTLBentriesandenhancingthehitratesforIOMMU. performsLinuxinmorebenchmarks.Thisresultsuggeststhat
Incontrast,adynamicmechanismwouldnecessitatefrequent ASTERINASiscomparabletoLinuxinperformance,butdoes
unmaps,leadingtoIOTLBinvalidationandasubsequentper- notnecessarilymeanASTERINASisbetteroptimized.Asa
formancedecline. newlydevelopedRustkernel,ASTERINASmissessomeofthe
Thusfar,ouroptimizationeffortshavebeenconcentrated advancedfeaturesandconfigurationsinLinux.Forexample,
onsingle-coresystems.Ongoingworkisfocusedonimprov- inthenetworkTCPtests,ASTERINASusesthesmoltcp[22]
ingSMPscalabilitythroughtheuseofSMP-friendlylocks library,whichlackscongestioncontrol,enablingTCPtooper-
(e.g.,RCU[45],MCSlocks[35])andtheapplicationofmore ateatfullspeedandresultinginfasterperformancecompared
fine-grainedlockingmechanisms.Inthispaper,ourevaluation toLinux.IntheFS-relatedopenandstattests,Linuxemploys
comparesASTERINASdirectlywithLinuxinasingle-coreen- RCU-walktoachievefasterfilenamelookup,anoptimization
vironment,withacomprehensivemulti-coreanalysisplanned notimplementedinASTERINAS.
forfuturework.
6.1.2 Macro-benchmarks
6 Evaluation
We evaluate ASTERINAS’s performance with popular I/O-
intensive applications, including Nginx (1.26.2), Redis
6.1 PerformanceEvaluation
(7.0.15),andSQLite(3.46.1).TheresultsinFigure5report
We evaluate the performance of ASTERINAS. The experi-
ASTERINAS’sperformancewithIOMMUenabled(default)
anddisabled(forcomparison).
mentsareperformedonamachinewithanInteli7-10700pro-
cessor,32GBofmemory,andanIntelSSDPEKNW512GB • Nginx. We evaluate the throughput of Nginx using
solidstatedrive.Thesystemsoftwareonthemachineincludes ApacheBench[26]withaconcurrencylevelof32andatotal
Ubuntu22.04(Linuxversion6.8.0)andQEMU9.1.0. of200,000requests.TheresultsshowninFigure5(a)indi-
For comparison with ASTERINAS,we use Linux kernel catethatthethroughputofNginxishigheronASTERINAS
version 5.15 as the baseline. Some Linux features that (22,912rps)thanLinux(19,227rps)whentherequestedfile
are missing in ASTERINAS, including CPU mitigations size is 4096 bytes (19% higher). When the file size is 64
(mitigations=off)andhugepages(hugepages=0),aredis- KiB,ASTERINAS’sthroughputdropsto9,234RPS,whichis
abledtoensurefairness.WithoutdisablingCPUmitigations, closetoLinux’sresult.ThisdropmayhappenbecauseAS-
Linux’sperformancewouldbeaffectedconsiderably. TERINAS’ssendfileimplementationislessoptimized—it
USENIX Association 2025 USENIX Annual Technical Conference 315

<!-- PAGE 11 -->
·104 ·105
Linux Asterinas Asterinas-no-IOMMU Linux Asterinas Asterinas-no-IOMMU 4 Linux Asterinas Asterinas-no-IOMMU
3
2 3
2
2
1
1 1
0 0 0
4KB 8KB 16KB 32KB 64KB SET GET LPUSH LPOP LRANGE600 120 200 230 400 410
Filesize Operation TestNumber
(a) Nginx (b) Redis (c) SQLite

<details>
<summary>Surrounding context</summary>

<!-- PAGE 9 -->
Table6:SelectAPIsforslaballocatorinjection.ASlabrep- UUssUeesrr e PrP rProorcocceeessssss
resentsoneormorememorypagesarrangedintofixed-size
slots,withfreeslotsrepresentedbyHeapSlot. OSTD (unsafe Rust allowed)
APIs Descriptions ASTERINAS (unsafe Rust forbidden)
Slab::new() Createanewslab Syscall & Process IPC Virtual Memory File Sockets Peripheral
Slab::alloc(&self) AllocateanewHeapSlot haf na du ll et rs Scheduling Page Cache Systems TCP UDP DD re iv vi ec re s
Slab::dealloc(&self, slot) RecycleaHeapSlot
HeapSlot::into_box(self, val) Convertintoaheapobject
User-Mode CPU Tasks Heap Untyped Peripherals’ Peripheral DMA
Registers/Traps/Mappings Memory I/O Ports & Mem Interrupts
tor(FrameAlloc::add_free_memory).Subsequently,when-
ever an OSTD client requests a new Frame (or Segment), CPU, Memory, and Core Devices Peripheral Devices
OSTD redirects the request to the injected allocator
Figure4:AnoverviewofAsterinas.
(FrameAlloc::alloc),whichreturnstheaddressoftheal-
located memory. Conversely, when a Frame (or Segment)
is dropped and its reference count is reduced to zero, the Inv.9: AHeapSlotoranyobjectderivedfromitmustnot
underlyingframeswillbereturnedtotheinjectedallocator outliveitsparentSlab.
(FrameAlloc::dealloc).
Additionally, when HeapSlot::into_box is called, the
A Frame (or Segment) must be created out of a valid
methodcheckscheaplywhethertheslot’saddressandsize
andunused range ofphysicalmemory. Butthis safety pre-
canfitarequestedobjectoftypeT:
condition m

</details>

---

### Figure 5 (Page 11) ![fig-05](figures/fig-05.png)

**Caption:** I/O-intensiveapplicationbenchmarkswithNgnix,Redis,andSQLite.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
·104 ·105
Linux Asterinas Asterinas-no-IOMMU Linux Asterinas Asterinas-no-IOMMU 4 Linux Asterinas Asterinas-no-IOMMU
3
2 3
2
2
1
1 1
0 0 0
4KB 8KB 16KB 32KB 64KB SET GET LPUSH LPOP LRANGE600 120 200 230 400 410
Filesize Operation TestNumber
(a) Nginx (b) Redis (c) SQLite
Figure5:I/O-intensiveapplicationbenchmarkswithNgnix,Redis,andSQLite.
Table7:Systemcall-intensiveLMbenchmicrobenchmarks. Table8:OverheadduetoOSTD’ssafetymechanism.
Command Unit Linux Asterinas Norm.1 CPUCycles
Sourcesof
lat_syscall null µs 0.050 0.066±0.001 0.76 Operations
lat_ctx 18 µs 0.826 0.829±0.019 1.00 SafetyOverheads Overhead/Total
Proc lat_proc fork µs 59.20 57.46±0.721 1.03
Segment::read_bytes(4KB) Boundarycheck 3/125(2.4%)
lat_proc exec µs 204.8 174.4±2.156 1.17
lat_proc shell µs 319.3 294.3±1.915 1.08 Segment::write_bytes(4KB) Boundarycheck 2/239(0.8%)
lat_pagefault µs 0.109 0.100±0.002 1.09 IoMem::read_once(4bytes) Boundarycheck 170/10988(1.5%)
Mem lat_mmap 4m µs 19.4 16.80±0.422 1.15 IoMem::write_once(4bytes) Boundarycheck 166/10666(1.6%)
bw_mmap2256m MB/s 15405 13197±186.7 0.86 KernelStack::new Guardpagecreation 25/2950(0.8%)
lat_pipe µs 1.826 1.881±0.009 0.97 Task::yield_now Runningflagcheck 1/167(0.6%)
bw_pipe MB/s 11133 14664±1073 1.32
FrameAlloc::alloc(1frame) Ownershipcheck 12/180(6.7%)
IPC lat_fifo µs 1.825 1.938±0.008 0.94
lat_unix µs 2.677 2.493±0.023 1.07 Box::new(48bytes) Ownershipcheck 1/148(0.7%)
bw_unix MB/s 7875 14183±598.2 1.80
lat_syscall open µs 0.611 0.740±0.02

</details>

---

### Figure 5 (Page 11) ![fig-05](figures/fig-05.png)

**Caption:** (b)shows increases to 80% and 83% of Linux’s performance with
asubsetofrepresentativecommands,andthecompletere- IOMMUenabledanddisabled,respectively.Thisanalysis
sultscanbefoundinAppendixB.Theresultsindicatethat shows that ASTERINAS could benefit from optimization
ASTERINASoutperformsLinux.Forinstance,thethrough- for both pwrite64 operations with small data writes and
putforGEToperationonASTERINASis218,670rps,40.2% IOMMU.
highercomparedto155,994rpsonLinux.Thisresultaligns
316 2025 USENIX Annual Technical Conference USENIX Association
)spr(tuphguorhT )spr(tuphguorhT
)s(ycnetaL

<!-- PAGE 12 -->
Dynamicmapping Pooling-staticmapping Rust,cratesserveastheprimaryunitsfororganizinganddis-
tributingcode,withnoadditionalisolationmechanismswithin
4,000 1,000
a crate. Consequently,a crate’s interface naturally forms a
2,000 500 trustboundary.Soweconsideracrateeitherbelongstothe
TCB,implyingitmustbetrustedforsecurity,orisexcluded
0 0
fromtheTCB,indicatingitissecuredbytheRustcompiler.
SeqRead SeqWrite 128 65536
Weadheretothefollowingrulestodeterminewhetheracrate
Operation MessageSize
iswithintherun-timeTCBornot:
(a) Blockdevicebandwidth (b) Networkdevicebandwidth
• Rule1:TheRusttoolchainistrusted.Consequently,crates

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
·104 ·105
Linux Asterinas Asterinas-no-IOMMU Linux Asterinas Asterinas-no-IOMMU 4 Linux Asterinas Asterinas-no-IOMMU
3
2 3
2
2
1
1 1
0 0 0
4KB 8KB 16KB 32KB 64KB SET GET LPUSH LPOP LRANGE600 120 200 230 400 410
Filesize Operation TestNumber
(a) Nginx (b) Redis (c) SQLite
Figure5:I/O-intensiveapplicationbenchmarkswithNgnix,Redis,andSQLite.
Table7:Systemcall-intensiveLMbenchmicrobenchmarks. Table8:OverheadduetoOSTD’ssafetymechanism.
Command Unit Linux Asterinas Norm.1 CPUCycles
Sourcesof
lat_syscall null µs 0.050 0.066±0.001 0.76 Operations
lat_ctx 18 µs 0.826 0.829±0.019 1.00 SafetyOverheads Overhead/Total
Proc lat_proc fork µs 59.20 57.46±0.721 1.03
Segment::read_bytes(4KB) Boundarycheck 3/125(2.4%)
lat_proc exec µs 204.8 174.4±2.156 1.17
lat_proc shell µs 319.3 294.3±1.915 1.08 Segment::write_bytes(4KB) Boundarycheck 2/239(0.8%)
lat_pagefault µs 0.109 0.100±0.002 1.09 IoMem::read_once(4bytes) Boundarycheck 170/10988(1.5%)
Mem lat_mmap 4m µs 19.4 16.80±0.422 1.15 IoMem::write_once(4bytes) Boundarycheck 166/10666(1.6%)
bw_mmap2256m MB/s 15405 13197±186.7 0.86 KernelStack::new Guardpagecreation 25/2950(0.8%)
lat_pipe µs 1.826 1.881±0.009 0.97 Task::yield_now Runningflagcheck 1/167(0.6%)
bw_pipe MB/s 11133 14664±1073 1.32
FrameAlloc::alloc(1frame) Ownershipcheck 12/180(6.7%)
IPC lat_fifo µs 1.825 1.938±0.008 0.94
lat_unix µs 2.677 2.493±0.023 1.07 Box::new(48bytes) Ownershipcheck 1/148(0.7%)
bw_unix MB/s 7875 14183±598.2 1.80
lat_syscall open µs 0.611 0.740±0.02

</details>

---

### Figure 6 (Page 12) ![fig-06](figures/fig-06.png)

**Caption:** IOMMUoverheadwithdifferentmechanism
providedbytheRusttoolchainitself,likeallocandcore,
arenotconsideredpartoftherun-timeTCB.
6.1.3 OverheadduetoSafetyChecks
• Rule2:Cratescontainingunsafecodemaypotentiallyin-
troducesoundnessbugs,andasaresult,theyareconsidered
TheoverheadintroducedbytheOSTD’ssafetymechanisms
partoftheTCB.
doesnotpreventASTERINAS’sperformancefrombeingcom-
parable to a monolithickernel. ASTERINAS has integrated • Rule3:CratesthataredependenciesofTCBcratesshould
severalsafety mechanisms into its OSTD to ensure system also be part of the TCB. This is because even if a crate
safety.Toevaluatethecostofsafetymechanisms,wedirectly doesn’tuseunsafeatallandthusdoesn’tintroducesound-
invoke the interfaces corresponding to these safety mecha- nessissuesonitsown,thecorrectnessofitsAPIscanstill
nismsattheAPIlevel,measuringtheCPUcyclesrequired impactthesoundnessoftheTCBcratethatreliesonit.
withandwithoutthesafetychecks.Theresultsarepresented Sincecratesvaryinsize,evaluatingtheTCBsizebycount-
inTable8.The"Allocateframe"test,whichisrelatedtothe ingthenumberofcrateswouldbetoosimplisticandinaccu-
Frame allocator injection,exhibits the highest overhead at rate. Therefore,a more refinedmetric is needed. However,
6.7%,whiletheoverheadofallothertestsremainsbelow3%. directly comparing lines of code across crates is not ideal,
as notallcode within a crate is necessarilyutilizedduring
6.1.4 IOMMUOptimization runtime.Thisisespeciallytrueforthird-partydependencies,
whereoftenonlyasmallfractionofthecodeisactuallyused
OneoptimizationofIOMMUusingthepoolingmechanism atruntime.
leadstoasignificantperformancegain.AsshowninFigure5, Toaddressthis,weintroduceametriccalledLinkedCode
theresultsindicatethatASTERINASdoesnotintroducesignif- Size(LCS),whichmeasuresthenumberoflinesofcodethat
icantoverheadforNginx,Redis,andSQLite(inmostcases). areultimatelycompiledandlinkedduringtheOSbuild.
Both Nginx and Redis show almost no overhead,with the WeleveragetheLLVMtoolchain[42]toestimatetheLCS
largestoverheadobservedintheSPOPtestofRedisat2.3%. foreachOS.Specifically,wemeasurethenumberofsource
However,SQLiteexhibitshigheroverheadinsomecases codelinesthathavecorrespondingstatementsinthegenerated
(8.3%),primarilyduetotheincompletepoolingmechanismin LLVMIRsafterlink-timeoptimization.Thecontentofthe
theblockdevicedrivercomparedtothenetworkdevicedriver. LLVMIRisclosertothatofabinaryfile,primarilyretaining

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Dynamicmapping Pooling-staticmapping Rust,cratesserveastheprimaryunitsfororganizinganddis-
tributingcode,withnoadditionalisolationmechanismswithin
4,000 1,000
a crate. Consequently,a crate’s interface naturally forms a
2,000 500 trustboundary.Soweconsideracrateeitherbelongstothe
TCB,implyingitmustbetrustedforsecurity,orisexcluded
0 0
fromtheTCB,indicatingitissecuredbytheRustcompiler.
SeqRead SeqWrite 128 65536
Weadheretothefollowingrulestodeterminewhetheracrate
Operation MessageSize
iswithintherun-timeTCBornot:
(a) Blockdevicebandwidth (b) Networkdevicebandwidth
• Rule1:TheRusttoolchainistrusted.Consequently,crates
Figure6:IOMMUoverheadwithdifferentmechanism
providedbytheRusttoolchainitself,likeallocandcore,
arenotconsideredpartoftherun-timeTCB.
6.1.3 OverheadduetoSafetyChecks
• Rule2:Cratescontainingunsafecodemaypotentiallyin-
troducesoundnessbugs,andasaresult,theyareconsidered
TheoverheadintroducedbytheOSTD’ssafetymechanisms
partoftheTCB.
doesnotpreventASTERINAS’sperformancefrombeingcom-
parable to a monolithickernel. ASTERINAS has integrated • Rule3:CratesthataredependenciesofTCBcratesshould
severalsafety mechanisms into its OSTD to ensure system also be part of the TCB. This is because even if a crate
safety.Toevaluatethecostofsafetymechanisms,wedirectly doesn’tuseunsafeatallandthusdoesn’tintroducesound-
invoke the interfaces corresponding to these safety mecha- nessissuesonitsown,thecorrectnessofitsAPIscanstill
nismsattheAPIlevel,measuringtheCPUcyclesreq

</details>

---

### Figure 6 (Page 12) ![fig-06](figures/fig-06.png)

**Caption:** furtherhighlightsthesignificanceofpooling. We theIRcorrespondingtoexecutablestatementswithinfunc-
evaluatethebandwidthofblockdevicesusingFIO[13]and tions. Itdoesnottracebacktostatementsusedforimports
networkdevicesusingbw_tcp.Uponswitchingfrompolling orstructdefinitions,whicharenotdirectlyexecutableduring
to a dynamic mechanism,both network and block devices runtime.ThisfocusonexecutableIRprovidesamoreaccu-
experiencedconsiderableperformancedegradation. ratemeasureofthecodethatisrelevanttotheTCBduring
runtimeoperations.
6.2 TCBEvaluation Results.Asillustratedin Table9,therelativeTCBsizeof
ASTERINAS is a mere 14.0%,whichis notably lowerthan
Inthissection,weevaluatethecurrentTCBsizeofASTERI-
that of other Rust-based OSes. While some OSes,such as
NASandestimateitsgrowthasthecodebaseevolves.
RedLeaf,enforce restrictions thatpermitonly safe Rustin
specificcrates,theystilldependonnumerousself-maintained
6.2.1 TCBComparison cratesthatutilizeunsafe,leadingtoasubstantialportionof
theircodebeingpartoftheTCB(i.e.,66.1%).
ToassesstheefficacyofASTERINAS’simplementationofthe
TockOS,beinganembeddedOS,isrelativelylightweight,
minimalityprinciple,wecomparetheTCBsizeofASTERI-
and thus its TCB size is slightly better than the other two.
NASwithRedLeaf[49],Theseus[16],andTock[38].
However,itsTCBsize(i.e.,43.8%)isstillmorethandouble
Methodology. We employ a crate-level classification ap- ofASTERINAS.Theseresultsclearlyunderscoretheeffective-
proachtoevaluatetherun-timeTCBsofRust-basedOSes.In nessoftheminimalityprinciplethatweadhereto.
USENIX Association 2025 USENIX Annual Technical Conference 317
s/BM s/BM

<!-- PAGE 13 -->
Miri KernMiri

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
Dynamicmapping Pooling-staticmapping Rust,cratesserveastheprimaryunitsfororganizinganddis-
tributingcode,withnoadditionalisolationmechanismswithin
4,000 1,000
a crate. Consequently,a crate’s interface naturally forms a
2,000 500 trustboundary.Soweconsideracrateeitherbelongstothe
TCB,implyingitmustbetrustedforsecurity,orisexcluded
0 0
fromtheTCB,indicatingitissecuredbytheRustcompiler.
SeqRead SeqWrite 128 65536
Weadheretothefollowingrulestodeterminewhetheracrate
Operation MessageSize
iswithintherun-timeTCBornot:
(a) Blockdevicebandwidth (b) Networkdevicebandwidth
• Rule1:TheRusttoolchainistrusted.Consequently,crates
Figure6:IOMMUoverheadwithdifferentmechanism
providedbytheRusttoolchainitself,likeallocandcore,
arenotconsideredpartoftherun-timeTCB.
6.1.3 OverheadduetoSafetyChecks
• Rule2:Cratescontainingunsafecodemaypotentiallyin-
troducesoundnessbugs,andasaresult,theyareconsidered
TheoverheadintroducedbytheOSTD’ssafetymechanisms
partoftheTCB.
doesnotpreventASTERINAS’sperformancefrombeingcom-
parable to a monolithickernel. ASTERINAS has integrated • Rule3:CratesthataredependenciesofTCBcratesshould
severalsafety mechanisms into its OSTD to ensure system also be part of the TCB. This is because even if a crate
safety.Toevaluatethecostofsafetymechanisms,wedirectly doesn’tuseunsafeatallandthusdoesn’tintroducesound-
invoke the interfaces corresponding to these safety mecha- nessissuesonitsown,thecorrectnessofitsAPIscanstill
nismsattheAPIlevel,measuringtheCPUcyclesreq

</details>

---

### Figure 8 (Page 13) ![fig-08](figures/fig-08.png)

**Caption:** KERNMIRI,aUBdetectiontoolforRustOSes

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
Miri KernMiri
Table9:ComparisonofTCBsize
RustMIR
RedLeaf Theseus Tock1 Asterinas
Total(LoC) 25992 70468 6628 75285 Interpreter Core Shims KernMiriShims
TCB(LoC) 17182 43978 2903 10571
RelativeTCB 66.1% 62.4% 43.8% 14.0%
PhysicalMemory Simulation
1Tockimplementationofboardnrf52840dk. NativeAddressManagement
Paging System
300
OSTD (TCB)
Asterinas (non-TCB) Internal MemoryOperations UBCheckers
200
Figure8: KERNMIRI,aUBdetectiontoolforRustOSes
100
Table10:CoverageandefficiencyofKERNMIRIonOSTD.
0
2022-07 2023-01 2023-07 2024-01 2024-07 2025-01 2025-07 2026-01 2026-07 2027-01
Date Lines Unsafe Execution
Modules #Tests
Figure7: ThecodebaseofASTERINAS(non-TCB)hasgrown Covered/Total Covered/Total Native KernMiri
fasterthanOSTD(TCB)andisexpectedtoremainso. dma 12 385/443 (87%) 8/8 (100%) 0.25s 1.22s
frame 28 634/649 (98%) 41/41 (100%) 0.21s 3.14s
heap 6 278/319 (87%) 6/6 (100%) 0.01s 0.31s
6.2.2 TCBEvolution kspace 8 287/323 (89%) 9/9 (100%) 0.04s 0.93s
page_table 34 931/1032 (90%) 46/46 (100%) 1.23s 34.83s
io 29 358/371 (97%) 23/23 (100%) 0.16s 3.12s
ASTERINAShasbeenunderdevelopmentforthreeyears.We
vm_space 17 662/672 (99%) 10/10 (100%) 0.28s 6.95s
analyzeandvisualizethegrowthofitscodebase(inKLoC). All 134 3535/3809(93%) 145/145(100%) 2.18s 50.50s
As shown in Figure 7, ASTERINAS (non-TCB) has experi-
encedsignificantgrowth,whileOSTD(TCB)hasmaintained executeseachunittestofOSTDviainterpretation.Assuch,
aslower,steadierexpansion.Curvefittingindicatesthatthe the coverage

</details>

---

### Figure 7 (Page 13) ![fig-07](figures/fig-07.png)

**Caption:** ThecodebaseofASTERINAS(non-TCB)hasgrown Covered/Total Covered/Total Native KernMiri
fasterthanOSTD(TCB)andisexpectedtoremainso. dma 12 385/443 (87%) 8/8 (100%) 0.25s 1.22s
frame 28 634/649 (98%) 41/41 (100%) 0.21s 3.14s
heap 6 278/319 (87%) 6/6 (100%) 0.01s 0.31s
6.2.2 TCBEvolution kspace 8 287/323 (89%) 9/9 (100%) 0.04s 0.93s
page_table 34 931/1032 (90%) 46/46 (100%) 1.23s 34.83s
io 29 358/371 (97%) 23/23 (100%) 0.16s 3.12s
ASTERINAShasbeenunderdevelopmentforthreeyears.We
vm_space 17 662/672 (99%) 10/10 (100%) 0.28s 6.95s
analyzeandvisualizethegrowthofitscodebase(inKLoC). All 134 3535/3809(93%) 145/145(100%) 2.18s 50.50s
As shown in Figure 7, ASTERINAS (non-TCB) has experi-
encedsignificantgrowth,whileOSTD(TCB)hasmaintained executeseachunittestofOSTDviainterpretation.Assuch,
aslower,steadierexpansion.Curvefittingindicatesthatthe the coverage of KERNMIRI depends on the unit test cases
TCB portion of the kernel will continue to grow in a con- thathavebeendevelopedforOSTD.
trolled manner. This aligns with prior research on Linux
codebase development [27,57],which suggests that while
6.3.1 CoverageofKERNMIRI
overallcodebasesgrowsuper-linearlywithincreasingcom-
plexity,corekernelfunctionality—excludingdrivers—grows WeprimarilyuseKERNMIRItotestandvalidatethemmmod-
sub-linearly[34]. uleofOSTD,whichiscloselyrelatedtomemorysafety.This
modulealsocontainsthemajorityofunsafecodeinOSTD.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
Miri KernMiri
Table9:ComparisonofTCBsize
RustMIR
RedLeaf Theseus Tock1 Asterinas
Total(LoC) 25992 70468 6628 75285 Interpreter Core Shims KernMiriShims
TCB(LoC) 17182 43978 2903 10571
RelativeTCB 66.1% 62.4% 43.8% 14.0%
PhysicalMemory Simulation
1Tockimplementationofboardnrf52840dk. NativeAddressManagement
Paging System
300
OSTD (TCB)
Asterinas (non-TCB) Internal MemoryOperations UBCheckers
200
Figure8: KERNMIRI,aUBdetectiontoolforRustOSes
100
Table10:CoverageandefficiencyofKERNMIRIonOSTD.
0
2022-07 2023-01 2023-07 2024-01 2024-07 2025-01 2025-07 2026-01 2026-07 2027-01
Date Lines Unsafe Execution
Modules #Tests
Figure7: ThecodebaseofASTERINAS(non-TCB)hasgrown Covered/Total Covered/Total Native KernMiri
fasterthanOSTD(TCB)andisexpectedtoremainso. dma 12 385/443 (87%) 8/8 (100%) 0.25s 1.22s
frame 28 634/649 (98%) 41/41 (100%) 0.21s 3.14s
heap 6 278/319 (87%) 6/6 (100%) 0.01s 0.31s
6.2.2 TCBEvolution kspace 8 287/323 (89%) 9/9 (100%) 0.04s 0.93s
page_table 34 931/1032 (90%) 46/46 (100%) 1.23s 34.83s
io 29 358/371 (97%) 23/23 (100%) 0.16s 3.12s
ASTERINAShasbeenunderdevelopmentforthreeyears.We
vm_space 17 662/672 (99%) 10/10 (100%) 0.28s 6.95s
analyzeandvisualizethegrowthofitscodebase(inKLoC). All 134 3535/3809(93%) 145/145(100%) 2.18s 50.50s
As shown in Figure 7, ASTERINAS (non-TCB) has experi-
encedsignificantgrowth,whileOSTD(TCB)hasmaintained executeseachunittestofOSTDviainterpretation.Assuch,
aslower,steadierexpansion.Curvefittingindicatesthatthe the coverage

</details>

---

### Figure 8 (Page 13) ![fig-08](figures/fig-08.png)

**Caption:** ItretainsMiri’soriginal MIRIcoversallinstancesofunsafecodeandover90%on
UB detection logic (represented by grey boxes and lines) average of lines in all submodules. This confirms that the
whileintroducinganadditional1,200LoCtoimplementnew majority ofthe OSTD’s memory operations is free ofUBs.
components(indicatedbygreenboxesandlines). Furthermore,thefewdetectedinstancesofUBhavebeenad-
AsillustratedinFigure8,KERNMIRI enhancesMiri by dressed,withadetaileddiscussionprovidedinSection6.3.2.
simulatingphysicalmemoryandimplementingabasicpaging Inaddition,asshowninthelastcolumnofTable10,KERN-
system.TheseimprovementsenableKERNMIRItoaccurately MIRI’sinterpretedexecutiontakesapproximately25times
interpret OS operations that demand fine-grained memory longerthannormalexecution.Whilesignificantlyhigher,this
management. Moreover, KERNMIRI introduces additional overheadisreasonableasaone-timecostforsoundnesseval-
shimstosynchronizetheOSstate,whichcanbeleveragedto uation.Thus,weconcludethatKERNMIRIisapracticaland
directKERNMIRItoactivateapagetableataspecificaddress effectivetoolforvalidatingthesoundnessofRust-basedop-
ortoinformKERNMIRIofchangesinthestateofaphysical eratingsystems.
page,suchastransitionsbetweentypedanduntypedstates.
KERNMIRI interprets the execution of OSTD and all its
6.3.2 CaseStudies
test cases. Following the workflow of OSTD’s unit testing,
KERNMIRIfirstinterpretstheinitializationphaseofOSTD KERNMIRIhashelpedusdetectseveralUBsthatwewould
to synchronize the system’s initial memory state,and then not be able to catch using other methods,significantly im-
318 2025 USENIX Annual Technical Conference USENIX Association
CoLK

<!-- PAGE 14 -->
/// Overview: 1 and 2 execute concurrently with 2 executing first. This Intra-kernel privileged separation. Various mechanisms
/// allows 1 to exchange successfully, leading to a race condition in
/// subsequent metadata modifications. havebeenproposedtoachieveprivilegeseparationwithinthe
kernel.PerspicuOS[20]enforcesseparationusingpagetable
impl<M: FrameMeta> Frame<M> {
pub fn from_unused(paddr: Paddr, metadata: M) -> Self { writeprotectionandstaticanalysis.RustyHermit-MPK[59],
...
1 ref_count.compare_exchange(0, 1, Acquire, Relaxed).expect(...); CubicleOS[56],andKDPM[36]employIntelMPKforiso-
// Modify metadata.
} lation.LightweightVirtualizedDomains[50]achievesepara-
}
tionthroughEPTandVMFUNC.RedLeaf[49],Tock[38],
impl<M: FrameMeta> Drop for Frame<M> { andTheseus[16]utilizeRust’ssafetyfeaturestocreateanew
fn drop(&mut self) {
2 let last_ref_cnt = self.ref_count().fetch_sub(1, Release); privilegelevelwithinthekernel.ASTERINASachievesboth
if last_ref_cnt == 1 {// Modify metadata.}
} soundnessandminimalityofintra-kernelprivilegeseparation
}
througharedefinitionoftheessentialTCBfunctions.
(a) DataRaceUB SchedulerInjection.ghOSt[32]modifiesLinuxtodelegate
schedulingtouserspace,incurringnon-trivialoverhead,while
/// Overview: The reference to the heap arrayis converted into a const
/// pointer for its first time pointertransition, yet the heap region Enoki[47]adaptsghOSt’sarchitecturebutmovesscheduler
/// will be mutated later whichresults in mutability UB.
backtothekernel.Incontrast,ASTERINASoffers(i)asmaller
pub unsafe fninit() {
static mut HEAP_SPACE: InitHeapSpace= InitHeapSpace([0; HEAP_SIZE]); TCB—ghOStreliesonC-basedrun-queues,andEnokican’t
HEAP_ALLOCATOR.init(HEAP_SPACE.0.as_ptr(), HEAP_SIZE);
} catchallsemanticbugs—and(ii)moreflexibleAPIs,asEnoki
read-onlytransition
schedulersmustcoordinatewithLinuxtoavoidinconsisten-
(b) MutabilityUB
cieswhenmanagingrun-queues,limitingindependence.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
Miri KernMiri
Table9:ComparisonofTCBsize
RustMIR
RedLeaf Theseus Tock1 Asterinas
Total(LoC) 25992 70468 6628 75285 Interpreter Core Shims KernMiriShims
TCB(LoC) 17182 43978 2903 10571
RelativeTCB 66.1% 62.4% 43.8% 14.0%
PhysicalMemory Simulation
1Tockimplementationofboardnrf52840dk. NativeAddressManagement
Paging System
300
OSTD (TCB)
Asterinas (non-TCB) Internal MemoryOperations UBCheckers
200
Figure8: KERNMIRI,aUBdetectiontoolforRustOSes
100
Table10:CoverageandefficiencyofKERNMIRIonOSTD.
0
2022-07 2023-01 2023-07 2024-01 2024-07 2025-01 2025-07 2026-01 2026-07 2027-01
Date Lines Unsafe Execution
Modules #Tests
Figure7: ThecodebaseofASTERINAS(non-TCB)hasgrown Covered/Total Covered/Total Native KernMiri
fasterthanOSTD(TCB)andisexpectedtoremainso. dma 12 385/443 (87%) 8/8 (100%) 0.25s 1.22s
frame 28 634/649 (98%) 41/41 (100%) 0.21s 3.14s
heap 6 278/319 (87%) 6/6 (100%) 0.01s 0.31s
6.2.2 TCBEvolution kspace 8 287/323 (89%) 9/9 (100%) 0.04s 0.93s
page_table 34 931/1032 (90%) 46/46 (100%) 1.23s 34.83s
io 29 358/371 (97%) 23/23 (100%) 0.16s 3.12s
ASTERINAShasbeenunderdevelopmentforthreeyears.We
vm_space 17 662/672 (99%) 10/10 (100%) 0.28s 6.95s
analyzeandvisualizethegrowthofitscodebase(inKLoC). All 134 3535/3809(93%) 145/145(100%) 2.18s 50.50s
As shown in Figure 7, ASTERINAS (non-TCB) has experi-
encedsignificantgrowth,whileOSTD(TCB)hasmaintained executeseachunittestofOSTDviainterpretation.Assuch,
aslower,steadierexpansion.Curvefittingindicatesthatthe the coverage

</details>

---

### Figure 9 (Page 14) ![fig-09](figures/fig-09.png)

**Caption:** UBcasesdetectedbyKERNMIRI.
8 Conclusions
proves the soundness ofourimplementation of OSTD. We
This paper presents ASTERINAS,a Linux ABI-compatible
outline two representative UB cases in OSTD detected by
OSkernelbasedonournovelframekernelarchitecture.By
KERNMIRI,asillustratedinFigure9.
harnessing Rust’s ownership and type-safety guarantees,a
The first case involves a data race UB (Figure 9(a)). framekernel enforces intra-kernel privilege separation to
When creating a Frame using from_unused (see 4.4.2),if
achieve a small TCB in terms of memory safety. Using
the ref_count corresponding to the physical address has
the APIs of OSTD (TCB), ASTERINAS (non-TCB) is im-
justbeendecrementedbyadropoperationthathasnotyet
plementedentirelyinsafeRust,supportingover210Linux
completed,thesetwooperationsmayconcurrentlymodifythe
systemcalls.OurcomprehensiveevaluationshowsthatAS-
metadata,leadingtodataraceUB.
TERINAS delivers performance on par with Linux,demon-
ThesecondcasepertainstomutabilityUB(Figure9(b)), stratingthatafully-featured,general-purposeOScanbeboth
wherethecodeoverlooksRust’srulesregardingtheconver- memory-safeandhighlyefficient.
sionofreferencestopointers.Specifically,whenareference
isfirstconvertedintoapointer,thetypeofpointerdetermines 9 Acknowledgments
themutabilityconstraintsofthememoryregion.Inthiscase
areferencetotheHEAP_SPACEisincorrectlyconvertedinto The SUSTech authors are affiliated with the Research In-
animmutablepointerduringinitialization.Thisconversion stitute of Trustworthy Autonomous Systems and in part
conflictswithsubsequentmutableoperations,resultinginUB. supported by National Key R&D Program of China (No.
2023YFB4503902), CCF-AFSG RF20220012 and CCF-
AFSG RF20230211. The Peking University authors are in
7 RelatedWork partsupportedbyNationalScienceFoundationofChina(No.
62032001).Asterinashasbenefitedfromthecollectiveexper-
Safelanguage-basedOSes.Thedevelopmentofoperating tiseandsupportofnumerouscolleaguesincludingTaoXie,
systemsusingsafeprogramminglanguageshasbeensteadily BoAn,Lingxin Kong,Yao Guo,LeyeWang,Huashan Yu,
increasing.ExamplesincludeBiscuit[19],implementedin JieZhang,WenfeiWu,HuiXu,ZhaozhongNi,WeiZhang,
Go; JX[28],developedinJava; MirageOS[43],builtwith Zhengyu He,Tao Wei,Lin Huang,Chuan Song,Yu Chen,
OCaml;Verve[62],writteninC#;andSingularity[33],which Weijie Liu,Zhi Li,and many more. Special recognition is
utilizesSing#(anextensionofC#).Rusthasalsobecomea due to our open source contributors - Qing Li, Fabing Li,
popularchoiceforsystemdevelopment,asseeninprojects ShaoweiSong,QingsongChen,SiyuanHui,ZejunZhao,Qi-
likeTheseus[16],Tock[38],RustyHermit[37],Redox[21], hangXu,AnminLiu,WangSiyuan,WenqianYan,Zhenchen
andrCore[52].ASTERINASisalsoimplementedinRustbut Wang,Yingdi Shan,Hu Kang,Zhe Tang,Ruize Tang,and
goes further by leveraging Rust’s type and memory safety manymore - whose technicaldedication andcollaborative
featurestoachieveaminimalandsoundTCB. spirittransformedthisambitiousvisionintoareality.
USENIX Association 2025 USENIX Annual Technical Conference 319

<!-- PAGE 15 -->
References [14] JeffBonwick. TheSlabAllocator:AnObject-Caching
KernelMemoryAllocator. InUSENIXSummer.
[1] The Asterinas Github repository. https://github.
com/asterinas/asterinas. [15] Jeff Bonwick and Jonathan Adams. Magazines and
Vmem: Extending the Slab Allocator to Many CPUs
[2] The ATC’25 artifact evaluation reposi- and Arbitrary Resources. In USENIX ATC, General
tory. https://github.com/asterinas/ Track.
atc25-artifact-evaluation/.
[16] Kevin Boos,Namitha Liyanage,Ramla Ijaz,and Lin
[3] Rustforlinuxonwikipedia. https://en.wikipedia. Zhong. Theseus: an experiment in operating system
org/wiki/Rust_for_Linux,2024. structureandstatemanagement. In14thUSENIXSym-
posium on Operating Systems Design and Implemen-
[4] cppreference . C++ named requirements: POD-
tation (OSDI 20),pages 1–19. USENIX Association,
Type (deprecated in C++20) - cppreference.com.
November2020.
https://en.cppreference.com/w/cpp/named_
req/PODType. [17] Andy Chou, Junfeng Yang, Benjamin Chelf, Seth
Hallem, and Dawson Engler. An empirical study of
[5] Linux .CFSScheduler—TheLinuxKerneldocumenta-
operating systems errors. SIGOPS Oper. Syst. Rev.,
tion. https://www.kernel.org/doc/html/latest/
35(5):73–88,October2001.
scheduler/sched-design-CFS.html.
[18] JonathanCorbet. AfirstlookatRustinthe6.1kernel.
[6] The Rust Project Developers . Behavior con- https://lwn.net/Articles/910762/,2022.
sidered undefined - The Rust Reference. https:
//doc.rust-lang.org/nightly/reference/ [19] CodyCutler,M.FransKaashoek,andRobertT.Morris.
behavior-considered-undefined.html. ThebenefitsandcostsofwritingaPOSIXkernelina
high-levellanguage.In13thUSENIXSymposiumonOp-
[7] The Rust Project Developers . The borrow eratingSystemsDesignandImplementation(OSDI18),
checker - Rust Compiler Development Guide. pages89–105,Carlsbad,CA,October2018.USENIX
https://rustc-dev-guide.rust-lang.org/
Association.
borrow_check.html.
[20] NathanDautenhahn,TheodorosKasampalis,WillDietz,
[8] TheRustProjectDevelopers . HowSafeandUnsafeIn- JohnCriswell,andVikramAdve. Nestedkernel:Anop-
teract-TheRustonomicon. https://doc.rust-lang. eratingsystemarchitectureforintra-kernelprivilegesep-
org/nomicon/safe-unsafe-meaning.html. aration. InProceedingsoftheTwentiethInternational
ConferenceonArchitecturalSupportforProgramming
[9] The Rust Project Developers . Type check-
LanguagesandOperatingSystems,ASPLOS’15,page
ing - Rust Compiler Development Guide.
191–206,NewYork,NY,USA,2015.Associationfor
https://rustc-dev-guide.rust-lang.org/
ComputingMachinery.
type-checking.html.
[21] RedoxDevelopers. Redox-yournext(gen)os. https:
[10] The Rust Project Developers . What is
//www.redox-os.org/,2024.
Ownership? - The Rust Programming Lan-
guage. https://doc.rust-lang.org/book/ [22] SmoltcpDevelopers.Smoltcp:TCP/IPStackforEmbed-
ch04-01-what-is-ownership.html. dedRust. https://github.com/smoltcp-rs,2025.
[11] America’s Cyber Defense Agency. Widespread [23] TheAsterinasdevelopers. Example:WritingaKernel
IT Outage Due to CrowdStrike Update. https:// in100LinesofSafeRust-TheAsterinasBook. https:
www.cisa.gov/news-events/alerts/2024/07/19/ //github.com/asterinas/asterinas/blob/
widespread-it-outage-due-crowdstrike-update, dec7ac1346649a0ef1a1256da258cd2f9f11ac4b/
2024. docs/src/ostd/a-100-line-kernel.md.
[12] VytautasAstrauskas,ChristophMatheja,FedericoPoli, [24] The Asterinas developers. The reader-
PeterMüller,andAlexanderJ.Summers. Howdopro- writer interface of untyped memory. https:
grammersuseunsaferust? Proc.ACMProgram.Lang., //github.com/asterinas/asterinas/blob/
4(OOPSLA):136:1–136:27,2020. main/ostd/src/mm/frame/untyped.rs#L73.
[13] Jens Axboe. Flexible I/O Tester. https://github. [25] The Rust Project Developers. The Rustonomicon.
com/axboe/fio,2022. https://github.com/rust-lang/nomicon,2024.
320 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 16 -->
[26] The Apache Software Foundation. ab - apache http [37] StefanLankes,JensBreitbart,andSimonPickartz. Ex-
server benchmarking tool. https://httpd.apache. ploringrustforunikerneldevelopment. InProceedings
org/docs/2.4/programs/ab.html,2024. ofthe10thWorkshoponProgrammingLanguagesand
OperatingSystems,PLOS’19,page8–15,NewYork,
[27] MichaelGodfreyandQiangTu. Growth,evolution,and
NY,USA,2019.AssociationforComputingMachinery.
structuralchangeinopensourcesoftware. InProceed-
ings of the 4th International Workshop on Principles [38] Amit Levy, Bradford Campbell, Branden Ghena,
ofSoftwareEvolution,IWPSE’01,page103–106,New DanielB.Giffin,PatPannuto,PrabalDutta,andPhilip
York,NY,USA,2001.AssociationforComputingMa- Levis. Multiprogramminga64kbcomputersafelyand
chinery. efficiently. InProceedingsofthe26thSymposiumon
OperatingSystemsPrinciples,SOSP’17,page234–251,
[28] MichaelGolm,MeikFelser,ChristianWawersich,and
NewYork,NY,USA,2017.AssociationforComputing
JürgenKleinoeder. TheJXoperatingsystem. In2002
Machinery.
USENIXAnnualTechnicalConference(USENIXATC
02),Monterey,CA,June2002.USENIXAssociation.
[39] Hongyu Li, Liwei Guo, Yexuan Yang, Shangguang
[29] Google. Android rust introduction. https: Wang,andMengweiXu. AnEmpiricalStudyof{Rust-
//source.android.com/docs/setup/build/ for-Linux}:TheSuccess,Dissatisfaction,andCompro-
rust/building-rust-modules/overview. mise. pages425–443.
[30] Internet Security Research Group. What is mem- [40] Hongyu Li, Liwei Guo, Yexuan Yang, Shangguang
ory safety and why does it matter? https://www. Wang,andMengwei Xu. An empiricalstudy ofrust-
memorysafety.org/docs/memory-safety/,2025. for-linux:Thesuccess,dissatisfaction,andcompromise.
InSaurabhBagchiandYiyingZhang,editors,Proceed-
[31] Gary Guo. Klint: Compile-time detection
ingsofthe2024USENIXAnnualTechnicalConference,
of atomic context violations for kernel rust
USENIXATC2024,SantaClara,CA,USA,July10-12,
code. https://www.memorysafety.org/blog/
2024,pages425–443.USENIXAssociation,2024.
gary-guo-klint-rust-tools/,2023.
[41] Linux. Rust — The Linux Kernel documen-
[32] Jack TigarHumphries,NeelNatu,Ashwin Chaugule,
tation. https://docs.kernel.org/rust/index.
OfirWeisse,BarretRhoden,JoshDon,LuigiRizzo,Oleg
html,2024.
Rombakh,PaulTurner,andChristosKozyrakis. ghost:
Fast&flexibleuser-spacedelegationoflinuxschedul-
[42] LLVM Project. Llvm tools. https://llvm.org/
ing. InProceedingsoftheACMSIGOPS28thSympo-
docs/CommandGuide/,2025. Accessed:2025-01-14.
siumonOperatingSystemsPrinciples,SOSP’21,page
588–604,NewYork,NY,USA,2021.Associationfor [43] Anil Madhavapeddy and David J. Scott. Unikernels:
ComputingMachinery. Riseofthevirtuallibraryoperatingsystem:Whatifall
thesoftwarelayersinavirtualappliancewerecompiled
[33] Galen Hunt and Jim Larus. Singularity: Rethinking
withinthesamesafe,high-levellanguageframework?
thesoftwarestack. ACMSIGOPSOperatingSystems
Queue,11(11):30–44,December2013.
Review,41(2):37–49,April2007.
[44] A.TheodoreMarkettos,ColinRothwell,BrettF.Gut-
[34] Clemente Izurieta andJames Bieman. The evolution
stein, Allison Pearce, Peter G. Neumann, Simon W.
of freebsd and linux. In Proceedings of the 2006
Moore,and Robert N. M. Watson. Thunderclap: Ex-
ACM/IEEEInternationalSymposiumonEmpiricalSoft-
ploringVulnerabilitiesin OperatingSystemIOMMU
wareEngineering,ISESE’06,page204–211,NewYork,
Protection via DMA from UntrustworthyPeripherals.
NY,USA,2006.AssociationforComputingMachinery.
InProceedings2019NetworkandDistributedSystem
[35] TheodoreJohnsonandKrishnaHarathi. Asimplecor- SecuritySymposium,NDSS’19.InternetSociety.
rectnessproofoftheMCScontention-freelock. Infor-
mationProcessingLetters,48(5):215–220. [45] Paul E. McKenney, Joel Fernandes, Silas Boyd-
Wickizer, and Jonathan Walpole. RCU usage in the
[36] HirokiKuzunoandToshihiroYamauchi. Kdpm:Kernel
Linuxkernel:Eighteenyearslater. SIGOPSOper.Syst.
dataprotectionmechanismusingamemoryprotection
Rev.,54(1):47–63,August2020.
key.InAdvancesinInformationandComputerSecurity:
17thInternationalWorkshoponSecurity,IWSEC2022, [46] LarryWMcVoy,CarlStaelin,etal. Lmbench:Portable
Tokyo,Japan,August31–September2,2022,Proceed- toolsforperformanceanalysis. InUSENIXannualtech-
ings,page66–84,Berlin,Heidelberg,2022. Springer- nicalconference,pages279–294.SanDiego,CA,USA,
Verlag. 1996.
USENIX Association 2025 USENIX Annual Technical Conference 321

<!-- PAGE 17 -->
[47] SamanthaMiller,AnirudhKumar,TanayVakharia,Ang [58] Strace. Stracelinuxsyscalltracer. https://strace.
Chen,DanyangZhuo,andThomasAnderson. Enoki: io/,2024.
Highvelocitylinuxkernelschedulerdevelopment. In
[59] MincheolSung,PierreOlivier,StefanLankes,andBi-
ProceedingsoftheNineteenthEuropeanConferenceon
noyRavindran.Intra-unikernelisolationwithintelmem-
ComputerSystems,EuroSys’24,page 962–980,New
oryprotectionkeys. InProceedingsofthe16thACM
York,NY,USA,2024.AssociationforComputingMa-
SIGPLAN/SIGOPSInternationalConferenceonVirtual
chinery.
ExecutionEnvironments,VEE’20,page143–156,New
[48] Miri. Miri - an interpreter for rust’s mid-level in- York,NY,USA,2020.AssociationforComputingMa-
termediate representation. https://github.com/ chinery.
rust-lang/miri,2024.
[60] Rust Secure Code WG. RustSec Advisory Database.
[49] VikramNarayanan,TianjiaoHuang,DavidDetweiler,
https://github.com/RustSec/advisory-db,
Dan Appel,Zhaofeng Li,GerdZellweger,andAnton 2024.
Burtsev. RedLeaf: Isolation and communication in a
[61] Paul Willmann,Scott Rixner,and Alan L. Cox. Pro-
safeoperatingsystem. In14thUSENIXSymposiumon
tection strategies for direct access to virtualized I/O
OperatingSystemsDesignandImplementation(OSDI
devices. In2008USENIXAnnualTechnicalConference
20), pages 21–39. USENIX Association, November
(USENIXATC08),Boston,MA,June2008.USENIX
2020.
Association.
[50] VikramNarayanan,YongzheHuang,GangTan,Trent [62] JeanYangandChrisHawblitzel. Safetothelastinstruc-
Jaeger,andAntonBurtsev. Lightweightkernelisolation tion: Automated verification of a type-safe operating
withvirtualizationandvmfunctions. InProceedingsof system. InPLDI.AssociationforComputingMachin-
the16thACMSIGPLAN/SIGOPSInternationalConfer-
ery,Inc.,June2010.
enceonVirtualExecutionEnvironments,VEE’20,page
157–171,NewYork,NY,USA,2020.Associationfor [63] ZongweiZhou,VirgilD.Gligor,JamesNewsome,and
ComputingMachinery. JonathanM.McCune. Buildingverifiabletrustedpath
oncommodityx86computers. In2012IEEESympo-
[51] SQLiteorganization.Measuringandreducingcpuusage siumonSecurityandPrivacy,pages616–630,2012.
insqlite. https://sqlite.org/cpu.html,2024.
[52] rcore os. rcore. https://github.com/rcore-os/ A AnotherExamplefor OSTD APIs
rCore,2023.
[53] Redis. Redisbenchmark. https://redis.io/docs/ OSTD (TCB) OSTD client (Non-TCB)
latest/operate/oss_and_stack/management/ Manages
Task Context
the context
optimization/benchmarks/,2024. Task Request data from device
[54] The Register. Microsoft is busy rewrit- Uses
Frame Create a data buffer
ing core windows code in memory-safe rust.
Uses
https://www.theregister.com/2023/04/27/ DmaStream Create a DMA mapping for the buffer
microsoft_windows_rust/.
Uses
IoMem Notify the device
[55] RustforLinux. Mutex::lock_noguard()maybeunsafe
Manages
·Issue#862·Rust-for-Linux/linux. https://github. the context Interrupt Context
IrqLine
com/Rust-for-Linux/linux/issues/862. Complete the request
Uses
Copy data to the kernel
[56] VasilyA.Sartakov,LluísVilanova,andPeterPietzuch.
Cubicleos:alibraryoswithsoftwarecomponentisation
forpracticalisolation. InProceedingsofthe26thACM
InternationalConferenceonArchitecturalSupportfor

<details>
<summary>Surrounding context</summary>

<!-- PAGE 14 -->
/// Overview: 1 and 2 execute concurrently with 2 executing first. This Intra-kernel privileged separation. Various mechanisms
/// allows 1 to exchange successfully, leading to a race condition in
/// subsequent metadata modifications. havebeenproposedtoachieveprivilegeseparationwithinthe
kernel.PerspicuOS[20]enforcesseparationusingpagetable
impl<M: FrameMeta> Frame<M> {
pub fn from_unused(paddr: Paddr, metadata: M) -> Self { writeprotectionandstaticanalysis.RustyHermit-MPK[59],
...
1 ref_count.compare_exchange(0, 1, Acquire, Relaxed).expect(...); CubicleOS[56],andKDPM[36]employIntelMPKforiso-
// Modify metadata.
} lation.LightweightVirtualizedDomains[50]achievesepara-
}
tionthroughEPTandVMFUNC.RedLeaf[49],Tock[38],
impl<M: FrameMeta> Drop for Frame<M> { andTheseus[16]utilizeRust’ssafetyfeaturestocreateanew
fn drop(&mut self) {
2 let last_ref_cnt = self.ref_count().fetch_sub(1, Release); privilegelevelwithinthekernel.ASTERINASachievesboth
if last_ref_cnt == 1 {// Modify metadata.}
} soundnessandminimalityofintra-kernelprivilegeseparation
}
througharedefinitionoftheessentialTCBfunctions.
(a) DataRaceUB SchedulerInjection.ghOSt[32]modifiesLinuxtodelegate
schedulingtouserspace,incurringnon-trivialoverhead,while
/// Overview: The reference to the heap arrayis converted into a const
/// pointer for its first time pointertransition, yet the heap region Enoki[47]adaptsghOSt’sarchitecturebutmovesscheduler
/// will be mutated later whichresults in mutability UB.
backt

</details>

---

### Figure 10 (Page 17) ![fig-10](figures/fig-10.png)

**Caption:** AnexampleofOSTDAPIusage:requestdatafrom
adevice.
ProgrammingLanguagesandOperatingSystems,AS-
PLOS’21,page546–558,NewYork,NY,USA,2021.
B CompleteresultsforRedisbenchmark
AssociationforComputingMachinery.
[57] Walt Scacchi. Understanding open source software Table 11 displays the complete results from testing Redis
evolution. SoftwareEvolutionandFeedback: Theory usingtheredis-benchmark.Theleftcolumnlistsalltheoper-
andPractice,9:181–205,2006. ationsconductedinthebenchmark,whilethethreecolumns
322 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 18 -->
ontherightpresentperformancemetricsforLinux,ASTER- Num. TestName Linux Aster. Aster.no
(s) (s) IOMMU(s)
INAS,andASTERINASwithoutIOMMU,respectively.The 100 500000INSERTsintotablewith 0.27 0.33 0.32
performance metrics are measured in requests per second noindex
110 500000orderedINSERTSwithone 0.43 0.49 0.49
(rps). index/PK
120 500000unorderedINSERTSwith 0.88 1.00 1.00
oneindex/PK
130 25 SELECTS, numeric BE- 0.40 0.45 0.44
TWEEN,unindexed
140 10SELECTS,LIKE,unindexed 0.61 0.71 0.73
142 10SELECTSw/ORDERBY,unin- 1.17 1.35 1.34
dexed
145 10SELECTSw/ORDERBYand 0.49 0.57 0.56
LIMIT,unindexed
Operation Linux(rps) Asterinas(rps) Asterinas 150 CREATEINDEXfivetimes 0.95 1.16 1.13
noIOMMU(rps) 160 100000 SELECTS,numeric BE- 1.74 2.02 2.03
PING_INLINE 151022.44 213341.84 211694.22 TWEEN,indexed
PING_MBULK 157978.9 220975.64 218040.66 161 100000 SELECTS,numeric BE- 1.75 2.02 2.02
TWEEN,PK
SET 153390.59 211647.77 210302.41
170 100000 SELECTS, text BE- 1.72 2.06 2.03
GET 155994.34 218670.04 219300.26
TWEEN,indexed
INCR 152132.93 219217.17 219302.27 180 500000 INSERTS with three in- 2.14 2.41 2.42
LPUSH 149886.75 211691.68 211960.12 dexes
RPUSH 150504.81 214605.21 214053.79 190 DELETEandREFILLonetable 2.09 2.38 2.38
LPOP 148347.63 209365.11 209308.7 200 VACUUM 1.59 2.21 2.07
210 ALTERTABLEADDCOLUMN, 0.04 0.04 0.04
RPOP 150713.57 210426.48 210138.93
andquery
SADD 156514.14 217682.08 217877.7 230 100000 UPDATES,numeric BE- 1.81 2.11 2.08
HSET 152276.36 209336.32 211663.65 TWEEN,indexed
SPOP 157350.85 217016.38 221988.13 240 500000 UPDATES ofindividual 1.34 1.58 1.55
ZADD 149385.73 206069.24 207479.97 rows
250 One big UPDATE of the whole 0.21 0.26 0.24
ZPOPMIN 158360.84 219783.59 221895.17
500000-rowtable
LRANGE_100 92696.06 114471.67 113062.24 260 Queryaddedcolumnafterfilling 0.02 0.02 0.02
LRANGE_300 39268.41 39732.19 39629.18 270 100000 DELETEs,numeric BE- 2.26 2.63 2.58
LRANGE_500 27429.67 27843.41 27338.37 TWEEN,indexed
LRANGE_600 23876.49 23649.05 23674.88 280 500000 DELETEs of individual 2.19 2.6 2.58
rows
MSET(10keys) 125746.68 160040.56 157920.17
290 Refilltwo500000-rowtablesusing 3.85 4.31 4.22
REPLACE
300 Refill a 500000-row table using 2.20 2.51 2.48

<details>
<summary>Surrounding context</summary>

<!-- PAGE 17 -->
[47] SamanthaMiller,AnirudhKumar,TanayVakharia,Ang [58] Strace. Stracelinuxsyscalltracer. https://strace.
Chen,DanyangZhuo,andThomasAnderson. Enoki: io/,2024.
Highvelocitylinuxkernelschedulerdevelopment. In
[59] MincheolSung,PierreOlivier,StefanLankes,andBi-
ProceedingsoftheNineteenthEuropeanConferenceon
noyRavindran.Intra-unikernelisolationwithintelmem-
ComputerSystems,EuroSys’24,page 962–980,New
oryprotectionkeys. InProceedingsofthe16thACM
York,NY,USA,2024.AssociationforComputingMa-
SIGPLAN/SIGOPSInternationalConferenceonVirtual
chinery.
ExecutionEnvironments,VEE’20,page143–156,New
[48] Miri. Miri - an interpreter for rust’s mid-level in- York,NY,USA,2020.AssociationforComputingMa-
termediate representation. https://github.com/ chinery.
rust-lang/miri,2024.
[60] Rust Secure Code WG. RustSec Advisory Database.
[49] VikramNarayanan,TianjiaoHuang,DavidDetweiler,
https://github.com/RustSec/advisory-db,
Dan Appel,Zhaofeng Li,GerdZellweger,andAnton 2024.
Burtsev. RedLeaf: Isolation and communication in a
[61] Paul Willmann,Scott Rixner,and Alan L. Cox. Pro-
safeoperatingsystem. In14thUSENIXSymposiumon
tection strategies for direct access to virtualized I/O
OperatingSystemsDesignandImplementation(OSDI
devices. In2008USENIXAnnualTechnicalConference
20), pages 21–39. USENIX Association, November
(USENIXATC08),Boston,MA,June2008.USENIX
2020.
Association.
[50] VikramNarayanan,YongzheHuang,GangTan,Trent [62] JeanYangandChrisHawblitzel. Safetothelastinstruc-
Jaeger,andA

</details>

---

### Table 1 (Page 2)

**Caption:** Theunsafekeywordiswidelyutilizedinthecrates
How can one build a feature-rich, general-purpose, Rust-
(orkernelmodules)ofexistingRust-basedOSes.Thestatis-
based operating system (OS) with a minimal and sound
ticswerederivedfromananalysisofthelatestsourcecodeof
Trusted Computing Base (TCB) for memory safety? Exist-
theseOSesatthetimeofwriting.
ingRust-basedOSesfallshortduetotheirimproperuseof
Rust-basedOSes Linux Tock RedLeaf Theseus
unsafe Rust in kernel development. To address this chal-
lenge,weproposeanovelOSarchitecturecalledframekernel 6/111 91/98 36/58 54/171
Unsafe-utilizingcrates
(55%) (93%) (62%) (32%)
thatrealizesRust’sfullpotentialtoachieveintra-kernelprivi-
legeseparation,ensuringTCBminimalityandsoundness.We 1ThisincludestheRFLcrateand10notableRust-writtenkernelmodules[3].
presentOSTD,astreamlinedframeworkforsafeRustOSde-
velopment,andASTERINAS,aLinuxABI-compatibleframek-
ernelOSimplementedentirelyinsafeRustusingOSTD.Sup- as the dominantsystems programming language. With the
portingover210Linuxsystemcalls,ASTERINASdeliversper- endorsementofLinusTorvalds,theLinuxkernelhasofficially
formanceonparwithLinux,whilemaintainingaminimized, adoptedRustasitssecondprogramminglanguage[18]and
memory-safety TCB of only about 14.0% of the codebase. integratedtheRustforLinux[41](RFL)projecttofacilitate
Theseresultsunderscorethepracticalityandbenefitsofthe writing"leaf"kernelmodulesinRust.Additionally,newOS
framekernelarchitectureinbuildingsafeandefficientOSes. kernelslikeTock[38],RedLeaf[49],andTheseus[16]are
builtfromthegroundupusingRust,furtherdemonstrating
Rust’spotentialinthisdomain.
1 Introduction
WhileadoptingRustisasignificantsteptowardachieving
kernel memory safety,this is insufficient on its own since
Despite three decades of research into defending against
Rust-basedOSesmustincludeunsafeRustcode.Thesafety
memorysafetybugsinoperatingsystems(OSes)writtenin
of the kinds of low-level controls required by kernel pro-
C,achievingtruememorysafetyremainselusive.Thiswas
grammingcannotbestaticallyverifiedbytheRustcompiler
starklydemonstratedbytherecentCrowdStrikeoutage[11],
andthusisonlyallowedbyRustwithinspecialcodeblocks
where millions of Windows PCs crashed due to an out-of-
markedbytheunsafekeyword.DespitetheRustlanguage
boundsmemoryaccessinafaultydriver.Itisestimatedthat
teamdedicatinganentirebook[25]tothe“darkartsofun-
60-70%ofsecurityvulnerabilitiesinsystemsoftwarewritten
safeRust”,developersarestillpronetomisusingit,andthe
inCstemfrommemorysafetyissues[30].
RustSecAdvisoryDatabasehasrecordedhundredsofbugs
In recent years, as the Rust programming language ma-
stemmingfromunsafemisuse[60].
turesandbecomespopular,thedevelopmentofRust-based,
memory-safeOSeshasgainedmomentum.Rustoffersmem- TomitigatetherisksassociatedwithunsafeinRust,two
orysafetyguaranteesthroughinnovativelanguagefeatures widely accepted best practices have emerged [12]: (1) use
suchasownership,borrowing,andlifetimes,enablingsafe unsafe sparingly and (2) encapsulate unsafe code within
memorymanagementwithoutrelyingongarbagecollection. safeabstractions.However,wehavefoundthatexistingRust-
Many now see Rust as a potential successorto C and C++ basedOSkernelsoftenfallshortofthesestandards.Unsafe
Rust code permeates a significant portion of a Rust-based
∗Co-firstauthors.
OS.Weobservethatunsafe-utilizingcratesmakeup55%,
†Co-corresponding authors: Yinqian Zhang (yinqianz@acm.org);
93%,62%,and32%ofallcratesinLinux,Tock,RedLeaf,
Shoumeng Yan (shoumeng.ysm@antgroup.com); Yingwei Luo
(lyw@pku.edu.cn). andTheseus,respectively(asshowninTable1). Although
USENIX Association 2025 USENIX Annual Technical Conference 307

<!-- PAGE 3 -->
kernel developers generally view unsafe as a “necessary
App App App
evil”,wequestionwhethersuchwidespreaduseofunsafeis
trulynecessary.Inparticular,wechallengethenecessityof
unsafeindevicedrivers(asseeninallexistingRust-based
OSes),whichaccountforthemajorityofthecodebaseofa
matureOS(70%inLinux[17]).Detailsaboutthepitfallsof
unsafehandlinginexistingRustOSeswillbepresentin§2.
Monolithic kernel Microkernel Framekernel
Giventhelimitationsofpriorwork,weposethequestion:
isitpossibletobuildafeature-rich,general-purpose,Rust-
TCB Non-TCB Slow path (e.g., syscall) Fast path (e.g., func call)
basedOSkernelalmostentirelyinsafeRust?Weintroduce
framekernel(§3),anovelOSarchitecturedesignedtoachieve Figure1:Aframekernelcombinesthespeedofamonolithic
aminimalandsoundTCBforaRust-basedOS.Intheframek- kernelandthesecurityofamicrokernel.Thememory-safety
ernelarchitecture,theentireOSresidesinasingleaddress TCBofaframekernelisreducedtotheprivilegedOSframe-
space(asinamonolithickernel)andisimplementedinRust. work (akin to a microkernel) without any communication
Thekernelislogicallydividedintotwoparts:theprivileged overheadsduetoextrahardware-basedisolation(similartoa
OSframework(akintoamicrokernel)andthede-privileged monolithickernel).WedepicttheTCBportionofaframeker-
OS services. Only the privileged framework is allowed to nelasa“frame”tohighlightthefactalllow-levelinteractions
useunsafe,whilethede-privilegedservicesmustbewritten ofnon-TCBwiththehardware(beneaththe“frame”)andthe
insafeRustcompletely.AstheTCB,theprivilegedframe- userspace(abovethe“frame”)ismediatedbytheTCB.
workencapsulatesalllow-level,hardware-orientedunsafe
operationsbehindsafeAPIs.UsingthesesafeAPIs,thede-
privilegedOSservicescanimplementallkindsofOSfunc- subsetofLinuxfunctionality:itsupportsover210Linuxsys-
tionalities,includingdevicedrivers.Aframekernelminimizes temcalls,multiplefilesystemsandsockettypes,andavariety
theTCBsizewithoutincurringextraoverheadsduetohard- ofperipherals(e.g.,disksandNICs).Allthesefeaturesare
wareisolation.Thus,weclaimthataframekernelcombines writteninsafeRust,leveragingOSTD’sAPIs. ASTERINAS
the benefits ofbotha monolithic kernelanda microkernel hasbeenunderdevelopmentforthreeyears.Therepository
(seeFigure1). of ASTERINAS and OSTD isopensource[1,2],containing
Weenforcethislanguage-based,intra-kernelprivilegesep- over100KlinesofRustcodecontributedbymorethan 50
arationbysystematicallyidentifyingsensitiveOSresources, individuals.
namely those that can be mis-programmed or misused to Weconductathoroughevaluation(§6)ofASTERINASand
compromisememorysafety–evenwithsafeRust.Thus,the OSTDacrossthreedimensions:performance,TCBsize,and
designprincipleofaframekernelistokeepsensitiveOSre- soundness. ASTERINAS delivers performance on par with
sourceswithintheprivilegedframeworkforsoundness,while Linux: on LMbench, a syscall-intensive microbenchmark,
delegatinginsensitiveOSresourcestothede-privilegedOS ASTERINASachievesameannormalizedperformancescore
servicesforminimality. of 1.08 (relative to Linux, higher is better); for three I/O-
To realize the vision of framekernels, we develop intensiveapplications,Nginx,Redis,andSQLite,itdeliversa
OSTD (§4), the privileged OS framework required by a normalizedperformanceof1.17,1.31,and0.85,respectively.
framekernel. OSTD provides a small yet expressive set of TheframekerneldesignalsoyieldsaleanTCB:ASTERINAS’s
safeOSdevelopmentabstractions,coveringsafeuser-kernel TCBaccountsforjust14.0%ofitscodebase,versus43.8%
interactions,safekernellogic,andsafekernel-peripheralinter- inTock,62.4%inTheseus,and66.1%inRedLeaf.Finally,
actions.Ofparticularnoteistheuntypedmemoryabstraction, to strengthen our confidence in OSTD’s soundness,we de-
whichaddressesthechallengeofsafelyhandlingexternally- velopKERNMIRI,aretrofittedversionofMiri[48]forRust
modifiablememory(e.g.,MMIOorDMA-capablememory) OSes,whichisusedtodetectpotentialsafetyissuesinOSTD
–alongstandingobstacleinsafedriverdevelopment.Inad- systematically.
dition,we introduce safe policy injection,a technique that
Contributions.Insummary,thispapermakesthefollowing
separatespotentiallycomplex"policy"components(e.g.,task
contributions:
schedulers, page allocators, and slab allocators) from the
• Weproposeframekernel,anovelOSarchitecturethatcom-
core"mechanisms"ofOSTD,thuscontainingthegrowthof
binesthebenefitsofbothmonolithicandmicrokernelsby
OSTD’scomplexityovertime.Furthermore,wedefineaset
enforcingRust-basedintra-kernelprivilegeseparation.
ofkeysafetyinvariantsthatcollectivelyensurethesoundness
ofOSTD’sprivilegeseparation. • We develop OSTD,a small and sound OS framework to
Todemonstratethepracticalityandbenefitsofframeker- facilitateOSdevelopmentinsafeRust.
nels,wedevelopASTERINAS(§5),aLinuxABI–compatible • WedevelopASTERINAS,ahighly-optimized,LinuxABI-
framekernelbuiltonOSTD.ASTERINASimplementsarich compatibleOSbasedonOSTD.
308 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 4 -->
• Weconductextensiveevaluationstoshowtheperformance, RFLaimsatestablishingRustasthesecondofficiallan-
TCBsize,andsafetyofbothASTERINASandOSTD. guageoftheLinuxkernel,allowingdeveloperstowrite“leaf”
kernelmodulesinsafeRust.OfficiallymergedintoLinuxin
2022,RFLhaslaidthegroundworkforRustintegrationby
2 BackgroundandMotivation
2024[40].Notably,threeRust-writtendevicedrivers,albeit
basic,havealreadybeenaddedtothekerneltree[39].
2.1 TheRustyWaytoSafety Despitethisprogress,theunsafenatureofLinuxremains.
By design, RFL has to offer safe Rust abstractions over
Rustisanefficientsystemprogramminglanguagethatoffers
Linux’sextensivelegacyCAPIs,resultinginsubstantialuse
strongguaranteesformemory,type,andthreadsafetywithout
ofunsafeRust.Arecentstudy[39]notesthatRFLalready
compromisingruntimeperformance,thankstoitsstrongtype
has19KlinesofRustcodeupstream,withanadditional112K
systemanduniqueownershipmodel.
linesstagedforupstreaminclusion.AgreatportionofRFLis
Ownership,borrowing,andlifetime.InRust’sownership devotedtounsafeRustcodethatinteractswiththelegacyC
model, each value has a single owning variable, and the APIs.AsRFLexpandstocovermoresubsystemsandtheir
value’slifetimeistiedtotheowner’sscope[10].Whenthe CAPIs,weexpectitscodebasetogrowtohundredsofthou-
ownergoes out of scope,the value is dropped. Ownership sandsoflines.Therefore,theTCBsizeofRFLissubstantial,
canbeborrowedthroughreferences,subjecttolifetimecon- evennotconsideringLinux’shugeCcoreandthecountless
straintsenforcedbythecompile-timeborrowchecker. Ckernelmodulesaroundit.
Typesystem.TheRustcompilerimplementsatailoredtype LessonLearned:ConstructingsafeRustabstractionson
systemcoupledwithcomprehensivecompile-timechecks[7, alegacymonolithickernelinevitablyrequiresasubstantial
9].Utilizingtypeinformation,thecompilerensuresthatallac- useofunsafeRust.
cessesoccurwithinvalidlifetimes,generatescorrectmemory
InadditiontotheinflatedTCBsize,theburdenofahuge
offsets,andperformsboundschecking,therebyguaranteeing
legacycodebase-itsstatusquoandestablishedphilosophy-
bothtemporalandspatialmemorysafety.
constrainstheeffectivenessofRustandthesoundnessofRFL.
UnsafeRust.Toofferadditionalexpressivepower,Rustpro- Thisconstraintleavesknownsoundnessvulnerabilitiesunre-
videstheunsafekeyword,enablingprogrammerstobypass solvedinRFL.Forexample,Rustexplicitlyexcludesmemory
compile-timechecksandthusshiftingtheresponsibilityfor leaksfromitsmemorysafetyguarantees,permittingobjectsto
ensuringsafetytothoseusingunsafecodeblocks[8]. beforgotten.However,itwasdiscoveredthatforgettingRFL’s
mutexguardscantriggeruse-after-freevulnerabilities[55].
Undefinedbehaviors. Undefinedbehaviors (UBs) in Rust
ThisvulnerabilityarisesfromconflictingAPIcontractsbe-
referstooperationsthatcompromisethelanguage’scorrect-
tweenCandRustregardingmutexunlockingobligations,so
nessandsafetyguarantees,includingmemorysafety,thread
neithersideiswillingorcapabletofixit.Anotherexample
safety, and type safety. The Rust Reference book enumer-
ofasoundnessissuestemsfromLinux’s(andbyextension
atescommonUBs[6],e.g.,dataraces,memoryaccessbased
RFL’s)toleranceforsleepinginatomiccontextssuchasspin-
on dangling or misaligned pointers,out-of-bound memory
lockorRCU-lockheldregions.Sleep-in-atomic-contextbugs
access,breakingthepointeraliasingrules,andmutatingim-
maycausedataracesinRCU-protectedmemoryaccesses,un-
mutablebytes.However,thislistisneithercomprehensivenor
derminingRustAPIsafetyguarantees[31].Theseunresolved
preciseduetoRust’slackofaformalizedspecification.The
soundnessissuesreflecttheLinuxcommunity’straditional
RustlanguageteammaintainsanofficialUBdetectiontool
valueof"pragmatismoversafety"[31],creatingfundamental
calledMiri[48],which,aspartoftheRusttoolchain,serves
tensionswithRust’ssecurity-firstparadigm.
as a de-facto executable standard for UBs. Although Miri
caneffectivelydetectUBsinstandardRustapplications,Miri Lesson Learned: Achieving sound memory safety re-
isnotapplicabletoRust-basedOSesasitsdesigndoesnot quiresaclean-slateOSthatprioritizessafetyaboveallelse.
takeintoaccounttheneedsoflow-levelsystemprogramming,
particularlyinareasofmemorymanagementandhardware
2.3 Clean-SlateRustOSes
interaction.Thisworkaimsatsystematicidentificationand
preventionofUBsinthecontextofRustOSes.
Clean-slateRustOSeslikeTock[38],RedLeaf[49],and
Theseus [16] strive to fully leverage Rust’s features to im-
2.2 RustificationofMainstreamOSes proveOSsafetyandreliability.However,theyfaceanotable
limitation: inadequate supportforsafe driverdevelopment.
TheefficiencyandsafetyofRustmakeitanattractivechoice As shown in Table 2, device drivers in these systems fre-
fordevelopingOSes,leadingtoseveralmainstreamOSes[29, quentlyrelyonunsafecodetomanagelow-levelresources,
41,54] integrating Rust into their codebases. The Rust for suchasrawdatabuffers,MMIO,I/Oports,andDMAregions.
Linux(RFL)project[41]standsoutasaprominentexample. Giventhatdriverstypicallyconstitutethelargestportionof
USENIX Association 2025 USENIX Annual Technical Conference 309

<!-- PAGE 5 -->
theprivilegedOSframework(similartoamicrokernel)and

---

### Table 2 (Page 5)

**Caption:** RepresentativeunsafeRustcodepatternindrivers
thede-privilegedOSservices.Onlytheprivilegedframework
Resourceaccess Resourceacquisition mayuseRust’sunsafefeatures,whilethede-privilegedser-
withinunsafeblocks withinunsafeblocks
vicesarebuiltentirelyinsafeRust.Theprivilegedframework
// chips/nrf52: // chips/nrf52:
Tock encapsulateslow-level,hardware-orientedunsafeoperations
buf[idx] = *byte_ptr StaticRef::new(ptr)
intosafeAPIs,usingwhichthede-privilegedservicesimple-
// lib/devices/ixgbe: // lib/devices/tpm:
RedLeaf
ptr::read_volatile(addr) MmioAddr::new(base,len) mentmostOSfunctionalities,includingdrivers,insafeRust.
Theseus // kernel/pci: // kernel/ixgbe: Likeamonolithickernel,allcomponentswithinaframeker-
pci_port.write(val) Box::from_raw(ptr)
nelcommunicateefficiently(e.g.,viafunctioncallsorshared
memory).Byrestrictingtheprivilegedframeworktoamin-
imalsetoffunctionalities,framekernels,likemicrokernels,
anOScodebase,extensiveuseofunsafecodesignificantly
reducethesizeoftheTCB,therebyenhancingsafety,security,
heightenstheriskofmemorysafetyvulnerabilities.
andreliability.
LessonLearned:Safedriverdevelopmentrequiressafe
Design philosophy. At the heart of the framekernel archi-
abstractionsforacquiringandaccessinglow-levelsystem
tectureisintra-kernelprivilegeseparation:althoughOSser-
resources.
vices operate in privileged CPU mode,their behaviors are
AmongthethreeRustOSes,Theseusminimizesunsafe
constrainedbysafeRustandtheprivilegedframework,main-
codethroughitsMappedPagesabstraction,whichrepresents
tainingtheirde-privilegedstatus.Onlyflawswithintheprivi-
the exclusive ownership of a virtually-contiguous memory
legedframeworkcanjeopardizethekernel’smemorysafety.
regionbackedbysomeexclusively-ownedphysicalframes.
Thisintra-kernelprivilegeseparationmustupholdtwokey
Thisexclusivenessalone(seemingly)preservesthesafetyof
properties:soundnessandminimality.
Rustreferences(e.g.,&T)borrowedfromthatrange.However,
Soundness:TheOSframeworkguaranteestheabsence
thisdesignoverlookssensitiveorexternally-modifiablemem-
ofUBsunderallcircumstances,irrespectiveofinteractions
ory.Forexample,usingMappedPagestomodifythesensitive
withOSservices,usercode,orperipheraldevices.
memoryofLocalAPICmaycauseunpredictableCPUbehav-
ior(e.g.,sendinganIPIthatresetsaCPU).Similarly,Theseus ThispropertyaimstopreventallformsofUBs,whichmay
driverscreateRustreferences(&T)toMMIOdevicememory, originateatthreelevels(fromhightolow).First,language-
anunsoundpracticesincesuchreferencesassumenoexternal levelUBsinRustaredescribedin§2.1.Second,environment-
modifications,whichhardwaremayviolate. levelUBs arise when the code,stack,orheapis corrupted.
LessonLearned:RustOSesmustdevelopsafeabstrac- Programminglanguageshaveimplicitassumptionsabouttheir
tionsformemorythatissubjecttoexternalmodifications, executionenvironments;UBoccursifthoseassumptionsare
suchashardware,userprograms,orDMA. compromised.Third,architecture-levelUBsstemfromin-
correctuseofCPUorhardwaredevices,suchasimproperly
Finally,whilelanguage-levelUBsareeffectivelyaddressed saving/restoringCPUregisters,misconfiguringpagetables,
byRust’ssafetyguarantees,UBsstemmingfromexecution orallowingperipheralDMAtocorruptmemory.
environmentsorCPUarchitecturesremainunresolvedinexist-
Minimality: A component is tolerated inside the OS
ingRust-basedOSes.Forexample,amaliciousdevicecould
frameworkonlyifmovingitoutsidewouldpreventtheim-
corruptkernelmemoryviaDMA[44]orspoofinterruptsto
plementationofOSservices’requiredfunctionalityorcom-
manipulateCPUtraphandlers[63].Similarly,astackover-
promisesoundnessoftheframework.
flowcouldcompromisetheexecutionenvironment—anissue
beyondthedetectioncapabilitiesofsafeRust. Thispropertyfocusesonminimizingtheprincipalcompo-
Lesson Learned: RustOSes shouldsafeguardagainst nentoftheruntimeTCBresponsibleforkernelmemorysafety.
UBsnotonlyatthelanguagelevelbutalsoatthearchitec- Naturally,thewholeTCBextendsbeyondtheOSframework
turalandenvironmentallevels. itself,alsoincludingtheRusttoolchain,theRustcorelibraries,
bootloader,andfirmwareinvolvedinloadingaframekernel,
as well as the CPU plus some core devices (e.g.,interrupt
3 FramekernelArchitecture controllerandIOMMU).Thesoftwareandhardwareoutside
theTCB,includingthesafeOSservices,user-spaceprograms,
andperipheraldevices(e.g.,disks,NICs,andGPUs),arenot
Weintroduceframekernel,anovelOSarchitecturethatcom-
trusted.
binesthebenefitsofbothmonolithickernelsandmicrokernels
byfullyleveragingthemodernsafesystemlanguageofRust. Towards effective privilege separation. Realizing intra-
In a framekernelOS,the entire OS kernelresides within a kernel privilege separation prompts a key question: What
singleaddressspace,akintoamonolithickernel,andisimple- muststayinsidetheframework(forsoundness),andwhatcan
mentedinRust.Thekernelislogicallydividedintotwoparts: bemovedoutside(forminimality)?
310 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 6 -->
The OS framework The OS Services OSTD (TCB) OSTD client (Non-TCB)
Manages
User-Mode Registers the context Task Context
Registers Task
Kernel-Mode Registers Handle system calls
User-Mode Traps Uses
CPU Traps Kernel-Mode Traps User Space UserMode Execute in the user space until a trap
User Mappings Uses
MMU UserContext Parse system call arguments
Kernel Mappings
Tasks
Kernel Stack VmSpace Uses Copy user data from the user space
Sensitive Memory Heap Objects
Kernel Heap Kernel Logic Uses
And more APIs … Handle the system call
Memory
Untyped Memory
Insensitive Memory

---

### Table 3 (Page 8)

**Caption:** IncreasedcomplexitiesinsomeLinuxcomponents Table4:SelectAPIsfortaskschedulerinjection.Scheduler
representsataskscheduler,andeachCPU’slocalrunqueue
Linux EarlyVersion LatestVersion
Components (2.1.23,1997) (6.12.0,2024) isrepresentedbyRunQueue.
Taskscheduler 1.6KLoC 27.2KLoC 17× APIs Descriptions
Slaballocator 1.6KLoC 8.7KLoC 6×
Scheduler::enqueue(&self, task) Enqueueatask
Frameallocator 1.2KLoC 7.1KLoC 6×
Scheduler::local_rq_with(&self, Accesstothelocalrun
closure) queuewithaclosure
RunQueue::update_curr(&mut self) Updatecurrenttask
4.4 SafePolicyInjection RunQueue::pick_next(&mut self) Pickthenexttask
RunQueue::dequeue_curr(&mut self) Removethecurrenttask
One’sconfidenceinthecorrectnessofanysafeabstraction
ultimatelyhingesonthesizeandcomplexityofitsTCB.In
this section,we explain how to contain OSTD—even if its Table 5: Select APIs for frame allocator injection. The
implementationadoptsincreasinglysophisticatedstrategies
FrameAlloctraitabstractsanyinjectableframeallocator.
andpoliciesovertime. APIs Descriptions
Specifically,OSTDconsistsofthefollowingcomponents, FrameAlloc::alloc(&self, layout) Allocateframes
eachofwhichmakesdecisionsbasedonparticularstrategies FrameAlloc::dealloc(&self, addr, size) Deallocateframes
or policies: (1) Task scheduler determines which task to FrameAlloc::add_free_memory(&self, Addarangeof
addr, size) usableframes
runnext,(2)Frameallocatordecideshowtoallocatelarge
chunks ofmemory,and(3) Slaballocator decides how to
allocatesmallerchunksofmemory.Thesecomponentscan
itovertotheschedulerviatheenqueuemethod.
growsignificantlywhenequippedwithadvancedfeatures.For
WerequireschedulerstobeSMP-friendlybykeepingper-
instance,theircounterpartsinLinuxhavegrowninsizeand
CPUrunqueues,accessiblethroughlocal_rq_with.Tore-
sophisticationovertheyears,assummarizedinTable3.
placethecurrenttask,OSTDcallspick_next,andifthecur-
Intuitively,aTCBshouldcontainonlymechanismsrather
renttaskbecomesunrunnable(e.g.,itsleeps),dequeue_curr
thanpoliciesforminimality.Wethereforeproposesafepolicy
removes itfrom the queue. Ateachscheduling event(e.g.,
injection,atechniquethatremovescomplexpoliciesfrom
sleep,yield,ortimertick), OSTD invokes update_curr to
aRustTCBwithoutcompromisingfunctionality,efficiency,
notifythescheduler,whichcanthenupdatethescheduling
orsoundness.Toapplythetechnique,adeveloperidentifies
informationaboutthecurrenttask.
componentsinsidetheTCBthatmightusecomplexstrate-
For efficiency, the scheduler API takes ownership of
giesorpolicies,thendetermineswhetheracompletepolicy
runnable tasks (Arc<Task>). Because the task objects are
implementationcanbewritteninsafeRust.Ifitcan,thede-
clonable,theycanbestoredinadvanceddatastructures(e.g.,
veloperdesignsabstractionsforacceptablepoliciesplusAPIs
red-blacktrees)ormovedbetweenCPUqueuesforloadbal-
toregisterthosepolicies,aprocesswerefertoas“injection”.
ancing. Each task may also carry custom data (Box<dyn
Althoughtheideaofsafepolicyinjectionappearssimple,
Any>) for storing scheduling attributes, making these at-
ensuringsoundnesscanbechallengingbecausethesepolicies
tributescheaplyaccessible.
affectthebehaviorsofTCBcode. Forexample,asafe-but-
The client-provided pick_next method could return an
buggyschedulercouldinadvertentlyschedulethesametask
invalid task. In particular, returning a task that is already
ontwoCPUsatonce–acatastrophicmistakeformemory
runningonanotherCPUmayleadtosevereconsequences,as
safety.Similarly,thechoiceofwhichmemorypageorslotto
runningonetaskontwoCPUscorruptsitsstack. Wemust
allocatenextdirectlyaffectsmemorysafety.Allmainstream
thuspreservethiskeyinvariant:
OSesincludeframeandslaballocatorswithintheirTCBsfor
preciselythesereasons.Therestofthissubsectiondescribes Inv.8: ATaskrunsonatmostoneCPUatanygiventime.
howweovercomesuchchallenges. To enforce this, OSTD gives each Task a private flag,
is_running, which is checked and set prior to a context
switch.Afterswitching,theprevioustaskwillhaveitsflag
4.4.1 TaskScheduler
cleared.
Ourgoalistosupportadvancedschedulers,suchasLinux’s
Completely Fair Scheduler (CFS) [5], atop OSTD. We in-
4.4.2 FrameAllocator
troducetoOSTDtwonewtraits:SchedulerandRunQueue.
TheirAPIs are summarized in Table 4. A type implement- AninjectableframeallocatorisabstractedbytheFrameAlloc
ingSchedulershouldberegisteredonceatanearlystageof trait, whose APIs are shown in Table 5. During the
kernelinitialization(whennotasksexist).Wheneveratask initialization phase, OSTD passes the information of all
becomesrunnable(e.g.,isspawnedorwoken),OSTDhands usable physical memory to the injected frame alloca-
USENIX Association 2025 USENIX Annual Technical Conference 313

<!-- PAGE 9 -->

---

### Table 6 (Page 9)

**Caption:** SelectAPIsforslaballocatorinjection.ASlabrep- UUssUeesrr e PrP rProorcocceeessssss
resentsoneormorememorypagesarrangedintofixed-size
slots,withfreeslotsrepresentedbyHeapSlot. OSTD (unsafe Rust allowed)
APIs Descriptions ASTERINAS (unsafe Rust forbidden)
Slab::new() Createanewslab Syscall & Process IPC Virtual Memory File Sockets Peripheral
Slab::alloc(&self) AllocateanewHeapSlot haf na du ll et rs Scheduling Page Cache Systems TCP UDP DD re iv vi ec re s
Slab::dealloc(&self, slot) RecycleaHeapSlot
HeapSlot::into_box(self, val) Convertintoaheapobject
User-Mode CPU Tasks Heap Untyped Peripherals’ Peripheral DMA
Registers/Traps/Mappings Memory I/O Ports & Mem Interrupts
tor(FrameAlloc::add_free_memory).Subsequently,when-
ever an OSTD client requests a new Frame (or Segment), CPU, Memory, and Core Devices Peripheral Devices
OSTD redirects the request to the injected allocator

---

### Table 6 (Page 9)

**Caption:** These TCP,UDP,Unix,andNetlink),anddevices(e.g.,VirtioBlock,
VirtioNetwork,VirtioVsock,USBcontroller,andUSBHID).
APIs perform type conversions critical to memory safety:
fromanunusedmemorypagetoaslab(Slab::new),thento Two CPU architectures are supported: x86-64 (tier-1) and
a free slot (Slab::alloc),and ultimately to a heap object RISC-V(tier-2).AllthefunctionalityiswritteninsafeRust
(HeapSlot::into_box).Withtheseabstractions,developers byleveragingOSTD’sAPIs.ASTERINAShasbeenunderde-
velopmentforthreeyears(seeFigure7).Therepositoryof
canimplementslabcachesandtheslaballocatorinASTERI-
NASusingonlysafeRust.
ASTERINASandOSTDisopen-sourced[1,2],containsover
100KlinesofRustcontributedbyover50individuals.
Theseabstractionsmaintainsomekeyinvariants.Forex-
ample,a Slab owns its underlying pages,so dropping the TowardssmallerTCB.InpursuitofasmallerTCB,ASTER-
Slab should free those pages – unless some slots are still INAS(ratherthanOSTD)implementsmuchoftheOSinfras-
occupiedbyactiveobjects.Toavoiduse-after-free,eachSlab tructure that Linux considers part of its core. Forinstance,
tracksthenumberofactiveHeapSlotsitspawned.Apanicis ASTERINAS manages all interrupt bottom halves, such as
triggeredifaSlabisdroppedwhileanyslotremainsactive: softirq,tasklets,andworkqueues,byusinganinterrupthan-
314 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 10 -->
dlinghookprovidedbyOSTD.OSTDenforces“atomicmode” BoththeLinuxandASTERINASkernelsaretestedwithin
topreventclient-providedcallbacksfromsleepingininterrupt QEMUvirtualmachines(VMs)configuredasfollows:SMP
context.ASTERINASalsomaintainssystemtime,monotonic setto 1,machine type setto q35 withthe kernelIRQ chip
time,andwallclocksbyregisteringtimerinterruptsandread- in split mode, CPU specified as Icelake-Server, PCID dis-
ingthetimestampcounter(TSC)throughOSTD. abled,andx2APICandKVMenabled.EachVMisattached
ASTERINAStakesadvantageofOSTD’ssafepolicyinjec- withavirtio-blkdevice(havingasinglequeuewithalength
tionfeature.ItincorporatesaLinux-styletaskschedulerwith of64)andavirtio-netdevice(atapdevicewithvhostsup-
multipleschedulingclasses—includingareal-timescheduler portenabled),whichwillbeusedforblockandnetworkI/O
andarudimentaryCFS[5].ASTERINASprovidesanefficient benchmarks,respectively.
and scalable buddy system frame allocator, with per-CPU
caching.ASTERINASalsofeaturesaslaballocatorfollowing
6.1.1 Micro-benchmarks
theoriginaldesign[14].Ourprimaryfocushasbeenestablish-
ingtheinjectionmechanismratherthanextensivelyrefining We run LMbench [46], a series of system call-intensive
each scheduling or allocation policy; we plan to continue microbenchmarks. Specifically,the benchmarks are classi-
improvingthesecomponentsforgreatermaturity. fied into five categories: process-related (Proc), memory-
Performanceoptimization.Manyperformancebottlenecks related(Mem),Inter-processcommunication-related(IPC),
inASTERINASandOSTDhavebeenidentifiedandaddressed. filesystem-related (FS), and network-related benchmarks
Due to space constraints,we cannot cover every optimiza- (Net). The last column (Norm) of Table 7 shows the nor-
tionindetail.Inmanyinstances,wehaveadaptedstrategies malizedperformance—forthroughputitshowsresultsofAs-
fromLinux’soptimizedCimplementationstoalignwiththe terinas/Linux;forlatencyitshowsresultsofLinux/Asterinas—
framekernelphilosophyandtheconstraintsofsafeRust. andhencehigherresultssuggestbetterperformanceofAS-
One optimization in ASTERINAS is a pooling mecha- TERINAS. ASTERINAS is evaluated with IOMMU enabled
nismforDMA-ablememoryregions(akintopersistentmap- and all reported results are averaged over ten runs of the
ping [61]), which may be requested frequently by device benchmarks.
drivers.ThisapproachminimizestheneedforDMAmapping AsshowninTable7,thegeometricmeanofthenormalized
setup,requiringitonlyduringinitialization,therebypreserv- performanceis1.08,whichmeansASTERINASslightlyout-
ingIOTLBentriesandenhancingthehitratesforIOMMU. performsLinuxinmorebenchmarks.Thisresultsuggeststhat
Incontrast,adynamicmechanismwouldnecessitatefrequent ASTERINASiscomparabletoLinuxinperformance,butdoes
unmaps,leadingtoIOTLBinvalidationandasubsequentper- notnecessarilymeanASTERINASisbetteroptimized.Asa
formancedecline. newlydevelopedRustkernel,ASTERINASmissessomeofthe
Thusfar,ouroptimizationeffortshavebeenconcentrated advancedfeaturesandconfigurationsinLinux.Forexample,
onsingle-coresystems.Ongoingworkisfocusedonimprov- inthenetworkTCPtests,ASTERINASusesthesmoltcp[22]
ingSMPscalabilitythroughtheuseofSMP-friendlylocks library,whichlackscongestioncontrol,enablingTCPtooper-
(e.g.,RCU[45],MCSlocks[35])andtheapplicationofmore ateatfullspeedandresultinginfasterperformancecompared
fine-grainedlockingmechanisms.Inthispaper,ourevaluation toLinux.IntheFS-relatedopenandstattests,Linuxemploys
comparesASTERINASdirectlywithLinuxinasingle-coreen- RCU-walktoachievefasterfilenamelookup,anoptimization
vironment,withacomprehensivemulti-coreanalysisplanned notimplementedinASTERINAS.
forfuturework.
6.1.2 Macro-benchmarks
6 Evaluation
We evaluate ASTERINAS’s performance with popular I/O-
intensive applications, including Nginx (1.26.2), Redis
6.1 PerformanceEvaluation
(7.0.15),andSQLite(3.46.1).TheresultsinFigure5report
We evaluate the performance of ASTERINAS. The experi-
ASTERINAS’sperformancewithIOMMUenabled(default)
anddisabled(forcomparison).
mentsareperformedonamachinewithanInteli7-10700pro-
cessor,32GBofmemory,andanIntelSSDPEKNW512GB • Nginx. We evaluate the throughput of Nginx using
solidstatedrive.Thesystemsoftwareonthemachineincludes ApacheBench[26]withaconcurrencylevelof32andatotal
Ubuntu22.04(Linuxversion6.8.0)andQEMU9.1.0. of200,000requests.TheresultsshowninFigure5(a)indi-
For comparison with ASTERINAS,we use Linux kernel catethatthethroughputofNginxishigheronASTERINAS
version 5.15 as the baseline. Some Linux features that (22,912rps)thanLinux(19,227rps)whentherequestedfile
are missing in ASTERINAS, including CPU mitigations size is 4096 bytes (19% higher). When the file size is 64
(mitigations=off)andhugepages(hugepages=0),aredis- KiB,ASTERINAS’sthroughputdropsto9,234RPS,whichis
abledtoensurefairness.WithoutdisablingCPUmitigations, closetoLinux’sresult.ThisdropmayhappenbecauseAS-
Linux’sperformancewouldbeaffectedconsiderably. TERINAS’ssendfileimplementationislessoptimized—it
USENIX Association 2025 USENIX Annual Technical Conference 315

<!-- PAGE 11 -->
·104 ·105
Linux Asterinas Asterinas-no-IOMMU Linux Asterinas Asterinas-no-IOMMU 4 Linux Asterinas Asterinas-no-IOMMU
3
2 3
2
2
1
1 1
0 0 0
4KB 8KB 16KB 32KB 64KB SET GET LPUSH LPOP LRANGE600 120 200 230 400 410
Filesize Operation TestNumber
(a) Nginx (b) Redis (c) SQLite

---

### Table 7 (Page 11)

**Caption:** Systemcall-intensiveLMbenchmicrobenchmarks. Table8:OverheadduetoOSTD’ssafetymechanism.
Command Unit Linux Asterinas Norm.1 CPUCycles
Sourcesof
lat_syscall null µs 0.050 0.066±0.001 0.76 Operations
lat_ctx 18 µs 0.826 0.829±0.019 1.00 SafetyOverheads Overhead/Total
Proc lat_proc fork µs 59.20 57.46±0.721 1.03
Segment::read_bytes(4KB) Boundarycheck 3/125(2.4%)
lat_proc exec µs 204.8 174.4±2.156 1.17
lat_proc shell µs 319.3 294.3±1.915 1.08 Segment::write_bytes(4KB) Boundarycheck 2/239(0.8%)
lat_pagefault µs 0.109 0.100±0.002 1.09 IoMem::read_once(4bytes) Boundarycheck 170/10988(1.5%)
Mem lat_mmap 4m µs 19.4 16.80±0.422 1.15 IoMem::write_once(4bytes) Boundarycheck 166/10666(1.6%)
bw_mmap2256m MB/s 15405 13197±186.7 0.86 KernelStack::new Guardpagecreation 25/2950(0.8%)
lat_pipe µs 1.826 1.881±0.009 0.97 Task::yield_now Runningflagcheck 1/167(0.6%)
bw_pipe MB/s 11133 14664±1073 1.32
FrameAlloc::alloc(1frame) Ownershipcheck 12/180(6.7%)
IPC lat_fifo µs 1.825 1.938±0.008 0.94
lat_unix µs 2.677 2.493±0.023 1.07 Box::new(48bytes) Ownershipcheck 1/148(0.7%)
bw_unix MB/s 7875 14183±598.2 1.80
lat_syscall open µs 0.611 0.740±0.020 0.83
lat_syscall read µs 0.081 0.088±0.002 0.92
lat_syscall write µs 0.065 0.080±0.003 0.81 withourLMbenchfindings,whereASTERINASoutperforms
lat_syscall stat µs 0.299 0.400±0.009 0.75
lat_syscall fstat µs 0.263 0.231±0.004 1.14 Linuxforsmallerpacketsizes,astheRedisbenchmarkin-
FS bw_file_rd3512m MB/s 10238 9198±44.25 0.90 volvessmallmessagesizesinitsoperations.Thegeometric
lmdd(Ramfs->Ramfs) MB/s 3219 2973±18.60 0.92
lmdd(Ramfs->Ext2) MB/s 2490 2612±57.08 1.05 meanofallthenormalizedperformanceresultsis1.31.
lmdd(Ext2->Ramfs) MB/s 3453 2962±30.77 0.86
lmdd(Ext2->Ext2) MB/s 2017 2626±68.94 1.30 • SQLite.WeutilizeSQLite’sspeedtest1[51]asthebench-
lat_udp µs 3.801 2.427±0.009 1.57 marking tool. In the test,we set the base size to 1000 to
Net:
lat_tcp µs 5.326 2.725±0.016 1.95
Loop- ensuredataiswrittentothedevice(defaultis100)andrun
bw_tcp 128 MB/s 280.0 356.5±78.94 1.27
back
bw_tcp 64k MB/s 6216 7647±321.5 1.23 the tests on an Ext2 mount over a virtio-blk device. Due
lat_udp µs 15.03 11.49±0.139 1.31
tospacelimits,weonlyshowrepresentativeresultsinFig-
Net: lat_tcp µs 16.75 12.94±0.135 1.29
VirtIO bw_tcp 128 MB/s 328.7 333.2±5.141 1.01 ure5(c),whosetestnumbersare120(500000unorderedIN-
bw_tcp 64k MB/s 1151 1116±15.05 0.97
SERTSwithoneindex/PK),200(VACUUM),230(100000
Mean 1.08
UPDATES,numericBETWEEN,indexed),400(700000RE-
1Normalizedperformance.Forthroughput,useAsterinas/Linux;forlatency,useLinux/
Asterinas.Thehigherthebetter. PLACEopsonanIPK),and410(700000SELECTSonan
2Withmmap_only.
IPK).ThecompleteresultsareshowninAppendixC.The
3Withio_only.
geometricmeanofallthenormalizedperformances(Linux/
requiresanextracopytoanintermediatebuffer.Forsmall ASTERINAS)is0.85.
files(4KiB),ASTERINAS performsbetterthan Linuxbe-
Inallthesetests,ASTERINASperformsworsethanLinux.
causeitlackscongestioncontrol(usingthesmoltcpcrate).
TheVacuumtest(200)showstheworstcase,reachingonly
However,asthefilesizeincreases,theoverheadofredun-
72%ofLinux’sperformancewithIOMMUenabled.Once
dantcopyingoutweighsthisadvantage,causingASTERINAS
theIOMMUisdisabled,theratiowillbecome77%.Toun-
’sperformancetofallbehindLinux. Thegeometricmean
derstandtherootcausesofVacuumtest,weusedStrace[58]
ofallthenormalizedperformances(ASTERINAS/Linux)is
forperformancediagnosis.TheanalysisrevealedthatVac-
1.17.
uum frequently makes pwrite64 calls for writing 4-byte
• Redis. We use the official Redis benchmark tool [53], data. When disabling the SQLite journal,pwrite64 with
whichmeasuresperformancebyexecutingaseriesofRedis smalldatawritesdisappears,andASTERINAS’performance
commandsandrecordingthethroughput.Figure5(b)shows increases to 80% and 83% of Linux’s performance with
asubsetofrepresentativecommands,andthecompletere- IOMMUenabledanddisabled,respectively.Thisanalysis
sultscanbefoundinAppendixB.Theresultsindicatethat shows that ASTERINAS could benefit from optimization
ASTERINASoutperformsLinux.Forinstance,thethrough- for both pwrite64 operations with small data writes and
putforGEToperationonASTERINASis218,670rps,40.2% IOMMU.
highercomparedto155,994rpsonLinux.Thisresultaligns
316 2025 USENIX Annual Technical Conference USENIX Association
)spr(tuphguorhT )spr(tuphguorhT
)s(ycnetaL

<!-- PAGE 12 -->
Dynamicmapping Pooling-staticmapping Rust,cratesserveastheprimaryunitsfororganizinganddis-
tributingcode,withnoadditionalisolationmechanismswithin
4,000 1,000
a crate. Consequently,a crate’s interface naturally forms a
2,000 500 trustboundary.Soweconsideracrateeitherbelongstothe
TCB,implyingitmustbetrustedforsecurity,orisexcluded
0 0
fromtheTCB,indicatingitissecuredbytheRustcompiler.
SeqRead SeqWrite 128 65536
Weadheretothefollowingrulestodeterminewhetheracrate
Operation MessageSize
iswithintherun-timeTCBornot:
(a) Blockdevicebandwidth (b) Networkdevicebandwidth
• Rule1:TheRusttoolchainistrusted.Consequently,crates

---

### Table 8 (Page 12)

**Caption:** The"Allocateframe"test,whichisrelatedtothe ingthenumberofcrateswouldbetoosimplisticandinaccu-
Frame allocator injection,exhibits the highest overhead at rate. Therefore,a more refinedmetric is needed. However,
6.7%,whiletheoverheadofallothertestsremainsbelow3%. directly comparing lines of code across crates is not ideal,
as notallcode within a crate is necessarilyutilizedduring
6.1.4 IOMMUOptimization runtime.Thisisespeciallytrueforthird-partydependencies,
whereoftenonlyasmallfractionofthecodeisactuallyused
OneoptimizationofIOMMUusingthepoolingmechanism atruntime.
leadstoasignificantperformancegain.AsshowninFigure5, Toaddressthis,weintroduceametriccalledLinkedCode
theresultsindicatethatASTERINASdoesnotintroducesignif- Size(LCS),whichmeasuresthenumberoflinesofcodethat
icantoverheadforNginx,Redis,andSQLite(inmostcases). areultimatelycompiledandlinkedduringtheOSbuild.
Both Nginx and Redis show almost no overhead,with the WeleveragetheLLVMtoolchain[42]toestimatetheLCS
largestoverheadobservedintheSPOPtestofRedisat2.3%. foreachOS.Specifically,wemeasurethenumberofsource
However,SQLiteexhibitshigheroverheadinsomecases codelinesthathavecorrespondingstatementsinthegenerated
(8.3%),primarilyduetotheincompletepoolingmechanismin LLVMIRsafterlink-timeoptimization.Thecontentofthe
theblockdevicedrivercomparedtothenetworkdevicedriver. LLVMIRisclosertothatofabinaryfile,primarilyretaining

---

### Table 9 (Page 12)

**Caption:** ,therelativeTCBsizeof
ASTERINAS is a mere 14.0%,whichis notably lowerthan
Inthissection,weevaluatethecurrentTCBsizeofASTERI-
that of other Rust-based OSes. While some OSes,such as
NASandestimateitsgrowthasthecodebaseevolves.
RedLeaf,enforce restrictions thatpermitonly safe Rustin
specificcrates,theystilldependonnumerousself-maintained
6.2.1 TCBComparison cratesthatutilizeunsafe,leadingtoasubstantialportionof
theircodebeingpartoftheTCB(i.e.,66.1%).
ToassesstheefficacyofASTERINAS’simplementationofthe
TockOS,beinganembeddedOS,isrelativelylightweight,
minimalityprinciple,wecomparetheTCBsizeofASTERI-
and thus its TCB size is slightly better than the other two.
NASwithRedLeaf[49],Theseus[16],andTock[38].
However,itsTCBsize(i.e.,43.8%)isstillmorethandouble
Methodology. We employ a crate-level classification ap- ofASTERINAS.Theseresultsclearlyunderscoretheeffective-
proachtoevaluatetherun-timeTCBsofRust-basedOSes.In nessoftheminimalityprinciplethatweadhereto.
USENIX Association 2025 USENIX Annual Technical Conference 317
s/BM s/BM

<!-- PAGE 13 -->
Miri KernMiri

---

### Table 9 (Page 13)

**Caption:** ComparisonofTCBsize
RustMIR
RedLeaf Theseus Tock1 Asterinas
Total(LoC) 25992 70468 6628 75285 Interpreter Core Shims KernMiriShims
TCB(LoC) 17182 43978 2903 10571
RelativeTCB 66.1% 62.4% 43.8% 14.0%
PhysicalMemory Simulation
1Tockimplementationofboardnrf52840dk. NativeAddressManagement
Paging System
300
OSTD (TCB)
Asterinas (non-TCB) Internal MemoryOperations UBCheckers
200

---

### Table 10 (Page 13)

**Caption:** CoverageandefficiencyofKERNMIRIonOSTD.
0
2022-07 2023-01 2023-07 2024-01 2024-07 2025-01 2025-07 2026-01 2026-07 2027-01
Date Lines Unsafe Execution
Modules #Tests

---

### Table 34 (Page 13)

**Caption:** 931/1032 (90%) 46/46 (100%) 1.23s 34.83s
io 29 358/371 (97%) 23/23 (100%) 0.16s 3.12s
ASTERINAShasbeenunderdevelopmentforthreeyears.We
vm_space 17 662/672 (99%) 10/10 (100%) 0.28s 6.95s
analyzeandvisualizethegrowthofitscodebase(inKLoC). All 134 3535/3809(93%) 145/145(100%) 2.18s 50.50s
As shown in Figure 7, ASTERINAS (non-TCB) has experi-
encedsignificantgrowth,whileOSTD(TCB)hasmaintained executeseachunittestofOSTDviainterpretation.Assuch,
aslower,steadierexpansion.Curvefittingindicatesthatthe the coverage of KERNMIRI depends on the unit test cases
TCB portion of the kernel will continue to grow in a con- thathavebeendevelopedforOSTD.
trolled manner. This aligns with prior research on Linux
codebase development [27,57],which suggests that while
6.3.1 CoverageofKERNMIRI
overallcodebasesgrowsuper-linearlywithincreasingcom-
plexity,corekernelfunctionality—excludingdrivers—grows WeprimarilyuseKERNMIRItotestandvalidatethemmmod-
sub-linearly[34]. uleofOSTD,whichiscloselyrelatedtomemorysafety.This
modulealsocontainsthemajorityofunsafecodeinOSTD.

---

### Table 10 (Page 13)

**Caption:** summarizesthemeasuredmetricsforeachsubmod-
6.3 SafetyEvaluation
uleofmmmoduleseparately,includingthecoverageoflines
ToevaluatethesoundnessofOSTD,wedevelopatestingtool ofcode(ColumnLine),coverageofunsafeblocks(Column
named KERNMIRI. This toolextends the officialRustUB Unsafe)andinterpretedexecutiontimecomparedtonative
detectiontool,Miri[48],tosupportcoreOSconceptssuchas execution(ColumnExecution).
physicalmemory,pagetables,etc.Theoverallarchitectureof Theresultssuggestthat,withintotal134unittests,KERN-
KERNMIRIisdepictedinFigure8.ItretainsMiri’soriginal MIRIcoversallinstancesofunsafecodeandover90%on
UB detection logic (represented by grey boxes and lines) average of lines in all submodules. This confirms that the
whileintroducinganadditional1,200LoCtoimplementnew majority ofthe OSTD’s memory operations is free ofUBs.
components(indicatedbygreenboxesandlines). Furthermore,thefewdetectedinstancesofUBhavebeenad-
AsillustratedinFigure8,KERNMIRI enhancesMiri by dressed,withadetaileddiscussionprovidedinSection6.3.2.
simulatingphysicalmemoryandimplementingabasicpaging Inaddition,asshowninthelastcolumnofTable10,KERN-
system.TheseimprovementsenableKERNMIRItoaccurately MIRI’sinterpretedexecutiontakesapproximately25times
interpret OS operations that demand fine-grained memory longerthannormalexecution.Whilesignificantlyhigher,this
management. Moreover, KERNMIRI introduces additional overheadisreasonableasaone-timecostforsoundnesseval-
shimstosynchronizetheOSstate,whichcanbeleveragedto uation.Thus,weconcludethatKERNMIRIisapracticaland
directKERNMIRItoactivateapagetableataspecificaddress effectivetoolforvalidatingthesoundnessofRust-basedop-
ortoinformKERNMIRIofchangesinthestateofaphysical eratingsystems.
page,suchastransitionsbetweentypedanduntypedstates.
KERNMIRI interprets the execution of OSTD and all its
6.3.2 CaseStudies
test cases. Following the workflow of OSTD’s unit testing,
KERNMIRIfirstinterpretstheinitializationphaseofOSTD KERNMIRIhashelpedusdetectseveralUBsthatwewould
to synchronize the system’s initial memory state,and then not be able to catch using other methods,significantly im-
318 2025 USENIX Annual Technical Conference USENIX Association
CoLK

<!-- PAGE 14 -->
/// Overview: 1 and 2 execute concurrently with 2 executing first. This Intra-kernel privileged separation. Various mechanisms
/// allows 1 to exchange successfully, leading to a race condition in
/// subsequent metadata modifications. havebeenproposedtoachieveprivilegeseparationwithinthe
kernel.PerspicuOS[20]enforcesseparationusingpagetable
impl<M: FrameMeta> Frame<M> {
pub fn from_unused(paddr: Paddr, metadata: M) -> Self { writeprotectionandstaticanalysis.RustyHermit-MPK[59],
...
1 ref_count.compare_exchange(0, 1, Acquire, Relaxed).expect(...); CubicleOS[56],andKDPM[36]employIntelMPKforiso-
// Modify metadata.
} lation.LightweightVirtualizedDomains[50]achievesepara-
}
tionthroughEPTandVMFUNC.RedLeaf[49],Tock[38],
impl<M: FrameMeta> Drop for Frame<M> { andTheseus[16]utilizeRust’ssafetyfeaturestocreateanew
fn drop(&mut self) {
2 let last_ref_cnt = self.ref_count().fetch_sub(1, Release); privilegelevelwithinthekernel.ASTERINASachievesboth
if last_ref_cnt == 1 {// Modify metadata.}
} soundnessandminimalityofintra-kernelprivilegeseparation
}
througharedefinitionoftheessentialTCBfunctions.
(a) DataRaceUB SchedulerInjection.ghOSt[32]modifiesLinuxtodelegate
schedulingtouserspace,incurringnon-trivialoverhead,while
/// Overview: The reference to the heap arrayis converted into a const
/// pointer for its first time pointertransition, yet the heap region Enoki[47]adaptsghOSt’sarchitecturebutmovesscheduler
/// will be mutated later whichresults in mutability UB.
backtothekernel.Incontrast,ASTERINASoffers(i)asmaller
pub unsafe fninit() {
static mut HEAP_SPACE: InitHeapSpace= InitHeapSpace([0; HEAP_SIZE]); TCB—ghOStreliesonC-basedrun-queues,andEnokican’t
HEAP_ALLOCATOR.init(HEAP_SPACE.0.as_ptr(), HEAP_SIZE);
} catchallsemanticbugs—and(ii)moreflexibleAPIs,asEnoki
read-onlytransition
schedulersmustcoordinatewithLinuxtoavoidinconsisten-
(b) MutabilityUB
cieswhenmanagingrun-queues,limitingindependence.

---

### Table 11 (Page 17)

**Caption:** displays the complete results from testing Redis
evolution. SoftwareEvolutionandFeedback: Theory usingtheredis-benchmark.Theleftcolumnlistsalltheoper-
andPractice,9:181–205,2006. ationsconductedinthebenchmark,whilethethreecolumns
322 2025 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 18 -->
ontherightpresentperformancemetricsforLinux,ASTER- Num. TestName Linux Aster. Aster.no
(s) (s) IOMMU(s)
INAS,andASTERINASwithoutIOMMU,respectively.The 100 500000INSERTsintotablewith 0.27 0.33 0.32
performance metrics are measured in requests per second noindex
110 500000orderedINSERTSwithone 0.43 0.49 0.49
(rps). index/PK
120 500000unorderedINSERTSwith 0.88 1.00 1.00
oneindex/PK
130 25 SELECTS, numeric BE- 0.40 0.45 0.44
TWEEN,unindexed
140 10SELECTS,LIKE,unindexed 0.61 0.71 0.73
142 10SELECTSw/ORDERBY,unin- 1.17 1.35 1.34
dexed
145 10SELECTSw/ORDERBYand 0.49 0.57 0.56
LIMIT,unindexed
Operation Linux(rps) Asterinas(rps) Asterinas 150 CREATEINDEXfivetimes 0.95 1.16 1.13
noIOMMU(rps) 160 100000 SELECTS,numeric BE- 1.74 2.02 2.03
PING_INLINE 151022.44 213341.84 211694.22 TWEEN,indexed
PING_MBULK 157978.9 220975.64 218040.66 161 100000 SELECTS,numeric BE- 1.75 2.02 2.02
TWEEN,PK
SET 153390.59 211647.77 210302.41
170 100000 SELECTS, text BE- 1.72 2.06 2.03
GET 155994.34 218670.04 219300.26
TWEEN,indexed
INCR 152132.93 219217.17 219302.27 180 500000 INSERTS with three in- 2.14 2.41 2.42
LPUSH 149886.75 211691.68 211960.12 dexes
RPUSH 150504.81 214605.21 214053.79 190 DELETEandREFILLonetable 2.09 2.38 2.38
LPOP 148347.63 209365.11 209308.7 200 VACUUM 1.59 2.21 2.07
210 ALTERTABLEADDCOLUMN, 0.04 0.04 0.04
RPOP 150713.57 210426.48 210138.93
andquery
SADD 156514.14 217682.08 217877.7 230 100000 UPDATES,numeric BE- 1.81 2.11 2.08
HSET 152276.36 209336.32 211663.65 TWEEN,indexed
SPOP 157350.85 217016.38 221988.13 240 500000 UPDATES ofindividual 1.34 1.58 1.55
ZADD 149385.73 206069.24 207479.97 rows
250 One big UPDATE of the whole 0.21 0.26 0.24
ZPOPMIN 158360.84 219783.59 221895.17
500000-rowtable
LRANGE_100 92696.06 114471.67 113062.24 260 Queryaddedcolumnafterfilling 0.02 0.02 0.02
LRANGE_300 39268.41 39732.19 39629.18 270 100000 DELETEs,numeric BE- 2.26 2.63 2.58
LRANGE_500 27429.67 27843.41 27338.37 TWEEN,indexed
LRANGE_600 23876.49 23649.05 23674.88 280 500000 DELETEs of individual 2.19 2.6 2.58
rows
MSET(10keys) 125746.68 160040.56 157920.17
290 Refilltwo500000-rowtablesusing 3.85 4.31 4.22
REPLACE
300 Refill a 500000-row table using 2.20 2.51 2.48

---

### Table 11 (Page 18)

**Caption:** Completeresultsofredis-benchmark.
(b&1)==(a&1)
310 100000four-waysjoins 3.60 4.27 4.25
320 subqueryinresultset 7.14 8.3 8.35
400 700000REPLACEopsonanIPK 1.44 1.57 1.58
410 700000SELECTSonanIPK 2.25 3.06 3.05
500 700000REPLACEonTEXTPK 1.66 1.82 1.85
510 700000SELECTSonaTEXTPK 2.56 3.4 3.41
520 700000SELECTDISTINCT 0.57 0.62 0.64
980 PRAGMAintegrity_check 3.33 3.95 3.97
990 ANALYZE 0.20 0.22 0.22
TOTAL 52.88 62.44 62.07

---

### Table 12 (Page 18)

**Caption:** CompleteresultsofSQLite.
C CompleteresultsforSQLitebenchmark

---

