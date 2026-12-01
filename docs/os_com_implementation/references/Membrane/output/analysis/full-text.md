# Extracted Text

<!-- PAGE 1 -->
Membrane: Operating System Support for
Restartable File Systems
SWAMINATHANSUNDARARAMAN,SRIRAMSUBRAMANIAN,ABHISHEK
RAJIMWALE,ANDREAC.ARPACI-DUSSEAU,REMZIH.ARPACI-DUSSEAU,
andMICHAELM.SWIFT
UniversityofWisconsin-Madison
We introduce Membrane, a set of changes to the operating system to support restartable file
systems.Membraneallowsanoperatingsystemtotolerateabroadclassoffilesystemfailures,
and does so while remaining transparent to running applications; upon failure, the file system
restarts,itsstateisrestored,andpendingapplicationrequestsareservicedasifnofailurehad
occurred.Membraneprovidestransparentrecoverythroughalightweightloggingandcheckpoint
infrastructure,andincludesnoveltechniquestoimproveperformanceandcorrectnessofitsfault- 11
anticipationandrecoverymachinery.WetestedMembranewithext2,ext3,andVFAT.Through
experimentation,weshowthatMembraneinduceslittleperformanceoverheadandcantolerate
awiderangeoffilesystemcrashes.Morecritically,Membranedoessowithlittleornochangeto
existingfilesystems,thusimprovingrobustnesstocrasheswithoutmandatingintrusivechanges
toexistingfile-systemcode.
CategoriesandSubjectDescriptors:D.4.5[OperatingSystems]:Reliability—Fault-tolerance
GeneralTerms:Design,Algorithms,Reliability
AdditionalKeyWordsandPhrases:Checkpointing,restartability,faultrecovery,filesystems
ACMReferenceFormat:
Sundararaman, S., Subramanian, S., Rajimwale, A., Arpaci-Dusseau, A. C., Arpaci-Dusseau, R.
H.,andSwift,M.M.2010.Membrane:OperatingSystemSupportforRestartableFileSystems.
ACMTrans.Storage6,3,Article11(September2010),30pages.
DOI=10.1145/1837915.1837919 http://doi.acm.org/10.1145/1837915.1837919
AnearlierversionofthispaperappearedintheProceedingsofthe8thFileandStorageTechnologies
Conference(FAST).
This material is based upon work supported by the National Science Foundation under grants
CCF-0621487, CNS-0509474, CNS-0834392, CCF-811697, CCF-0811697, CCF-0937959, as well
as by generous donations from NetApp, Sun Microsystems, and Google. Any opinions, findings,
andconclusionsorrecommendationsexpressedinthismaterialarethoseoftheauthorsanddo
notnecessarilyreflecttheviewsofNSForotherinstitutions.
Contactauthor’semailaddress:S.Sundararaman;email:swami@cs.wisc.edu.
Permissiontomakedigitalorhardcopiesofpartorallofthisworkforpersonalorclassroomuse
isgrantedwithoutfeeprovidedthatcopiesarenotmadeordistributedforprofitorcommercial
advantageandthatcopiesshowthisnoticeonthefirstpageorinitialscreenofadisplayalong
withthefullcitation.CopyrightsforcomponentsofthisworkownedbyothersthanACMmustbe
honored.Abstractingwithcreditispermitted.Tocopyotherwise,torepublish,topostonservers,
toredistributetolists,ortouseanycomponentofthisworkinotherworksrequirespriorspecific
permissionand/orafee.PermissionsmayberequestedfromPublicationsDept.,ACM,Inc.,2Penn
Plaza,Suite701,NewYork,NY10121-0701USA,fax+1(212)869-0481,orpermissions@acm.org.
(cid:2)C 2010ACM1553-3077/2010/09-ART11$10.00
DOI10.1145/1837915.1837919 http://doi.acm.org/10.1145/1837915.1837919
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 2 -->
11:2 • S.Sundararamanetal.

## 1. INTRODUCTION
Operatingsystemscrash.Whetherduetosoftwarebugs[Engleretal.2001]or
hardware bit-flips [Milojicic et al. 2000], the reality is clear: large code bases
arebrittle,andthesmallestprobleminsoftwareimplementationorhardware
environmentcanleadtheentiremonolithicoperatingsystemtofail.
Recent research has made great headway in operating-system crash toler-
ance, particularly in surviving device driver failures [Erlingsson et al. 2006;
Fraser et al. 2004; Herder et al. 2006; Herder et al. 2007; LeVasseur et al.
2004; Swift et al. 2003, 2004; Williams et al. 2008; Zhou et al. 2006. Many of
theseapproachesachievesomeleveloffaulttolerancebybuildingahardwall
aroundOSsubsystemsusingaddress-space-basedisolationandmicrorebooting
[CandeaandFox2003;Candeaetal.2004]saiddriversuponfaultdetection.For
example,Nooks(andfollow-onworkwithShadowDrivers)encapsulatedevice
drivers in their own protection domain, thus making it challenging for errant
driver code to overwrite data in other parts of the kernel [Swift et al. 2003;
Swiftetal.2004].Otherapproachesaresimilar,usingvariantsofmicrokernel-
basedarchitectures[Davidetal.2008;Herderetal.2006;Williamsetal.2008]
orvirtualmachines[Fraseretal.2004;LeVasseuretal.2004]toisolatedrivers
fromthekernel.
DevicedriversarenottheonlyOSsubsystem,noraretheynecessarilywhere
themostimportantbugsreside.Manyrecentstudieshaveshownthatfilesys-
tems contain a large number of bugs [Chou et al. 2001; Engler et al. 2001;
Gunawi et al. 2008; Prabhakaran et al. 2005; Yang et al. 2006; Yang et al.
2004]. Perhaps this is not surprising, as file systems are one of the largest
and most complex code bases in the kernel; for example, modern file systems
such as Sun’s Zettabyte File System (ZFS) [Bonwick and Moore 2007]; SGI’s
XFS[Sweeneyetal.1996];andoldercodebasessuchasSun’sUFS[McVoyand
Kleiman 1991] contain nearly 100,000 lines of code [Schrock 2005]. Further,
file systems are still under active development, and new ones are introduced
quite frequently. For example, Linux has many established file systems, in-
cluding ext2 [Ts’o 2001]; ext3 [Ts’o and Tweedie 2002]; reiserfs [Reiser 2004],
and still there is great interest in next-generation file systems such as Linux
ext4 [Mathur et al. 2007] and btrfs [Wikipedia 2009]. Thus, file systems are
large,complex,andunderdevelopment,theperfectstormfornumerousbugsto
arise.
Because of the likely presence of flaws in their implementation, it is criti-
caltoconsiderhowtorecoverfromfilesystemcrashesaswell.Unfortunately,
we cannot directly apply previous work from the device-driver literature to
improving file-system fault recovery. File systems, unlike device drivers, are
extremely stateful, as they manage vast amounts of both in-memory and per-
sistent data; making matters worse is the fact that file systems spread such
state across many parts of the kernel, including the page cache, dynamically-
allocatedmemory,andsoforth.On-diskstateofthefilesystemalsoneedstobe
consistentuponrestarttoavoidanydamagetothestoreddata.Thus,whena
filesystemcrashes,agreatdealmorecareisrequiredtorecoverwhilekeeping
therestoftheOSintact.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 3 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:3
In this article, we introduce Membrane, an operating system framework to
supportlightweight,statefulrecoveryfromfilesystemcrashes.Duringnormal
operation, Membrane logs file system operations, tracks file system objects,
andperiodicallyperformslightweightcheckpointsoffilesystemstate.Ifafile
system crash occurs, Membrane parks pending requests, cleans up existing
state,restartsthefilesystemfromthemostrecentcheckpoint,andreplaysthe
in-memory operation log to restore the state of the file system. Once finished
withrecovery,Membranebeginstoserviceapplicationrequestsagain;applica-
tionsareunawareofthecrashandrestart,exceptforasmallperformanceblip
duringrecovery.
Membrane achieves its performance and robustness through the applica-
tion of a number of novel mechanisms. For example, a generic checkpointing
mechanism enables low-cost snapshots of file system-state that serve as re-
covery points after a crash with minimal support from existing file systems.
A page–stealing technique greatly reduces logging overheads of write opera-
tions, which would otherwise increase time and space overheads. Finally, an
intricate skip/trust unwind protocol is applied to carefully unwind in-kernel
threadsthroughboththecrashedfilesystemandkernelproper.Thisprocessre-
storeskernelstatewhilepreventingfurtherfile-system-induceddamagefrom
takingplace.
Interestingly, file systems already contain many explicit error checks
throughout their code. When triggered, these checks crash the operating sys-
tem(e.g.,bycallingpanic)afterwhichthefilesystemeitherbecomesunusable
or unmodifiable. Membrane leverages these explicit error checks and invokes
recoveryinsteadofcrashingthefilesystem.Webelievethatthisapproachwill
havethepropaedeuticside-effectofencouraging filesystemdevelopers toadd
a higher degree of integrity-checking in order to fail quickly, rather than run
theriskoffurthercorruptingthesystem.Ifsuchfaultsaretransient(asmany
importantclassesofbugsare[Luetal.2008]),crashingandquicklyrestarting
isasensiblemannerinwhichtorespondtothem.
As performance is critical for file systems, Membrane only provides a
lightweight fault-detection mechanism and does not place an address-space
boundary between the file system and the rest of the kernel. Hence, it is pos-
sible that some types of crashes (e.g., wild writes [Chapin et al. 1995]) will
corrupt kernel data structures and thus prohibit complete recovery, an inher-
entweaknessofMembrane’sarchitecture.Userswillingtotradeperformance
for reliability could use Membrane on top of stronger protection mechanism
suchasNooks[Swiftetal.2003].
WeevaluatedMembranewiththeext2,VFAT,andext3filesystems.Through
experimentation,wefindthatMembraneenablesexistingfilesystemstocrash
and recover from a wide range of fault scenarios (around 50 fault injection
experiments).WealsofindthatMembranehaslessthan2%overheadacrossa
setoffilesystembenchmarks.Membraneachievesthesegoalswithlittleorno
intrusivenesstoexistingfilesystems:onlyfivelinesofcodewereaddedtomake
ext2,VFAT,andext3restartable.Finally,Membraneimprovesrobustnesswith
completeapplicationtransparency;eventhoughtheunderlyingfilesystemhas
crashed,applicationscontinuetorun.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 4 -->
11:4 • S.Sundararamanetal.
Therestofthisarticleisorganizedasfollows.Section2placesMembranein
thecontextofotherrelevantwork.Sections3and4presentthedesignandim-
plementation,respectively,ofMembrane.Section5discussestheconsequence
of having Membrane in the operating system; finally, we evaluate Membrane
inSection6andconcludeinSection7.

## 2. BACKGROUND
Before presenting Membrane, we first discuss previous systems that have a
similargoalofincreasingoperatingsystemfaultresilience.Weclassifyprevious
approachesalongtwoaxes:overheadandstatefulness.
We classify fault isolation techniques that incur little overhead as
lightweight, while more costly mechanisms are classified as heavyweight.
Heavyweight mechanisms are not likely to be adopted by file systems, which
have been tuned for high performance and scalability [Hitz et al. 1994;
Sweeneyetal.1996;BonwickandMoore2007],especiallywhenusedinserver
environments.
We also classify techniques based on how much system state they are de-
signed to recover after failure. Techniques that assume the failed component
has little in-memory state is referred to as stateless, which is the case with
most device-driver recovery techniques. Techniques that can handle compo-
nents within-memory and even persistent storage are stateful;when recover-
ingfromfile-systemfailure,statefultechniquesarerequired.
We now examine three particular systems, as they are exemplars of three
previouslyexploredpointsinthedesignspace.Membrane,describedingreater
detail in subsequent sections, represents an exploration into the fourth point
inthisspace,andhenceitscontribution.
2.1 NooksandShadowDrivers
The renaissance in building isolated OS subsystems is found in Swift et al.’s
work on Nooks, and subsequently shadow drivers [Swift et al. 2003, 2004].
In these works, the authors use memory-management hardware to build an
isolation boundary around device drivers; not surprisingly, such techniques
incurhighoverheads[Swiftetal.2003].ThekernelcostofNooks(andrelated
approaches) is high, in this one case spending nearly 6× more time in the
kernel.
The subsequent shadow driver work shows how recovery can be transpar-
entlyachievedbyrestartingfaileddriversanddivertingclientsbypassingthem
error codes and related tricks. However, such recovery is relatively straight-
forward: only a simple reinitialization must occur before reintegrating the
restarteddriverintotheOS.
2.2 SafeDrive
SafeDrive takes a different approach to fault resilience [Zhou et al. 2006]. In-
stead of address-space-based protection, SafeDrive automatically adds asser-
tionsintodevicedrivers.Whenanassertistriggered(e.g.,duetoanullpointer
or an out-of-bounds index variable), SafeDrive enacts a recovery process that
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 5 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:5
TableI. SummaryofApproaches
Heavyweight Lightweight
Xen[Fraseretal.2004] SafeDrive[Zhouetal.2006]∗
Stateless L4[LeVasseuretal.2004] Singularity[Larus2005]
Nexus[Williamsetal.2008]
Minix[Herderetal.2006,2007]
Nooks/Shadow[Swiftetal.2003,2004]∗
Stateful CuriOS[Davidetal.2008] Membrane∗
EROS[ShapiroandHardy2002]
ThetableperformsacategorizationofpreviousapproachesthathandleOSsubsystemcrashes.
Approachesthatuseaddressspacesorfull-systemcheckpoint/restartaretooheavyweight;other
language-basedapproachesmaybelighter-weightinnaturebutdonotsolvethestatefulrecovery
problemasrequiredbyfilesystems.Finally,thetablemarks(withanasterisk)thosesystemsthat
integratewellintoexistingoperatingsystems,andthusdonotrequirethewidespreadadoption
ofanewoperatingsystemorvirtualmachinetobesuccessfulinpractice.
restarts the driver and thus survives the would-be failure. Because the as-
sertions are added in a C-to-C translation pass and the final driver code is
produced through the compilation of this code, SafeDrive is lightweight and
inducesrelativelylowoverheads(upto17%reducedperformanceinanetwork
throughputtestand23%higherCPUutilizationfortheUSBdriver[Zhouetal.
2006],Table6.).
However,theSafeDriverecoverymachinerydoesnothandlestatefulsubsys-
tems;asaresult,thedriverwillbeinaninitialstateafterrecovery.Thus,while
currently well-suited for a certain class of device drivers, SafeDrive recovery
cannotbeapplieddirectlytofilesystems.
2.3 CuriOS
CuriOS,arecentmicrokernel-basedoperatingsystem,alsoaimstoberesilient
to subsystem failure [David et al. 2008]. It achieves this end through classic
microkernel techniques (i.e., address-space boundaries between servers) with
an additional twist: instead of storing session state inside a service, it places
such state in an additional protection domain where it can remain safe from
a buggy service. However, the added protection is expensive. Frequent kernel
crossings,aswouldbecommonforfilesystemsindata-intensiveenvironments,
woulddominateperformance.
As far as we can discern, CuriOS represents one of the few systems that
attempt to provide failure resilience for more stateful services such as file
systems; other heavyweight checkpoint/restart systems also share this prop-
erty [Shapiro and Hardy 2002]. In the paper there is a brief description of an
“ext2 implementation”; unfortunately it is difficult to understand exactly how
sophisticatedthisfileserviceisorhowmuchworkisrequiredtorecover from
failures.Italsoseemsthatthereislittlesharedstateasiscommoninmodern
systems(e.g.,pagesinapagecache).
2.4 Summary
Wenowclassifythesesystemsalongthetwoaxesofoverheadandstatefulness,
asshowninTableI.Fromthetable,wecanseethatmanysystemsusemeth-
odsthataresimplytoocostlyforfilesystems;placingaddress-spaceboundaries
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 6 -->
11:6 • S.Sundararamanetal.
betweentheOSandthefilesystemgreatlyincreasestheamountofdatacopy-
ing (or page remapping) that must occur and thus is untenable. We can also
seethatfewerlightweighttechniqueshavebeendeveloped.Ofthose,weknow
ofnonethatworkforstatefulsubsystemssuchasfilesystems.Thus,thereisa
needforalightweight,transparent,andstatefulapproachtofaultrecovery.

## 3. DESIGN
Membraneisdesignedtotransparentlyrestarttheaffectedfilesystemupona
crash, while applications and the rest of the OS continue to operate normally.
Aprimarychallengeinrestartingfilesystemsistocorrectlymanagethestate
associated with the file system (e.g., file descriptors, locks in the kernel, and
in-memoryinodesanddirectories).
In this section we first outline the high-level goals for our system. Then,
we discuss the nature and types of faults Membrane will be able to detect
andrecoverfrom.Finally,wepresentthethreemajorpiecesoftheMembrane
system:faultdetection,faultanticipation,andrecovery.
3.1 Goals
Webelievetherearefivemajorgoalsforasystemthatsupportsrestartablefile
systems.
Fault tolerant. A large range of faults can occur in file systems. Failures
can be caused by faulty hardware and buggy software, can be permanent or
transient,andcancorruptdataarbitrarilyorbefail-stop.Theidealrestartable
filesystemrecoversfromallpossiblefaults.
Lightweight.Performanceisimportanttomostusers,andmostfilesystems
have had their performance tuned over many years. Thus, adding significant
overheadisnotaviablealternative:arestartablefilesystemwillonlybeused
ifithascomparableperformancetoexistingfilesystems.
Transparent.Wedonotexpectapplicationdeveloperstobewillingtorewrite
orrecompileapplicationsforthisenvironment.Weassumethatitisdifficultfor
most applications to handle unexpected failures in the file system. Therefore,
therestartableenvironmentshouldbecompletelytransparenttoapplications;
applicationsshouldnotbeabletodiscernthatafilesystemhascrashed.
Generic. A large number of commodity file systems exist and each has its
own strengths and weaknesses. Ideally, the infrastructure should enable any
filesystemtobemaderestartablewithlittleornochanges.
Maintain file-system consistency. File systems provide different crash con-
sistencyguarantees,anduserstypicallychoosetheirfilesystemdependingon
theirrequirements.Therefore,therestartableenvironmentshouldnotchange
theexistingcrashconsistencyguarantees.
Manyofthesegoalsareatoddswithoneanother.Forexample,higherlevels
of fault resilience can be achieved with heavier-weight fault-detection mecha-
nisms.ThusindesigningMembrane,weexplicitlymakethechoicetofavorper-
formance,transparency,andgeneralityovertheabilitytohandleawiderrange
of faults. We believe that heavyweight machinery to detect and recover from
relatively-rarefaultsisnotacceptable.Finally,althoughMembraneshouldbe
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 7 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:7
as generic a framework as possible, a few file system modifications can be
tolerated.
3.2 FaultModel
Membrane’srecoverydoesnotattempttohandlealltypesoffaults.Likemost
work in subsystem fault detection and recovery, Membrane best handles fail-
ures that are transient and fail-stop [Qin et al. 2005; Swift et al. 2004; Zhou
etal.2006].
Deterministicfaults,suchasmemorycorruption,arechallengingtorecover
fromwithoutalteringfile-systemcode.Weassumethattestingandotherstan-
dard code-hardening techniques have eliminated most of these bugs. Faults
such as a bug that is triggered on a given input sequence could be handled
by failing the particular request. Currently, we return an error (-EIO) to the
requests triggering such deterministic faults, thus preventing the same fault
frombeingtriggeredagainandagainduringrecovery.Transientfaults,onthe
otherhand,arecausedbyraceconditionsandotherenvironmentalfactors[Ta-
lagala and Patterson 1999]. Thus, our aim is to mainly cope with transient
faults,whichcanbecuredwithrecoveryandrestart.
We feel that many faults and bugs can be caught with lightweight hard-
ware and software checks. Other solutions, such as extremely large address
spaces [Koldinger et al. 1992], could help reduce the chances of wild writes
causingharmbyhidingkernelobjects(“needles”)inamuchlargeraddressable
region(“thehaystack”).
Recoveringastatefulfilesystemwithlightweightmechanismsisespecially
challenging when faults are not fail-stop. For example, consider buggy file-
system code that attempts to overwrite important kernel data structures. If
there is a heavyweight address-space boundary between the file system and
kernel proper, then such a stray write can be detected immediately; in effect,
the fault becomes fail-stop. If, in contrast, there is no machinery to detect
straywrites,thefaultcancausefurthersilentdamagetotherestofthekernel
before causing a detectable fault; in such a case, it may be difficult to recover
fromthefault.
Westronglybelievethatonceafaultisdetectedinthefilesystem,noaspect
of the file system should be trusted: no more code should be run in the file
systemanditsin-memorydatastructuresshouldnotbeused.
The major drawback of our approach is that the boundary we use is soft:
somefilesystembugscanstillcorruptkernelstateoutsidethefilesystemand
recoverywillnotsucceed.However,thispossibilityexistseveninsystemswith
hardware boundaries: data is still passed across boundaries, and no matter
how many integrity checks one makes, it is possible that bad data is passed
acrosstheboundaryandcausesproblemsontheotherside.
3.3 Overview
The main design challenge for Membrane is to recover file-system state in a
lightweight,transparentfashion.Atahighlevel,Membraneachievesthisgoal
asfollows.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 8 -->
11:8 • S.Sundararamanetal.
Fig. 1. Membrane overview. The figure shows a file being created and written to on top of a
restartablefilesystem.Halfwaythrough,Membranecreatesacheckpoint.Afterthecheckpoint,the
applicationcontinuestowritetothefile;thefirstsucceeds(andreturnssuccesstotheapplication)
andtheprogramissuesanotherwrite,whichleadstoafilesystemcrash.ForMembranetooperate
correctly,itmust(1)unwindthecurrently-executingwriteandparkthecallingthread;(2)clean
up file system objects (not shown), restore state from the previous checkpoint; and (3) replay
the activity from the current epoch (i.e., write w1). Once file-system state is restored from the
checkpointandsessionstateisrestored,Membranecan(4)unparktheunwoundcallingthread
andletitreissuethewrite,which(hopefully)willsucceedthistime.Theapplicationshouldthus
remainunaware,onlyperhapsnoticingthetimingofthethirdwrite(w2)wasalittleslow.
Once a fault has been detected in the file system, Membrane rolls back
the state of the file system to a point in the past that it trusts: this trusted
point is a consistent file-system image that was checkpointed to disk. This
checkpoint serves to divide file-system operations into distinct epochs; no file-
systemoperationspansmultipleepochs.
Tobringthefilesystemuptodate,Membranereplaysthefile-systemopera-
tionsthatoccurredafterthecheckpoint.Inordertocorrectlyinterpretsomeop-
erations,Membranemustalsoremembersmallamountsofapplication-visible
statefrombeforethecheckpoint,suchasfiledescriptors.Sincethepurposeof
thisreplayisonlytoupdatefile-systemstate,nonupdatingoperationssuchas
readsdonotneedtobereplayed.
Finally,tocleanupthepartsofthekernelthatthebuggyfilesysteminter-
actedwithinthepast,Membranereleasesthekernellocksandfreesmemory
thefilesystemallocated.Allofthesestepsaretransparenttoapplicationsand
requirenochangestofile-systemcode.ApplicationsandtherestoftheOSare
unaffected by the fault. Figure 1 gives an example of how Membrane works
duringnormalfile-systemoperationanduponafilesystemcrash.
Thus, there are three major pieces in the Membrane design. First, fault-
detectionmachineryenablesMembranetodetectfaultsquickly.Second,fault-
anticipation mechanisms record information about current file-system opera-
tions and partition operations into distinct epochs. Finally, the fault-recovery
subsystemexecutestherecoveryprotocoltocleanupandrestartthefailedfile
system.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 9 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:9
3.4 FaultDetection
The main aim of fault detection within Membrane is to be lightweight while
catching as many faults as possible. Membrane uses both hardware and soft-
waretechniquestocatchfaults.Thehardwaresupportissimple:nullpointers,
divide-by-zero, and many other exceptions are caught by the hardware and
routed to the Membrane recovery subsystem. More expensive hardware ma-
chinery,suchasaddress-space-basedisolation,isnotused.
Thesoftwaretechniquesleveragethemanychecksthatalreadyexistinfile
system code. For example, file systems contain assertions as well as calls to
panic() and similar functions. We take advantage of such internal integrity
checking and transform calls that would crash the system into calls into our
recoveryengine.AnapproachsuchasthatdevelopedbySafeDrive[Zhouetal.
2006] could be used to automatically place out-of-bounds pointer and other
checksinthefilesystemcode.
Membrane provides further software-based protection by adding extensive
parameter checking on any call from the file system into the kernel proper.
Theselightweightboundarywrappersprotectthecallsbetweenthefilesystem
andthekernelandhelpensuresuchroutinesarecalledwithproperarguments,
thus preventing the file system from corrupting kernel objects through bad
arguments.Sophisticatedtools(e.g.,Ballista[Kroppetal.1998])couldbeused
togeneratemanyofthesewrappersautomatically.
3.5 FaultAnticipation
Aswithanysystemthatimprovesreliability,thereisaperformanceandspace
cost to enabling recovery when a fault occurs. We refer to this component as
fault anticipation. Anticipation is pure overhead, paid even when the system
is behaving well; it should be minimized to the greatest extent possible while
retainingtheabilitytorecover.
In Membrane, there are two components of fault anticipation. First, the
checkpointingsubsystempartitionsfilesystemoperationsintodifferentepochs
(ortransactions)andensuresthatthecheckpointedimageondiskrepresentsa
consistentstate.Second,updatestodatastructuresandotherstatearetracked
with a set of in-memory logs and parallel stacks. The recovery subsystem (de-
scribed below) utilizes these pieces in tandem to restart the file system after
failure.
File system operations use many core kernel services (e.g., locks, memory
allocation), are heavily intertwined with major kernel subsystems (e.g., the
page cache), and have application-visible state (e.g., file descriptors). Careful
state-tracking and checkpointing are thus required to enable clean recovery
afterafaultorcrash.
3.5.1 Checkpointing. Checkpointing is critical because a checkpoint rep-
resents a point in time to which Membrane can safely roll back and initiate
recovery. We define a checkpoint as a consistent boundary between epochs
where no operation spans multiple epochs. By this definition, file-system
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 10 -->
11:10 • S.Sundararamanetal.
state at a checkpoint is consistent, as no file system operations are in
flight.
We require such checkpoints for the following reason: file-system state is
constantlymodifiedbyoperationssuchaswritesanddeletes,andfilesystems
lazilywritebackthemodifiedstatetoimproveperformance.Asaresult,atany
point in time, file system state is comprised of (i) dirty pages (in memory); (ii)
in-memory copies of its metadata objects (that have not been copied to its on-
diskpages);and(iii)dataonthedisk.Thus,thefilesystemisinaninconsistent
state until all dirty pages and metadata objects are quiesced to the disk. For
correct operation, one needs to ensure that the file system is in a consistent
stateatthebeginningofthemountprocess(ortherecoveryprocessinthecase
ofMembrane).
Modern file systems take a number of different approaches to the consis-
tencymanagementproblem:somegroupupdatesintotransactions(asinjour-
nalingfilesystems[Hagmann1987;Reiser2004;Sweeneyetal.1996;Ts’oand
Tweedie2002]);othersdefineclearconsistencyintervalsandcreatesnapshots
(as in shadow-paging file systems [Bonwick and Moore 2007; Hitz et al. 1994;
Rosenblum and Ousterhout 1992]). All such mechanisms periodically create
checkpoints of the file system in anticipation of a power failure or OS crash.
Older file systems do not impose any ordering on updates at all (as in Linux
ext2[Ts’o2001]andmanysimplerfilesystems).Inallcases,Membranemust
operatecorrectlyandefficiently.
The main challenge with checkpointing is to accomplish it in a lightweight
andnonintrusivemanner.Formodernfilesystems,Membranecanleveragethe
in-builtjournaling(orsnapshotting)mechanismtoperiodicallycheckpointfile
systemstate;asthesemechanismsatomicallywritebackdatamodifiedwithin
acheckpointtothedisk.Totrackfile-system-levelcheckpoints,Membraneonly
requires that these file systems explicitly notify the beginning and end of the
file-system transaction (or snapshot) to it, so that it can throw away the log
records before the checkpoint. Upon a file system crash, Membrane uses the
filesystem’srecoverymechanismtogobacktothelastknowncheckpointand
initiatetherecoveryprocess.Notethattherecoveryprocessuseson-diskdata
anddoesnotdependonthein-memorystateofthefilesystem.
For file systems that do not support any consistent-management scheme
(e.g.,ext2),MembraneprovidesagenericcheckpointingmechanismattheVFS
layer.Membrane’scheckpointingmechanismgroupsseveralfile-systemopera-
tionsintoasingletransactionandcommitsitatomicallytothedisk.Atransac-
tioniscreatedbytemporarilypreventingnewoperationsfromenteringintothe
filesystemforasmalldurationinwhichdirtymetadataobjectsarecopiedback
totheiron-diskpages,andalldirtypagesaremarkedcopy-on-write.Through
copy-on-writesupportforfile-systempages,Membraneimprovesperformance
by allowing file system operations to run concurrently with the checkpoint
of the previous epoch. Membrane associates each page with a checkpoint (or
epoch)numbertopreventpagesdirtiedinthecurrentepochfromreachingthe
disk. It is important to note that the checkpointing mechanism in Membrane
is implemented at the VFS layer; as a result, it can be leveraged by all file
systemswithlittleornomodifications.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 11 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:11
3.5.2 TrackingStatewithLogsandStacks. Membranemusttrackchanges
tovariousaspectsoffilesystemstatethattranspiredafterthelastcheckpoint.
This is accomplished with five different types of logs or stacks handling: file
system operations, application-visible sessions, mallocs, locks, and execution
state.
First, an in-memory operation log (op-log) records all state-modifying file
systemoperations(suchasopen)thathavetakenplaceduringtheepochorare
currentlyinprogress.Theop-logrecordsenoughinformationaboutrequeststo
enablefullrecoveryfromagivencheckpoint.
Membrane also requires a small session log (s-log). The s-log tracks which
files are open at the beginning of an epoch and the current position of the file
pointer.Theop-logisnotsufficientforthistask,asafilemayhavebeenopened
in a previous epoch; thus, by reading the op-log alone, one can only observe
reads and writes to various file descriptors without the knowledge of which
filessuchoperationsreferto.
Third, an in-memory malloc table (m-table) tracks heap-allocated memory.
Upon failure, the m-table can be consulted to determine which blocks should
be freed. If failure is infrequent, an implementation could ignore memory left
allocatedbyafailedfilesystem;althoughmemorywouldbeleaked,itmayleak
slowlyenoughnottoimpactoverallsystemreliability.
Fourth, lock acquires and releases are tracked by the lock stack (l-stack).
When a lock is acquired by a thread executing a file system operation, infor-
mation about said lock is pushed onto a per-thread l-stack; when the lock is
released, the information is popped off. Unlike memory allocation, the exact
orderoflockacquiresandreleasesiscritical;bymaintainingthelockacquisi-
tionsinLIFOorder,recoverycanreleasethemintheproperorderasrequired.
Also note that only locks that are global kernel locks (and hence survive file
systemcrashes)needtobetrackedinsuchamanner;privatelocksinternalto
afilesystemwillbecleanedupduringrecoveryandthereforerequirenosuch
tracking.
Finally, an unwind stack (u-stack) is used to track the execution of code
in the file system and kernel. By pushing register state onto the per-thread
u-stackwhenthefilesystemisfirstcalledonkernel-to-file-systemcalls,Mem-
branerecordssufficientinformationtounwindthreadsafterafailurehasbeen
detectedinordertoenablerestart.
Note that the m-table, l-stack, and u-stack are compensatory [Weimer and
Necula2004];theyareusedtocompensateforactionsthathavealreadytaken
place and must be undone before proceeding with restart. On the other hand,
both the op-log and s-log are restorative in nature; they are used by recovery
to restore the in-memory state of the file system before continuing execution
afterrestart.
3.6 FaultRecovery
ThefaultrecoverysubsystemislikelythelargestsubsystemwithinMembrane.
Onceafaultisdetected,controlistransferredtotherecoverysubsystem,which
executestherecoveryprotocol.Thisprotocolhasthefollowingphases:
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 12 -->
11:12 • S.Sundararamanetal.
Haltexecutionandparkthreads.Membranefirsthaltstheexecutionofthreads
within the file system. Such “in-flight” threads are prevented from further
execution within the file system in order to both prevent further damage as
well as to enable recovery. Late-arriving threads (i.e., those that try to enter
thefilesystemafterthecrashtakesplace)areparkedaswell.
Unwind in-flight threads. Crashed and any other in-flight threads are un-
wound and brought back to the point where they are about to enter the file
system;Membrane usestheu-stacktorestoreregistervaluesbeforeeach call
intothefilesystemcode.Duringtheunwind,anyheldgloballocksrecordedon
l-stackarereleased.
Commitdirtypagesfrompreviousepochtostablestorage.Membranemoves
thesystemtoacleanstartingpointatthebeginningofanepoch;alldirtypages
fromthepreviousepochareforcefullycommittedtodisk.Thisactionleavesthe
on-disk file system in a consistent state. Note that this step is not needed for
filesystemsthathavetheirowncrashconsistencymechanism.
“Unmount”thefilesystem.Membraneconsultsthem-tableandfreesallin-
memory objects allocated by the the file system. The items in the file system
buffer cache (e.g., inodes and directory entries) are also freed. Conceptually,
thepagesfromthisfilesysteminthepagecachearealsoreleased,mimicking
anunmountoperation.
“Remount” the file system. In this phase, Membrane reads the super block
ofthefilesystemfromstablestorageandperformsallothernecessaryworkto
reattachtheFStotherunningsystem.
Rollforward.Membraneusesthes-logtorestorethesessionsofactivepro-
cessestothestatetheywereatthelastcheckpoint.Itthenprocessestheop-log,
replayspreviousoperationsasneeded,andrestorestheactivestateofthefile
system before the crash. Note that Membrane uses the regular VFS interface
to restore sessions and to replay logs. Hence, Membrane does not require any
explicitsupportfromfilesystems.
Restartexecution. Finally,Membrane wakes allparked threads.Thosethat
werein-flightatthetimeofthecrashbeginexecutionasiftheyhadnotentered
the file system; those that arrived after the crash are allowed to enter the file
systemforthefirsttime,bothremainingobliviousofthecrash.
4. IMPLEMENTATION
WenowpresenttheimplementationofMembrane.Wefirstdescribetheoperat-
ingsystem(Linux)environment,andthenpresenteachofthemaincomponents
of Membrane. Much of the functionality of Membrane is encapsulated within
two components: the checkpoint manager (CPM) and the recovery manager
(RM).Eachofthesesubsystemsisimplementedasabackgroundthreadandis
needed during anticipation (CPM) and recovery (RM). Beyond these threads,
Membrane also makes heavy use of interposition to track the state of various
in-memoryobjectsandtoprovidetherestofitsfunctionality.WeranMembrane
withext2,VFAT,andext3filesystems.
In implementing the functionality described above, Membrane employs
three key techniques to reduce overheads and make lightweight restart of
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 13 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:13
statefulfilesystemsfeasible.Thetechniquesare(i)pagestealing:forlow-cost
operationlogging;(ii)COW-basedcheckpointing:forfastin-memorypartition-
ingofpagesacrossepochsusingcopy-on-writetechniquesforfilesystemsthat
do not support transactions; and (iii) control-flow capture and skip/trust un-
windprotocol:tohaltin-flightthreadsandproperlyunwindin-flightexecution.
4.1 LinuxBackground
Before delving into the details of Membrane’s implementation, we first pro-
videsomebackgroundontheoperatingsysteminwhichMembranewasbuilt.
MembraneiscurrentlyimplementedinsideLinux2.6.15.
Linux provides support for multiple file systems via the VFS inter-
face[Kleiman1986],muchlikemanyotheroperatingsystems.Thus,theVFS
layerpresentsanidealpointofinterpositionforafilesystemframeworksuch
asMembrane.
Like many systems [Cranor and Parulkar 1999], Linux file systems cache
user data in a unified page cache. The page cache is thus tightly integrated
with file systems and there are frequent crossings between the generic page
cacheandfilesystemcode.
Writestodiskarehandledinthebackground(exceptwhenforcedtodiskby
applications). A background I/O daemon, known as pdflush, wakes up, finds
oldanddirtypages,andflushesthemtodisk.
4.2 FaultDetection
There are numerous fault detectors within Membrane, each of which, when
triggered,immediatelybeginstherecoveryprotocol.Wedescribethedetectors
Membranecurrentlyuses;becausetheyarelightweight,weimaginemorewill
be added over time, particularly as file-system developers learn to trust the
restartinfrastructure.
4.2.1 Hardware-Based Detectors. The hardware provides the first line of
faultdetection.InourimplementationinsideLinuxonx86(64-bit)architecture,
we track the following runtime exceptions: null-pointer exception, invalid op-
eration,generalprotectionfault,alignmentfault,divideerror(dividebyzero),
segmentnotpresent,andstacksegmentfault.Theseexceptionconditionsare
detected by the processor; software fault handlers, when run, inspect system
state to determine whether the fault was caused by code executing in the file
system module (i.e., by examining the faulting instruction pointer). Note that
thekernelalreadytrackstheseruntimeexceptions,whichareconsideredker-
nel errors and triggers panic as it doesn’t know how to handle them. We only
check if these exceptions were generated in the context of the restartable file
systemtoinitiaterecovery,thuspreventingkernelpanic.
4.2.2 Software-Based Detectors. A large number of explicit error checks
are extant within the file system code base; we interpose on these macros
and procedures to detect a broader class of semantically-meaningful faults.
Specifically,weredefinemacrossuchasBUG(),BUG ON(),panic(),andassert()
sothatthefilesystemcallsourversionofsaidroutines.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 14 -->
11:14 • S.Sundararamanetal.
TableII. Software-BasedFaultDetectors
FileSystem assert() BUG() panic()
xfs 2119 18 43
ubifs 369 36 2
ocfs2 261 531 8
gfs2 156 60 0
jbd 120 0 0
jbd2 119 0 0
afs 106 38 0
jfs 91 15 6
ext4 42 182 12
ext3 16 0 11
reiserfs 1 109 93
jffs2 1 86 0
ext2 1 10 6
ntfs 0 288 2
nfs 0 54 0
fat 0 10 16
Thetabledepictshowmanycallseachfilesystem
makes to assert(), BUG(), and panic() routines.
Thedatawasgatheredsimplybysearchingforvar-
iousstringsinthesourcecode.Arangeoffilesys-
temsandtheext3journalingdevices(jbdandjbd2)
areincludedinthemicrostudy.Thestudywasper-
formedonthelateststableLinuxrelease(2.6.26.7).
These routines are commonly used by kernel programmers when some un-
expected event occurs and the code cannot properly handle the exception. For
example, Linux ext2 code that searches through directories often calls BUG()
if directory contents are not as expected; see ext2 add link() where a failed
scan through the directory leads to such a call. Other file systems, such as
reiserfs, routinely call panic() when an unanticipated I/O subsystem failure
occurs[Prabhakaranetal.2005].TableIIpresentsasummaryofcallspresent
inexistingLinuxfilesystems.
Inadditiontothosecheckswithinfilesystems,wehaveaddedasetofchecks
across the file-system/kernel boundary to help prevent fault propagation into
the kernel proper. Overall, we have added roughly 100 checks across various
keypointsinthegenericfilesystemandmemorymanagementmodulesaswell
asintwentyorsoheaderfiles.Asthesechecksarelow-costandrelativelyeasy
toadd,wewillcontinueto“harden”thefile-system/kernelinterfaceasourwork
continues.
4.3 FaultAnticipation
We now describe the fault-anticipation support within the current Membrane
implementation. We begin by presenting our approach to reducing the cost of
operationloggingviaatechniquewerefertoaspagestealing.
4.3.1 Low-Cost Op-Logging via Page Stealing. Membrane interposes at
the VFS layer in order to record the necessary information about file-system
operationstotheop-logduringanepoch.Thus,foranyrestartablefilesystem
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 15 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:15
Fig.2. Pagestealing.Thefiguredepictstheop-logbothwithandwithoutpagestealing.Without
pagestealing(leftsideofthefigure),userdataquicklyfillsthelog,thusexactingharshpenalties
inbothtimeandspaceoverheads.Withpagestealing(right),onlyareferencetothein-memory
pagecacheisrecordedwitheachwrite;further,onlythelatestsuchentryisneededtoreplaythe
op-logsuccessfully.
thatismounted,theVFSlayerrecordsanentryforeachoperationthatupdates
thefilesystemstateinsomeway.
One key challenge of logging is to minimize the amount of data logged in
ordertokeepinterpositioningcostslow.Anaiveimplementation(includingour
first attempt) might log all state-updating operations and their parameters;
unfortunately, this approach has a high cost due to the overhead of logging
write operations. For each write to the file system, Membrane has to not only
recordthatawritetookplacebutalsologthedatatotheop-log,anexpensive
operationbothintimeandspace.
Membrane avoids the need to log this data through a novel page-stealing
mechanism. Because dirty pages are held in memory before checkpointing,
Membraneisassuredthatthemostrecentcopyofthedataisalreadyinmemory
(inthepagecache).Thus,whenMembraneneedstoreplaythewrite,itsteals
the page from the cache (before it is removed from the cache by recovery) and
writesthestolenpagetodisk.Inthisway,Membraneavoidsthecostlyloggingof
userdata.Figure2showshowpagestealinghelpsinreducingthesizeofop-log.
Whentwowritestothesameblockhavetakenplace,notethatonlythelast
write needs to be replayed. Earlier writes simply update the file position cor-
rectly.Thisstrategyworksbecausereadsarenotreplayed(indeed,theyhaveal-
readycompleted);hence,onlythecurrentstateofthefilesystem,asrepresented
bythelastcheckpointandcurrentop-logands-log,mustbereconstructed.
4.3.2 Other Logging and State Tracking. Membrane also interposes at
the VFS layer to track all necessary session state in the s-log. There is little
information totrack here: simplywhich files are open (withtheir pathnames)
andthecurrentfilepositionofeachfile.
Membrane also needs to track memory allocations performed by a
restartable file system. We added a new allocation flag, GFP RESTARTABLE, in
Membrane. We also provide a new header file to include in file-system code
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 16 -->
11:16 • S.Sundararamanetal.
to append GFP RESTARTABLE to all memory allocation calls. This enables the
memoryallocationmoduleinthekerneltorecordthenecessaryper-file-system
informationintothem-tableandthusprepareforrecovery.
Trackinglockacquisitionsisalsostraightforward.Aswementionedearlier,
locks that are private to the file system will be ignored during recovery, and
henceneednotbetracked;onlygloballocksneedtobemonitored.Thus,when
a thread is running in the file system, the instrumented lock function saves
thelockinformationinthethread’sprivatel-stackforthefollowinglocks:the
globalkernellock,super-blocklock,andtheinodelock.
Finally,Membranemustalsotrackregisterstateacrosscertaincodebound-
ariestounwindthreadsproperly.Todoso,Membranewrapsallcallsfromthe
kernelintothefilesystem;thesewrapperspushandpopregisterstate,return
addresses,andreturnvaluesontoandoffoftheu-stack.
4.3.3 COW-based Checkpointing. Our goal of checkpointing was to find a
solutionthatislightweightandworkscorrectlydespitethelackoftransactional
machineryinfilesystemssuchasLinuxext2,manyUFSimplementations,and
variousFATfilesystems;thesefilesystemsdonotincludejournalingorshadow
pagingtonaturallypartitionfilesystemupdatesintotransactions.
One could implement a checkpoint using the following strawman protocol.
First,duringanepoch,preventdirtypagesfrombeingflushedtodisk.Second,
attheendofanepoch,checkpointfile-systemstatebyfirsthaltingfilesystem
activityandthenforcingalldirtypagestodisk.Atthispoint,theon-diskstate
would be consistent. If a file-system failure occurred during the next epoch,
Membranecouldrollbackthefilesystemtothebeginningoftheepoch,replay
loggedoperations,andthusrecoverthefilesystem.
The obvious problem with the strawman is performance: forcing pages to
diskduringcheckpointingmakescheckpointingslow,whichslowsapplications.
Further,updatetrafficisbunchedtogetherandmusthappenduringthecheck-
point,insteadofbeingspreadoutovertime;asiswellknown,thiscanreduce
I/Operformance[Mogul1994].
Ourlightweightcheckpointingsolutioninsteadtakesadvantageofthepage-
table support provided by modern hardware to partition pages into different
epochs.Specifically,byusingtheprotectionfeaturesprovidedbythepagetable,
the CPM implements a copy-on-write-based checkpoint to partition pages into
different epochs. This COW-based checkpoint is simply a lightweight way for
Membrane to partition updates to disk into different epochs. Figure 3 shows
anexampleofhowCOW-basedcheckpointingworks.
We now present the details of the checkpoint implementation. First, at the
time of a checkpoint, the checkpoint manager (CPM) thread wakes and in-
dicates to the session manager (SM) that it intends to checkpoint. The SM
parksnewVFSoperationsandwaitsforin-flightoperationstocomplete;when
finished,theSMwakestheCPMsothatitcanproceed.
TheCPMthenwalksthelistsofdirtyobjectsinthefilesystem,startingat
the superblock, and finds the dirty pages of the file system. The CPM marks
thesekernelpagescopy-on-write;furtherupdatestosuchapagewillinducea
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 17 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:17
Fig. 3. COW-based checkpointing. The picture shows what happens during COW-based check-
pointing.Attime=0,anapplicationwritestoblock0ofafileandfillsitwiththecontents“A”.
Attime=1,Membraneperformsacheckpoint,whichsimplymarkstheblockcopy-on-write.Thus,
Epoch0isoverandanewepochbegins.Attime=2,block0isoverwrittenwiththenewcontents
“B”;thesystemcatchesthisoverwritewiththeCOWmachineryandmakesanewin-memorypage
forit.Attime=3,Membranedecidestoflushthepreviousepoch’sdirtypagestodisk,andthus
commitsblock0(with“A”init)todisk.
copy-on-writefaultandthusdirectsubsequentwritestoanewcopyofthepage.
Notethatthecopy-on-writemachineryispresentinmanysystems,tosupport
(amongotherthings)fastaddress-spacecopyingduringprocesscreation.This
machinery is either implemented within a particular subsystem (e.g., file sys-
tems such as ext3cow [Peterson and Burns 2005], WAFL [Hitz et al. 1994]
manually create and track their COW pages) or inbuilt in the kernel for ap-
plication pages. To our knowledge, copy-on-write machinery is not available
forkernelpages.Hence,weexplicitlyaddedsupportforcopy-on-writemachin-
ery for kernel pages in Membrane, thereby avoiding extensive changes to file
systemstosupportCOWmachinery.
The CPM then allows these pages to be written to disk (by tracking a
checkpoint number associated with the page), and the background I/O dae-
mon (pdflush) is free to write COW pages to disk at its leisure during the
nextepoch.Checkpointingthusgroupsthedirtypagesfromthepreviousepoch
andallowsonlysaidmodificationstobewrittentodiskduringthenextepoch;
newlydirtiedpagesareheldinmemoryuntilthecompleteflushoftheprevious
epoch’sdirtypages.
There are anumber of different policies thatcan beused todecide when to
checkpoint.Anidealpolicywouldlikelyconsideranumberoffactors,including
the time since the last checkpoint (to minimize recovery time); the number of
dirty blocks (to keep memory pressure low); and current levels of CPU and
I/Outilization(toperformcheckpointingduringrelatively-idletimes).Ourcur-
rent policy is simpler, and just uses time (5 secs) and a dirty-block threshold
(40MB) to decide when to checkpoint. Checkpoints are also initiated when an
applicationforcesdatatodisk.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 18 -->
11:18 • S.Sundararamanetal.
4.4 FaultRecovery
We now describe the last piece of our implementation that performs fault re-
covery. Most of the protocol is implemented by the recovery manager (RM),
which runs as a separate thread. The most intricate part of recovery is how
Membrane gains control of threads after a fault occurs in the file system and
the unwind protocol that takes place as a result. We describe this component
ofrecoveryfirst.
4.4.1 Gaining Control with Control-Flow Capture. The first problem en-
counteredbyrecoveryishowtogaincontrolofthreadsalreadyexecutingwithin
the file system. The fault that occurred (in a given thread) may have left the
filesysteminacorruptorunusablestate;thus,wewouldliketostopallother
threadsexecutinginthefilesystemasquicklyaspossibletoavoidanyfurther
executionwithinthenow-untrustedfilesystem.
Membrane, through the RM, achieves this goal by immediately marking
all code pages of the file system as non-executable, and thus ensnaring other
threadswithatechniquethatwereferascontrol-flowcapture.Whenathread
that is already within the file system next executes an instruction, a trap is
generatedbythehardware;Membranehandlesthetrapandthentakesappro-
priateactiontounwindtheexecutionofthethreadsothatrecoverycanproceed
afterallthesethreadshavebeenunwound.FilesystemsinMembranearein-
sertedasloadablekernelmodules,thisensuresthatthefilesystemcodeisina
4KBpageandnotpartofalargekernelpagewhichcouldpotentiallybeshared
amongdifferentkernelmodules.Hence,itisstraightforwardtotransparently
identifycodepagesoffilesystems.
4.4.2 IntertwinedExecutionandTheSkip/TrustUnwindProtocol. Unfor-
tunately, unwinding a thread is challenging, as the file system interacts with
the kernel in a tightly-coupled fashion. Thus, it is not uncommon for the file
system to call into the kernel, which in turn calls into the file system, and so
forth.Wecallsuchexecutionpathsintertwined.
IntertwinedcodeputsMembraneintoadifficultposition.Ideally,Membrane
would like to unwind the execution of the thread to the beginning of the first
kernel-to-file-system call, as described above. However, the fact that (nonfile-
system) kernel code has run complicates the unwinding; kernel state will not
be cleaned up during recovery, and thus any state modifications made by the
kernelmustbeundonebeforerestart.
Forexample,assumethatthefilesystemcodeisexecuting(e.g.,infunction
f1())andcallsintothekernel(functionk1());thekernelthenupdateskernel-
state in some way (e.g., allocates memory or grabs locks) and then calls back
intothefilesystem(functionf2());finally,f2()returnstok1()whichreturns
tof1()whichcompletes.Thetrickycaseariseswhenf2()crashes;ifwesimply
unwound execution naively, the state modifications made while in the kernel
wouldbeleftintact,andthekernelcouldquicklybecomeunusable.
Toovercomethischallenge,Membraneemploysacarefulskip/trustunwind
protocol. The protocol skips over file system code but trusts the kernel code
to behave reasonably in response to a failure and thus manage kernel state
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 19 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:19
Fig.4. TheSkip/TrustUnwindProtocol.Thefiguredepictsthecallpathfromtheopen()system
call through the ext2 file system. The first sequence of calls (through vfs create()) are in the
generic(trusted)kernel;thenthe(untrusted)ext2routinesarecalled;thenext2callsbackinto
thekerneltopreparetowriteapage,whichinturnmaycallbackintoext2togetablocktowrite
to.Assumeafaultoccursatthislastlevelinthestack;Membranecatchesthefault,andskips
backtothelasttrustedkernelroutine,mimickingafailedcalltoext2 get block();thisroutine
thenrunsitsnormalfailurerecovery(markedbythecircled“3”inthediagram),andthentriesto
returnagain.Membrane’scontrol-flowcapturemachinerycatchesthisandthenskipsbackallthe
waytothelasttrustedkernelcode(vfs create),thusmimickingafailedcalltoext2 create().
TherestofthecodeunwindswithMembrane’sinterference,executingvariouscleanupcodealong
theway(asindicatedbythecircled2and1).
correctly. Membrane coerces such behavior by carefully arranging the return
value on thestack,mimicking an error return fromthe failedfile-systemrou-
tine to the kernel; the kernel code is then allowed to run and clean up as it
seesfit.Wefoundthat theLinux kernel didagood jobofchecking return val-
ues from the file-system function and in handling error conditions. In places
whereitdidnot(12suchinstances),weexplicitlyaddedcodetodotherequired
check.
Intheexampleabove,whenthefaultisdetectedinf2(),Membraneplaces
anerrorcodeintheappropriatelocationonthestackandreturnscontrolimme-
diately to k1(). This trusted kernel code is then allowed to execute, hopefully
freeing any resources that it no longer needs (e.g., memory, locks) before re-
turningcontroltof1().Whenthereturntof1()isattempted,thecontrol-flow
capture machinery again kicks into place and enables Membrane to unwind
theremainderofthestack.ArealexamplefromLinuxisshowninFigure4.
Throughout this process, the u-stack is used to capture the necessary state
to enable Membrane to unwind properly. Thus, both when the file system is
firstenteredaswellasanytimethekernelcallsintothefilesystem,wrapper
functions push register state onto the u-stack; the values are subsequently
poppedoffonreturn,orusedtoskipbackthroughthestackduringunwind.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 20 -->
11:20 • S.Sundararamanetal.
4.4.3 OtherRecoveryFunctions. Therearemanyotheraspectsofrecovery
which we do not discuss in detail here for sake of space. For example, the RM
must orchestrate the entire recovery protocol, ensuring that once threads are
unwound(asdescribedabove),therestoftherecoveryprotocoltounmountthe
file system, free various objects, remount it, restore sessions, and replay file
system operations recorded in the logs, is carried out. Finally, after recovery,
RMallowsthefilesystemtobeginservicingnewrequests.
4.4.4 CorrectnessofRecovery. Wenowdiscussthecorrectnessofourrecov-
erymechanism.Membranethrowsawaythecorruptedin-memorystateofthe
filesystemimmediatelyafterthecrash.Sincefaultsarefail-stopinMembrane,
on-diskdataisnevercorrupted.Wealsopreventanynewoperationfrombeing
issued to the file system while recovery is being performed. The file-system
state is then reverted to the last known checkpoint (which is guaranteed to
beconsistent).Next,successfullycompletedop-logsarereplayedtorestorethe
file-systemstatetothecrashtime.Finally,theunwoundprocessesareallowed
toexecuteagain.
Nondeterminismcouldarisewhilereplayingthecompletedoperations.The
order recorded in op-logs need not be the same as the order executed by the
scheduler. This new execution order could potentially pose a problem, while
replaying completed write operations as applications could have observed the
modified state (via read) before the crash. On the other hand, operations that
modify the file-system state (such as create, unlink, etc.) would not be a prob-
lem,asconflictingoperationsareresolvedbythefilesystemthroughlocking.
Membrane avoids nondeterministic replay of completed write operations
throughpagestealing.Whilereplayingcompletedoperations,Membranereads
the final version of the page from the page cache and re-executes the write
operation by copying the data from it. As a result, write operations while
being replayed will end up with the same final version no matter what order
they are executed. Lastly, as the in-flight operations have not returned to the
application,Membraneallowstheschedulertoexecutetheminarbitraryorder.

## 5. DISCUSSION
ThemajornegativeoftheMembraneapproachisthat,withoutaddress-space-
based protection, file system faults may corrupt other components of the sys-
tem. If the file system corrupts other kernel data or code or data that resides
ondisk,Membranewillnotbeabletorecoverthesystem.Thus,animportant
factor in Membrane’s success will be minimizing the latency between when a
faultoccursandwhenitisdetected.
Anassumptionwemakeisthatkernelcodeistrustedtoworkproperly,even
when the file system code fails and returns an error. We found that this is
true in most of the cases across the kernel proper code. But in twenty or so
places, we found that the kernel proper did not check the return value from
thefilesystem,andadditionalcodewasaddedtocleanupthekernelstateand
propagatetheerrorbacktothecallee.
A potential limitation of our implementation is that, in some scenarios, a
file system restart can be visible to applications. For instance, when a file is
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 21 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:21
created,thefilesystemassignsitaspecificinodenumber,whichanapplication
may query (e.g., rsync and similar tools may use this low-level number for
backup and archival purposes). If a crash occurs before the end of the epoch,
Membranewillreplaythefilecreate;duringreplay,thefilesystemmayassign
a different inode number to the file (based on in-memory state). In this case,
the application would possess what it thinks is the inode number of the file,
butwhatmaybeinfacteitherunallocatedorallocatedtoadifferentfile.Thus,
to guarantee that the user-visible inode number is valid, an application must
syncthefilesystemstateafterthecreateoperation.
Onthebrighterside,webelieveMembranewillencouragetwopositivefault-
detectionbehaviorsamongfile-systemdevelopers.First,webelievethatquick-
fix bug patching will become more prevalent. Imagine a scenario where an
important customer has a workload that is causing the file system to occa-
sionally corrupt data, thus reducing the reliability of the system. After some
diagnosis,thedevelopment teamdiscoversthelocationofthebuginthecode,
butunfortunatelythereisnoeasyfix.WiththeMembraneinfrastructure,the
developers may be able to transform the corruption into a fail-stop crash. By
installing a quick patch that crashes the code instead of allowing further cor-
ruptiontocontinue,thedeploymentcanoperatecorrectlywhilealonger-term
fixisdeveloped.Evenmoreinterestingly,ifsuchproblemscanbedetected,but
wouldrequireextensivecoderestructuringtofix,thenapatchmaybethebest
possiblepermanentsolution.AsTomWestsaid:notallproblemsworthsolving
areworthsolvingwell[Kidder1981].
Second,withMembrane,file-systemdeveloperswillseesignificantbenefits
to putting integrity checks into their code. Some of these lightweight checks
couldbeautomated(aswasnicelydonebySafeDrive[Zhouetal.2006]),butwe
believethatdeveloperswillbeabletoplacemuchricherchecks,astheyhavea
deepknowledgeaboutexpectationsatvariouslocations.Forexample,develop-
ersunderstandtheexactmeaningofadirectoryentryandcansignalaproblem
if one has gone awry; automating such a check is a great deal more compli-
cated[DemskyandRinard2003].Themotivationtocheckforviolationsislow
incurrentfilesystems,sincethereislittlerecoursewhenaproblemisdetected.
TheabilitytorecoverfromtheprobleminMembranegivesgreatermotivation.

## 6. EVALUATION
We now evaluate Membrane in the following three categories: transparency,
performance, and generality. All experiments were performed on a machine
witha2.2GHzOpteronprocessor,two80GBWDCdisks,and2GBofmemory
runningLinux2.6.15.WeevaluatedMembraneusingext2,VFAT,andext3.The
ext3filesystemwasmountedindatajournalingmodeinalltheexperiments.
6.1 Transparency
WeemployfaultinjectiontoanalyzethetransparencyofferedbyMembranein
hiding file system crashes from applications. The goal of these experiments is
to show the inability of current systems in hiding faults from application and
howusingMembranecanavoidthem.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 22 -->
11:22 • S.Sundararamanetal.
TableIII. FaultStudyofext2
ext2+ ext2+
ext2 boundary Membrane
ext2Function Fault
√√√
create null-pointer o ×× × o ×× × d√√√
create markinodedirty o × √× √× o ×× √× d√√√
writepage writefullpage o × √a d s × √a d√√√
writepages writefullpage o ×× a d s × √a d√√√
freeinode markbufferdirty o ×× × ob × √× √a d√√√
mkdir dinstantiate o ×× √× d s d√√√
getblock mapbh o ×× a ob ×× × d√√√
readdir pageaddress G× √× × G × √× × d√√√
getpage kmap o × √ × ob × √ × d√√√
getpage waitpagelocked o × √ × ob × √ × d√√√
getpage readcachepage o × √ × o × √ × d√√√
lookup iget o × × ob × √ √× d√√√
addnondir dinstantiate o × √× × d e √ d√√√
findentry pageaddress G× × Gb× √ × d√√√
symlink null-pointer o × √× × o × √ × d√√√
rmdir null-pointer o × √ × o × √ × d√√√
emptydir pageaddress G× √ × G × × d√√√
makeempty grabcachepage o × √ × ob ×× × d√√√
commitchunkunlockpage o × √ √× d e √× √× d√√√
readpage mpagereadpage o × i × d
ThetableshowstheresultsoffaultinjectionsonthebehaviorofLinuxext2.
Eachrowpresentstheresultsofasingleexperiment,andthecolumnsshow(in
left-to-rightorder)whichroutinethefaultwasinjectedintothenatureofthe
fault,how/ifitwasdetected,howitaffectedtheapplication,whetherthefile
systemwasconsistentafterthefault,andwhetherthefilesystemwasusable.
Varioussymbolsareusedtocondensethepresentation.Fordetection,“o”:ker-
neloops;“G”:generalprotectionfault;“i”:invalidopcode;“d”:faultdetected,
s√aybyanassertion.Forapplicationbehavior,“×”:applicationkilledbytheOS;
“ ”:applicationcontinuedoperationcorrectly;“s”:operationfailedbutapplica-
tionransuccessfully(silentfailure);“e”:applicationranandreturnedanerror.
Footnotes:a-filesystemusable,butun-unmountable;b-lateoopsorfault,e.g.,
afteranerrorcodewasreturned.
Our injection study is quite targeted; we identify places in the file system
codewherefaultsmaycausetrouble,injectfaultsthere,andobservetheresult.
These faults represent transient errors from three different components: vir-
tual memory (e.g., kmap, d alloc anon), disks (e.g., write full page, sb bread),
andkernel-proper(e.g.,clear inode,iget).Inall,weinjected47faultsindiffer-
entcodepathsinthreefilesystems.Webelievethatmanymorefaultscouldbe
injectedtohighlightthesameissue.
TablesIII,IV,and Vpresenttheresultsofourstudy.Thecaptionexplains
howtointerpretthedatainthetable.Inallexperiments,theoperatingsystem
wasalwaysusableafterfaultinjection(notshowninthetable).Wenowdiscuss
ourmajorobservationsandconclusions.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.
?detceteDwoH
?noitacilppA
?tnetsisnoC:SF
?elbasU:SF
?detceteDwoH
?noitacilppA
?tnetsisnoC:SF
?elbasU:SF
?detceteDwoH
?noitacilppA
?tnetsisnoC:SF
?elbasU:SF

<!-- PAGE 23 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:23
TableIV. FaultStudyofVFAT
vfat+ vfat+
vfat boundary Membrane
vfatFunction Fault
√√√
create null-pointer o ×× × o ×× × d√√√
create dinstantiate o ×× √× o ×× √× d√√√
writepage blkwritefullpage o × √× a d s √× √a d√√√
mkdir dinstantiate o × √ × d s √√ d√√√
rmdir null-pointer o × √ × o × √ √a d√√√
lookup dfindalias o × √ × d e √ d√√√
getentry sbbread o × √× o × √× d√√√
getblock mapbh o ×× √a o ×× √a d√√√
removeentriesmarkbufferdirty o ×× √a d s √× √ d√√√
writeinode markbufferdirty o ×× √a d s √ √ d√√√
clearinode isbadinode o ×× √a d s d√√√
getdentry dallocanon o × √× √a ob× √× √× d√√√
readpage mpagereadpage o × a o × a d
ThetableshowstheresultsoffaultinjectionsonthebehaviorofLinuxVFAT.
Eachrowpresentstheresultsofasingleexperiment,andthecolumnsshow(in
left-to-rightorder)whichroutinethefaultwasinjectedinto,thenatureofthe
fault,how/ifitwasdetected,howitaffectedtheapplication,whetherthefile
systemwasconsistentafterthefault,andwhetherthefilesystemwasusable.
Varioussymbolsareusedtocondensethepresentation.Fordetection,“o”:kernel
oops;“G”:generalprotectionfault;“i”:invalidopcode;“d”:faultdetected,say√by
anassertion.Forapplicationbehavior,“×”:applicationkilledbytheOS;“ ”:
applicationcontinuedoperationcorrectly;“s”:operationfailedbutapplication
ransuccessfully(silentfailure);“e”:applicationranandreturnedanerror.Foot-
notes:a-filesystemusable,butun-unmountable;b-lateoopsorfault,e.g.,after
anerrorcodewasreturned.
First,weanalyzedthevanillaversionsofthefilesystemsonstandardLinux
kernel as our base case. The results are shown in the leftmost result column
in Tables III, IV, and V. We observed that Linux does a poor job in recov-
ering from the injected faults; most faults (around 91%) triggered a kernel
“oops” and the application (i.e., the process performing the file system opera-
tion that triggered the fault) was always killed. Moreover, in one-third of the
cases, the file system was left unusable, thus requiring a reboot and repair
(fsck).
Second, we analyzed the usefulness of fault detection without recovery by
hardening the kernel and file-system boundary through parameter checks.
The second result column (denoted by +boundary) of Tables III, IV, and V
showstheresults.Althoughassertionsdetectthebadargumentpassedtothe
kernel proper function, in the majority of cases, the returned error code was
not handled properly (or propagated) by the file system. The application was
alwayskilledandthefilesystemwasleftinconsistent,unusable,orboth.
Finally,wefocusedonfilesystemssurroundedbyMembrane.Theresultsof
the experiments are shown in the rightmost column of Tables III, IV, and V;
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.
?detceteDwoH
?noitacilppA
?tnetsisnoC:SF
?elbasU:SF
?detceteDwoH
?noitacilppA
?tnetsisnoC:SF
?elbasU:SF
?detceteDwoH
?noitacilppA
?tnetsisnoC:SF
?elbasU:SF

<!-- PAGE 24 -->
11:24 • S.Sundararamanetal.
TableV. FaultStudyofext3
ext3+ ext3+
ext3 boundary Membrane
ext3Function Fault
√ √√√
create null-pointer o ×× × o × √× d√√√
getblkhandlebhresult o ×× √× d s √× √a d√√√
followlink ndsetlink o ×× a d e √ √ d√√√
mkdir dinstantiate o ×× × d s √ d√√√
symlink null-pointer o ×× √× d× √√× d√√√
readpage mpagereadpage o × √× a d× √ a d√√√
addnondir dinstantiate o × √ × o × √ √× d√√√
preparewrite blkpreparewrite o × √ × i e √ d√√√
readblkbmapsbbread o × √ × o × √ × d√√√
newblock dquotallocblk o × × o × √√× d√√√
readdir null-pointer o × √× √× o × √ √a d√√√
filewrite fileaiowrite G× i e √ d√√√
freeinode clearinode o × √× × o × √× d√√√
newinode null-pointer o × × i ×× a d
ThetableshowstheresultsoffaultinjectionsonthebehaviorofLinuxext3.
Eachrowpresentstheresultsofasingleexperiment,andthecolumnsshow(in
left-to-rightorder)whichroutinethefaultwasinjectedinto,thenatureofthe
fault,how/ifitwasdetected,howitaffectedtheapplication,whetherthefile
systemwasconsistentafterthefault,andwhetherthefilesystemwasusable.
Various symbols are used to condense the presentation. For detection, “o”:
kerneloops;“G”:generalprotectionfault;“i”:invalidopcode;“d”:faultdetected,
sayb√yanassertion.Forapplicationbehavior,“×”:applicationkilledbythe
OS; “ ”: application continued operation correctly; “s”: operation failed but
applicationransuccessfully(silentfailure);“e”:applicationranandreturned
anerror.Footnotes:a-filesystemusable,butun-unmountable;b-lateoopsor
fault,e.g.,afteranerrorcodewasreturned.
faults were handled, applications did not notice faults, and the file system
remainedinaconsistentandusablestate.
In summary, even in a limited and controlled set of fault injection experi-
ments,wecaneasilyrealizetheusefulnessofMembraneinrecoveringfromfile
systemcrashes.Inastandardorhardenedenvironment,afilesystemcrashis
almost always visible to the user and the process performing the operation is
killed.Membrane,ondetectingafilesystemcrash,transparentlyrestartsthe
filesystemandleavesitinaconsistentandusablestate.
6.2 Performance
ToevaluatetheperformanceofMembrane,werunaseriesofbothmicrobench-
markandmacrobenchmarkworkloadswhereext2,VFAT,andext3arerunina
standardenvironmentandwithintheMembraneframework.TablesVIandVII
showtheresultsofourmicrobenchmarkandmacrobenchmarkexperimentsre-
spectively.Fromthetables,onecanseethattheperformanceoverheadsofour
prototypearequiteminimal;inallcases,theoverheadswerebetween0%and
2%.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.
?detceteDwoH
?noitacilppA
?tnetsisnoC:SF
?elbasU:SF
?detceteDwoH
?noitacilppA
?tnetsisnoC:SF
?elbasU:SF
?detceteDwoH
?noitacilppA
?tnetsisnoC:SF
?elbasU:SF

<!-- PAGE 25 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:25
TableVI. Microbenchmarks
ext2+ VFAT+ ext3+
Benchmark ext2 Membrane VFAT Membrane ext3 Membrane
Seq.read 17.8 17.8 17.7 17.7 17.8 17.8
Seq.write 25.5 25.7 18.5 20.2 56.3 56.3
Rand.read 163.2 163.5 163.5 163.6 163.2 163.2
Rand.write 20.3 20.5 18.9 18.9 65.5 65.5
create 34.1 34.1 32.4 34.0 33.9 34.3
delete 20.0 20.1 20.8 21.0 18.6 18.7
Thistablecomparestheexecutiontime(inseconds)forvariousbenchmarksforrestartable
versionsofext2,VFAT,andext3(onMembrane)againsttheirregularversionsontheunmod-
ifiedkernel.Sequentialread/writesare4KBatatimetoa1-GBfile.Randomreads/writes
are4KBatatimeto100MBofa1-GBfile.Create/deletecopies/removes1000fileseachof
size1MBto/fromthefilesystemrespectively.Allworkloadsuseacoldfile-systemcache.
TableVII. Macrobenchmarks
ext2+ VFAT+ ext3+
Benchmark ext2 Membrane VFAT Membrane ext3 Membrane
Sort 142.2 142.6 146.5 146.8 152.1 152.5
OpenSSH 28.5 28.9 30.1 30.8 28.7 29.1
PostMark 46.9 47.2 43.1 43.8 478.2 484.1
The table presents the performance (in seconds) of different benchmarks running on
both standard and restartable versions of ext2, VFAT, and ext3. The sort benchmark
(CPUintensive)sortsroughly100MBoftextusingthecommand-linesortutility.Forthe
OpenSSHbenchmark(CPU+I/Ointensive),wemeasurethetimetocopy,untar,configure,
andmaketheOpenSSH4.51sourcecode.PostMark(I/Ointensive)parametersare:3,000
files(sizes4KBto4MB),60,000transactions,and50/50read/appendandcreate/delete
biases.
Recovery time. Beyond baseline performance under no crashes, we were in-
terested in studying the performance of Membrane during recovery. Specifi-
cally, how long does it take Membrane to recover from a fault? This metric is
particularlyimportantashighrecoverytimesmaybenoticedbyapplications.
Wemeasuredtherecoverytimeinacontrolledenvironmentbyvaryingthe
amount of state, kept by Membrane and found that the recovery time grows
sub-linearlywiththeamountofstate,andisonlyafewmillisecondsinallthe
cases. Table VIII shows the result of varying the amount of state in the s-log,
op-log,andthenumberofdirtypagesfromthepreviouscheckpoint.
We also ran microbenchmarks and forcefully crashed ext2, ext3, and VFAT
filesystemsduringexecutiontomeasuretheimpactinapplicationthroughput
inside Membrane. Figure 5 shows the results for performing recovery during
therandom-readmicrobenchmarkfortheext2filesystem.Fromthefigure,we
canseethatMembranerestartsthefilesystemwithin10msfromthepointof
crash. Subsequent read operations are slower than the regular case because
the indirect blocks, which were cached by the file system, are thrown away at
recovery time in our current prototype, and have to be read back again after
recovery(asshowninthegraph).
In summary, both micro and macrobenchmarks show that the fault antici-
pation in Membrane almost comes for free. Even in the event of a file system
crash,Membranerestartsthefilesystemwithinafewmilliseconds.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 26 -->
11:26 • S.Sundararamanetal.
TableVIII. RecoveryTime
Data Recovery Open Recovery Log Recovery
(MB) time(ms) Sessions time(ms) Records time(ms)
10 12.9 200 11.4 1K 15.3
20 13.2 400 14.6 10K 16.8
40 16.1 800 22.0 100K 25.2
(a) (b) (c)
Tablesa,b,andcshowrecoverytimeasafunctionofdirtypages(atcheckpoint),s-log,and
op-logrespectively.Dirtypagesarecreatedbycopyingnewfiles.Opensessionsarecreated
bygettinghandlestofiles.Logrecordsaregeneratedbyreadingandseekingtoarbitrary
datainsidemultiplefiles.Therecoverytimewas8.6mswhenallthreestateswereempty.
Fig. 5. Recovery overhead. The figure shows the overhead of restarting ext2 while running
random-readmicrobenchmark.Thexaxisrepresentstheoverallelapsedtimeofthemicrobench-
markinseconds.Theprimaryyaxiscontainstheexecutiontimeperreadoperationasobserved
bytheapplicationinmilliseconds.Afile-systemcrashwastriggeredat34s,asaresultthetotal
elapsedtimeincreasedfrom66.5sto67.1s.Thesecondaryyaxiscontainsthenumberofindirect
blocksreadbytheext2filesystemfromthediskpersecond.
6.3 Generality
We chose ext2, VFAT, and ext3 to evaluate the generality of our approach.
ext2andVFATwerechosenfortheirlackofcrashconsistencymachineryand
for their completely different on-disk layout. ext3 was selected for its journal-
ing machinery which provides better crash consistency guarantees than ext2.
TableIXshowsthecodechangesrequiredineachfilesystem.
From the table, we can see that the file system-specific changes required
to work with Membrane are minimal. For ext3, we also added four lines of
code to JBD to notify the beginning and the end of transactions to the check-
point manager, which could then discard the operation logs of the committed
transactions.Alloftheadditionswerestraightforward,includingaddinganew
header file to propagate the GFP RESTARTABLE flag and code to write back the
freeblock/inode/clustercountwhenthewrite supermethodofthefilesystem
wascalled.Nomodification(ordeletions)ofexistingcodewererequiredinany
ofthefilesystems.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 27 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:27
TableIX. ImplementationComplexity
FileSystem Added Modified
ext2 4 0
VFAT 5 0
ext3 1 0
JBD 4 0
IndividualFile-systemChanges
NoCheckpoint WithCheckpoint
Components Added Modified Added Modified
FS 1929 30 2979 64
MM 779 5 867 15
Arch 0 0 733 4
Headers 522 6 552 6
Module 238 0 238 0
Total 3468 41 5369 89
KernelChanges
Thetablepresentsthecodechangesrequiredtotransformaext2,
VFAT, ext3, and vanilla Linux 2.6.15 x8664 kernel into their
restartablecounterparts.Mostofthemodifiedlinesindicateplaces
wherethevanillakerneldidnotcheck/handleerrorspropagatedby
thefilesystem.Asourchangeswerenonintrusiveinnature,noneof
existingcodewasremovedfromthekernel.
Insummary,Membranerepresentsagenericapproachtoachievefilesystem
restartability; existing file systems can work with Membrane with minimal
changesofaddingafewlinesofcode.
7. CONCLUSIONS
Filesystemsfail.WithMembrane,failureistransformedfromashow-stopping
event into a small performance issue. The benefits are many: Membrane en-
ablesfile-systemdevelopers toshipfilesystemssooner,assmallbugswillnot
cause massive user headaches. Membrane similarly enables customers to in-
stallnewfilesystems,knowingthatitwon’tbringdowntheirentireoperation.
Membrane further encourages developers to harden their code and catch
bugsassoonaspossible.Thisfringebenefitwilllikelyleadtomorebugsbeing
triggered in the field (and handled by Membrane, we hope); if so, diagnos-
tic information could be captured and shipped back to the developer, further
improvingfilesystemrobustness.
We live in an age of imperfection, and software imperfection seems a fact
of life rather than a temporary state of affairs. With Membrane, we can learn
to embrace that imperfection instead of fearing it. Bugs will still arise, but
those that are rare and hard to reproduce will remain where they belong,
automatically“fixed”byasystemthatcantoleratethem.
ACKNOWLEDGMENTS
We thank the anonymous reviewers, Kim Keeton, Randal Burns, and
DushyanthNarayanan(ourFASTshepherd)fortheirfeedbackandcomments,
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 28 -->
11:28 • S.Sundararamanetal.
whichhavesubstantiallyimprovedthecontentandpresentationofthispaper.
WealsothankHaryadiGunawiforhisinsightfulcomments.

## REFERENCES
BONWICK,J.ANDMOORE,B. 2007. ZFS:Thelastwordinfilesystems.
http://opensolaris.org/os/community/zfs/docs/zfslast.pdf.
CANDEA,G.ANDFOX,A. 2003. Crash-onlysoftware.InProceedingsofthe9thWorkshoponHot
TopicsinOperatingSystems(HotOSIX).
CANDEA,G.,KAWAMOTO,S.,FUJIKI,Y.,FRIEDMAN,G.,ANDFOX,A. 2004. Microreboot–Atechnique
for cheap recovery. In Proceedings of the 6th Symposium on Operating Systems Design and
Implementation(OSDI’04).31–44.
CHAPIN,J.,ROSENBLUM,M.,DEVINE,S.,LAHIRI,T.,TEODOSIU,D.,ANDGUPTA,A. 1995. Hive:Fault
containmentforshared-memorymultiprocessors.InProceedingsofthe15thACMSymposium
onOperatingSystemsPrinciples(SOSP’95).ACM,NewYork.
CHOU,A.,YANG,J.,CHELF,B.,HALLEM,S.,ANDENGLER,D. 2001. Anempiricalstudyofoperating
system errors. In Proceedings of the 18th ACM Symposium on Operating Systems Principles
(SOSP’01).ACM,NewYork,73–88.
CRANOR,C.D.ANDPARULKAR,G.M. 1999. TheUVMvirtualmemorysystem.InProceedingsofthe
USENIXAnnualTechnicalConference(USENIX’99).USENIXAssociation,Monterey,CA.
DAVID,F.M.,CHAN,E.M.,CARLYLE,J.C.,ANDCAMPBELL,R.H. 2008. CuriOS:Improvingreliability
throughoperatingsystemstructure.InProceedingsofthe8thSymposiumonOperatingSystems
DesignandImplementation(OSDI’08).
DEMSKY,B.ANDRINARD,M. 2003. Automaticdetectionandrepairoferrorsindatastructures.In
Proceedingsofthe18thACMSIGPLANConferenceonObject-OrientedProgramming,Systems,
Languages,andApplications(OOPSLA’03).ACM,NewYork.
ENGLER,D.,CHEN,D.Y.,HALLEM,S.,CHOU,A.,ANDCHELF,B. 2001. Bugsasdeviantbehavior:A
generalapproachtoinferringerrorsinsystemscode.InProceedingsofthe18thACMSymposium
onOperatingSystemsPrinciples(SOSP’01).ACM,NewYork,57–72.
ERLINGSSON,U.,ABADI,M.,VRABLE,M.,BUDIU,M.,ANDNECULA,G.C. 2006. XFI:Softwareguards
for system address spaces. In Proceedings of the 7th USENIX OSDI. USENIX Association,
Monterey,CA,75–88.
FRASER, K., HAND, S., NEUGEBAUER, R., PRATT, I., WARFIELD, A., AND WILLIAMSON, M. 2004. Safe
hardware access with the Xen virtual machine monitor. In Proceedings of the Workshop on
OperatingSystemandArchitecturalSupportfortheOn-DemandITInfrastructure.
GUNAWI,H.S.,RUBIO-GONZALEZ,C.,ARPACI-DUSSEAU,A.C.,ARPACI-DUSSEAU,R.H.,ANDLIBLIT,B. 2008.
EIO:Errorhandlingisoccasionallycorrect.InProceedingsofthe6thUSENIXSymposiumon
FileandStorageTechnologies(FAST’08).USENIXAssociation,Monterey,CA,207–222.
HAGMANN,R. 1987. ReimplementingtheCedarfilesystemusingloggingandgroupcommit.In
Proceedingsofthe11thACMSymposiumonOperatingSystemsPrinciples(SOSP’87).ACM,New
York.
HERDER, J.N., BOS, H., GRAS, B., HOMBURG, P., AND TANENBAUM, A. S. 2006. Construction of a
highlydependableoperatingsystem.InProceedingsofthe6thEuropeanDependableComputing
Conference.
HERDER,J.N.,BOS,H.,GRAS,B.,HOMBURG,P.,ANDTANENBAUM,A.S. 2007. Failureresiliencefor
devicedrivers.InProceedingsofthe2007IEEEInternationalConferenceonDependableSystems
andNetworks.IEEE,LosAlamitos,CA,41–50.
HITZ,D.,LAU,J.,ANDMALCOLM,M. 1994. FilesystemdesignforanNFSfileserverappliance.In
ProceedingsoftheUSENIXWinterTechnicalConference.USENIXAssociation,Monterey,CA.
KIDDER,T. 1981. SoulofaNewMachine.Little,Brown,Boston,MA.
KLEIMAN, S. R. 1986. Vnodes: An architecture formultiple file systemtypes in Sun UNIX. In
ProceedingsoftheUSENIXSummerTechnicalConference.USENIXAssociation,Monterey,CA,
238–247.
KOLDINGER, E., CHASE, J., AND EGGERS, S. 1992. Architectural support for single address space
operatingsystems.InProceedingsofthe5thInternationalConferenceonArchitecturalSupport
forProgrammingLanguagesandOperatingSystems(ASPLOSV).
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 29 -->
Membrane: OperatingSystemSupportforRestartableFileSystems • 11:29
Kropp, N.P., Koopman, P.J., and Siewiorek, D.P. 1998. Automated robustness testing of off-
the-shelfsoftwarecomponents.InProceedingsofthe28thInternationalSymposiumonFault-
TolerantComputing(FTCS-28).
LARUS,J. 2005. Thesingularityoperatingsystem.Seminar,UniversityofWisconsin,Madison.
LEVASSEUR, J., UHLIG, V., STOESS, J., AND GOTZ, S. 2004. Unmodified device driver reuse and
improvedsystemdependabilityviavirtualmachines.InProceedingsofthe6thUSENIXOSDI.
USENIXAssociation,Monterey,CA
LU,S.,PARK,S.,SEO,E.,ANDZHOU,Y. 2008. LearningfromMistakes—Acomprehensivestudyon
realworldconcurrencybugcharacteristics.InProceedingsofthe13thInternationalConference
onArchitecturalSupportforProgrammingLanguagesandOperatingSystems(ASPLOSXIII).
MATHUR,A.,CAO,M.,BHATTACHARYA,S.,DILGER,A.,TOMAS,A.,VIVIER,L.,ANDS.A.S.,B. 2007. The
newExt4filesystem:currentstatusandfutureplans.InOttawaLinuxSymposium(OLS’07).
MCVOY, L.W. AND KLEIMAN, S.R. 1991. Extent-like performance from a UNIX file system. In
ProceedingsoftheUSENIXWinterTechnicalConference.USENIXAssociation,Monterey,CA,
33–43.
MILOJICIC,D.,MESSER,A.,SHAU,J.,FU,G.,ANDMUNOZ,A. 2000. Increasingrelevanceofmemory
hardwareerrors:Acaseforrecoverableprogrammingmodels.InProceedingsofthe9thACM
SIGOPSEuropeanWorkshop.ACM,NewYork.
MOGUL, J. C. 1994. A better update policy. In Proceedings of the USENIX Summer Technical
Conference.USENIXAssociation,Monterey,CA.
PETERSON,Z.ANDBURNS,R. 2005. Ext3cow:atime-shiftingfilesystemforregulatorycompliance.
Trans.Storage1,2,190–212.
PRABHAKARAN, V., BAIRAVASUNDARAM, L.N., AGRAWAL, N., GUNAWI, H.S., ARPACI-DUSSEAU, A.C., AND
ARPACI-DUSSEAU,R.H. 2005. IRONfilesystems.InProceedingsofthe20thACMSymposium
onOperatingSystemsPrinciples(SOSP’05).ACM,NewYork,206–220.
QIN,F.,TUCEK,J.,SUNDARESAN,J.,ANDZHOU,Y. 2005. Rx:Treatingbugsasallergies.InProceedings
ofthe20thACMSymposiumonOperatingSystemsPrinciples(SOSP’05).ACM,NewYork.
REISER,H. 2004. ReiserFS.www.namesys.com.
ROSENBLUM,M.ANDOUSTERHOUT,J. 1992. Thedesignandimplementationofalog-structuredfile
system.ACMTrans.Comput.Syst.10,1,26–52.
SCHROCK,E. 2005. UFS/SVMvs.ZFS:Codecomplexity.http://blogs.sun.com/eschrock/.
SHAPIRO,J.S.ANDHARDY,N. 2002. EROS:Aprinciple-drivenoperatingsystemfromtheground
up.IEEESoftw.19,1.
SWEENEY,A.,DOUCETTE,D.,HU,W.,ANDERSON,C.,NISHIMOTO,M.,ANDPECK,G. 1996. Scalability
intheXFSfilesystem.InProceedingsoftheUSENIXAnnualTechnicalConference.USENIX
Association,Monterey,CA.
SWIFT, M.M., BERSHAD, B.N., AND LEVY, H.M. 2003. Improving the reliability of commodity op-
eratingsystems.InProceedingsofthe19thACMSymposiumonOperatingSystemsPrinciples
(SOSP’03).ACM,NewYork.
SWIFT,M.M.,ANNAMALAI,M.,BERSHAD,B.N.,ANDLEVY,H.M. 2004. Recoveringdevicedrivers.In
Proceedingsofthe6thSymposiumonOperatingSystemsDesignandImplementation(OSDI’04).
1–16.
TALAGALA,N.ANDPATTERSON,D. 1999. Ananalysisoferrorbehaviourinalargestoragesystem.
InProceedingsoftheIEEEWorkshoponFaultToleranceinParallelandDistributedSystems,
IEEE,LosAlamitos,CA.
TS’O,T. 2001. http://e2fsprogs.sourceforge.net.
TS’O, T. AND TWEEDIE, S. 2002. Future directions for the ext2/3 filesystem. In Proceedings of
the USENIX Annual Technical Conference, FREENIX Track. USENIX Association, Monterey,
CA.
WEIMER,W.ANDNECULA,G.C. 2004. Findingandpreventingrun-timeerror-handlingmistakes.
InProceedingsofthe19thACMSIGPLANConferenceonObject-OrientedProgramming,Systems,
Languages,andApplications(OOPSLA’04).ACM,NewYork.
WIKIPEDIA. 2009. Btrfs.en.wikipedia.org/wiki/Btrfs.
WILLIAMS,D.,REYNOLDS,P.,WALSH,K.,SIRER,E.G.,ANDSCHNEIDER,F.B. 2008. Devicedriversafety
throughareferencevalidationmechanism.InProceedingsofthe8thUSENIXOSDI.USENIX
Association,Monterey,CA.
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.

<!-- PAGE 30 -->
11:30 • S.Sundararamanetal.
YANG, J., SAR, C., AND ENGLER, D. 2006. EXPLODE: A lightweight, general system for finding
seriousstoragesystemerrors.InProceedingsofthe7thSymposiumonOperatingSystemsDesign
andImplementation(OSDI’06).
YANG,J.,TWOHEY,P.,ENGLER,D.,ANDMUSUVATHI,M. 2004. Usingmodelcheckingtofindserious
file system errors. In Proceedings of the 6th Symposium on Operating Systems Design and
Implementation(OSDI’04).
ZHOU, F., CONDIT, J., ANDERSON, Z., BAGRAK, I., ENNALS, R., HARREN, M., NECULA, G., AND BREWER,
E. 2006. SafeDrive: Safe and recoverable extensions using language-based techniques. In
Proceedingsofthe7thSymposiumonOperatingSystemsDesignandImplementation(OSDI’06).
ReceivedApril2010;revisedMay2010;acceptedJune2010
ACMTransactionsonStorage,Vol.6,No.3,Article11,Publicationdate:September2010.