# Figures & Tables

### Figure 1 (Page 1) ![fig-01](figures/fig-01.png)

**Caption:** Acommonreplace-via-renamepattern(a)caused
aswellasnewlibraryinterfacesforcrash-safeapplications.
the“ext4dataloss”incidentof2009[84].Onlytheordering
CategoriesandSubjectDescriptors D.4.3[OperatingSys- edgesin(b)areenforcedbytheext4filesystem,whichmay
tems]: File Systems Management; D.2.4 [Software Engi- splitthesinglewriteintosmalleractionswrite .Unexpected
n
neering]:Software/ProgramVerification on-diskstates(c)ariseifthesystemcrashesduringexecution.
Keywords Crashconsistency;filesystems;verification
etal.[62]andZhengetal.[92]showthatevenmatureap-
1. Introduction
plicationscontainseriouspersistencebugs,makingincorrect
Manyapplicationsinteractwithfilesystemsandusethemas assumptionsaboutthebehaviorofthefilesysteminterface.
persistentstoragethatwillbepreservedinthefaceofhard- To illustrate the challenges in writing crash-safe appli-
wareorsoftwarecrashes.Toachievetheintegrityproperties cations,considerthe2009“ext4dataloss”incident,where
theydesire,theseapplicationsmustusefilesysteminterfaces multipleusersreportedthat“prettymuchanyfilewrittentoby
correctly.Failuretodosocanleadtocorruptedapplication anyapplication”becameemptyafterasystemcrash[19,84].
stateandcatastrophicdataloss[83].RecentstudiesbyPillai The root cause was the pattern in Figure 1(a), intended to
atomicallyupdate“file”usingatemporaryfile.Duetomod-
ernfilesystemoptimizations,theeffectsoftheprogramdo
notnecessarilyreachdiskintheordertheyareexecuted—
Permissiontomakedigitalorhardcopiesofpartorallofthisworkforpersonalorclassroomuseisgrantedwithout onlytheorderingsinFigure1(b)areenforced.Theseordering
feeprovidedthatcopiesarenotmadeordistributedforprofitorcommercialadvantageandthatcopiesbearthisnotice
andthefullcitationonthefirstpage.CopyrightsforcomponentsofthisworkownedbyothersthanACMmustbe relaxationsareusuallyinvisibletoapplicationsandprovide
honored.Abstractingwithcreditispermitted.Tocopyotherwise,torepublish,topostonservers,ortoredistributeto
lists,contacttheOwner/Author.Requestpermissionsfrompermissions@acm.orgorPublicationsDept.,ACM,Inc.,fax significant performance gains. But if the machine crashes
+1(212)869-0481.Copyright2016heldbyOwner/Author.PublicationRightsLicensedtoACM.
ASPLOS’16 April2–6,2016,Atlanta,Georgia,USA during out-of-order execution, the relaxations can become
Copyright©2016ACM978-1-4503-4091-5/16/04...$15.00
DOI:http://dx.doi.org/10.1145/2872362.2872406 visible.Inthiscase,therenamecanreachthediskbeforethe
83

<!-- PAGE 2 -->
writes.Ifthemachinecrashesbeforethewritespersist,users tests)andagainstrealfilesystems(tovalidateourmodels).
canseeemptyorpartialfiles,andlosetheoldfilecompletely, FERRITEexhaustivelyexploresallpossiblecrashbehaviors
asFigure1(c)shows.Onepossiblefixistoaddanfsync(fd) ofagivenlitmustest,bothbyexplicitenumerationandSMT-
beforeclosetoensureatomicity:applicationswillseeeither basedmodelchecking.Theenumerator(builtonQEMU[7])
theoldorthenewdata. executes tests against actual file system implementations,
Whoistoblameforsuchabug?Ononehand,application while the symbolic model checker (built in Rosette [80])
writers argue that file systems are “broken” [56] and are executes tests against formal specifications. We have used
tooaggressiveaboutbufferingandreorderingfileoperations. FERRITEbothtoconfirmknowncrash-safetyproblemsand
On the other hand, file system developers argue that this touncovernewproblemsinexistingwork.UnlikeFiSC[88]
behaviorisallowedbyPOSIXand,aswithrelaxedmemory and eXplode [89], which use model checking to discover
orderings,isnecessaryforperformance[41].Thistrade-off file system bugs, FERRITE focuses on distilling the crash
betweenconsistencyandperformancehaslongbeenapoint guaranteesprovidedbyafilesysteminterface.
ofcontentioninfilesystemdesign[26]. Weshowtheutilityofcrash-consistencymodelswithtwo
Thekeychallengeforapplicationwritersistounderstand proof-of-concepttoolsforapplicationwriters:
the precise behavior of file systems across system crashes.
• Averifierthatprovesthataprogramprovidesintended
ThePOSIXstandardislargelysilentontheguaranteesfile
crashguarantees(suchasatomicityanddurability)with
systeminterfacesshouldprovideintheeventofcrashes(see
respecttoanoperationalcrash-consistencymodel;
§2.1).Inpractice,applicationwritersmakeassumptionsabout
thecrashguaranteesprovidedbyfilesystems,andbasetheir • Asynthesizerthatinsertsaminimalsetoffsyncinvoca-
applicationsontheseassumptions(e.g.,filesystem-specific tionsintoaprogramtomakeitsatisfyintendedguarantees
optimizations adopted by GNOME [45] and SQLite [77]). withrespecttoanaxiomaticcrash-consistencymodel;and,
Beingtoooptimisticaboutcrashguaranteeshasledtoserious
Crash-consistencymodelsalsosuggestnewOSextensions
data losses [10, 46, 62, 92]. But being too conservative
tobettersupportwritingcrash-safeapplications.Ourexperi-
leadstoexpensiveandunnecessarysynchronization,costing
encewithdesigningandusingthesetoolsshowsthatcrash-
energy,performance,andhardwarelifespan[55].Itisthus
consistencymodelsofferapragmaticformalbasisforreason-
critical to describe crash guarantees of file systems in an
ingaboutcrashsafety,muchasmemoryconsistencymodels
unambiguousandaccessiblemanner.
doforreasoningaboutthecorrectnessofparallelprograms.
We propose to describe the behavior of file systems
In summary, the main contributions of this paper are:
across crashes as crash-consistency models, analogous to
(1) litmus tests and formal specifications for precisely de-
the memory consistency models [1, 75] used to describe
scribingfilesystemcrash-consistencymodels,(2)atoolkit
relaxedmemoryorderings.Forexample,theapplicationin
calledFERRITEforrunninglitmustestsagainstformalspeci-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 1 -->
Specifying and Checking File System Crash-Consistency Models
JamesBornholt AntoineKaufmann JialinLi ArvindKrishnamurthy EminaTorlak XiWang
UniversityofWashington
{bornholt,antoinek,lijl,arvind,emina,xi}@cs.washington.edu
Abstract
open
Applications depend on persistent storage to recover state
/* "file" has old data */
aftersystemcrashes.ButthePOSIXfilesysteminterfaces fd = open("file.tmp", ...);
write0
donotdefinethepossibleoutcomesofacrash.Asaresult,it write(fd, new, size);
isdifficultforapplicationwriterstocorrectlyunderstandthe close(fd);
rename("file.tmp", "file"); rename write1
orderingofanddependenciesbetweenfilesystemoperations,
whichcanleadtocorruptapplicationstateand,intheworst
(a) (b)
case,catastrophicdataloss.
Thispaperpresentscrash-consistencymodels,analogous
file’son-diskstate possibleexecutionsseenondisk
tomemoryconsistencymodels,whichdescribethebehavior
of a file system across crashes. Crash-consistency models
new open,write0,write1,rename,...
include both litmus tests, which demonstrate allowed and
open,write0,rename,write1,...
forbidden behaviors, and axiomatic and operational spec-
open,rename,write0,write1,...
old open,crash
ifications. We present a formal framework for developing
crash-consistencymodels,andatoolkit,calledFERRITE,for
open,write0,crash
validatingthosemodelsagainstrealfilesystemimplementa-
open,write0,write1,crash
empty open,rename,crash
tions.Wedevelopacrash-consistencymodelforext4,and
useFERRITEtodemonstrateunintuitivecrashb

</details>

---

### Figure 1 (Page 2) ![fig-01](figures/fig-01.png)

**Caption:** assumessequentialcrash-consistency—afteracrash,
ficationsandfilesystemimplementations,and(3)example
thesystemappearsasifitcommittedthesystemcallsinorder.
applicationsofcrash-consistencymodels.
Theext4filesystem,however,implementsaweakermodel,
The rest of this paper is organized as follows. §2 gives
whichallowsrenametobereorderedacrossawrite.
background on POSIX file systems. §3 introduces litmus
Crashconsistencymodels,aswithmemoryconsistency
tests and their results using FERRITE. §4 presents formal
models,taketwoforms:
specifications.§5describeshowFERRITEworks.§6demon-
• Litmustests:smallprogramsthatdemonstrateallowedor stratesapplicationsofcrash-consistencymodels.§7relates
forbiddenbehaviorsoffilesystemsacrosscrashes;and topreviouswork.§8concludes.
• Formalspecifications:axiomaticandoperationaldescrip-
tionsofcrash-consistencybehaviorusinglogicand(non- 2. Background
deterministic)statemachines,respectively.
ThissectionprovidesbackgroundonPOSIXfilesystemsand
onout-of-orderwritestodiskinreal-worldimplementations.
These forms of specification serve different purposes, and
neithercansupplanttheother.Formalspecificationsprovide
2.1 ThePOSIXfilesysteminterface
completedescriptionsof(dis)allowedcrashbehaviorsand,
assuch,provideabasisforautomatedreasoningaboutcrash ThePOSIXstandard[30]definesasetofsystemcallsforfile
guaranteesofapplications.Litmustests,ontheotherhand, systemaccess[67].Applicationsallocateafiledescriptorfor
provideapreciseandintuitivedescriptionthatiswellsuited afileordirectoryusingopen,tofurtherperformfileopera-
forcommunicatingtoapplicationdevelopers,aswellasfor tions(e.g.,writeandread)ordirectoryoperations(e.g.,link,
validatingformalmodelsagainstfilesystemimplementations. unlink,mkdir,andtheir*atvariants[79]).Theymayexplic-
We have developed FERRITE, a toolkit for executing itlyflushdatatodiskusingsyncorfsync,anddeallocatea
litmustestsagainstformalspecificationsofcrash-consistency filedescriptorusingclose.Acalltoclosefreesin-memory
models (to ensure that the specifications agree with the datastructuresbutneednotflushdatatodisk[43].
84

<!-- PAGE 3 -->
userspace thekerneldecidestoflushthedataorapplicationsexplicitly
invokesystemcallslikefsync.Lower-levellayersperform
applications
theirownoptimizationsbycachingandbatchingwrites.For
example,thedevicemappermaycachedatausingafaster,
systemcalls
kernel secondarydisk(e.g.,bcacheanddm-cache),whiletheblock
layer may sort and merge writes, as well as device drivers
filesystems&pagecache
anddiskcontrollers[32].
devicemapper Duetotheseoptimizations,theI/Ostackgenerallypersists
blocklayer datatodiskoutofprogramorder.Ordinarily,theintermediate
statesareinvisibletoapplications,whichretrievedatafrom
drivers
thecached,up-to-dateversion,andsobehaveasifthesystem
callswereexecutedsequentially(asrequiredbyPOSIX).But
diskcommands
hardware ifthesystemcrashes,theintermediatestatescanbeexposed.
Ourgoalinthispaperistopreciselydescribetheguarantees
diskcache
providedbyfilesystemsinthefaceofcrashes,withoutthe
stablestorage
need to understand details of the I/O stack or file system

<details>
<summary>Surrounding context</summary>

<!-- PAGE 2 -->
writes.Ifthemachinecrashesbeforethewritespersist,users tests)andagainstrealfilesystems(tovalidateourmodels).
canseeemptyorpartialfiles,andlosetheoldfilecompletely, FERRITEexhaustivelyexploresallpossiblecrashbehaviors
asFigure1(c)shows.Onepossiblefixistoaddanfsync(fd) ofagivenlitmustest,bothbyexplicitenumerationandSMT-
beforeclosetoensureatomicity:applicationswillseeeither basedmodelchecking.Theenumerator(builtonQEMU[7])
theoldorthenewdata. executes tests against actual file system implementations,
Whoistoblameforsuchabug?Ononehand,application while the symbolic model checker (built in Rosette [80])
writers argue that file systems are “broken” [56] and are executes tests against formal specifications. We have used
tooaggressiveaboutbufferingandreorderingfileoperations. FERRITEbothtoconfirmknowncrash-safetyproblemsand
On the other hand, file system developers argue that this touncovernewproblemsinexistingwork.UnlikeFiSC[88]
behaviorisallowedbyPOSIXand,aswithrelaxedmemory and eXplode [89], which use model checking to discover
orderings,isnecessaryforperformance[41].Thistrade-off file system bugs, FERRITE focuses on distilling the crash
betweenconsistencyandperformancehaslongbeenapoint guaranteesprovidedbyafilesysteminterface.
ofcontentioninfilesystemdesign[26]. Weshowtheutilityofcrash-consistencymodelswithtwo
Thekeychallengeforapplicationwritersistounderstand proof-of-concepttoolsforapplicationwriters:
the precise behavior of file systems across system crashes.
•

</details>

---

### Figure 2 (Page 3) ![fig-02](figures/fig-02.png)

**Caption:** LinuxI/Opathexample:fromapplicationstodisk. implementation.
As the effects of file and directory operations may be
2.3 Assumptions
cachedinmemory,thefsyncsystemcalliskeytoproviding
Unless otherwise specified, we assume that file systems
data integrity in the face of crashes. POSIX defines the
arePOSIX-compliant,runningintheirdefaultconfiguration
rationaleforfsync[58]:
mode, on a single disk, and accessed by a single-threaded
Thefsync()functionisintendedtoforceaphysical
application. We focus on what applications should expect
writeofdatafromthebuffercache,andtoassurethat
fromfilesystemsuponacleanrebootafterafail-stopcrash.
afterasystemcrashorotherfailurethatalldataupto
Wedonotconsiderdiskcorruptioncausedbybuggykernels,
thetimeofthefsync()callisrecordedonthedisk.
brokenhardware,ormalicioususers.
ButPOSIXislargelysilentoncrashguaranteesofcallsother
thanfsync.Forexample,thestandardrequiresrenametobe
atomic, in the sense that when there is no crash, reading 3. Litmustests
from the destination path can return only the old or new
In memory consistency models, a litmus test is a small
filecontent,notanintermediatestate.ButPOSIXdoesnot
programandanoutcomethatcommunicatesthereordering
specify what should happen when a crash occurs [6]. As
behaviorofthememorysystemtoapplicationwriters[4,31].
showninFigure1,filesystemscanexhibitunexpectedcrash
We adopt litmus tests to document the crash behavior of
behaviorsforsystemcallssuchasrename.
filesystems.Afilesystemlitmustestshowsaguaranteethe
applicationwritermightexpecttohold—forexample,that
2.2 Out-of-orderwrites
alaterwritebeingpersistedimpliesanearlierwriteisalso
Filesystemsimplementavarietyofmechanismstoprovide
persisted.Developerscanpreciselydocumentthebehaviorof
data integrity in the face of crashes. Early file systems re-
theirfilesystembylistingwhethercertainlitmustestsholdor
lied on check-and-repair tools such as fsck [51] to fix in-
not.Litmustestsarealsousefulforcross-validatingformal
consistent state on disk after a crash. Modern file systems
specificationsagainstrealimplementations.
adopt techniques such as write-ahead logging (or journal-
Thissectionillustratesfilesystemcrash-consistencybe-
ing) [27, 28, 54], log-structured file systems [69], copy-
haviorsusinglitmustests.OurFERRITEtoolkitcanexecute
on-write (or shadowing) [11, 17, 29, 44, 68], and soft up-
theselitmustestsagainstavarietyoffilesystems.Weshow
dates[25,50],amongmanyothers[15,16,24,57,59,85].
severalexamplesinwhichalitmustestclarifiesambiguous
But the modern operating system’s I/O stack complicates
documentationorcorrectsmisconceptionsinpriorresearch.
reasoningaboutfilesystemguarantees,asitoftenconsists
ofmultiplelayers,eachwithitsowncachingandreordering
3.1 Specifyinglitmustests
policies[72].
Asanexample,Figure2showsatypicaldatapathtaken InFERRITE,alitmustestconsistsofthreeparts:initialsetup,
by applications when storing data to disk on Linux. First, main body, and final checking. It can include POSIX file
applicationsinvokesystemcallssuchaswritetotransferdata systemcallsandcontrolflowconstructs(e.g.,dealingwith
from user space into the kernel. A file system may simply errors if a call fails). For presentation purposes, we omit
copy the data to the page cache and return to user space; errorhandlinginthissection,assumingthatallsystemcalls
pushingdatafurtherdownthestackwillhappenlater,when succeed.
85

<!-- PAGE 4 -->
Belowisasimpleexampleofalitmustest: main:
write(f, bs)
initial:
exists?:
f creat("f", 0600)
content("file") 6v as + bs
main:
write(f, "data") Thisproperty,alsoreferredas“safeappend”[61,77],ensures
fsync(f)
that no out-of-thin-air or garbage data can appear in a file.
mark("done")
close(f) Manyapplications(e.g.,Chrome[10])assumeprefixappend.
exists?: Butpopularfilesystems,suchasext4indefaultconfiguration,
marked("done") ^ content("f") 6= "data" donotguaranteethisproperty,asweshowin§3.5.
Theinitialsetupisoptional.Itstartswith“initial:”and
Ordered-file-overwrites. Most file systems reorder file
containsstatementstocreateaninitialfilesystemstateforthe
writes, which can lead to surprising results for application
mainbody.Itendswithanimplicitsync(i.e.,whole-system
writers who assume that these writes happen in program
flush).Iftheinitialsetupisomitted,themainbodyofthetest
order.Thefollowingtwolitmustestsexpressthiscommon
runsagainstanemptyfilesystem.
butunsoundassumption.
The main body starts with “main:” and runs after the
The ordered-same-file-overwrites test checks whether
initialsetup.Theprogrammaycrashatanypointinthemain
overwritestothesamefileareordered:
body.Aspecialpseudo-functionmarklabelsexternallyvisible
events (e.g., printing messages on screen or responding to initial:
N 40 * 1024
users);thelabelcanbeanyuniquestring.Weshownexthow
f creat("f", 0600)
tousemarkstodescribedurabilityproperties.
write(f, "0" * N)
Thefinalpartisalistofpredicatestobetested.Apredicate main:
inthelistholdsifthereexistsa(possiblycrashing)execution pwrite(f, "1", N - 1) # overwrite at offset N - 1
pwrite(f, "1", 0) # overwrite at offset 0
oftheprogramwhosefinalstatesatisfiesthepredicate.The
exists?:
helperfunctioncontent(name)returnsthefilecontentforthe
content("f")[0] = "1" ^ content("f")[N - 1] = "0"
givenfilename,or∅ifthefiledoesnotexist;marked(label)
The ordered-two-file-overwrites test checks whether
returnstrueifftheprogramcrashesafterthegivenlabel.
overwritestodifferentfilesareordered:
Intheaboveexample,theinitialstateconsistsofanempty
filef.Themainbodyofthetestappends“data”tothefile, initial:
callsfsync,andclosesthefile.Inthefinalpart,thepredicate f creat("f", 0600)
g creat("g", 0600)
checks whether there exists an execution in which the file
write(f, "0")
doesnotcontain“data”afterthe“done”point.
write(g, "0")
Intherestofthissection,weuselitmusteststoshowfile main:
systembehaviorthatmaybeunintuitivetoapplicationwriters. pwrite(f, "1", 0) # overwrite f at offset 0
pwrite(g, "1", 0) # overwrite g at offset 0
Thepredicatesinthefinalsectionaresurprisingoutcomes:
exists?:
a“sequential”filesystemthatperformsnoreorderingwill
content("f") ="0" ^ content("g") ="1"
disallowallthesesurprisingbehaviors(i.e.,noneofthetests’
predicateswillhold).
3.3 Litmustestsfordirectoryoperations
3.2 Litmustestsforfileoperations Litmustestsfordirectoryoperationscheckwhetheropera-
We use FERRITE to develop existing litmus tests for two tionstothesamedirectoryortotwodifferentdirectoriescan
typesoffilewrites:appendandoverwrite.Appendwritesare bereordered.Thetestsaresimilartothoseforfileoverwrites
generallymorecomplicated,involvingmultiplesteps(e.g., andsoweomitthem.ThereisadebateaboutwhetherPOSIX
updating inode, data block, and bitmap [5]) and delayed prescribes different guarantees for directory operations as
allocation[78].Moreover,theon-diskstatedependsonhow opposedtofileoperations[6].
thefilesystemordersupdatestometadata(e.g.,filesize)and
3.4 Litmustestsforfile-directoryoperations
newdata.Thefollowinglitmustestselucidatetheintended
behaviorofappendsandoverwrites. Theinterplaybetweenfileanddirectoryoperationsissubtle
and can have surprising consequences. We develop three
Prefix-append (PA). The prefix-append (PA) litmus test
litmusteststodemonstratesuchbehavior.Thefirsttestchecks
checkswhether,intheeventofacrash,afilealwayscontains
whetherupdatestoafileandtoitsparentdirectorycanbe
aprefixofthedatathathasbeenappendedtoit:
reordered. The next two tests check two widely assumed
initial: atomicitypropertiesofrename,whicharereferredtoas“safe
N 2500
rename”intheliterature.Weshow(§3.5)that“saferename”
as, bs "a" * N, "b" * N
propertiesarenotguaranteedbymostfilesystems,despite
f creat("file", 0600)
write(f, as) widespreadbeliefsotherwise[46,61,62].
86

<!-- PAGE 5 -->
4.1andFreeBSD10.2,allindefaultconfigurationmode(§5
filesystem kernel PA ARVR ACVR
willdetailhowFERRITEworks).Ourevaluationcoversfile
journaling systemsusingawiderangeofcrashrecoverytechniques.As
ext4 Linux explained earlier, most file systems reorder file overwrites
xfs Linux andsomeevenreorderdirectoryoperations;thisisconsistent
log-structured withpreviousreportsandweomitthecorrespondingresults.
f2fs[39] Linux We highlight three tests—PA, ARVR, and ACVR—for
nilfs2 Linux which FERRITE’s results differ from common belief and
copy-on-write previousstudies.TheresultsareshowninFigure3.Unlike
btrfs[68] Linux ambiguousdocumentation,theselitmustestsshowprecisely
softupdates(SU+J) whichunexpectedbehaviorsareallowedbyeachfilesystem.
ufs2[50] FreeBSD
Prefix-append (PA) is not guaranteed by several file sys-
tems,includingext4,Samsung’snewfilesystemf2fs,and

<details>
<summary>Surrounding context</summary>

<!-- PAGE 3 -->
userspace thekerneldecidestoflushthedataorapplicationsexplicitly
invokesystemcallslikefsync.Lower-levellayersperform
applications
theirownoptimizationsbycachingandbatchingwrites.For
example,thedevicemappermaycachedatausingafaster,
systemcalls
kernel secondarydisk(e.g.,bcacheanddm-cache),whiletheblock
layer may sort and merge writes, as well as device drivers
filesystems&pagecache
anddiskcontrollers[32].
devicemapper Duetotheseoptimizations,theI/Ostackgenerallypersists
blocklayer datatodiskoutofprogramorder.Ordinarily,theintermediate
statesareinvisibletoapplications,whichretrievedatafrom
drivers
thecached,up-to-dateversion,andsobehaveasifthesystem
callswereexecutedsequentially(asrequiredbyPOSIX).But
diskcommands
hardware ifthesystemcrashes,theintermediatestatescanbeexposed.
Ourgoalinthispaperistopreciselydescribetheguarantees
diskcache
providedbyfilesystemsinthefaceofcrashes,withoutthe
stablestorage
need to understand details of the I/O stack or file system
Figure2.LinuxI/Opathexample:fromapplicationstodisk. implementation.
As the effects of file and directory operations may be
2.3 Assumptions
cachedinmemory,thefsyncsystemcalliskeytoproviding
Unless otherwise specified, we assume that file systems
data integrity in the face of crashes. POSIX defines the
arePOSIX-compliant,runningintheirdefaultconfiguration
rationaleforfsync[58]:
mode, on a single disk, and accessed by a single-threaded
Thefsync()functionisintendedtoforceaphysical
application. We focus on what a

</details>

---

### Figure 3 (Page 5) ![fig-03](figures/fig-03.png)

**Caption:** Characterizingfilesystemimplementationswith
FreeBSD’s default ufs2. This is particularly surprising for
litmustestsusingFERRITE:
ext4’sdefaultdata=orderedmode.Accordingtothismode’s
: FERRITEfoundnoexecutionsatisfyinganyofthetest’s
documentation[42],
predicates.
: FERRITE found an execution which allows unintuitive [ext4]logicallygroupsmetadatainformationrelated
behaviorandmaysurpriseapplicationwriters. todatachangeswiththedatablocksintoasingleunit
calledatransaction.Whenit’stimetowritethenew
Implied-directory-fsync. Thistestcheckswhetheranfsync- metadata out to disk, the associated data blocks are
edupdatetoafilecanbereorderedwiththecreationofthat writtenfirst.
file(i.e.,anupdatetoitsparentdirectory):
Manyapplicationwritersandresearchersinterpretedthisto
main:
mean that metadata updates (e.g., file size) would always
f creat("file", 0600)
write(f, data) reachdiskafterfiledata,andthustheprefix-appendproperty
fsync(f) shouldhold[10,55,62].
mark("written") However,weobservedfileswithout-of-thin-airtrailing
exists?:
nulls(i.e.,binaryzeros):acrashafterappending2500“a”s
marked("written") ^ content("file") =∅
andthen2500“b”sresultedinafileof4096bytes,with2500
Atomic-replace-via-rename (ARVR). The ARVR test ch- “a”sand1596nulls.Wefurtherobservedthatext4updated
ecks whether replacing file contents via rename is atomic thefilesizeto4096withoutwritingthefiledatablock(i.e.,
acrosscrashes(i.e.,thefilecontainseitheroldornewdata): 2500 “a”s and 1596 “b”s) first, which it did not consider
asan“associateddatablock.”WhenChromeOSdevelopers
initial:
observedsimilarbehavior,theext4developersexplainedthat
g creat("file", 0600)
write(g, old) it is “working as intended” [10]. Failing to anticipate this
main: behaviorcausesapplicationcrashes(uponrecovery)oreven
f creat("file.tmp", 0600) corrupteddata.
write(f, new)
rename("file.tmp", "file") Atomicreplace-via-rename(ARVR)isnotguaranteedby
exists?:
mostfilesystems,includingext4.Afterthe“ext4dataloss”
content("file") 6= old ^ content("file") 6= new
incident [84], the ext4 developers changed the behavior
of the file system to accommodate applications that use
Atomic-create-via-rename (ACVR). The ACVR test is a
thereplace-via-renamepatternbutdonotcallfsyncbefore
variation of the ARVR test in which the destination file
rename(seeFigure1).Thenewbehaviorisdescribedinthe
name does not exist initially. The test checks whether the
ext4documentation[42]:
destinationfileiseitherabsentorpresentinitsentirety:
main: [T]he data blocks of the new file are forced to disk
f creat("file.tmp", 0600) beforetherename()operationiscommitted.Thispro-
write(f, data) vides roughly the same level of guarantees as ext3,
rename("file.tmp", "file")
andavoidsthe“zero-length”problemthatcanhappen
exists?:
content("file") 6= ∅ ^ content("file") 6= data whenasystemcrashesbeforethedelayedallocation
blocksareforcedtodisk.
3.5 Characterizingfilesystemswithlitmustests
Thedocumentationseemstoimplythatitissafetoomitfsync
Weapplied FERRITE tocheckthelitmustestspresentedin in replace-via-rename, as understood by many application
this section against commonly used file systems on Linux writersandresearchers[41,46,62].Forexample,GNOME
87

<!-- PAGE 6 -->
anddpkgremovedthesecallstofsynconext4toimprove Program Executions. Programs update the state of an
performance,causingsomeuserstolosedata. underlying file system (Definition 1). As is common in
Applying FERRITE to the ARVR litmus test shows this axiomatic specifications of memory models, we describe
optimizationtobeunsoundonext4.Recentext4doeshave executionsofprogramsintermsoftheevents(Definition2)
a special workaround to reduce the chance of replace-via- that they generate, such as writing a block to a file or
renameproducingzero-lengthfilesbyforcingoutthenew renamingafile.Theseeventsareatomic,sowemodelhigh-
datablocksuponrename.However,renamedoesnotwaitfor level operating system procedures as emitting sequences
thisflushtocomplete,andthereforeprovidesnoatomicity of atomic events (e.g., a system call to write k ⇥n bytes
guarantee—it is possible to end up with only partial new generatesasequenceofnatomicwriteeventsthatwritek
contentafteracrash.Ofthefilesystemswetested,btrfsis bytes each). We distinguish between two kinds of events:
theonlyonethatprovidesthereplace-via-renameatomicity updateeventsmodifythestateoftheunderlyingfilesystem,
guarantee[13]. while synchronization events constrain the order in which
events may be generated when executing a program. A
Atomic create-via-rename (ACVR) offers atomicity guar-
sequence of events is called a trace (Definition 3), and a
anteesdifferenttothoseofatomicreplace-via-rename(ARVR)
crash-consistency model decides whether a given trace is
onsomefilesystems.Forexample,btrfsguaranteesARVR,
permissibleforaprogram.
butnotACVR.Forthisreason,theterm“saferename”[62]
cancauseconfusionforapplicationwriters. Definition 1 (File Systems). A file system σ is a tuple
hσ ,σ i, where σ is a map from object identifiers
Ourresultsshowthatlitmustestsprovideapreciseandin- meta data meta
(i.e., names) to natural numbers (analogous to inode num-
tuitive way of communicating crash-consistency behavior.
bers),andσ isamapfromnaturalnumbers(inodenum-
Incontrast,documentationforfilesystemsisoftenambigu- data
bers) to file system objects (analogous to inodes). Object
ous,andsotheintentoffilesystemdeveloperscanbeeasily
identifiersiaredrawnfromacountablyinfinitesetofsym-
misinterpretedbyapplicationwriters.
bolsI=F[D,consistingofdisjointsetsoffileidentifiers
F and directory identifiers D. We write f and d to denote
fileanddirectoryidentifiers,respectively,andwewriteσ(i)
4. Formalspecifications
to denote the object σ (σ (i)). A file object σ(f) is a
data meta
Litmus tests are an effective medium for communicating tuplehb,mi,wherebisafinitestringofbits,andmisafinite
file system crash behavior to application writers. But tests key-valuemapoffilemetadata.Adirectoryobjectσ(d)is
aloneareinsufficientforconstructingautomatedreasoning amapfromobjectidentifierstonaturalnumbers.Wewrite
tools,whichimproveapplicationreliabilityandprogrammer σ(i)=?whentheobjectσ(i)hasnotbeencreated;thatis,
productivity.Thissectionpresentsaformalframeworkfor σ (i)=?.
meta
specifyingfilesystemcrash-consistencymodels,analogous
Definition 2 (Events). A file system event represents an
tomemoryconsistencymodels.In§6,weuseformalcrash-
atomic access to the file system σ. There are two kinds of
consistencymodelsexpressedinthisframeworktodevelop
events: update events and synchronization events. Update
automatedverificationandsynthesistools.
eventsatomicallymodifythefileanddirectoryobjectsinσ.
Acrash-consistencymodeldefinesthepermissiblestates
Synchronizationeventssynchronizeaccessesto(partsof)σ.
of a file system after a crash. We develop two styles of
Updateeventsincludewritestofile(meta)dataandupdates
specification:axiomaticandoperational.Axiomaticmodels
todirectorymaps:
describe valid crash behaviors declaratively, using a set of
axiomsandorderingrelations,whileoperationalmodelsare
• write(f,a,d)updatestheaddressaofthefilef tocontain
abstractmachinesthatsimulaterelevantaspectsoffilesystem
the data d (i.e., b[a] = d for σ(f) =h b,mi after the
behavior(suchascrashes,caching,etc.).Weshowbothkinds
update).
ofmodelsfortwoexamplefilesystems:seqfs,anidealfile
• setattr(f,k,v)updatesthemetadataattributekofthefile
systemwithstrongcrashconsistencyguarantees(analogous
f tocontainthevaluev(i.e.,m[k]=v forσ(f)=hb,mi
tosequentialconsistency[38]),andext4,arealfilesystem
aftertheupdate).
with weak consistency guarantees (analogous to a weak
• extend(f,a,d,s) sets the “size” attribute of f to s, and
memorymodel).
writesthedatadtotheaddressa(i.e.,m[“size”]=s and
b[a] =d for σ(f) =h b,mi after the update). extend is
4.1 Axiomaticspecifications usedtoimplementfileappendoperations.
An axiomatic crash-consistency model consists of a set of • link(i1,i2)updatesi2’sbindingtoreflectthatofi1 (i.e.,
rules, or axioms, that specify whether a given execution σ meta(i2)=σ meta(i1)andσ meta(i1)isunchangedafterthe
of a program is allowed. We first define programs and update).
their executions (Definitions 1–3), and then define crash- • unlink(i) removes the binding for i (i.e., σ (i) = ?
meta
consistencymodels(Definitions4–7). aftertheupdate).
88

<!-- PAGE 7 -->
• rename(i1,i2)linksi2toi1andunlinksi1wheni1 6=i2; {permissions 7! “0600”,...}. Assuming that the pwrite
otherwisenothingchanges. operations generate one write event each, the canonical
trace for the litmus test is τ = [e0,e1,e2], where e0 =
Synchronizationeventsincludewritebarriers,aswellas
write(f,0,“1”), e1 = write(g,0,“1”), and e2 = fsync(g).
externallyobservablenon-file-systemevents(suchassending
The valid traces, besides τ, are t1 = [e1,e0,e2] and t2 =
amessageoverthenetwork)andeventsforthebeginningand
[e1,e2,e0]. None of the other permutations of τ are valid
endofatransaction:
tracesbecausetheyviolatebarriersemantics.Anyprefixof
• fsync(i)synchronizesaccessestothefileordirectoryi. τ, t1, or t2 forms a crash trace—intuitively, a crash trace
• sync()synchronizesaccessestoallfilesanddirectoriesin representsthecrashofavalidexecutionataparticularpoint.
thefilesystem.
Crash-Consistency Models. A crash-consistency model
• mark(l)marksanexternallyobservableeventidentified (Definition 4) determines which valid program traces are
bytheuniquelabell. permissible, and therefore, what file system states may be
• begin()beginsanewtransaction. observedafteracrash.Thestrongestconsistencymodelis
• commit()endsthecurrenttransaction. SequentialCrash-Consistency(SCC)(Definition5),which
permitsnore-orderingofeventsinthecanonicaltrace.That
Definition3(Traces). Atracet isasequenceoffilesystem
P
is,anexecutionofaprogramP mayonlyemitthecanonical
eventsgeneratedduringtheexecutionofaprogramP.We
trace τ . As a result, the crash behavior of an application
write todenotethetotalorderoneventsinducedbythe P
tP
running under SCC is easy to reason about, and it can be
tracet P:e1 
tP
e2 iffe1 occursbeforee2 inthetracet P.
connecteddirectlytoprogramtext.SCCcanbethoughtofas
EachprogramP hasacanonicaltrace,τ ,whichisfreeof
P
theanalogueofsequentialconsistencyformemorymodels.
crashes and generates events in the order specified by the
Real file systems, however, implement weaker mod-
syntaxofP.Atracet isvalidiffitsatisfiesthefollowing
P
els (Definition 6), which permit additional valid traces. In
conditions:
particular, we say that a crash consistency model M1 is
• t isapermutationofτ .
P P weaker than a model M2 iff M1 permits a superset of the
• t P respectsthesynchronizationsemanticsofτ P.Thatis, validtracespermittedbyM2foreveryprogram.Themodel
e i  tP e j whene i  τP e j andanyofthefollowinghold: providedbytheext4filesystem,forexample,isweakerthan
e iisanfsync,sync,mark,begin,orcommitevent; SCC, permitting re-orderings of updates to different files
e isasync,begin,orcommitevent; (amongotherrelaxations).Definition7givesanaxiomatic
j
e isanfsynceventoniande isanupdateeventoni. specificationofext4inourframework,obtainedbyreading
j i
• t respectstheupdatesemanticsofτ .Thatis,applying thedocumentationandempiricallyobservingitsbehavioron
P P
the update events in the order specified by t to a file litmustestsusingFERRITE.Asweshowin§6,suchaspeci-
P
systemσleavesσinthesamestateasapplyingtheupdate ficationclarifiesthecontractbetweentheapplicationandthe
eventsintheorderspecifiedbyτ . underlyingfilesystem,andenablesautomaticsynthesisofa
P
minimalsetofbarriersthatensureatomicityanddurability
Acrashtrace,c ,isaprefixofavalidtracet thatrespects
P P afteracrash.
transactional semantics: c contains the same number of
P
beginandcommitevents.Boththeemptytraceandt itself Definition4(Crash-ConsistencyModel). Acrash-consistency
P
are crash traces of t . We omit the subscript P from the modelM relatesanarbitraryvalidtraceofaprogramP to
P
notationwhentheprogramP isirrelevantorclearincontext. itscanonicaltrace.WesaythatM permitst P iffM(t P,τ P)
evaluatestotrue.
Example1. Toillustrateourmodeloffilesystems,events,
andtraces,considerthefollowinglitmustest: Definition5(SequentialCrash-Consistency(SCC)). Avalid
tracet ofaprogramP issequentiallycrash-consistentiff
initial: P
t =τ .Thatis,SCC(t ,τ ),t =τ .
f creat("f", 0600) P P P P P P
g creat("g", 0600)
Example 2. Consider the litmus test from Example 1.
write(f, "0")
For this test, SCC permits only the canonical trace τ =
write(g, "0")
main: [e0,e1,e2]. No crash trace (i.e., prefix) of τ results in the
pwrite(f, "1", 0) specifiedfinalstatecontent(f) =“0” ^content(g) =“1” ,
pwrite(g, "1", 0)
andsotheSCCmodeldoesnotallowthesurprisingbehavior
fsync(g)
exists?: ofthistest.
content("f") ="0" ^ content("g") ="1"
Example 3. FSCQ [14] is a file system that is verified to
Suppose that we execute this test on an empty file system becrash-safe:amachine-checkableproofinCoqshowsthat
σ (i.e., σ(i) = ? for all identifiers i). The initial setup FSCQ will always recover correctly after a crash. FSCQ
updatestheabstractstateofσtoincludethebindingsσ(f)= wrapseachPOSIXsystemcallintoatransactioncommitted
hb,mi and σ(g) =h b,mi, where b = “0” and m = toawrite-aheadlog,andsoeachsystemcallisbothatomic
89

<!-- PAGE 8 -->
andpersistent.Inourformalization,thecanonicaltraceτ P σ0 =FLUSH(APPLY(P[p],σ))
for a program P running on FSCQ includes a begin event hσ,pi!hσ0 ,p+1i
STEPSEQ
before the sequence of events generated by each system
call,andacommiteventafterthoseevents.Forexample,a CRASH
writesystemcallonFSCQmayproducethecanonicaltrace
hσ,pi!hσ,?i
τ
P
= [begin,write0,...,write n,commit] (with one write
i Figure4.AnoperationalmodelforSCC(Definition5).
perblock).Thiscanonicaltraceyieldsonlytwovalidcrash
traces:theemptytraceandτ
P
itself. σ0 =APPLY(P[p],σ)
0
STEP CRASH
Definition6(WeakerCrash-ConsistencyModel). Acrash- hσ,pi!hσ ,p+1i hσ,pi!hσ,?i
consistency model M1 is weaker than the model M2 iff 0
σ =PARTIALFLUSH(σ)
M2(t P,τ P) =) M1(t P,τ P)foreveryvalidtracet
P
and
0
NONDET
hσ,pi!hσ ,pi
itscorrespondingcanonicaltraceτ .
P
Definition 7 (ext4 Crash-Consistency). Let t be a valid Figure5.Asampleoftheext4operationalmodel.
P
traceandτ thecorrespondingcanonicaltrace.Wesaythat
P
plehσ ,σ i,whereσ andσ arethemselves
t is ext4 crash-consistent iff e  e for all events inCore onDisk inCore onDisk
P i tP j
tuplesoftheformhσ ,σ i,asdefinedpreviously(Def-
e ,e suchthate  e andatleastoneofthefollowing meta data
i j i τP j
inition 1). Events update the volatile state of the files they
conditionsholds:
interactwith,occurringintheorderspecifiedbythesyntax
1. e and e are metadata updates to the same file: e = ofaprogramP.ThestatemachineM non-deterministically
i j i
setattr(f,k ,v )ande =setattr(f,k ,v ). choosestopersist(someof)theseupdatestodisk,ortocrash.
i i j j j
2. e and e are writes to the same block in the same Figure4showsanexampleoperationalspecificationof
i j
file: e = write(f,a ,d ), e = write(f,a ,d ), and sequentialcrash-consistency.Wemodelthemachinestateas
i i i j j j
sameBlock(a i,a j), where sameBlock is an implemen- apairhσ,pi,whereσ =hσ inCore,σ onDiskiisthecurrentstate
tation-specificpredicate. ofthefilesystem,andptheprogramcounter(anindexinto
3. e and e are updates to the same directory: args(e )\ theprogramP).TheAPPLYfunctionexecutesthesemantics
i j i
args(e j) 6= ;, where args(link(i1,i2)) = {i1,i2}, of an event as given in Definition 2. The FLUSH function
args(unlink(i1)) = {i1}, and args(rename(i1,i2)) = flushes the volatile state of all files to disk. The STEPSEQ
{i1,i2}. rule says that the volatile state is flushed to disk at every
4. e i is a write and e j is an extend to the same file: e i = step. In other words, σ inCore = σ onDisk at any point during
write(f,a ,d )ande =extend(f,a ,d ,s). execution. The non-deterministic rule CRASH can halt the
i i j j j
programatanypoint(denotedbysettingtheprogramcounter
Example4. ConsideragainthelitmustestfromExample1. to ?). It is easy to see that a machine executing these two
Theext4crash-consistencymodelpermitseveryvalidtrace rulescanonlyproducethecanonicaltrace(oritsprefix)of
(i.e., τ, t1, and t2) of the program. Crash traces (i.e., pre- anyprogramP.
fixes)oftwoofthesetraces(t1andt2)satisfythepredicate Figure5showsthekeyrulesforanoperationalspecifica-
content(f) = “0”^content(g) = “1”,andsounlikeSCC, tionofext4.Theext4modelpermitsmorenon-determinism
ext4allowsthesurprisingbehaviorofthistest.Theprogram- than the sequential model: the NONDET rule may transi-
mercanensurethatthetestexhibitsonlytheSCCbehaviors tionwithoutperformingthenexteventintheprogram.The
onext4byinsertinganfsync(f)barrierafterthewritetof. PARTIALFLUSHfunctionnon-deterministicallyflushesnone,
some, or all of each file in the file system. For space rea-
Note that a crash-consistency model does not include
sons,weomitafulldescriptionoftherulesforext4,butin
an explicit model of hardware disk behavior. Instead, the
§6.2,wedescribeaDafny-basedverifierforapplication-level
reorderings and caching behaviors of hardware disks are
propertiesthatusesthisoperationalcrash-consistencymodel.
implicitintheallowedreorderingsandinthesemanticsof
updateandsynchronizationevents.In§5,wedescribehow
5. Makingspecificationsexecutable
FERRITE simulatestheintermediatestatesofthehardware
diskafteracrash,andsoacrash-consistencymodeldeveloped ThissectiondescribesFERRITE,asuiteofautomatedtools
withFERRITEimplicitlycaptureshardwarebehavior. forreasoningaboutcrash-consistencymodels.FERRITEcon-
sists of two tools—an explicit enumerator and a bounded
4.2 Operationalspecifications
model checker—which exhaustively explore all possible
An operational crash-consistency model takes the form of crash behaviors of a litmus test (§3). The enumerator ex-
anon-deterministicstatemachineM,whichusesidealized ecuteslitmustestsagainstactualfilesystemimplementations
components—mapsandtuples—toabstracttheimplementa- to determine the set of all possible crash behaviors. The
tiondetailsofrealfilesystems.Wemodelthepersistent(on- modelcheckerexecuteslitmustestssymbolicallyagainstan
disk)andvolatile(in-core)stateofafilesystemσwithatu- axiomaticspecification(§4.1).Together,thesetoolsenable
90

<!-- PAGE 9 -->
schedules.Specifically,itallowstwodiskoperationso and
diskcommands description i
o tobereorderedunlessoneofthefollowingistrue:
write(blockID,data) writedatatoagivenblock j
flush() flushdiskcachetostablestorage • eithero oro isaflush;
i j
trim(blockID) wipeagivenblock
mark(label) labelexternallyobservableevent • o iando j arechangestothesameblock;
• o isamarkcommand.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 5 -->
4.1andFreeBSD10.2,allindefaultconfigurationmode(§5
filesystem kernel PA ARVR ACVR
willdetailhowFERRITEworks).Ourevaluationcoversfile
journaling systemsusingawiderangeofcrashrecoverytechniques.As
ext4 Linux explained earlier, most file systems reorder file overwrites
xfs Linux andsomeevenreorderdirectoryoperations;thisisconsistent
log-structured withpreviousreportsandweomitthecorrespondingresults.
f2fs[39] Linux We highlight three tests—PA, ARVR, and ACVR—for
nilfs2 Linux which FERRITE’s results differ from common belief and
copy-on-write previousstudies.TheresultsareshowninFigure3.Unlike
btrfs[68] Linux ambiguousdocumentation,theselitmustestsshowprecisely
softupdates(SU+J) whichunexpectedbehaviorsareallowedbyeachfilesystem.
ufs2[50] FreeBSD
Prefix-append (PA) is not guaranteed by several file sys-
tems,includingext4,Samsung’snewfilesystemf2fs,and
Figure3.Characterizingfilesystemimplementationswith
FreeBSD’s default ufs2. This is particularly surprising for
litmustestsusingFERRITE:
ext4’sdefaultdata=orderedmode.Accordingtothismode’s
: FERRITEfoundnoexecutionsatisfyinganyofthetest’s
documentation[42],
predicates.
: FERRITE found an execution which allows unintuitive [ext4]logicallygroupsmetadatainformationrelated
behaviorandmaysurpriseapplicationwriters. todatachangeswiththedatablocksintoasingleunit
calledatransaction.Whenit’stimetowritethenew
Implied-directory-fsync. Thistestcheckswhetheranfsync- metadata out to disk, the associated data blocks are
edupdatetoaf

</details>

---

### Figure 6 (Page 9) ![fig-06](figures/fig-06.png)

**Caption:** Diskcommandssupportedby FERRITE’svirtual i
disk; mark is a pseudo-command that corresponds to the CapturinghardwarebehaviorinadiskmodelallowsFERRITE
pseudo-functionofthesamenameinlitmustests(see§3.1). toeasilysimulateacrashatanypointduringP’sexecution,
andobservetheresultingintermediatestate.Thisguarantees
filesystemdeveloperstocreatehighfidelityspecifications thatallpossiblecrashstatesareobserved.
of crash behavior: the model checker ensures that the for- The enumerator executes litmus tests by intercepting
malizations(dis)allowrepresentativebehaviorsencodedin systemcallsandforwardingthemtoanunderlyingguestOS
litmustests,andtheenumeratorensuresthatthelitmustests runninginQEMU[7].TheguestOShasanattachedvirtual
are indeed representative of the behavior of the actual file diskprovidedby FERRITE.Thetargetfilesystem,running
systemimplementations. intheguestOS,issuesdiskcommandstothisvirtualdisk,
whichareforwardedto FERRITE toberecordedinatrace.
5.1 Executingtestsagainstfilesystemimplementations OnceexecutionofP iscomplete,theenumeratorproduces
allpossiblereorderingsofthetraceaccordingtothechosen
Thepossiblereorderingbehaviorsofafilesystemareoften
diskmodel,andforeachtrace,producesallpossibleprefixes.
subtleeventotheirdevelopers.Priorexperiencewithmemory
Eachprefixproducesadiskimagefilethatcorrespondsto
modelshasdemonstratedtheutilityoftoolssuchasDIY[3]
a possible disk state after a crash. The enumerator finally
that execute litmus tests against real hardware to observe
mountsthediskimageasaloopbackdeviceintheguestOS
possibleoutcomes.Tohelpspecificationwritersunderstand
torecoverthestateofthefileswrittenbyP.Optionally,the
thebehaviorsallowedbyafilesystem,FERRITEincludesan
enumeratorcanthenverifythepredicatesinthefinalsection
explicitenumeratorthatexecutesallpossiblecrashtracesof
ofthelitmustest(§3.1)againstthepossiblestates.Wehave
alitmustestagainstanactualfilesystemimplementation.
appliedenumerationtorunlitmustestsagainstfilesystems
TheenumeratortakesasinputalitmustestP andatarget
onLinuxandFreeBSD,withresultspresentedin§3.5earlier.
filesystem,andreportsallpossibleoutcomesofP onthatfile
system,includingpotentialcrashes.Thesystemcallsmade Limitations. Theresultoftheenumeratorisdependenton
byP passthroughseverallayersoftheI/Ostack(Figure2), aparticularimplementationofthefilesystemandtherestof
eachofwhichisfreetoreorderorbufferthemaccordingto theI/Ostack.Itisusefultoshowthatcertainsystemcallscan
itsownrules.Eventually,theoperatingsystemproducesdisk bereorderedbythefilesystem(assumingQEMUandtheI/O
commands,showninFigure6,whicharesenttothehardware stackarecorrect).Itcannotprovethattwosystemcallsmust
storagedevice.Thestoragedeviceisthenfreetoreorderand alwaysbeorderedevenifitneverseesacounter-examplein
bufferthoseeventsaccordingtoitsownrules.Thestateof theoutput;wecross-validatedwithdocumentationandwith
persistent storage after a crash therefore depends on both filesystemdevelopersforthosecases.
thetraceofdiskcommandsandthebehaviorofthestorage
5.2 Executingtestsagainstspecifications
device.
TogenerateallpossiblecrashstatesofthetestP,FERRITE Axiomaticspecificationsofcrashconsistencyareusefulonly
needstoobservetwosetsoftraces:(1)allpossiblesequences totheextentthattheyfaithfullycapturethebehavioroffile
of disk commands sent to the hardware, and (2) all possi- systemimplementations.Priorexperiencewithmemorymod-
blereorderingsofthosecommandsmadebythehardware. els [82] has shown that it is easy to accidentally write a
FERRITE determines the possible sequences of disk com- specificationthatisunder-constrained(allowingbehaviors
mandsbyexecutingP manytimes,asiscommonfortesting that should be forbidden) or over-constrained (forbidding
memorymodels[3,4].Butproducinghardwarereorderings behaviorsthatshouldbeallowed).Tohelpfilesystemdevel-
istrickier,sinceitalsorequiresproducingallintermediate opersavoidthesepitfallswhenspecifyingcrash-consistency
statesofthepersistentstorageinordertosimulatecrashes. models,FERRITEincludesamodelcheckerthatsymbolically
Inparticular,interposingonthehardwaretoinspectinterme- executesalitmustestagainstaspecification,ensuringthatthe
diate states or produce a crash at a certain point would be specification(dis)allowsthebehaviorsencodedinthetest.
expensiveandimprecise.Instead,FERRITEabstractsthebe- The model checker takes as input a litmus test P (§3)
haviorofstoragehardwarewithadiskmodel,producingonly andanaxiomaticspecificationofacrash-consistencymodel
thecommandreorderingsthatsatisfyachosendiskmodel. M (§4),andcheckswhetherthepredicatesspecifiedinthe
Adiskmodelcapturestheallowedbehaviorsofthedisk exists? section of the test are satisfied by any execution
hardware. FERRITE implements a default disk model that of the body. Conceptually, the model checker works by
resembles a disk with a large volatile cache and arbitrary generating all crash traces of P that are permitted by M
91

<!-- PAGE 10 -->
lowsourmodelcheckertoscaletotheselitmustestswithout
; SCC permits no reorderings
(define (SCC-reorder? e1 e2) #f) manualintervention.
; ext4 forbids the reorderings in Definition 7 6. Experiencewithspecifications
(define (ext4-reorder? e1 e2)
(and Inthissectionwedemonstratethatformalspecificationsare
(not (metadata-same-ino-deps? e1 e2)) ; (1)
usefulforbuildingtoolsthatcanaidapplicationwriters.We
(not (same-file-block-deps? e1 e2 BLOCK_SIZE)) ; (2)
(not (dir-same-ino-deps? e1 e2)) ; (3) alsodiscusshowapplicationscanbenefitfromsupportfrom
(not (file-write-extend-deps? e1 e2)))) ; (4) theoperatingsystemandhardware.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 9 -->
schedules.Specifically,itallowstwodiskoperationso and
diskcommands description i
o tobereorderedunlessoneofthefollowingistrue:
write(blockID,data) writedatatoagivenblock j
flush() flushdiskcachetostablestorage • eithero oro isaflush;
i j
trim(blockID) wipeagivenblock
mark(label) labelexternallyobservableevent • o iando j arechangestothesameblock;
• o isamarkcommand.
Figure6.Diskcommandssupportedby FERRITE’svirtual i
disk; mark is a pseudo-command that corresponds to the CapturinghardwarebehaviorinadiskmodelallowsFERRITE
pseudo-functionofthesamenameinlitmustests(see§3.1). toeasilysimulateacrashatanypointduringP’sexecution,
andobservetheresultingintermediatestate.Thisguarantees
filesystemdeveloperstocreatehighfidelityspecifications thatallpossiblecrashstatesareobserved.
of crash behavior: the model checker ensures that the for- The enumerator executes litmus tests by intercepting
malizations(dis)allowrepresentativebehaviorsencodedin systemcallsandforwardingthemtoanunderlyingguestOS
litmustests,andtheenumeratorensuresthatthelitmustests runninginQEMU[7].TheguestOShasanattachedvirtual
are indeed representative of the behavior of the actual file diskprovidedby FERRITE.Thetargetfilesystem,running
systemimplementations. intheguestOS,issuesdiskcommandstothisvirtualdisk,
whichareforwardedto FERRITE toberecordedinatrace.
5.1 Executingtestsagainstfilesystemimplementations OnceexecutionofP iscomplete,theenumeratorproduces
allpossiblereorderingsofthetraceaccordingtothechose

</details>

---

### Figure 7 (Page 10) ![fig-07](figures/fig-07.png)

**Caption:** Rosettespecificationsofthereorderingrulesfor 6.1 Synthesis
theSCC(Definition5)andext4(Definition7)models. Ratherthanrequireapplicationwriterstomanuallyensure
crash safety of their programs, formal crash-consistency
specificationsallowustosynthesizesufficientbarriersforan
(Definition4),andcheckingeachpredicateagainstthatset. implementation so that it satisfies the desired crash-safety
In particular, the checker produces the set of crash traces properties. In particular, the application writer develops
T = {c |c isacrashtraceoft andM(t ,τ )},where theprogramP assumingsequentialcrash-consistency.The
P P P P P
τ isthecanonicaltraceofP.Then,itcheckswhetherany synthesizerthentransformsP,byinsertingaminimalsetof
P
predicateinP issatisfiedbysometraceinT.Ifso,thecrash-
barriers,sothattheresultingprogramP0behavesjustlikeP
consistencymodelM allowssomesurprisingbehavior.This underagivenweakercrash-consistencymodel,suchasext4.
outcomecanbecross-checkedagainsttheactualfilesystem We built a proof-of-concept synthesizer on top of the
implementationusingFERRITEtoconfirmthemodelisnot FERRITE model checker described in §5.2. The synthe-
tooweak. sizerusesRosette’simplementation[80]ofcounterexample-
WeimplementedthemodelcheckerinRosette[80],apro- guided inductive synthesis (CEGIS) [73, 74] to generate
gramminglanguagethatextendsRacket[23]withfeatures
candidateprogramsP0andverifythattheypreserveP’sguar-
for program synthesis and verification, based on an under- anteesoneverypermittedtrace.Thesynthesizergenerates
lyingSATorSMTsolver[21,81].Thespecificationwriter candidateprogramsP0 byinsertingnewfsyncinvocations
uses Rosette to encode the axiomatic specification of the intoP.Moreover,thesynthesizerautomaticallyoptimizesthe
crash-consistencymodelM,andthemodelcheckerprovides insertionofbarriers,suchthattheprogramP0 containsthe
asimpleDSLforexpressingthelitmustestP.Thespecifi- minimalnumberofadditionalfsyncinvocationsnecessaryto
cationM iswrittensimplyasaprocedurethattakesasinput guaranteethedesiredsafetyproperties.
twoeventsfromthecanonicaltrace,e1 
τP
e2,andreturns To illustrate, consider the atomic-replace-via-rename
trueiffM allowsthesetwoeventstobereordered.Figure7 (ARVR)litmustestin§3.4.Thisprogramguaranteesatom-
showsthespecificationsfortheSCCandext4models,both icity under SCC. But recall from Figure 3 that it does not
ofwhicharedirecttranslationsofDefinitions5and7,respec- dosoonext4:afteracrash,itispossiblefor“file”tocon-
tively,intoRosette’ssyntax.Giventheseinputs,themodel tainneithertheoldnorthenewfilecontents.Toguarantee
checkerusesRosettetosymbolicallyexecuteP againstM, atomicity,wemustinsertadditionalsynchronization.Anaive
relyingontheSMTsolvertoimplicitlycheckP’sexists? solution would be to insert an fsync after each call in this
predicatesagainstthetracespermittedbyM,asdescribed program, but this is unnecessarily conservative and poten-
above. tiallyinhibitsperformance.Oursynthesizerinsteadchooses
We applied the model checker to validate the SCC and toinsertanfsync(f)afterthewriteoperation.Thissingle
ext4 specifications against our litmus tests (§3). The SCC fsyncissufficienttoguaranteeatomicityforthisprogramon
specification,byconstruction,doesnotpermitanyofthesur- ext4. The synthesizer automatically generates and verifies
prisingresultsinthetests,andourmodelcheckerconfirmed thisprograminunder30seconds,withsimilarperformance
thistobethecase.Theext4specification,ontheotherhand, onalltheotherlitmustestsin§3.Whileoursynthesizerisa
isexpectedtoallowsomeofthelitmustests,sincetheactual proof-of-concept,commonoptimizations(e.g.,Fender[37])
ext4implementationdoesaswell(§3.5).Themodelchecker wouldallowittoscaletolargerprograms.
confirms that the specification behaves like the implemen-
6.2 Verification
tationonalltests.Allofthecheckscompletewithinafew
seconds. In general, implementing a SAT/SMT-based tool To demonstrate the use of operational crash-consistency
thatscalestoourlitmustests—whichmanipulatefileswith models (§4.2), we developed a verification framework in
thousandsofbytes—wouldrequirehand-craftedencodings Dafny[40]basedonouroperationalmodelofext4,andwe
andsignificanttimeinvestment(aswiththespecializeden- applied it to prove crash safety of several small programs.
codings[48,82,90]forcheckinglitmustestsagainstmemory Dafnyproofsinourframeworkareunbounded,unlikethose
models).However,Rosette’saggressivepartialevaluational- producedbytheFERRITEmodelchecker.Inparticular,given
92

<!-- PAGE 11 -->
aprocedurethattakesasinputafile,Dafnyprovesitscrash- tionscaneasilyoverlook.Onesolutionistoprovideinterfaces
safety with respect to all possible file sizes. FERRITE, in forapplicationstoquerythepossiblebehaviorsofthecurrent
contrast,expectsaboundonthefilesize,asprovidedinour filesystem.Forexample,aflagcouldexposewhetherthefile
litmustests. systemguaranteesatomicreplace-via-rename(§3):
OurframeworkmodelsthefilesystemwithDafny’sbuilt- if (buf.f_charcs & FC_ATOMIC_REPLACE_VIA_RENAME) ...
in strings and maps: files are strings, and directories are
Applicationscanthenmaketheiroptimizationsandexpec-
maps.Eachsystemcallissimplyaprocedurewithassociated
tations explicit, making them more portable and easier to
pre-andpost-conditions.Weexpressnon-determinismusing
reasonabout.WeimplementedaprototypeonLinuxbyex-
Dafny’shavocstatements.Forexample,theCRASHrulein
posingsuchinformationthroughthereservedbitsofstatfs.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
lowsourmodelcheckertoscaletotheselitmustestswithout
; SCC permits no reorderings
(define (SCC-reorder? e1 e2) #f) manualintervention.
; ext4 forbids the reorderings in Definition 7 6. Experiencewithspecifications
(define (ext4-reorder? e1 e2)
(and Inthissectionwedemonstratethatformalspecificationsare
(not (metadata-same-ino-deps? e1 e2)) ; (1)
usefulforbuildingtoolsthatcanaidapplicationwriters.We
(not (same-file-block-deps? e1 e2 BLOCK_SIZE)) ; (2)
(not (dir-same-ino-deps? e1 e2)) ; (3) alsodiscusshowapplicationscanbenefitfromsupportfrom
(not (file-write-extend-deps? e1 e2)))) ; (4) theoperatingsystemandhardware.
Figure7.Rosettespecificationsofthereorderingrulesfor 6.1 Synthesis
theSCC(Definition5)andext4(Definition7)models. Ratherthanrequireapplicationwriterstomanuallyensure
crash safety of their programs, formal crash-consistency
specificationsallowustosynthesizesufficientbarriersforan
(Definition4),andcheckingeachpredicateagainstthatset. implementation so that it satisfies the desired crash-safety
In particular, the checker produces the set of crash traces properties. In particular, the application writer develops
T = {c |c isacrashtraceoft andM(t ,τ )},where theprogramP assumingsequentialcrash-consistency.The
P P P P P
τ isthecanonicaltraceofP.Then,itcheckswhetherany synthesizerthentransformsP,byinsertingaminimalsetof
P
predicateinP issatisfiedbysometraceinT.Ifso,thecrash-
barriers,sothattheresultingprogramP0behavesjustlikeP
consistencymodelM allowssomesu

</details>

---

