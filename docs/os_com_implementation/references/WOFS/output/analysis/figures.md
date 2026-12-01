# Figures & Tables

### Figure 1 (Page 4) ![fig-01](figures/fig-01.png)

**Caption:** AnalysisofI/OorderingonwriteandcreateofexistingPMfilesystems. i and p areinodeandparentinode; tx is
transaction.Thelight-redsquaresindicatedisaggregatedin-PMmetadataI/Os.Thecirclednumbersdenoteupdateorders.PMFS,SplitFS,
andNOVArepresentJFS,JFSwithtransactionalchecksum,andLFS.OurWOLVES(§5)writesmetadataoncewithasingleorderingpoint.
orderedupdatesonmultipledifferentmetadataobjects(e.g.,
Workload Avg.fsize R/Wsize R:W #.files
inode,m ,dentry,m ,etc.)tosatisfythreebasicrules[34]:
1 2 FIO-SW 32GiB 0KiB/4KiB 0:1 1
(1)neverpointtoastructurebeforeithasbeeninitialized;(2)
FIO-RW 32GiB 0KiB/4KiB 0:1 1
neverre-usearesourcebeforenullifyingallpreviouspointers
Fileserver 128KiB 4KiB/4KiB 1:2 10K
to it; and (3) never reset the old pointer to a live resource Varmail 32KiB 1MiB/16KiB 1:1 10K
beforethenewpointerhasbeenset.Withtheserules,SSU Webserver 64KiB 1MiB/8KiB 10:1 1K
ensuresthatincompletewriteswillneverbevisibletothefile Webproxy 32KiB 1MiB/16KiB 5:1 10K
system,thusachievingcrashconsistency.Consequently,these

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
metadata objects
SB log data pages
ffil fieliele rra raadddixixix t tr tre reeeee ffil fieliele mmmmmmaaapppsss ffil fieliele dddyyn ynnaaammmicicic a aarrr rra raayyy
metadata objects
④ node Maycreate/swapfilesinEXT4 ①⑤ ② ④ metadataobjects metadataobjects InodeTable File W-node pa③ rse
tx i③ Data i③ ① Data writeentry ② ①Data ③EXT4 txforwirte ② ① Data write pkg ②
(a)writeforPMFS. (b)writeforNOVA. (c)writeforSplitFS. (d)writeforWOLVES(Ours).
metadata objects
SB log data pages dddiririr rre reeddd--b -bblalalacck ckk t tr tre reeeee ffil fieliele mmmmmmaaapppsss dddiririr ddyynnhaaammsi hcic t a aar brrra leayy
metadataobjects
③ dentry CreatefilesinEXT4 ①⑥ ③ ⑤ metadata objects metadata objects InodeTable Dir C-node p② arse
tx p④ i② dentry p⑤ i① tx ④ ② dentry ② EXT4 txfor create ① ① create pkg
(e)createforPMFS. (f)createforNOVA. (g)createforSplitFS. (h)createforWOLVES(Ours).
Figure1:AnalysisofI/OorderingonwriteandcreateofexistingPMfilesystems. i and p areinodeandparentinode; tx is
transaction.Thelight-redsquaresindicatedisaggregatedin-PMmetadataI/Os.Thecirclednumbersdenoteupdateorders.PMFS,SplitFS,
andNOVArepresentJFS,JFSwithtransactionalchecksum,andLFS.OurWOLVES(§5)writesmetadataoncewithasingleorderingpoint.
orderedupdatesonmultipledifferentmetadataobjects(e.g.,
Workload Avg.fsize R/Wsize R:W #.files
inode,m ,dentry,m ,etc.)tosatisfythreebasicrules[34]:
1 2 FIO-SW 32GiB 0KiB/4KiB 0:1 1
(1)neverpointtoastructurebeforeithasbeeninitialized;(2)
FIO-RW 32GiB 0KiB/4Ki

</details>

---

### Figure 1 (Page 4) ![fig-01](figures/fig-01.png)

**Caption:** e).Notethat
3 ObservationsandMotivations PMFSchangestheoriginalJFSordertoJ →M→D→J ,
M C
Nevertheless,unorchestratedI/Osandorderingpointsarees- butitsmetadataI/Osandorderingpointsremainthesame.
sentiallydeficientinPM:(1)thecoarseflushunitofpersistent NOVA I/O path analysis. NOVA [21] is the first LFS de-
buffers(e.g.,256-byteXPLine[10])mismatcheswithsmall signedforPM.Itassociateseachinodewithalinkedmetadata
metadata,andthuscanintroduceI/Oamplifications;(2)order- logandleveragesDRAMforfastindexing.Forwrite,asFig-
ingpointsleadtowaitforpreviousI/Ooperations,reducing ure1bshows,NOVA(cid:172)persiststhedata(D),(cid:173)appendsa
I/Oparallelism.Thus,weask:whatexactsthetollonmeta- writeentrytoitsinodelog(m ),(cid:174)updatesthelogtailinthe
e
dataI/OsincrashconsistencyprocessingforPM?Toanswer inode(m),(cid:175)createsaDRAMnodetoindextheentry.For
t
this,wemakeanin-depthanalysisofthreePMfilesystems. multi-inode operations,suchas create,NOVA introduces
journalstoprotecttheatomicityofaffectedlogtails.AsFig-
3.1 AnalyzingI/OPathofPMFileSystems ure1fshows,createinvolvesjournalwrites((cid:175)),inodeup-
WeanalyzePMFSandSplitFSforJFSandCKwithadditional dates((cid:172)and(cid:176)),anddentryappends((cid:173)).NOVAtriggersGC
writes,andNOVAforLFSwithoutadditionalwrites.Weomit wheneverthelogisfullandneedstobeextended.
SSUasitissimilartoLFS,andwereportSquirrelFSin§6.11. SplitFSI/Opathanalysis. SplitFSisauser-spacefilesystem
PMFSI/Opathanalysis. PMFSisaclassicJFSinPM[22]. thatutilizestransactionalchecksumsforfastjournaling[20].
ItreservesalogspaceatthestartofthePMforjournaling,and Itfurtheraccelerates data writes (D) via mmap providedby
theremainingspaceisorganizedasaB-treeforstoringinodes underlyingEXT4,andEXT4assistsitsmetadataupdates(M),
and data blocks. For write,as Figure 1a shows,(cid:172) PMFS asshowninFigures1c((cid:174))and1g((cid:173)).
wraps metadata updates as a transaction (J ),(cid:173) allocates
M
blocksbytraversingtheB-treeand(cid:174)updatestheinode(M). 3.2 AnalyzingCrashConsistencyOverheads
Finally,(cid:175) PMFS persists data (D) and (cid:176) writes a commit Methodology. WebreakdowntheI/OpathofPMFS,SplitFS,
entry to the log (J ). The create is similar to write but andNOVA(byinsertingtimingcodearoundI/Ooperations)to
C
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 861
MP
MP
xdi
xdi
MARD
MP
MARD
MP
MARD
MP
MARD
MP
MARD
MP
MARD
MP

<!-- PAGE 5 -->
D Time J M (or m e in LFS) Time J C (or m t in LFS) Time M Time J MjJ C Time GC Time
(a) JFS (i.e., PMFS) (b) JFS + Checksum (i.e., SplitFS) (c) LFS (i.e., NOVA)
SW 4.7 4.1 5.1
RW 5.3 4.9 5.4
FSR 13 29 13
VML 2.1 7.2 1.7
WSR 0.7 5.0 0.8
WPX 3.7 7.7 2.0
0 20 40 60 80 100 0 20 40 60 80 100 0 20 40 60 80 100
Per Operation Latency Breakdown (%) Per Operation Latency Breakdown (%) Per Operation Latency Breakdown (%)

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
metadata objects
SB log data pages
ffil fieliele rra raadddixixix t tr tre reeeee ffil fieliele mmmmmmaaapppsss ffil fieliele dddyyn ynnaaammmicicic a aarrr rra raayyy
metadata objects
④ node Maycreate/swapfilesinEXT4 ①⑤ ② ④ metadataobjects metadataobjects InodeTable File W-node pa③ rse
tx i③ Data i③ ① Data writeentry ② ①Data ③EXT4 txforwirte ② ① Data write pkg ②
(a)writeforPMFS. (b)writeforNOVA. (c)writeforSplitFS. (d)writeforWOLVES(Ours).
metadata objects
SB log data pages dddiririr rre reeddd--b -bblalalacck ckk t tr tre reeeee ffil fieliele mmmmmmaaapppsss dddiririr ddyynnhaaammsi hcic t a aar brrra leayy
metadataobjects
③ dentry CreatefilesinEXT4 ①⑥ ③ ⑤ metadata objects metadata objects InodeTable Dir C-node p② arse
tx p④ i② dentry p⑤ i① tx ④ ② dentry ② EXT4 txfor create ① ① create pkg
(e)createforPMFS. (f)createforNOVA. (g)createforSplitFS. (h)createforWOLVES(Ours).
Figure1:AnalysisofI/OorderingonwriteandcreateofexistingPMfilesystems. i and p areinodeandparentinode; tx is
transaction.Thelight-redsquaresindicatedisaggregatedin-PMmetadataI/Os.Thecirclednumbersdenoteupdateorders.PMFS,SplitFS,
andNOVArepresentJFS,JFSwithtransactionalchecksum,andLFS.OurWOLVES(§5)writesmetadataoncewithasingleorderingpoint.
orderedupdatesonmultipledifferentmetadataobjects(e.g.,
Workload Avg.fsize R/Wsize R:W #.files
inode,m ,dentry,m ,etc.)tosatisfythreebasicrules[34]:
1 2 FIO-SW 32GiB 0KiB/4KiB 0:1 1
(1)neverpointtoastructurebeforeithasbeeninitialized;(2)
FIO-RW 32GiB 0KiB/4Ki

</details>

---

### Figure 2 (Page 5) ![fig-02](figures/fig-02.png)

**Caption:** ThestudyofcrashconsistencytechniquesinPM.Therighty-axispresentstheaverageper-operationlatency.Notethatin
RWandWSR,SplitFSdoesnotwritetransactions(i.e.,JM|J C=0).SWandRWareFIOsequential/random32GiBwritewith4KiBperI/Oand
syncengine.FSR,VML,WSR,andWPXareshortforFilebenchworkloads:fileserver,varmail,webserver,andwebproxy.NotethatNOVA’s
GCissignificantinFIOworkloadsasittriggersGCuponlogextensions[21];consequently,largerfilestriggermorefrequentGC,incurring
higheroverhead.Incomparison,inFilebenchworkloadswherefilesaresmall,GCoverheadremainslow.
learntheoverheads.Werunsixwidely-usedsingle-threaded larly,(1)transactionalchecksumachievesoneJ |J transac-
M C
micro-andmacro-benchmarks[21,22]aslistedinTable2. tionwrite,butitfailstoeliminatemultiple,random,orderless
Observation. Figure2suggeststhatmetadataI/Otimefor metadataupdates;(2)LFSsuccessfullyeliminatesredundant
synchronouscrashconsistencycanevenexceedthedataI/O journalwritesviaorderedlogentrywrites(m e)andtailcom-
time.Specifically,PMFS,SplitFS,andNOVAspend22.9%–
mit(m t).However,furtherattemptstoeliminateGCarefailed
76.5%,63.8%–97.4%,and11.3%–75.5%ofthetotalI/Otime asLFSmustuseacopy-basedGCtocompactthelayout;(3)
onmetadatainthesixevaluatedworkloads.Wefindthatthese althoughSSUdoesnothavetotriggerGC[25],itstillsuffers
metadataoverheadscomefromthreemainaspects: fromsmall,random,andorderedmetadataI/Osasexistingfile
• RandommetadataI/Osleadtopersistentbufferhitmisses,
systemsmanagemultiplemetadataobjects(e.g.,inode)for
whichcausesI/Oamplifications.WestudyI/Oamplifica- file/directoryabstractions,leadingtosignificantI/Ooverheads
tionsofPMFSintheSWworkload.Usingipmctl[46],we
(i.e.,∼30%degradationasshowninFigure15in§6.11).
findthatmetadataI/OsofPMFSareincreasedfromatheo- Insight. Wenotethatexistingcrashconsistencytechniques
retical∼2.9GiB(bycalculatingallissuedmetadataI/Os) struggletoorchestrateandoptimizeI/Osacrossarangeof
toameasured∼8.0GiB,leadingto2.8×amplifications. metadataobjects(e.g.,inode,logentry/tail,etc.).Thismethod-
• OrderedmetadataI/Osleadtowaitingforpreviousdata ology,however,misalignswiththegoalofminimalmetadata
transferandlimitPMI/Oconcurrency.AsFigure2aand2b I/Osandorderingpoints.Consequently,wearemotivatedto
show,PMFSspends6.73%–49.2%metadataI/Otimeon rethinkfilesystemmetadataitself.Intuitively,bydesigning
transactionwriteandcommit(steps(cid:172)and(cid:176)inFigure1a), specificmetadataforeachfileoperation(similartoJ )and
M
whiletheoverheadsarereducedto3.99%–6.27%inSplitFS attachingachecksumheadertoprotectit(similartoJ ),the
C
withtransactionalchecksumthateliminatesordering. filesystemcanwritethemetadata(i.e.,m =J |J )once
op M C
• IncreasingmetadataI/Osfurtherexacerbatetheoverheads. withasingleorderingpoint:D→J |J .
M C
ForNOVA,theGCexacerbatesmetadataI/Onumbers,caus-
Challenges. However,designingmetadataforeachoperation
ing an average of ∼13 metadata accesses per block I/O.
isnon-trivial,asreflectedinfourkeyquestions:(1)Howto
This,asshowninFigure2c,leadsto∼38.0%GCoverheads.
practicallydesign m considering various Linuxfile oper-
op
Meanwhile,metadataI/Osareincreasedfromatheoretical
ations [47,48]? (2) How to manage m to be compatible
op
∼4.2GiBtoameasured∼11.1GiB(2.8×).
withtraditionalfile/dirabstractions(e.g.,inode)?(3)Howto
Significance. Inanutshell,manysmall,random,andordered organizem inPMefficiently?(4)Howtorecoverfromm
op op
metadataI/Osleadtosevereoverheads.Consequently,inSW, reliably?WeanswerthesequestionsinthenextSection.
existingPMfilesystemsachievelessthan50%(notshown
in the figure) ofPM write bandwidth(∼2.26GiB/s on our 4 MetadataWrite-OnceFileSystemModel
machine).Thisobservationsignificantlychallengesexisting Motivatedby §3,we propose metadata write-once file sys-
crashconsistencytechniquesunderthesynchronouscontext. tem(WOFS).ThekeyideaofWOFSistogeneratespecific,
aggregatedmetadataforeachfileoperationasachecksum-
3.3 Motivation
protected package (corresponding to the m described in
op
Intuitively,onesolutiontotheabovedeficiencyistominimize
§3.3),andwritethepackageoncewithasingleorderingpoint.
metadataI/Osandorderingpointsforcrashconsistency.
Attempts. While manyexisting crashconsistencydesigns 4.1 OverviewandDesignPrinciples
attempttoachievethisgoal,theyultimatelyfallshort.Particu- TheWOFSoverviewisshowninFigure3,asdescribedbelow.
862 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association
)po/su(
taL
PO-reP

<!-- PAGE 6 -->
Applications hdr = pkg->hdr;
hdr->type = WRITE; hdr->ts = current_time();
Create File File Created Data Written Write Data
// fill other attributes inside pkg ...
①generate pkg ①generate pkg hdr->CRC32 = CRC32(pkg, pkg->size); // checksum
Inode Table Dir File
inonamehdr attr idx hdr // write package once with a single ordering point
PCOMMIT(pkg, pkg->size); // clwb+sfence
③parse pkgs as compatible metadata objects
②persist pkg rp ek ng a mfo er p ck reg a f to er p uk ng li nfo kr ②-(b)persist pkg Listing1:PackagewriteonceI/Oscheme.WOFSusesthe
WOFSLayout pkg for invalidated pkg pkg for ②-(a)datablock transactionalchecksumscheme[20,42]topersistthepackagewith
chmod truncate
asingleorderingpoint(i.e.,onePCOMMIT).

<details>
<summary>Surrounding context</summary>

<!-- PAGE 5 -->
D Time J M (or m e in LFS) Time J C (or m t in LFS) Time M Time J MjJ C Time GC Time
(a) JFS (i.e., PMFS) (b) JFS + Checksum (i.e., SplitFS) (c) LFS (i.e., NOVA)
SW 4.7 4.1 5.1
RW 5.3 4.9 5.4
FSR 13 29 13
VML 2.1 7.2 1.7
WSR 0.7 5.0 0.8
WPX 3.7 7.7 2.0
0 20 40 60 80 100 0 20 40 60 80 100 0 20 40 60 80 100
Per Operation Latency Breakdown (%) Per Operation Latency Breakdown (%) Per Operation Latency Breakdown (%)
Figure2:ThestudyofcrashconsistencytechniquesinPM.Therighty-axispresentstheaverageper-operationlatency.Notethatin
RWandWSR,SplitFSdoesnotwritetransactions(i.e.,JM|J C=0).SWandRWareFIOsequential/random32GiBwritewith4KiBperI/Oand
syncengine.FSR,VML,WSR,andWPXareshortforFilebenchworkloads:fileserver,varmail,webserver,andwebproxy.NotethatNOVA’s
GCissignificantinFIOworkloadsasittriggersGCuponlogextensions[21];consequently,largerfilestriggermorefrequentGC,incurring
higheroverhead.Incomparison,inFilebenchworkloadswherefilesaresmall,GCoverheadremainslow.
learntheoverheads.Werunsixwidely-usedsingle-threaded larly,(1)transactionalchecksumachievesoneJ |J transac-
M C
micro-andmacro-benchmarks[21,22]aslistedinTable2. tionwrite,butitfailstoeliminatemultiple,random,orderless
Observation. Figure2suggeststhatmetadataI/Otimefor metadataupdates;(2)LFSsuccessfullyeliminatesredundant
synchronouscrashconsistencycanevenexceedthedataI/O journalwritesviaorderedlogentrywrites(m e)andtailcom-
time.Specifically,PMFS,SplitFS,andNOVAspend22.9%–
mit(m t).However,furtherattemptstoelim

</details>

---

### Figure 3 (Page 6) ![fig-03](figures/fig-03.png)

**Caption:** WOFSoverview.Eachfileoperationcorrespondsto • Recoverfrompackagesaftercrashesefficiently.Thenon-
apackagethatcontainsnecessarymetadatafields,whichcanbe
log layout complicates failure recovery as WOFS stores
writtenonce.Thepackagesarethenparsedforfile/dirabstractions.
packagesacrossthewholePM.WOFSaimstoprovidea
coarsebitmaptoquicklylocateandcheckpackageswithout
Packageoverview. InWOFS,ageneratedpackagecontains
frequentrandomI/Ostosupportfastrecovery(§4.5).
necessaryfields(denotedasJ )forafileoperation(e.g.,name
M
forcreate).Further,aheaderisreservedforeachpackageas
4.2 WOFSPackageDesign
acommitflag(denotedasJ ),whichstoresamagicnumber,a
C
Considering15+filesystemoperationsinmodernLinux[47,
typeforpackagetype,atimestamp,andaCRC32checksum3
48],itispartiallyunnecessarytogeneratethespecificpackage
forpackagewriteonce(i.e.,J |J ),asshowninListing1.
M C
foreachfileoperationasmanyoperationshavesimilarseman-
Workflowoverview. AsillustratedinFigure3,formetadata
tics,whichalsoincreasescomplexityandreducesflexibility.
operations such as create,WOFS (cid:172) generates a package
Ourgoalistoabstractthemostfundamentalfileoperations,
for create, (cid:173) writes it once using a PCOMMIT, i.e., J |J ,
M C similartoCRUDoperationsindatabase[49].
and(cid:174)parsesittoorganizeinode,inodetable,anddirectory
Generateatomicpackage. Weobservethatfilesystemoper-
hierarchy.Dataoperations(e.g.,write)haveadifferentI/O
mechanism:WOFSfirstpersistsdata((cid:173)-(a))andthenwrites
ationscanbecategorizedintoCRUD:create(e.g.,create),
thepackagethatreferencesthem((cid:173)-(b)),i.e.,D→J |J . read (e.g., read, lstat), update (e.g., write, chown), and
M C
delete(e.g.,rm).Asreadoperationsdonotalterfilesystem
Crashconsistencyoverview. Withpackagesandthemeta-
states,weomitreadpackages.Forupdateoperations,wefind
data write-once scheme, WOFS can achieve fast and syn-
thattheycan be furtherdividedinto data (e.g.,write) and
chronouscrashconsistencywithminimalmetadataI/Osand
metadatamodification(e.g.,chown).Therefore,weabstract
orderingpoints.First,metadataoperationsinvolveonlyJ |J ;
M C thefollowingfourpackagesastheatomicpackage.
therefore,onceafailureoccurs,WOFScandetectincomplete
• Createpkg(256bytes)fortheoperationsthatcreatenew
packagesbycheckingthechecksumofJ andJ ,anddiscard
M C inodes,suchascreateandlink.Itcontains64bytestatic
invalidonesduringrecovery.Second,dataoperationsfollow
fileattributes,e.g.,createtimeandinodenumber(ino).The
D→J |J ;therefore,acrashbeforeorduringtheJ |J leads
M C M C next128bytesstoretheparentino,thelinkedino,andthe
to an incomplete package,which can be discarded; mean-
nameentry.Theremaining64bytesstoretheattributesof
while,asdatablocksarenotreferencedbyanyvalidpackage,
theparentinode(e.g.,linkchanges)andthepackageheader.
theycanberegardedasfreespacewithoutconsistencyissues.
• Writepkg(64bytes)fortheoperationsthatallocatenew
Designprinciples. Theoverallworkflowandcrashconsis- data blocks, such as write and fallocate. It uses the
tencyprinciplesofWOFSseemsimple,butitrequiresfurther extent [14,21] to index the continuously allocated data
designconsiderationsregardingpackages,asguidedbelow. blocksandrecordsthetimeandsizechangesoftheinode.
• Generateminimalpackages.Itispartiallyunnecessaryto • Attrpkg (64 bytes) forthe operations thatchange the at-
generatethespecificpackageforeachfileoperationasmany tributes(e.g.,mode,uid,etc.)ofaninode.
operationsshareasimilarsemantic[47,48].Thus,WOFS • Unlink pkg (64 bytes) for the operations that reduce the
aimstogenerateminimalpackagesthatcanrepresentorbe linkofaninode.Itcontainsthechangedattributesofboth
combinedtorepresentfileoperations(§4.2). parent(e.g.,timeandsize)andunlinkedinode(e.g.,link
• Parsepackagestoprovidecompatiblemetadataobjects.As countsandtheinodenumberthatistobeunlinked).
packagesupendthetraditionalfilesystemmetadataobjects
Generatecompoundpackagewithcrashconsistency. We
(e.g.,inode),WOFSaimstoprovidecompatiblemetadata
use multiple atomic sub-packages to represent complex
objectsforefficientfile/directoryabstractions(§4.3).
file operations, e.g., rename (=link+unlink). To ensure
• Organizepackagesanddatablocksinanon-logmanner.
thecrashconsistencyofcompoundpackages,wereservea
WOFS aims to allocate packages/data blocks across PM
forward-pointerinthepackageheadertolinksub-packages.
ratherthaninalogmannertoavoidcopy-basedGC(§4.4).
Weassignsub-packagesanextracompoundoperationtypeto
3CRC32iswidelyusedforprotectingfilesystems’metadata[20–22,36,45]. distinguishthemfromnormalones.Forexample,weassign
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 863

<!-- PAGE 7 -->
Pointer inPTL(volatile) PointerinPM(Persistence) Parse extentstructureparsedfromthewritepkg.Theupperfile
(a)InodeTable (b)Low-lvlFileAbstraction (c)Low-lvlDirAbstraction abstractioncanreorganizethesenodesforfastdataaccess.
inode inode • Low-leveldirectoryabstraction.Similarly,PTLmaintainsa
inode-1 inode-N Data list Dent list
listofC-nodes(i.e.,dentlist)tolocatethesub-inodesunder
C-node A-node W-node1 W-node2 C-node C-node adirectory.Thesenodesarefurtherorganizedbytheupper
staticattr dynattr size&time staticattr staticattr
nameaddr pkgaddr extent W-node3 nameaddr nameaddr directoryabstractiontoprovidehighsearchperformance
pkgaddr pkgaddr W-node4 pkgaddr pkgaddr (e.g.,usingahashtablefornamesearching).
4.4 Non-logLayoutandPackageReclamation ino1 “bar” h attr h extent1 h Data1 2 “a” h 3 “b” h
create pkg attrpkg write pkg create pkg create pkg WOFSintroducesanon-loglayoutthatallocatesblocks/pack-
agesacrossPMsimilartomalloc,whichhastwobenefits:(1)

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
Applications hdr = pkg->hdr;
hdr->type = WRITE; hdr->ts = current_time();
Create File File Created Data Written Write Data
// fill other attributes inside pkg ...
①generate pkg ①generate pkg hdr->CRC32 = CRC32(pkg, pkg->size); // checksum
Inode Table Dir File
inonamehdr attr idx hdr // write package once with a single ordering point
PCOMMIT(pkg, pkg->size); // clwb+sfence
③parse pkgs as compatible metadata objects
②persist pkg rp ek ng a mfo er p ck reg a f to er p uk ng li nfo kr ②-(b)persist pkg Listing1:PackagewriteonceI/Oscheme.WOFSusesthe
WOFSLayout pkg for invalidated pkg pkg for ②-(a)datablock transactionalchecksumscheme[20,42]topersistthepackagewith
chmod truncate
asingleorderingpoint(i.e.,onePCOMMIT).
Figure3:WOFSoverview.Eachfileoperationcorrespondsto • Recoverfrompackagesaftercrashesefficiently.Thenon-
apackagethatcontainsnecessarymetadatafields,whichcanbe
log layout complicates failure recovery as WOFS stores
writtenonce.Thepackagesarethenparsedforfile/dirabstractions.
packagesacrossthewholePM.WOFSaimstoprovidea
coarsebitmaptoquicklylocateandcheckpackageswithout
Packageoverview. InWOFS,ageneratedpackagecontains
frequentrandomI/Ostosupportfastrecovery(§4.5).
necessaryfields(denotedasJ )forafileoperation(e.g.,name
M
forcreate).Further,aheaderisreservedforeachpackageas
4.2 WOFSPackageDesign
acommitflag(denotedasJ ),whichstoresamagicnumber,a
C
Considering15+filesystemoperationsinmodernLinux[47,
typeforpackagetype,atimestamp,andaCRC32checksum3
48],itisp

</details>

---

### Figure 4 (Page 7) ![fig-04](figures/fig-04.png)

**Caption:** Package translation layer. h is package header.
allocatespaceanywheretoexploitPMfastI/Oanderase-free
PTLparsespackagesaspkg-nodes(e.g.,C-node/A-node/W-node
nature[10];(2)reclaimspaceviareusing(insteadofheavy
forthecreate/attr/writepkg)andorganizesdifferentpkg-nodesto
providecompatiblemetadataobjectsforfile/dirabstractions(§5.2). copy-based GC),which reasons invalidations by determin-
ing the causal-order of operations in the critical path,and
thetypeCREATE|RENAMEtothecreatepkgusedinarename reallocatesinvalidatedspace(similartofree),asfollows.
operation.Consequently,WOFScanwritesub-packageswith- • Createpkg.Thedeletionofafile(bywritinganunlinkpkg)
outorderingpoints,i.e.,P 1|P 2|...|P N,whereP i isshortfora invalidatesitscreatepkg.Afterthat,thespaceofcreatepkg
sub-packageI/O(i.e.,J M|J C)andP ipointstoP i+1. recordedintheC-node(i.e.,pkgaddr)ismarkedasfree
Werunrenameasanexample.renamecanberegardedas andcanbereallocatedfornewpackages.
firsthardlinkinganewfiletotheoldoneandthenunlinking • Write pkg. Size change (e.g.,truncate) leads to the in-
theoldone[37];therefore,itcanberepresentedusingcre- validationofthewritepkgandcorrespondingdatablocks.
atepkg(P )andunlinkpkg(P ).Wenowshowthat Overwritemightalsoleadtoinvalidationbutitdependson
create unlink
WOFS can safely issue P |P : If only P is par- theimplementation.Forexample,ifthefilesystemadopts
create unlink unlink
tiallywritten,WOFScandetecttheincompletenessbyfollow- Copy-on-Write(COW)fordataatomicity,overwritewill
ingtheforward-pointerinP andthendiscardrename.If invalidatetheoldwritepkgaccordingly(seedetailsin§5.2).
create
onlyP ispartiallywritten,WOFSdetectstheincomplete- • Attrpkg.Anyattributechangesresultinthepersistenceof
create
nessbydeterminingthatthereisaP withrenametype, anewattrpkgofthefile,whichleadstotheinvalidationof
unlink
butno P pointing to it. Note thatusing a dual-pointer theoldattrpkgthatbelongstothesamefile.
create
cansimplifythisreversedetection,butitwouldmisalignthe • Unlinkpkg.WOFScheckswhethertoinvalidateanunlink
atomicpackagesfromthe64-bytecacheline,whichiscur- pkgduringthecreationofafile.Thisisbecausetheunlink
rentlyavoidedinourdesign.Finally,ifbothofthemarepar- pkg cannot be reclaimed until its pointing create pkg is
tiallywritten,WOFScannotdetectvalidsub-packages,which reallocatedandoverwritten,orWOFSmightfindastalebut
isequivalenttothecasewhererenamehasneverhappened. validcreatepkgduringtherecovery.Specifically,WOFS
maintainsanordermapinthePTL,whichmapstheaddress
4.3 PackageTranslationLayer ofcreatepkgtothatofunlinkpkg.Wheneveracreatepkg
Byaggregatingmetadataofanoperationasapackage,WOFS isdurable,WOFSlooksupitswrittenaddressintheorder
upendsthetraditionalmetadataobjects(e.g.,inode,dentry, maptoreclaimtheassociatedunlinkpkg.
etc.).Consequently,WOFSshouldparsepackagestoprovide • Compoundpackagecannotbereclaimeduntilalltheatomic
compatiblefile/directoryabstractions.Weintroducepackage packagesareinvalidated.Totrackthis,weextendPTLby
translationlayer(PTL)toachievethisgoal.Thebasicman- generatingeachcompoundpackageacomp-pkg-nodeand
agementunitinPTLispkg-node,whichcontainstheparsed addingareversemappingfromthepkg-nodetothecomp-
datafromthepackageforfastaccessandtheaddressofthe pkg-nodetonotifythereclaimingoftheatomicpackages.
packageforreclamation(§4.4).Thesenodesareorganizedto
4.5 FastRecoverywithCoarsePersistence
formthecompatiblemetadataobjects,asshowninFigure4.
Forrecovery,WOFSrequireslocatingpackagestocheckcon-
• Inodetable.Toconstructaninode,PTLcombinesthepkg-
sistencyandrebuildingPTLtomanagepackages.However,it
nodes of create pkg and attr pkg to represent its static
isnon-trivialtoquicklylocatepackagesastheyaredistributed
andvariableattributes.PTLmapstheinodenumbertothe
acrossthePMduetothenon-loglayoutdesign.Wethereby
inodeastheinodetableforfastsearch.Aninodemanager
firstexplorepackagelocatingapproaches.
isintroducedtoallocate/freetheinodenumber.
• Low-levelfileabstraction.PTLisresponsibleforlocating Locatepackageswithdump-restore. Anaïveapproachis
datablockstoprovidelow-levelfileabstraction. AsFig- dump-restore(DR)[21]:WOFSdumpstheaddressesofpack-
ure 4b shows,PTL associates a listofW-nodes foreach agesinabitmap(whereeachbitfora64-byteslot,aspackages
regularfile(i.e.,datalist),wheretheW-nodecontainsthe are64-bytealigned)attheunmounttime.Duringrecovery,
864 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association
reyaL
noitalsnarT
.gkP
MP

<!-- PAGE 8 -->
WOFS uses this bitmap to locate and parse the packages. User-space applications
However,thisapproachstillcausesaPMscanafterthesys-
read/write/create/delete/…
temcrashesduetothefailuretotimelydumpthebitmap.DR
can be optimized(i.e.,DR-OPT) by“tagging” unallocated VFSDirectoryTree Directory FileIndex
blocks during format,allowing them to be skipped during insert/remove pkg-node
recovery,butitcannotavoidscanningallocateddatablocks.
CPU 1 CPU 2 CPU 3 CPU N
Locatepackagewithcoarsepersistence. Wearguethata PTL-Core-1 PTL-Core-2 PTL-Core-3 PTL-Core-N
centralized structure is a must for fast locating,but its im-
create/reclaimpackages
pactcanbeminimized.WeproposeCoarsePersistence(CP),
SB1Bitmaps
whichallocatesacoarsepkg-group(e.g.,4KiB)toholdmul- SB 2(forCP)
tiplepackagesandtimelypersiststheaddressofpkg-group per-core data block
layout pkgs pkg-group (4 KiB) pointer parse
into the bitmap once it is allocated (i.e.,a bit for a group).
Therefore,WOFScanscanthebitmaptolocatethepkg-group,

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
Pointer inPTL(volatile) PointerinPM(Persistence) Parse extentstructureparsedfromthewritepkg.Theupperfile
(a)InodeTable (b)Low-lvlFileAbstraction (c)Low-lvlDirAbstraction abstractioncanreorganizethesenodesforfastdataaccess.
inode inode • Low-leveldirectoryabstraction.Similarly,PTLmaintainsa
inode-1 inode-N Data list Dent list
listofC-nodes(i.e.,dentlist)tolocatethesub-inodesunder
C-node A-node W-node1 W-node2 C-node C-node adirectory.Thesenodesarefurtherorganizedbytheupper
staticattr dynattr size&time staticattr staticattr
nameaddr pkgaddr extent W-node3 nameaddr nameaddr directoryabstractiontoprovidehighsearchperformance
pkgaddr pkgaddr W-node4 pkgaddr pkgaddr (e.g.,usingahashtablefornamesearching).
4.4 Non-logLayoutandPackageReclamation ino1 “bar” h attr h extent1 h Data1 2 “a” h 3 “b” h
create pkg attrpkg write pkg create pkg create pkg WOFSintroducesanon-loglayoutthatallocatesblocks/pack-
agesacrossPMsimilartomalloc,whichhastwobenefits:(1)
Figure 4: Package translation layer. h is package header.
allocatespaceanywheretoexploitPMfastI/Oanderase-free
PTLparsespackagesaspkg-nodes(e.g.,C-node/A-node/W-node
nature[10];(2)reclaimspaceviareusing(insteadofheavy
forthecreate/attr/writepkg)andorganizesdifferentpkg-nodesto
providecompatiblemetadataobjectsforfile/dirabstractions(§5.2). copy-based GC),which reasons invalidations by determin-
ing the causal-order of operations in the critical path,and
thetypeCREATE|RENAMEtothecreatepkgusedinarename reallocatesinvalidated

</details>

---

### Figure 5 (Page 8) ![fig-05](figures/fig-05.png)

**Caption:** WOLVES filesystemarchitecture.Packagesare
thenprobetocheckvalidpackages,andfinallyrebuildPTL.
allocatedwithinpkg-groupsforfastrecovery.WOLVESthenwrites
ToensurethecrashconsistencyofCP,astraightforward
packageswithonePCOMMIT.PTListhenbuilttomanagepackages
approachistoinsertanorderingpointbetweenbitmapupdate astraditionalmetadataobjectsforupperfile/dirabstractions.To
(m cp)andthepackageI/O(P=J M|J C),i.e.,D→m cp→P. enablemulti-corescalability,PTLisdeployedinaper-coremanner.
However,this ordering is unnecessary (i.e.,P|m ). Partic-
cp
ularly,(1) if m cp is durable,P can be detected through the techniquestooptimizeI/OperformancebyleveragingIntel
bitmapandcheckedforcompleteness;(2)Otherwise,Pcan- PMcharacteristics(e.g.,XPLinesizeandmemoryinterface).
notbeaccessedthroughthebitmapandissimplydiscarded.
This is safe as m occurs only when a new pkg-group is 5.1 ArchitectureandWOFSProperties
cp
allocated;therefore,discardingPisequivalenttohandlinga Datalayout. AsFigure5shows,WOLVESmanagesPMata
normaldataoperationcrashasdescribedin§4.1. 4KiBblockgranularityandreservesthefirsttwoblocksfor
Recoverywithcoarsepersistence. Afterlocatingpackages superblockanditsredundantcopy.Thesubsequentfewblocks
usingCP,WOFSfixesinconsistenciesandre-parsespackages arereservedforbitmapsthatpersistpkg-groupaddressesfor
torebuildthePTL.Tofixinconsistencies,WOFSmustiden- fastrecovery(§4.5).Therestofthespacestoresdatablocks
tifyandreclaimstalepackages.Itdoessobydeterminingthe andpackages.WOLVESallowsonlyonetypeofpackageina
causalorderbetweenpackages,treatinglogicallyreclaimed pkg-grouptoreducebitmapsizeandsimplifyspacemanage-
packagesasinvalidated,e.g.,anewerunlinkpkginvalidates ment.Thus,WOLVESreserves 4 ≈0.012%PMspace
(4096×8)
itscorrespondingoldercreatepkg.Specifically,WOFSfirst forbitmaps,where“4”denotesfourtypesofatomicpackages.
detectssuccessfullywrittenpackagesusingthemagicnumber
Spacemanagement. WOLVESadoptsatwo-levelallocator
andchecksum,thentrackstheirversionsusingtimestamps
(tl-allocator) for space allocation on each CPU, and each
in headers,and finally determines their causal order based allocatormanagesacontiguousareaRwhereR= PMSize .
NumOfCPU
onoperationsemantics(followingrulessimilartothosein
Specifically,theallocatormaintainsalistoffreedatablocks
§4.4).Compoundpackagesarecheckedandfixedusingthe
in the current area using a red-black tree. If no blocks are
forward-pointermechanism,asdescribedin§4.2.
available,WOLVESallocatesspacebyconsultingothercore
Crashsafetysemantics. Consequently,WOFS’scrashsafety allocatorsinaround-robinmanner.Toreclaimadatablock,
guaranteesthatpackagespreservethesamecausalorderas sincetheallocatedspacenevercrossesallocatorboundaries,
beforethecrash,ratherthantheirissueorder.Forexample, WOLVESdeterminesthecorrespondingallocatorbysimple
assumeThread-1writesacreatepkgC forafile,followedby addressdivision,andreinsertstheblocknumberintoit.
1
awritepkgW ,andThread-2writesawritepkgW toanother Toallocatepackages,tl-allocatorfirstallocatesadatablock
1 2
file.ThesewritesareissuedintheorderC (t ),W (t ),and asthepkg-groupandthenallocatesapackageinthegroup.
1 1 2 2
W (t ),wheret denotesthetimestampandt <t <t .Acrash Specifically,tl-allocatortrackseachallocatedpkg-groupwith
1 3 i 1 2 3
mayleaveW partiallywrittenbutC andW fullywritten;in amemorynode,whichusesasmall64-bitbitmaptomanage
2 1 1
thiscase,WOFStreatsC (t )andW (t )asvalidtopreserve its space (i.e.,64=4096/64). The memory nodes are main-
1 1 1 3
thecorrectcausalorder.Ontheotherhand,WOFSdoesnot tainedinamappingwherethekeyistheaddressofthepkg-
requireW (t )forrecoverysinceW hasnocausaldependency group,andthevalueisthenodeitself.Toreclaimapackage,
2 2 2
onW (i.e.,theyoperateondifferentfiles). tl-allocatorfirstcalculatestheaddressofthepkg-group,then
1
findsthetrackednodeaccordingtothemapping,andclears
5 WOFSImplementation theassociatedbitsforfurtherallocation.
We built WOLVES as a WOFS prototype in Linux kernel PTLimplementationandspacereclamation. PTLbuilds
5.1.0with12,000+linesofCcode.Wealsointroduceseveral theinodetableasaglobalhashtablewithfine-grainedper-
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 865
serutcurtS
SF
LTP
MP

<!-- PAGE 9 -->
bucketlocksforconcurrency.Itmanagesthedatalistanddent
Ops Package(§4.2) ImplementationDetails
listinaper-CPUmannersimilartotl-allocator,whereeach create, (cid:172)Persistcreatepkg,(cid:173)updateinodemapand
coremapsinodenumberstothecorrespondinglistforfast mkdir, Createpkg parent’shashtable,(cid:174)checkordermaptodeter-
mknod minewhethertoreclaimanunlinkpkg(§4.4).
access.Tomanagepkg-nodes(intheselists)acrossdifferent
(cid:172)Searchthefileindextoobtaindataaddresses,
cores,high-level file system structures (e.g.,file/directory) read None (cid:173)copythedatafromPMtotheuserbuffer.
indexpkg-nodestoproduceaglobalfilesystemview.These faw lr li ot ce a,
te
Writepkg
(cid:172) indP ee xr ,s (cid:174)ist rw ecr li ate impk og v, e(cid:173) rwu rp itd tea nte wd ra itt ea pli ks gta (§n 4d .4fi )le
structuresareprotectedbyper-filelocks(i.e.,inodelocks),en-
unlink, (cid:172)Persistunlinkpkg,(cid:173)unlinkC-nodefromthe
suringconcurrentconsistency.Theeffectsofwrittenpackages rmdir, Unlinkpkg hashtableanddentrylistandfreeA-node,(cid:174)
remaininvisibleuntilthesehigh-levelstructuresareatomi- rm updateinodemapandordermap(§4.4).
Similartocreate,butchangesthelinkedinode
callyupdatedtoreferencethepkg-nodesvialocking.Finally, link Createpkg
ofthenameentrytothelinkedone(§4.2).
PTLreclaimsspacebyreasoningaboutoperationsalongthe chmod, (cid:172)Persistattrpkg,(cid:173)replacethenewlygener-
criticalpath(§4.4).Notethatthereclamationoverheadsare chown, Attrpkg atedA-nodefortheinode,(cid:174)reclaimtheoldattr
truncate pkgassociatedwiththefile(§4.4).
negligibleasnoextraPMI/Oisrequired:PTLsimplynotifies
Reuselinkandunlinkoperationswithpreal-
thetl-allocatorthatthespaceisavailableforreuse. rename Create+Unlink locatedcreate+unlinkpkg.Assignaforward-
pointerfromcreatepkgtounlinkpkg.
Concurrencymodel. WOLVESfollowsthecausal-ordering Reusecreateandwriteoperationswithpre-
concurrencyprotocol[50]toalignwithWOFS’scrashsafety symlink Create+Write allocatedcreate+writepkg.Assignaforward-
pointerfromcreatepkgtowritepkg.
semantics, meaning that the independent packages can be
persistedin paralleleven ifthey are orderedby timestamp Table3:Implementationof15typicalfilesystemopera-
(e.g., create two files under two different directories). For tions.Thistableshowsthefouratomicpackageabstractionsare
causallyrelatedpackages,suchasdeletingafileaftercreating fairlyenoughformostofthefileoperations.
it,WOLVESserializesthemforcorrectness.Thisisconsistent
withthevirtualfilesystem(VFS)framework. blocksandmodifiestheoldW-nodeto[d,b](or[a,c]);(3)
if[c,d]⊂[a,b],WOLVESmodifiestheoldW-nodeto[a,c],
5.2 HandlingFileSystemOperations andgeneratesanewwritepkgandW-nodefor[d,b].
Directoryabstractionandoperations. Overall,thefilesys- • Appendwrite.Foranappend-likeoperation(i.e.,offset=
temnamehierarchyisbasedonVFSdentry-formedtree,so size),insteadofcreatingawritepkg,WOLVESappends
thatWOLVESonlymaintainstheparent-childnamehierarchy: thenewdatatotheblocksthatarealreadyallocatedtothe
It deploys a 128-slot hash table for the directory inode to file,andwritesthechangedfilesizeinan8-byteatomicre-
reorganizedentlistbasedonnamehashes.Thetablesizeis servedfieldofthewritepkgheaderwithoutrecalculatingthe
configurabletomeetdifferentdemands.Giventhisorganiza- CRC32.Toverifythevalidityofawritepkg,WOLVESfirst
tion,theoperationsforcreatinganinode,suchasmkdir,can assignszerotothereservedfieldandthenchecksCRC32.
beachievedbywritingacreatepkgonceusingaPCOMMIT, Other operations. The implementations of 15 typical file
generatingaC-nodeinPTL,andupdatingtheparent’shashta- systemoperationswithpackagesareshowninTable3.Other
ble.Deletinganinodecanbesimilarlyachievedbywritingan operations,suchascp,areomittedastheyarehandledbyVFS
unlinkpkgandremovingrelatedmemoryobjects.Forinode onceWOLVEShasimplementedtheaboveoperations.Note
deletion/creation,ordermapshouldbeupdatedorcheckedto thattheimplementationofthesefileoperationsmayvary.For
trackandreclaimtheinvalidatedunlinkpkg;moreover,the example,ifa file system needs to maintain timestamps for
createpkgshouldbereclaimedafterinodedeletion(§4.4). read,itcansimplywriteanattrpkgtoupdatethetimestamps.
Fileabstractionandoperations. WOLVESadoptsdynamic
5.3 Recovery
arrays[16,51]forfilestoreorganizedatalist.Therefore,the
readoperationissimple:WOLVEScalculatesthearrayslot Atomicpackagerecovery. Foratomicpackages,WOLVES
forthegivenoffsetandcopiesthedatatotheuserbuffer.We reasons their causal ordering to fix inconsistencies and re-
nowintroducehowWOLVEShandlesthewriteoperations. build PTL: It first scans the create bitmap to locate create
pkgtorebuildtheinodetableandthentheunlinkbitmapto
• Non-overlapwrite.Typically,anon-overlapwriteisdone
reclaimtheinvalidatedinode.Dentlistisrebuiltalongwith
bywritingdatausingnon-temporalstores(i.e.,movnti)to
theinodetablebyparsingthenameentryinthecreatepkg.
bypassCPUcache[11],writingawritepkgonce,inserting
anewW-node,andupdatingthedynamicarray.
Next,WOLVESscansthewritebitmaptorecoverdatalists.
Whenconstructingdatalists,theoverlapsofwritepkgsare
• Overlapwrite.WOLVESwritesdatainaCOWmanner[21].
reasonedbasedontheirtimestamp,andW-nodesareupdated
Aftergeneratinganewwritepkg[c,d]andaW-node[c,d],
theoverlappedwritepkg(pointedbyW-noderanging[a,b])
accordingly.Finally,WOLVESscanstheattrbitmaptoupdate
theattributesoftheinodeandreclaimsthetruncateddata.
is handled in three ways: (1) if [c,d]⊃[a,b], WOLVES
reclaimstheoldwritepkganddatablocks;(2)ifc<a,d< Compoundpackagerecovery. Forthecompoundpackages,
b(orc>a,d>b),WOLVESreclaimstheoverlappeddata WOLVESverifiesintegritybycheckingtheforward-pointers:
866 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 10 -->
the compound package is valid unless all the linked pack- (a) SW (1 GB size) (b) RW (1 GB size)
2.2 2.2
agesarevalid.Thisverificationisintegratedintothepackage
scanningprocess.Asanexample,weconsidertherenameop- 1.6 1.6
eration,whichcombinescreateandunlinkpkgs.Forbrevity, 0.9 0.9
NOVA
wedenotethecreateandunlinkpkgsasP c|r andP u|r,respec- 0.2 P NM OVFS A-RELAX 0.2 W WO OL LV VE ES S-AVX
tively.Therecoveryofrenameproceedsintwophases. 256B 8 16 24 32 256B 8 16 24 32
First,validatethefirstpackageduringthecreatebitmap Per I/O size (KiB) Per I/O size (KiB)
(c) SR (1 GB size) (d) RR (1 GB size)
scan.IfaP isfound,followsitsforward-pointer.Ifitpoints
c|r 2.8 2.8
toavalidP ,therenameoperationissuccessful,andamap-
u|r
1.9 1.9
pingfromP toP isinsertedintoatemporaryhashtable.
u|r c|r
In this case,P is treatedlike a normalcreate pkg. Other- 1.1 1.1
c|r SplitFS XFS-DAX
wise,thepointedpackageisinvalid(e.g.,brokenchecksum) 0.2 EXT4-DAX 0.2 MadFS
or is not a P ,the pointer is deemed stale,and the P is 256B 8 16 24 32 256B 8 16 24 32
u|r c|r
Per I/O size (KiB) Per I/O size (KiB)
discarded. This is safe since a compound package can be
(e) SW (4 KiB per I/O) (f) RW (4 KiB per I/O)
reclaimedonlyifallitscomponentsarereclaimed.Second,
2.2 2.2
validatethesecondpackageduringtheunlinkbitmapscan.
1.6 1.6
IfaP isfoundbutnoP pointstoit(bycheckingthehash
u|r c|r
0.9 0.9

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
WOFS uses this bitmap to locate and parse the packages. User-space applications
However,thisapproachstillcausesaPMscanafterthesys-
read/write/create/delete/…
temcrashesduetothefailuretotimelydumpthebitmap.DR
can be optimized(i.e.,DR-OPT) by“tagging” unallocated VFSDirectoryTree Directory FileIndex
blocks during format,allowing them to be skipped during insert/remove pkg-node
recovery,butitcannotavoidscanningallocateddatablocks.
CPU 1 CPU 2 CPU 3 CPU N
Locatepackagewithcoarsepersistence. Wearguethata PTL-Core-1 PTL-Core-2 PTL-Core-3 PTL-Core-N
centralized structure is a must for fast locating,but its im-
create/reclaimpackages
pactcanbeminimized.WeproposeCoarsePersistence(CP),
SB1Bitmaps
whichallocatesacoarsepkg-group(e.g.,4KiB)toholdmul- SB 2(forCP)
tiplepackagesandtimelypersiststheaddressofpkg-group per-core data block
layout pkgs pkg-group (4 KiB) pointer parse
into the bitmap once it is allocated (i.e.,a bit for a group).
Therefore,WOFScanscanthebitmaptolocatethepkg-group,
Figure5: WOLVES filesystemarchitecture.Packagesare
thenprobetocheckvalidpackages,andfinallyrebuildPTL.
allocatedwithinpkg-groupsforfastrecovery.WOLVESthenwrites
ToensurethecrashconsistencyofCP,astraightforward
packageswithonePCOMMIT.PTListhenbuilttomanagepackages
approachistoinsertanorderingpointbetweenbitmapupdate astraditionalmetadataobjectsforupperfile/dirabstractions.To
(m cp)andthepackageI/O(P=J M|J C),i.e.,D→m cp→P. enablemulti-corescalability,PTLisdeployedinaper-coremanner.
However

</details>

---

### Figure 6 (Page 10) ![fig-06](figures/fig-06.png)

**Caption:** I/O performance comparison underdifferent
Huge allocation (HA). WOLVES allocates 2 MiB huge I/Opatterns.Sub-figures(a)–(d)studytheI/Othroughputvarying
blocks for append-like writes. Hence, smaller writes (e.g., perI/Osizewhenpopulatinga1GiBfile.Sub-figures(e)–(h)study
KV) can be appendedto the huge blockbyupdating exist- theI/OscalabilityunderdifferentfilesizeswithperI/Osize4KiB.
ingwritepkg(see§5.2),whichreducesPMbufferpollution
by increasing buffer hits. If huge blocks are not available, 6.1 ExperimentalSetup
WOLVESallocatesasmanycontiguousblocksaspossible. Testbed. Theexperimentsareconductedonaserverwitha
Readahead(RA). Forread,WOLVEScanprefetchtheto-be- 16-core Intel Xeon Gold 5218 CPU,128GiB DRAM,and
readdatainanXPLine(i.e.,256bytes)strideforacceleration. 2×256GiBIntelOptanePMconfiguredinnon-interleaved
Specifically,toreadsizedataatoffset,WOLVESfirstissues
mode4,runningatopLinuxKernel5.1.0[52].
anumberofsize/256prefetcht0fromoffsetwitha256- Competitors. WecomparesevenPMfilesystemsthatapply
byte stride; then,it copies the data to the userbuffer. This differentsynchronouscrashconsistencytechniques:PMFS,
enablescopyI/OtobeoverlappedwiththeprefetchingI/O. NOVA,NOVA-RELAX(NOVAw/odataatomicity),SplitFS,
MadFS,EXT4-DAX,andXFS-DAX.PMFSisequippedwith
6 Evaluation
a huge-page-aware technique from WineFS [18] to resist
WedesignexperimentsonWOLVES(i.e.,ourWOFSimple- file system aging. SplitFS is configured in POSIX mode
mentation)toanswerthefollowingquestions: for the highest performance. MadFS [28] is a recent user-
• CanWOLVESachieverobustcrashconsistency? spacePMLFSbuiltatopEXT4-DAX.Thelasttwofilesys-
• CanWOLVESfullyreleasetheI/OperformanceofthePM tems are production-ready andmountedin ordered mode.
andachieveoptimalmetadataoperationperformance? WealsocompareWOLVESwithsoftupdatefilesystemsin
• HowdoesWOLVESperformundertheagedscenarios? §6.11,including(asynchronous)SoupFS[53],(asynchronous)
• HowexpensiveareWOLVESrecoveryprocedures,memory HUNTER[51],and(synchronous)SquirrelFS[25].Notethat
overheads,andstoragespaceconsumption? despiteourbestefforts,weonlysuccessfullyrunMadFSin
• HowdoesWOLVEScompareto(synchronous)softupdate? FIO,single-threadedFilebench,andseveral FxMarkwork-
• DoestheWOFS/WOLVESdesigngeneralizetofutureplat-
4Notethattheinterleavedmodeshowssimilarperformancetrends.Wethus
formsbeyondIntelPM(e.g.,Memory-SemanticSSD[3])?
onlyreportnon-interleavedmodeduetopagelimits.
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 867
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT

<!-- PAGE 11 -->
(a) SW (b) RW %ile(us/op) WOLVES NOVA PMFS SplitFS MadFS
2.2 2.2
90% 2.21 5.22 5.00 1.76 1.70
1.6 1.6
99% 3.16 7.12 6.00 4.24 4.08
99.9% 12.84 19.38 21.00 951.09 1095.00 0.9 0.9
99.99% 18.92 23.27 329.4 1125.58 1302.53 0.2 0.2
1 4 8 12 16 1 4 8 12 16

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
the compound package is valid unless all the linked pack- (a) SW (1 GB size) (b) RW (1 GB size)
2.2 2.2
agesarevalid.Thisverificationisintegratedintothepackage
scanningprocess.Asanexample,weconsidertherenameop- 1.6 1.6
eration,whichcombinescreateandunlinkpkgs.Forbrevity, 0.9 0.9
NOVA
wedenotethecreateandunlinkpkgsasP c|r andP u|r,respec- 0.2 P NM OVFS A-RELAX 0.2 W WO OL LV VE ES S-AVX
tively.Therecoveryofrenameproceedsintwophases. 256B 8 16 24 32 256B 8 16 24 32
First,validatethefirstpackageduringthecreatebitmap Per I/O size (KiB) Per I/O size (KiB)
(c) SR (1 GB size) (d) RR (1 GB size)
scan.IfaP isfound,followsitsforward-pointer.Ifitpoints
c|r 2.8 2.8
toavalidP ,therenameoperationissuccessful,andamap-
u|r
1.9 1.9
pingfromP toP isinsertedintoatemporaryhashtable.
u|r c|r
In this case,P is treatedlike a normalcreate pkg. Other- 1.1 1.1
c|r SplitFS XFS-DAX
wise,thepointedpackageisinvalid(e.g.,brokenchecksum) 0.2 EXT4-DAX 0.2 MadFS
or is not a P ,the pointer is deemed stale,and the P is 256B 8 16 24 32 256B 8 16 24 32
u|r c|r
Per I/O size (KiB) Per I/O size (KiB)
discarded. This is safe since a compound package can be
(e) SW (4 KiB per I/O) (f) RW (4 KiB per I/O)
reclaimedonlyifallitscomponentsarereclaimed.Second,
2.2 2.2
validatethesecondpackageduringtheunlinkbitmapscan.
1.6 1.6
IfaP isfoundbutnoP pointstoit(bycheckingthehash
u|r c|r
0.9 0.9
table),itisreclaimed.Otherwise,itisprocessednormally.
0.2 0.2
A similar process applies to other compound packages,
1 8 1

</details>

---

### Figure 7 (Page 11) ![fig-07](figures/fig-07.png)

**Caption:** Concurrencyperformancecomparison.Theex-
Wehaveusedaformallogicalmodel[37,54,55]toprovethat perimentcomparesthe4KiBperI/Owritethroughputofdifferent
PMfilesystemsunder1–16threads.Eachthreadpopulatesadistinct
WOLVEScanproviderobustcrashconsistency.Theproofis
1GiBfileunderthesamedirectory.
attachedtotheAppendixA.Inthissubsection,wemeasure
ifWOLVESrecoverscorrectlyagainstcrashesviathreesteps: NOVA NOVA-RELAX PMFS WOLVES SplitFS MadFS
(1)runworkloadsforspecificI/Opatterns,(2)traceI/Osand 1491.81 1903.69 146.54 166.25 330.69
1.0
reorderthem,and(3)createimageswithrandomcrashpoints 0.8
and remount WOLVES. We manually trace PM I/Os at the 0.6
0.4
instructionlevel,includingstore+clwb,movnti,andsfence; 0.2
tracesarewrittentoafileforreordering(betweensfences) 0.0
DWTL MRPL MWCL MWUL MWRL
andreplaying(untilarandomcrashpoint).
Exhaustivecrashconsistencyverificationispracticallyin-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
(a) SW (b) RW %ile(us/op) WOLVES NOVA PMFS SplitFS MadFS
2.2 2.2
90% 2.21 5.22 5.00 1.76 1.70
1.6 1.6
99% 3.16 7.12 6.00 4.24 4.08
99.9% 12.84 19.38 21.00 951.09 1095.00 0.9 0.9
99.99% 18.92 23.27 329.4 1125.58 1302.53 0.2 0.2
1 4 8 12 16 1 4 8 12 16
Table4:Taillatencycomparison.Thetableismeasuredunder Threads (#.) Threads (#.)
thesingle-threaded32GiBSWworkloadwith4KiBperI/O. (c) SR (d) RR
6.6 6.6
loads,usingtheirprovidedconfigurations. 4.7 4.7
NOVA
Methodology. We ran each test at least five times and re- 2.9 N PMOV FSA-RELAX 2.9 S Ep Xl TitF 4-S DAX
WOLVES XFS-DAX
ported the average value. The standard deviation was less 1.0 WOLVES-bwr 1.0 MadFS
1 4 8 12 16 1 4 8 12 16
than5%,suggestingtheexperimentsarerepeatable.
Threads (#.) Threads (#.)
6.2 CrashConsistency Figure7:Concurrencyperformancecomparison.Theex-
Wehaveusedaformallogicalmodel[37,54,55]toprovethat perimentcomparesthe4KiBperI/Owritethroughputofdifferent
PMfilesystemsunder1–16threads.Eachthreadpopulatesadistinct
WOLVEScanproviderobustcrashconsistency.Theproofis
1GiBfileunderthesamedirectory.
attachedtotheAppendixA.Inthissubsection,wemeasure
ifWOLVESrecoverscorrectlyagainstcrashesviathreesteps: NOVA NOVA-RELAX PMFS WOLVES SplitFS MadFS
(1)runworkloadsforspecificI/Opatterns,(2)traceI/Osand 1491.81 1903.69 146.54 166.25 330.69
1.0
reorderthem,and(3)createimageswithrandomcrashpoints 0.8
and remount WOLVES. We manually trace PM I/Os at the 0.6
0.4
instructionlevel,includingstore+clwb,movnti,andsfence; 0.

</details>

---

### Figure 8 (Page 11) ![fig-08](figures/fig-08.png)

**Caption:** FxMarkevaluation.DWTLreducesthefilesizeby
4KiB;MRPLopensafileinfive-depthdirs;MWCLcreatesanempty
feasible due to the infinite space of workloads. Thus, we
file;MWULunlinksanemptyfile,andMWRLrenamesafile.
adoptthreerepresentativeworkloads,followingOptFS[15]
andBarrierFS[13],toshowthatWOLVEScanrecoverfrom
ceedthatofuser-spaceSplitFSthankstotheread-ahead(RA)
commonrandomcrashscenarios:anappendworkloadthat
technique. Notably,without RA (not shown in the figure),
keeps appending 4KiB data to a file, create_delete that WOLVEShasasimilarreadperformancetootherPMkernel
createsthendeletes10files,andrename_root_to_subthat
filesystemsduetotheirsimilarreadcodepaths.
createsandrenames(mv)afiletoasub-dir.Theseworkloads
Filesizescalability. AsFigures6eand6fshow,intheSW
covermostI/OpatternsinWOLVES:D→P|(m cp),P|(m cp),
andP unlink|P create. To see if WOLVES recovers to the latest
workload,thewritethroughputofWOLVESstabilizesat2.20–
2.24GiB/s,achieving97.3%–99.1%ofthethroughputofraw
consistentstate,wecreatecheckpointforeveryfileoperation
andcomparetherecoveredsystemwiththelatestcheckpoint.
PM[2].WOLVESfailstoachievesimilarperformanceinRW
asRWcannotbenefitfromthehugeallocation(HA),butit
Foreachworkload,wetest1000randomcrashpoints.The
stillachieves1.65–9.44×throughputcomparedtoothersdue
results show that WOLVES consistently recovers to the lat-
totheminimizedmetadataI/Osandorderingpointsforthe
estconsistentstatepriortothecrash,suggestingthatitcan
metadatawrite-oncescheme.
correctlyhandlemostcommoncrashscenarios.
Taillatency. AsTable4shows,WOLVESachievesthelow-
6.3 I/OPerformance esttaillatencycomparedtoNOVAandPMFS,butSplitFS
WeleverageFIO[56]tostudyWOLVESI/Ocharacteristics. andMadFSoutperformWOLVESbeforethe99.0percentile
since theypersistdata in the userspace. However,SplitFS
I/Opatterns. AsFigures6a–6dshow,allfilesystemsramp
andMadFSsufferseveretaillatencyafterwardduetotheiroc-
upthroughputwiththe perI/O size increases untilthe PM
casionalkernelmetadataaccess,whichbecomesbottlenecks.
buffer is exhausted [10,57]. For SW/RW, WOLVES shows
significantbenefitswhentheperI/Osizeislessthan16KiB Concurrency. AsshowninFigure7,WOLVESoutperforms
sinceitwritespackageonce,butcollapsesafterwardduetothe competitorsin1–8threads.Nevertheless,WOLVES suffers
deficiencyofmovnti,makingdataI/Odominated[23].Wead- performancedegradationwhenthreadnumbers≥9.Theob-
dressthisbyintegratingvmovntdqintokernel(i.e.,WOLVES- servationisconsistentwithpriorreportsthatPMhaslimited
AVX),andthethroughputscalestoPMbandwidthlimitswith concurrencyduetoitshardwarecontentions[11,16,17,51,57].
the increasing I/O size. In SR/RR, WOLVES demonstrates Toaddressthis,wesampletheI/Olatencyandinsertdelay
the read performance of a kernel file system can even ex- whentheI/Olatency>3000nstoalleviatethecontention
868 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
)s/poK(
tupT
mroN deliaF
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
86.0 deliaF

<!-- PAGE 12 -->
(a) Fileserver (b) Varmail
18.0 180.0
Workload MadFS WOLVES Speedup
NOVA NOVA-RELAX PMFS WOLVES
13.5 135.0 Fileserver 5.57Kops/s 80.4Kops/s 14.4×
9.0 90.0 Varmail 7.13Kops/s 438Kops/s 61.4×
4.5 45.0 Webserver 63.6Kops/s 581Kops/s 9.14×
0.0 0.0 Webproxy 9.6Kops/s 344Kops/s 35.8×
1 4 8 12 16 1 4 8 12 16
Threads (#.) Threads (#.)

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
(a) SW (b) RW %ile(us/op) WOLVES NOVA PMFS SplitFS MadFS
2.2 2.2
90% 2.21 5.22 5.00 1.76 1.70
1.6 1.6
99% 3.16 7.12 6.00 4.24 4.08
99.9% 12.84 19.38 21.00 951.09 1095.00 0.9 0.9
99.99% 18.92 23.27 329.4 1125.58 1302.53 0.2 0.2
1 4 8 12 16 1 4 8 12 16
Table4:Taillatencycomparison.Thetableismeasuredunder Threads (#.) Threads (#.)
thesingle-threaded32GiBSWworkloadwith4KiBperI/O. (c) SR (d) RR
6.6 6.6
loads,usingtheirprovidedconfigurations. 4.7 4.7
NOVA
Methodology. We ran each test at least five times and re- 2.9 N PMOV FSA-RELAX 2.9 S Ep Xl TitF 4-S DAX
WOLVES XFS-DAX
ported the average value. The standard deviation was less 1.0 WOLVES-bwr 1.0 MadFS
1 4 8 12 16 1 4 8 12 16
than5%,suggestingtheexperimentsarerepeatable.
Threads (#.) Threads (#.)
6.2 CrashConsistency Figure7:Concurrencyperformancecomparison.Theex-
Wehaveusedaformallogicalmodel[37,54,55]toprovethat perimentcomparesthe4KiBperI/Owritethroughputofdifferent
PMfilesystemsunder1–16threads.Eachthreadpopulatesadistinct
WOLVEScanproviderobustcrashconsistency.Theproofis
1GiBfileunderthesamedirectory.
attachedtotheAppendixA.Inthissubsection,wemeasure
ifWOLVESrecoverscorrectlyagainstcrashesviathreesteps: NOVA NOVA-RELAX PMFS WOLVES SplitFS MadFS
(1)runworkloadsforspecificI/Opatterns,(2)traceI/Osand 1491.81 1903.69 146.54 166.25 330.69
1.0
reorderthem,and(3)createimageswithrandomcrashpoints 0.8
and remount WOLVES. We manually trace PM I/Os at the 0.6
0.4
instructionlevel,includingstore+clwb,movnti,andsfence; 0.

</details>

---

### Figure 10 (Page 12) ![fig-10](figures/fig-10.png)

**Caption:** studiesthelatency
55.0 40.0
breakdownofcriticalfileoperations.WOLVESachievesthe
0.0 0.0
1 4 8 12 16 1 4 8 12 16 lowestlatencywhenperformingfilecreation/deletiondueto
Threads (#.) Threads (#.) itsmetadatawrite-oncescheme.WeobservethatPMFShasa
similarappendperformanceasWOLVESbecausePMFSuses

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
(a) Fileserver (b) Varmail
18.0 180.0
Workload MadFS WOLVES Speedup
NOVA NOVA-RELAX PMFS WOLVES
13.5 135.0 Fileserver 5.57Kops/s 80.4Kops/s 14.4×
9.0 90.0 Varmail 7.13Kops/s 438Kops/s 61.4×
4.5 45.0 Webserver 63.6Kops/s 581Kops/s 9.14×
0.0 0.0 Webproxy 9.6Kops/s 344Kops/s 35.8×
1 4 8 12 16 1 4 8 12 16
Threads (#.) Threads (#.)
Table5:FilebenchcomparisonwithMadFS.Here,wereport
(c) Webserver (d) Webproxy single-threadedFilebenchperformanceforMadFS.
220.0 160.0
SplitFS EXT4-DAX XFS-DAX WOLVES-bwr putunderbothwrite-andread-intensiveworkloads.InFile-
165.0 120.0
server,WOLVES canalleviateI/Ocontentionbyregulating
110.0 80.0
bandwidth(i.e.,WOLVES-bwr).Figure10studiesthelatency
55.0 40.0
breakdownofcriticalfileoperations.WOLVESachievesthe
0.0 0.0
1 4 8 12 16 1 4 8 12 16 lowestlatencywhenperformingfilecreation/deletiondueto
Threads (#.) Threads (#.) itsmetadatawrite-oncescheme.WeobservethatPMFShasa
similarappendperformanceasWOLVESbecausePMFSuses
Figure9:Filebenchevaluation.Eachworkloadrunsfor60sec-
asimilarappendapproach.SplitFS,however,sufferssevere
ondsunder1–16threads.Operationspersecond(OPS)isreported.
metadataoverheadsduetoitsin-kernelmetadataoperations.
(a) Fileserver (b) Varmail
WealsocompareWOLVESwithMadFSinTable5andfind
NOVA NOVA-RELAX PMFS WOLVES
thatMadFSsuffersextremelylowthroughputduetoitsheavy
1.0 115.0 3.0 5.0 4.0 1.0 5.0 9.0 4.0 5.0
metadataoverheads,whichisconsistentwithFxMarkresults.
0.8 0.8
0.6 0.6
0.4 0.4 6.6 PerformanceBreakdown
0.2 0.2
0.0 0.0 I

</details>

---

### Figure 9 (Page 12) ![fig-09](figures/fig-09.png)

**Caption:** Filebenchevaluation.Eachworkloadrunsfor60sec-
asimilarappendapproach.SplitFS,however,sufferssevere
ondsunder1–16threads.Operationspersecond(OPS)isreported.
metadataoverheadsduetoitsin-kernelmetadataoperations.
(a) Fileserver (b) Varmail
WealsocompareWOLVESwithMadFSinTable5andfind
NOVA NOVA-RELAX PMFS WOLVES
thatMadFSsuffersextremelylowthroughputduetoitsheavy
1.0 115.0 3.0 5.0 4.0 1.0 5.0 9.0 4.0 5.0
metadataoverheads,whichisconsistentwithFxMarkresults.
0.8 0.8
0.6 0.6
0.4 0.4 6.6 PerformanceBreakdown
0.2 0.2
0.0 0.0 I/Obreakdown. ComparingFigure11withFigure2,WOL-
RdWr Appd. Create Delete Read Appd. Create Delete
VESreduceslatencyby5%–86%comparedtoNOVA,SplitFS,
(c) Webserver (d) Webproxy
andPMFS.Furthermore,CPoverheadislessthan0.5%.No-
SplitFS EXT4-DAX XFS-DAX
1.0 20.0 20.0 6.0 1.0 20.0 11.0 4.0 6.0
tably,inSW,WOLVESreducesdatatimeby42.2%;thereason
0.8 0.8 isthatthemetadatawrite-onceandHAreduceXPBufferpol-
0.6 0.6 lution;asaresult,eventhemetadatatimeaccountsfornearly
0.4 0.4
0.2 0.2 40%,itcan achieve more than 97% ofPM bandwidth. Us-
0.0 0.0 ingipmctl,weconfirmthatWOLVESreducesper-operation
Open Read Append Read Appd. Create Delete
metadataI/Oby70%–17.3×comparedtoPMFSandNOVA.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
(a) Fileserver (b) Varmail
18.0 180.0
Workload MadFS WOLVES Speedup
NOVA NOVA-RELAX PMFS WOLVES
13.5 135.0 Fileserver 5.57Kops/s 80.4Kops/s 14.4×
9.0 90.0 Varmail 7.13Kops/s 438Kops/s 61.4×
4.5 45.0 Webserver 63.6Kops/s 581Kops/s 9.14×
0.0 0.0 Webproxy 9.6Kops/s 344Kops/s 35.8×
1 4 8 12 16 1 4 8 12 16
Threads (#.) Threads (#.)
Table5:FilebenchcomparisonwithMadFS.Here,wereport
(c) Webserver (d) Webproxy single-threadedFilebenchperformanceforMadFS.
220.0 160.0
SplitFS EXT4-DAX XFS-DAX WOLVES-bwr putunderbothwrite-andread-intensiveworkloads.InFile-
165.0 120.0
server,WOLVES canalleviateI/Ocontentionbyregulating
110.0 80.0
bandwidth(i.e.,WOLVES-bwr).Figure10studiesthelatency
55.0 40.0
breakdownofcriticalfileoperations.WOLVESachievesthe
0.0 0.0
1 4 8 12 16 1 4 8 12 16 lowestlatencywhenperformingfilecreation/deletiondueto
Threads (#.) Threads (#.) itsmetadatawrite-oncescheme.WeobservethatPMFShasa
similarappendperformanceasWOLVESbecausePMFSuses
Figure9:Filebenchevaluation.Eachworkloadrunsfor60sec-
asimilarappendapproach.SplitFS,however,sufferssevere
ondsunder1–16threads.Operationspersecond(OPS)isreported.
metadataoverheadsduetoitsin-kernelmetadataoperations.
(a) Fileserver (b) Varmail
WealsocompareWOLVESwithMadFSinTable5andfind
NOVA NOVA-RELAX PMFS WOLVES
thatMadFSsuffersextremelylowthroughputduetoitsheavy
1.0 115.0 3.0 5.0 4.0 1.0 5.0 9.0 4.0 5.0
metadataoverheads,whichisconsistentwithFxMarkresults.
0.8 0.8
0.6 0.6
0.4 0.4 6.6 PerformanceBreakdown
0.2 0.2
0.0 0.0 I

</details>

---

### Figure 10 (Page 12) ![fig-10](figures/fig-10.png)

**Caption:** Filebench operation latency breakdown. We Techniquebreakdown. Figure12studieshowthemetadata
reportsingle-threadedperformancebreakdown.Thenumbersabove
write-once(WO),hugeallocation(HA),andreadahead(RA)
thebarsshowWOLVESlatency.Notethattheopenlatencyissimilar
contributetoWOLVES.First,themetadatawrite-oncescheme
underfourworkloads,andthusweonlyreportitunderWebserver.
improves1.01–1.66×and72%–1.30×throughputunderSW
(i.e.,WOLVES-bwr).Consequently,WOLVEScanscaletoPM andRWcomparedtootherPMfilesystems,whichisthemain
bandwidthlimitswiththeincreasingthreadnumbers. sourceofperformanceimprovement.Weobservethatsome-
times WOLVES can reach 2.01GiB/s under SW,primarily
6.4 MetadataOperationPerformance becausetheCPUhasthepotentialtoreordermovntis(fordata
We study metadata operations using FxMark [58] under a I/O,§5.2)toimproveI/OparallelismsandreducePMcon-
singlethread.Fortheconcurrentmetadataoperations,VFS’ tention.Second,HAfurtherimprovesthroughputby20.2%
lockingschemelimitstheparallelism[16,35],andoptimizing forSW,butitislesseffectiveforRWduetothelackofse-
itslockingisbeyondthescopeofthispaper.Figure8shows quentialI/OpatternsinRW.Finally,RAcanimproveSRand
thatWOLVESachievesthehighestthroughputformostmeta- RRby22%–27%duetotheimprovedreadparallelism.
dataoperationsthankstothemetadata(i.e.,package)write-
6.7 Real-worldApplications
oncescheme.IntheMRPLworkload,alltheevaluatedfile
systems,exceptforSplitFSandMadFS,showsimilarthrough- LevelDB. Figure13ashowstheperformanceofdifferentPM
putsincetheyrelyonVFSdirectorytraversing.SplitFSand filesystemsonLevelDBusingYCSBworkloads(drivenby
MadFS, however, suffer from their own traversing and in-
built-indb_bench)[20].WOLVESachievesthemostsignifi-
kerneltraversing,therebyreducingtheoverallthroughput. cantimprovementunderwrite-intensiveworkloads(LoadA,
E,andRunA).Ontheread-intensiveworkloads,WOLVES’s
6.5 Macrobenchmarks throughputisstillhigherthanothers,thankstotheRA.
WeevaluatefourworkloadsinFilebench[59](seeTable2). RocksDB. Figure 13b runs RocksDB [23] (1M key-value
AsFigure9shows,WOLVES achievesthehighestthrough- pairs),whichisconfiguredwithnopreallocate.Despiteour
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 869
)401×(
SPO
)401×(
SPO
)po/su(
taL
mroN
)po/su(
taL
mroN
)401×(
SPO
)401×(
SPO

<!-- PAGE 13 -->
D Time J MjJ C Time (Package I/O) M Time (CP) Category Workload NOVA DR DR-OPT WOLVES
Largefile FIO-32G 24.2s 70.1s 60.4s 2.61s
SW 1.2
Writeintensive Fileserver 2.48s 71.9s 45.8s 3.99s
RW 3.1
FSR 8.6 Readintensive Webserver 2.52s 70.5s 43.1s 2.75s
VML 1.0

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
(a) Fileserver (b) Varmail
18.0 180.0
Workload MadFS WOLVES Speedup
NOVA NOVA-RELAX PMFS WOLVES
13.5 135.0 Fileserver 5.57Kops/s 80.4Kops/s 14.4×
9.0 90.0 Varmail 7.13Kops/s 438Kops/s 61.4×
4.5 45.0 Webserver 63.6Kops/s 581Kops/s 9.14×
0.0 0.0 Webproxy 9.6Kops/s 344Kops/s 35.8×
1 4 8 12 16 1 4 8 12 16
Threads (#.) Threads (#.)
Table5:FilebenchcomparisonwithMadFS.Here,wereport
(c) Webserver (d) Webproxy single-threadedFilebenchperformanceforMadFS.
220.0 160.0
SplitFS EXT4-DAX XFS-DAX WOLVES-bwr putunderbothwrite-andread-intensiveworkloads.InFile-
165.0 120.0
server,WOLVES canalleviateI/Ocontentionbyregulating
110.0 80.0
bandwidth(i.e.,WOLVES-bwr).Figure10studiesthelatency
55.0 40.0
breakdownofcriticalfileoperations.WOLVESachievesthe
0.0 0.0
1 4 8 12 16 1 4 8 12 16 lowestlatencywhenperformingfilecreation/deletiondueto
Threads (#.) Threads (#.) itsmetadatawrite-oncescheme.WeobservethatPMFShasa
similarappendperformanceasWOLVESbecausePMFSuses
Figure9:Filebenchevaluation.Eachworkloadrunsfor60sec-
asimilarappendapproach.SplitFS,however,sufferssevere
ondsunder1–16threads.Operationspersecond(OPS)isreported.
metadataoverheadsduetoitsin-kernelmetadataoperations.
(a) Fileserver (b) Varmail
WealsocompareWOLVESwithMadFSinTable5andfind
NOVA NOVA-RELAX PMFS WOLVES
thatMadFSsuffersextremelylowthroughputduetoitsheavy
1.0 115.0 3.0 5.0 4.0 1.0 5.0 9.0 4.0 5.0
metadataoverheads,whichisconsistentwithFxMarkresults.
0.8 0.8
0.6 0.6
0.4 0.4 6.6 PerformanceBreakdown
0.2 0.2
0.0 0.0 I

</details>

---

### Figure 11 (Page 13) ![fig-11](figures/fig-11.png)

**Caption:** WOLVES I/Obreakdown.SWandRWareboth
32GiBwith4KiBperI/O.FSR,VML,WSR,andWPXareshortfor 6.9 RecoveryOverhead
fileserver,varmail,webserver,andwebproxyrunningfor60seconds.
Commonscenarios. Table6comparesthefailurerecovery
PMFS NOVA SplitFS WO WO+HA WO+HA+RA timeofNOVA,DR,DR-OPT,andWOLVESunderthreerepre-
2.0
sentativeevaluatedworkloads.ThankstoCP(§4.5),WOLVES
1.5
canonlyscanbitmapsandpkg-groups,thusachievingafail-
1.0 urerecoverytimecomparabletothatofNOVA.Notethatthe
0.5 extremelyslowrecoveryofNOVAunderFIG-32Gisdueto
0.0 itsengineeringdeficiency:Forfileslargerthan1GiB,NOVA
SW (32 GiB) RW (32 GiB) SR (32 GiB) RR (32 GiB)
mustscanitsinode-logmultipletimes,asitcanonlyreplay

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
D Time J MjJ C Time (Package I/O) M Time (CP) Category Workload NOVA DR DR-OPT WOLVES
Largefile FIO-32G 24.2s 70.1s 60.4s 2.61s
SW 1.2
Writeintensive Fileserver 2.48s 71.9s 45.8s 3.99s
RW 3.1
FSR 8.6 Readintensive Webserver 2.52s 70.5s 43.1s 2.75s
VML 1.0
Table6:Failurerecoverytime.DRdumpspackageaddresses
WSR 0.7
WPX 1.5 intobitmapswhenunmount;DR-OPTtagsunallocatedblocksdur-
0 20 40 60 80 100 ingformatandskipsscanningthemwhenrecovery.Notethat(write-
Per Operation Latency Breakdown (%) intensive)Varmailand(read-intensive)Webproxyhavesimilarre-
sultstoFileserverandWebserver,thusweomittheminthetable.
Figure11: WOLVES I/Obreakdown.SWandRWareboth
32GiBwith4KiBperI/O.FSR,VML,WSR,andWPXareshortfor 6.9 RecoveryOverhead
fileserver,varmail,webserver,andwebproxyrunningfor60seconds.
Commonscenarios. Table6comparesthefailurerecovery
PMFS NOVA SplitFS WO WO+HA WO+HA+RA timeofNOVA,DR,DR-OPT,andWOLVESunderthreerepre-
2.0
sentativeevaluatedworkloads.ThankstoCP(§4.5),WOLVES
1.5
canonlyscanbitmapsandpkg-groups,thusachievingafail-
1.0 urerecoverytimecomparabletothatofNOVA.Notethatthe
0.5 extremelyslowrecoveryofNOVAunderFIG-32Gisdueto
0.0 itsengineeringdeficiency:Forfileslargerthan1GiB,NOVA
SW (32 GiB) RW (32 GiB) SR (32 GiB) RR (32 GiB)
mustscanitsinode-logmultipletimes,asitcanonlyreplay
Figure12: WOLVES techniquesbreakdown.Weshowthe entriesfor1GiBofdataperpass.
single-threadedI/Operformancewith4KiBperI/O.WOdenotes
Worst scenario. We build a worst-case workload to show
WOLVESwit

</details>

---

### Figure 12 (Page 13) ![fig-12](figures/fig-12.png)

**Caption:** WOLVES techniquesbreakdown.Weshowthe entriesfor1GiBofdataperpass.
single-threadedI/Operformancewith4KiBperI/O.WOdenotes
Worst scenario. We build a worst-case workload to show
WOLVESwithoutHAandRA.WO+HA+RAisthefinalWOLVES.
that WOLVES can recover quickly thanks to the metadata-
onlyscanning:Weassumethefilesystemisfullypopulated
bestefforts,wefailtorunSplitFS[20]onRocksDB.WOLVES
withnon-emptyfiles(i.e.,PMisfullyoccupied).Eachfileis
has1.26–6.73×,1.36–5.21×,1.26–3.93×,and1.20–4.46×
writtenwithasingledatablock,modifiedviachown,andeven-
the throughputofotherPM file systems forthe Sequential
tuallydeleted.ThisprocessgeneratesforeachPMdatablock
Fill,RandomFill,RandomAppend,andRandomUpdate.
one256-bytecreatepkg,one64-bytewritepkg,one64-byte
6.8 AgingandFragmentation attrpkg,andone64-byteunlinkpkg,leadingtothehighest
metadata (packages) scanning overhead. Even in this case,
Duringfrequentfilecreations/deletions(i.e.,aging),WOLVES
incursdata/packagefragmentation.ToretrieveWOLVESag-
WOLVESscansonlyaround(256+64+64+64)/4096=10.9%of
thetotal256GiBPMspacewith∼60millionfiles(whichis
ingperformance,weuseGeriatrixandwidelycitedAgrawal
profile[60]toageWOLVESat80%PMutilizationuntilcon-
similartoNOVA),andtheoverallrecoverytimeforWOLVES
is ∼21.6seconds. We believe that this overhead is accept-
vergence in relative age distribution [61]. Following aging
ableasitremainsfasterthanthetraditionalfsckforSSDfile
process,westressSWandRWonWOLVES.
systems,whichcantakemorethan2miniutesfor60million

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
D Time J MjJ C Time (Package I/O) M Time (CP) Category Workload NOVA DR DR-OPT WOLVES
Largefile FIO-32G 24.2s 70.1s 60.4s 2.61s
SW 1.2
Writeintensive Fileserver 2.48s 71.9s 45.8s 3.99s
RW 3.1
FSR 8.6 Readintensive Webserver 2.52s 70.5s 43.1s 2.75s
VML 1.0
Table6:Failurerecoverytime.DRdumpspackageaddresses
WSR 0.7
WPX 1.5 intobitmapswhenunmount;DR-OPTtagsunallocatedblocksdur-
0 20 40 60 80 100 ingformatandskipsscanningthemwhenrecovery.Notethat(write-
Per Operation Latency Breakdown (%) intensive)Varmailand(read-intensive)Webproxyhavesimilarre-
sultstoFileserverandWebserver,thusweomittheminthetable.
Figure11: WOLVES I/Obreakdown.SWandRWareboth
32GiBwith4KiBperI/O.FSR,VML,WSR,andWPXareshortfor 6.9 RecoveryOverhead
fileserver,varmail,webserver,andwebproxyrunningfor60seconds.
Commonscenarios. Table6comparesthefailurerecovery
PMFS NOVA SplitFS WO WO+HA WO+HA+RA timeofNOVA,DR,DR-OPT,andWOLVESunderthreerepre-
2.0
sentativeevaluatedworkloads.ThankstoCP(§4.5),WOLVES
1.5
canonlyscanbitmapsandpkg-groups,thusachievingafail-
1.0 urerecoverytimecomparabletothatofNOVA.Notethatthe
0.5 extremelyslowrecoveryofNOVAunderFIG-32Gisdueto
0.0 itsengineeringdeficiency:Forfileslargerthan1GiB,NOVA
SW (32 GiB) RW (32 GiB) SR (32 GiB) RR (32 GiB)
mustscanitsinode-logmultipletimes,asitcanonlyreplay
Figure12: WOLVES techniquesbreakdown.Weshowthe entriesfor1GiBofdataperpass.
single-threadedI/Operformancewith4KiBperI/O.WOdenotes
Worst scenario. We build a worst-case workload to show
WOLVESwit

</details>

---

### Figure 14 (Page 13) ![fig-14](figures/fig-14.png)

**Caption:** asuggeststhatundertheSW,(1)WOLVEShas
files[62–64],thankstoPM’shighreadbandwidth(∼2GiB/s).
anunstablethroughput1.85–1.95GiB/sduetofragmentation;
(2) the performance degradation is minor as ∼50% of the
6.10 ResourceConsumption
Agrawalprofile’sfilesare≥8KiB,andtheirdeletionsfreeup
Memory overhead. We measure memory usage by hook-
manycontiguousspace(e.g.,morethan50%freecontiguous
ingin-kernelmemoryallocation.InFileserverandVarmail,
blocknumbersarein[19,384]),whichisthenleveragedby
HAtoalleviatefragmentedpackagewrites.Toshowanex-
WOLVESandNOVAachievecomparablememoryconsump-
tremecase,wesetallfilesintheAgrawalprofileto4KiB,
tion: WOLVES uses ∼8.93MiB and ∼10.82MiB memory,
whileNOVAuses10.48MiBand8.31MiBmemory.Unlike
resulting in an extremely fragmented space (e.g.,all avail-
able contiguous block numbers ≤8). However,even under
NOVA,whichconsumesnomemoryforclosedfiles,WOLVES
maintains3.8MiB–5.12MiBofmemoryforPTLevenwhen
this profile, WOLVES still outperforms NOVA and PMFS,
allfilesareclosed.Thismodestmemoryoverhead(i.e.,around
andobtains1.70–1.82GiB/sthroughputthankstoitsmeta-
0.3%–1.6%oftheworkload’ssize)enablessignificantper-
data write-once scheme. Figure 14b shows that under the
RW,WOLVESthroughputis1.31–1.44GiB/s.Here,theper-
formance benefits,with WOLVES achieving 68% and65%
higherthroughputinFileserverandVarmail,respectively.
formance degradation mainly comes from the fragmented
packagesasWOLVEShasnoHAoptimizationforRW. Spaceoverhead. Addingheadersforpackagesincursextra
Insummary,thoughperformancedegradationoccursdur- spaceoverheads,butwearguethatitisacceptable:conducting
ingaging,WOLVESstilloutperformsotherPMfilesystems. atotalof128GiB4KiBI/Osrequires(1K+1)–(512K+1)pkg-
NotethatWOLVESdoesnotapplyanydefragmentationtech- groupsforonecreatepkgplus64K–32Mwritepkg(withor
niquescurrently,whichweplantoexploreasafuturework. w/oHA),leadingto0.0015%–0.7%spaceina256GiBPM.
870 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association
)s/poK(
tupT
mroN
)po/su(
taL
PO-reP

<!-- PAGE 14 -->
NOVA NOVA-RELAX PMFS WOLVES SplitFS EXT4-DAX XFS-DAX
(a) YCSB on LevelDB (b) RocksDB
1.0 49.7 88.3 173.2 208.9 278.8 49.6 20.1 143.1 1.0 569.2 393.8 462.0 430.3
0.8 0.8
0.6 0.6
0.4 0.4
0.2 0.2
0.0 0.0
LoadA RunA RunB RunC RunD LoadE RunE RunF FillSeq FillRnd AppdRnd UpdRnd

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
D Time J MjJ C Time (Package I/O) M Time (CP) Category Workload NOVA DR DR-OPT WOLVES
Largefile FIO-32G 24.2s 70.1s 60.4s 2.61s
SW 1.2
Writeintensive Fileserver 2.48s 71.9s 45.8s 3.99s
RW 3.1
FSR 8.6 Readintensive Webserver 2.52s 70.5s 43.1s 2.75s
VML 1.0
Table6:Failurerecoverytime.DRdumpspackageaddresses
WSR 0.7
WPX 1.5 intobitmapswhenunmount;DR-OPTtagsunallocatedblocksdur-
0 20 40 60 80 100 ingformatandskipsscanningthemwhenrecovery.Notethat(write-
Per Operation Latency Breakdown (%) intensive)Varmailand(read-intensive)Webproxyhavesimilarre-
sultstoFileserverandWebserver,thusweomittheminthetable.
Figure11: WOLVES I/Obreakdown.SWandRWareboth
32GiBwith4KiBperI/O.FSR,VML,WSR,andWPXareshortfor 6.9 RecoveryOverhead
fileserver,varmail,webserver,andwebproxyrunningfor60seconds.
Commonscenarios. Table6comparesthefailurerecovery
PMFS NOVA SplitFS WO WO+HA WO+HA+RA timeofNOVA,DR,DR-OPT,andWOLVESunderthreerepre-
2.0
sentativeevaluatedworkloads.ThankstoCP(§4.5),WOLVES
1.5
canonlyscanbitmapsandpkg-groups,thusachievingafail-
1.0 urerecoverytimecomparabletothatofNOVA.Notethatthe
0.5 extremelyslowrecoveryofNOVAunderFIG-32Gisdueto
0.0 itsengineeringdeficiency:Forfileslargerthan1GiB,NOVA
SW (32 GiB) RW (32 GiB) SR (32 GiB) RR (32 GiB)
mustscanitsinode-logmultipletimes,asitcanonlyreplay
Figure12: WOLVES techniquesbreakdown.Weshowthe entriesfor1GiBofdataperpass.
single-threadedI/Operformancewith4KiBperI/O.WOdenotes
Worst scenario. We build a worst-case workload to show
WOLVESwit

</details>

---

### Figure 13 (Page 14) ![fig-13](figures/fig-13.png)

**Caption:** Real-worldapplicationperformancecomparison.Wemeasuretheperformanceusingtheapplication’sbuilt-indb_bench
tool.ThenumbersabovethebarsindicatetheabsolutethroughputofWOLVES.
(a) FIO-SW (data fragmentation) (b) FIO-RW (pkg fragmentation) (a) FIO-SW (b) FIO-RW
2.8 NOVA PMFS WOLVES 2.4 NOVA PMFS WOLVES 2.5 XFS F2FS 2.5 EXT4 WOLVES
2.2 Topmost WOLVES throughput 1.8 Topmost WOLVES throughput 1.8 1.8
1.6 1.2
1.0 1.0
1.0 0.6
0.4 0.0 0.2 0.2
0 5 10 15 20 25 0 5 10 15 20 25 4 12 20 28 36 44 4 12 20 28 36 44
Time (s) Time (s) Per I/O Size (KiB) Per I/O Size (KiB)

<details>
<summary>Surrounding context</summary>

<!-- PAGE 14 -->
NOVA NOVA-RELAX PMFS WOLVES SplitFS EXT4-DAX XFS-DAX
(a) YCSB on LevelDB (b) RocksDB
1.0 49.7 88.3 173.2 208.9 278.8 49.6 20.1 143.1 1.0 569.2 393.8 462.0 430.3
0.8 0.8
0.6 0.6
0.4 0.4
0.2 0.2
0.0 0.0
LoadA RunA RunB RunC RunD LoadE RunE RunF FillSeq FillRnd AppdRnd UpdRnd
Figure13:Real-worldapplicationperformancecomparison.Wemeasuretheperformanceusingtheapplication’sbuilt-indb_bench
tool.ThenumbersabovethebarsindicatetheabsolutethroughputofWOLVES.
(a) FIO-SW (data fragmentation) (b) FIO-RW (pkg fragmentation) (a) FIO-SW (b) FIO-RW
2.8 NOVA PMFS WOLVES 2.4 NOVA PMFS WOLVES 2.5 XFS F2FS 2.5 EXT4 WOLVES
2.2 Topmost WOLVES throughput 1.8 Topmost WOLVES throughput 1.8 1.8
1.6 1.2
1.0 1.0
1.0 0.6
0.4 0.0 0.2 0.2
0 5 10 15 20 25 0 5 10 15 20 25 4 12 20 28 36 44 4 12 20 28 36 44
Time (s) Time (s) Per I/O Size (KiB) Per I/O Size (KiB)
Figure14:Aging/Fragmentationperformance.Wemeasure Figure16:PerformancecomparisoninMS-SSD.Wemea-
thesingle-threadedsequential/randomwritethroughputwith4KiB suresequential/random writethroughputin asinglethread. The
perI/OundertheAgrawal-profile-agedfilesystem. maximalwritethroughputofMS-SSDis∼1900MiB/s.
HUNTER-SSU SquirrelFS WOLVES HUNTER SoupFS
(a) FIO-SW (b) Fileserver (b) Varmail emergingcommercialPMbackedbySSD.TosimulateMS-
2.4 9.0 45.0
async async async SSD,weuseio_uring[65](with128depths)toemulatethe
1.8 6.8 33.8 byte-addressable interface, which allows the host to issue
1.2 4.5 22.5 I/Ototheio_uringbuffersusingloads/stores.Thebuff

</details>

---

### Figure 14 (Page 14) ![fig-14](figures/fig-14.png)

**Caption:** Aging/Fragmentationperformance.Wemeasure Figure16:PerformancecomparisoninMS-SSD.Wemea-
thesingle-threadedsequential/randomwritethroughputwith4KiB suresequential/random writethroughputin asinglethread. The
perI/OundertheAgrawal-profile-agedfilesystem. maximalwritethroughputofMS-SSDis∼1900MiB/s.
HUNTER-SSU SquirrelFS WOLVES HUNTER SoupFS
(a) FIO-SW (b) Fileserver (b) Varmail emergingcommercialPMbackedbySSD.TosimulateMS-
2.4 9.0 45.0
async async async SSD,weuseio_uring[65](with128depths)toemulatethe
1.8 6.8 33.8 byte-addressable interface, which allows the host to issue
1.2 4.5 22.5 I/Ototheio_uringbuffersusingloads/stores.Thebufferis
0.6 2.2 11.2 protected by a Castle UPS [66] and regarded as persistent
0.0 0.0 0.0 buffers.Thebackendisa1.6TBIntelDCP4610SeriesSSD;
no fsync fsync when close fsync when append
theissuedI/OsaredigestedtoSSDina4KiBI/Ounitthrough

<details>
<summary>Surrounding context</summary>

<!-- PAGE 14 -->
NOVA NOVA-RELAX PMFS WOLVES SplitFS EXT4-DAX XFS-DAX
(a) YCSB on LevelDB (b) RocksDB
1.0 49.7 88.3 173.2 208.9 278.8 49.6 20.1 143.1 1.0 569.2 393.8 462.0 430.3
0.8 0.8
0.6 0.6
0.4 0.4
0.2 0.2
0.0 0.0
LoadA RunA RunB RunC RunD LoadE RunE RunF FillSeq FillRnd AppdRnd UpdRnd
Figure13:Real-worldapplicationperformancecomparison.Wemeasuretheperformanceusingtheapplication’sbuilt-indb_bench
tool.ThenumbersabovethebarsindicatetheabsolutethroughputofWOLVES.
(a) FIO-SW (data fragmentation) (b) FIO-RW (pkg fragmentation) (a) FIO-SW (b) FIO-RW
2.8 NOVA PMFS WOLVES 2.4 NOVA PMFS WOLVES 2.5 XFS F2FS 2.5 EXT4 WOLVES
2.2 Topmost WOLVES throughput 1.8 Topmost WOLVES throughput 1.8 1.8
1.6 1.2
1.0 1.0
1.0 0.6
0.4 0.0 0.2 0.2
0 5 10 15 20 25 0 5 10 15 20 25 4 12 20 28 36 44 4 12 20 28 36 44
Time (s) Time (s) Per I/O Size (KiB) Per I/O Size (KiB)
Figure14:Aging/Fragmentationperformance.Wemeasure Figure16:PerformancecomparisoninMS-SSD.Wemea-
thesingle-threadedsequential/randomwritethroughputwith4KiB suresequential/random writethroughputin asinglethread. The
perI/OundertheAgrawal-profile-agedfilesystem. maximalwritethroughputofMS-SSDis∼1900MiB/s.
HUNTER-SSU SquirrelFS WOLVES HUNTER SoupFS
(a) FIO-SW (b) Fileserver (b) Varmail emergingcommercialPMbackedbySSD.TosimulateMS-
2.4 9.0 45.0
async async async SSD,weuseio_uring[65](with128depths)toemulatethe
1.8 6.8 33.8 byte-addressable interface, which allows the host to issue
1.2 4.5 22.5 I/Ototheio_uringbuffersusingloads/stores.Thebuff

</details>

---

### Figure 15 (Page 14) ![fig-15](figures/fig-15.png)

**Caption:** Comparisonwith(synchronous)softupdate. backgroundthreads(usingO_DIRECT).Underthisplatform,
WehackHUNTERtosupportorderedsynchronoussoftupdate(i.e., themaximalwritethroughputisaround1900MiB/s.
HUNTER-SSU).SquirrelFSiswritteninRusttosupportcompile- WeaddseverallinesofcodetoemulateaPM-likeinterface,
timeconsistencycheck,andismeasuredunderLinuxkernel6.3.0. andthusporting WOLVES totheMS-SSDplatform istriv-
ial.WecomparethewritethroughputofWOLVESwithXFS,
6.11 CaseStudy:Beyond(Sync.)SoftUpdate
EXT4 and F2FS using FIO. For fairness,they are all con-
We use workloads with no/heavy/real-fsync to show that figuredtousedirect-I/Oandio_uringenginewithoutfsync
WOFS crash consistency outperforms SSU andeven asyn- calls.Unsurprisingly,Figure16verifiessimilarresultsasin
chronoussoftupdate(ASU):(1)Figure15ashowsthatASU theIntelPMplatformthatWOLVEScanachievethehighest
canoutperformmostofSSU,butWOLVESoutperformsASU writethroughputthankstothemetadatawrite-oncescheme.
astheformerminimizesmetadataI/Oswhilethelatterperi-
odicallyflushesmetadataorderly,interferingwithforeground 7 DiscussionsandFutureWork
I/Os.(2)BymodifyingFIOtoissuefsyncforeverysystem
Whydopriorfilesystemsmanagemetadataseparately?
call,weemulatetheI/ObehaviorinRocksDB.Theresults
Separatingfilesystemmetadatawithdifferentresponsibilities,
(notshown)suggestthatSSUhasnoperformancedegrada-
suchasinode,bitmap,anddentry,inheritstheoldwisdomof
tion,whileHUNTERdropsto762MiB/sduetosynchroniza-
filesystemdesigns[67,68].ModernLFS,F2FS[45],alsoem-
tionandI/Ooverheads. (3)Figures15band15cshowthat
ploysmultipletables(e.g.,SIT andNAT)tomanagemetadata
WOLVESoutperformsASUby21%–52%inworkloadswith
objects. Such design enables simplified crash consistency,
occasionalfsync,whileotherSSUsufferssevereoverheads
easy/clearfileabstraction,andavoidanceofthewandering
duetomanysmall,random,andorderedmetadataI/Os.
treeinflashmemories[45].However,itmeetslimitationsfor
6.12 CaseStudy:Memory-SemanticSSD exploitingfastsynchronousPMI/Os.
Inthissubsection,weshowthegeneralityofWOFS/WOLVES DistinguishingfromLFS. ThekeynoveltyofWOFSliesin
onSamsungMemorySemantic(MS)SSD[3],whichisan generatingthespecific,aggregatedpackageforeachfileoper-
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 871
)s/poK(
tupT
mroN
)s/BiG(
tupT
)s/BiM(
tuphguorhT
)401×(
ces/noitarepO
)s/BiG(
tupT
)401×(
ces/noitarepO
)s/BiG(
tupT
)s/BiM(
tupT
mroN
)s/BiG(
tupT

<!-- PAGE 15 -->
ation,whichisdifferentfromthescatteredmetadataproduced introducesdatachecksumtoeliminatetheorderingbetween
bymodernLFSes,suchasNOVA[21]andF2FS[45].This dataandtransactionsforslowHDD[15].BarrierFSredesigns
write-onceschememinimizesmetadataI/Os,resultingina theblockI/OstacktoenforceI/Oorderthroughmulti-layer
considerableimprovementoverLFScompetitors.Moreover, collaborationwithoutwaitingforpersistence[13].Hardware
WOFS’snon-loglayoutandimmediatepackagereclamation TransactionalMemory(HTM)isanattractivehardwaretech-
alsodistinguishitfromLFS.ThesedesignsfacilitatePM’s niquetoeliminatesoftwareordering.However,HTM-based
relativelygoodrandomI/O(comparedtoHDDs/SSDs)and crashconsistencyiscurrentlyonlyapplicableontheeADR
avoidsignificantGCoverheadtypicallyassociatedwithLFS. platform[24],whichlimitsitsusage.Incontrast,ourWOFS
redesignsmetadataaspackagestominimizemetadataI/Os
Shall WOFS eliminate data ordering? It is charming to
andorderingpointsforfastsynchronouscrashconsistency.
eliminatedataorderingviadatachecksum[15](i.e.,D|J |J ).
M C
However,wefindthatdatachecksums,whichcauseuser-to- Metadata-optimizedfilesystems. BPFS[73]novellyem-
kernelmemorycopiesandcomputationoverheadsonlarge ploysshadowpagingthatusesaCOWschemeformetadata
content, outweigh the benefits of eliminating ordering in updates,butitleadstocascadeofupdates,whichcanbeeven
fastPM. Specifically,wefindthatusingCRC32andfaster more costly than JFS [21]. TableFS [74] and BetrFS [75]
xxHash[57,69]asdatachecksuminverselyadds∼40.1%and deploywrite-optimizedindexestodeferandbatchsmallmeta-
∼32.3%overheadsinthewritepath.Moreover,WOFScan datawrites[76].Severalworksaimtousesupercapacitorsto
alreadyreachthePMbandwidthlimitwithoutdatachecksum. protectasynchronousmetadataI/Os,butthesedevicesarenot
Hence,weleaveexploringdatachecksumsforfuturework. widelyavailable[27,77].Incontrast,WOFSgeneratesspe-
ShallWOFSusecheckpointtoacceleraterecovery? Peri- cificmetadataforafileoperationasonecompactpackageto
odicallycheckpointingthePTLcanalleviatepackagescan/re- minimizemetadataoverheadswithouttradingoffdurability.
buildoverhead.However,wedonotintendtouseitforthree Data-optimizedfilesystems. OdinFS[17]andArckFS[16]
reasons.First,checkpointinginterfereswithforegroundPM aretwoPMfilesystemsdesignedtostripedataacrossmultiple
I/Os,therebydegradingfilesystemthroughput[70],which nodestoavoidsinglePMcontention.However,theseworks
weaimtoavoid.Second,package/metadataoccupyasmall followtraditionalcrashconsistencymechanisms,leadingto
portionofstorage,andscanningthemisfastasnodatablock unorchestrated metadata I/Os. As a result,ArckFS (which
involved [21]. Finally,PM enables a muchfasterscanning evenupdatesmetadataintheuserspace)achievesonlyaround
performance than SSDs/HDDs,and reconstructing PTL is 1400MiB/sthroughputunderthesingle-threadedSWinour
alsofastasitmerelymanipulatesDRAM.Asaresult,WOFS machine.Webelievethattheseworksarecomplementaryto
canrecoverinlessthan30secondsevenintheworstscenario WOFSformachineswithmultiplenodesandPMarrays.
(§6.9).Wedoacknowledgetheopportunitytocheckpointthe
PTLduringsystemidletime,whichweleaveforfuturework. 9 Conclusion
CanmemoryoverheadsinWOFSbereduced? Ifmemory WeintroduceWOFS,anewfilesystemmodelforfastandsyn-
overheadforPTLmaintenanceisaconcern(e.g.,formemory- chronouscrashconsistency.WOFSgeneratesandmanages
sensitivescenarios),itisfeasibletouseaPM-DRAMhybrid specificmetadataforafileoperationasachecksum-protected
approachforPTLtoreducememoryoverheadswhileretain- package,andwritesitoncewithasingleorderingpoint.Ex-
ingperformance,sincePTLdoesnotrequireflush/fencefor periments driven by various benchmarks and applications
orderinganddurability.Specifically,weallocate25%,50%, showthatWOLVES,aWOFSprototype,outperformsexist-
75%,and100%ofPTLmetadatadirectlyfromPMandfind ing file systems on PM platforms (e.g.,both Intel PM and
thattheperformancedegradationisnegligibleinSW,while MS-SSD),and can potentially reach PM bandwidth limits.
only3.1%,6.3%,8.8%,and12.5%degradationinRW. The source code and test scripts are publicly available at
Performanceconsiderationsforcompoundpackages. Cur- https://github.com/WOFS-for-PM/.
rently,eventhemostcomplexoperation[21],suchasrename,
Acknowledgment
involvesonlytwopackages,andtheoverheadofwritingthem
concurrentlywiththeforward-pointeriscomparabletothatof Wesincerelythankourshepherd,JonHowell,andtheanony-
writingasinglepackage.Figure8alsoshowsthatWOLVES’s mousreviewersinOSDIfortheirconstructivecommentsand
renameoperationsignificantlyoutperformsexistingPMfile
insightful suggestions. This research was partly supported
systems.Besides,suchoperationsareinfrequent.Particularly, by the National Key R&D Program of China under Grant
renameoperationsaccountfor∼1%–10%ofoperationsin
2023YFB4502900,NationalNaturalScienceFoundationof
manyrealistic/syntheticworkloads[71,72]. ChinaunderGrant62472127,ShenzhenScienceandTech-
nologyProgramunderGrantsRCYX20210609104510007,
8 RelatedWork
GXWD20231128111309001andKJZD20230923114610021,
Optimizingorderingpoints. NOFSleveragesback-pointers andGuangDongBasicandAppliedBasicResearchFounda-
toeliminatetheorderbetweenmetadataanddata[37].OptFS tionunderGrant2023A1515110072.
872 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 16 -->
References totheBehaviorandUseofScalablePersistentMemory.
[1] IntelAnnouncesOptaneStorageBrandfor3DXPoint
InProceedingsofthe18thUSENIXConferenceonFile
Products. https://www.anandtech.com/show/954 andStorageTechnologies(FAST),pages169–182,Santa
1/intel-announces-optane-storage-brand-for Clara,CA,USA,2020.
-3d-xpoint-products,2015.
[12] ShashankGugnani,ArjunKashyap,andXiaoyiLu. Un-
[2] Intel@OptaneDCTM PersistentMemory. https://ww derstandingtheIdiosyncrasiesofRealPersistentMem-
w.intel.com/content/www/us/en/products/mem ory. TheVLDBEndowment(PVLDB),14(4):626–639,
ory-storage/optane-dc-persistent-memory.ht 2021.
ml,2019.
[13] YoujipWon,JaeminJung,GyeongyeolChoi,Joontaek
[3] Samsung Electronics Unveils Far-Reaching, Next- Oh, Seongbae Son, Jooyoung Hwang, and Sangyeun
GenerationMemorySolutionsatFlashMemorySum- Cho. Barrier-Enabled IO stack for flash storage. In
mit2022. https://news.samsung.com/global/sa Proceedingsof16thUSENIXConferenceonFileand
msung-electronics-unveils-far-reaching-nex StorageTechnologies(FAST),pages211–226,Oakland,
t-generation-memory-solutions-at-flash-mem CA,USA,2018.
ory-summit-2022,2022.
[14] Mingming Cao,Suparna Bhattacharya,and Ted Ts’o.
[4] UnderstandHowtheCXLSSDcanAidPerformance. Ext4:TheNextGenerationofExt2/3Filesystem.InPro-
https://www.techtarget.com/searchstorage/f ceedingsof2007LinuxStorage&FilesystemWorkshop
eature/Understand-how-the-CXL-SSD-can-aid- (LSF),pages1–36,SanJose,CA,USA,2007.
performance,2023.
[15] VijayChidambaram,ThanumalayanSankaranarayana
[5] JonasRabensteinetal.OnthePerformanceofNVRAM- Pillai,AndreaC.Arpaci-Dusseau,andRemziH.Arpaci-
basedOperatingSystems:ACaseStudywithLinuxand Dusseau. OptimisticCrashConsistency. InProceedings
FreeBSD. https://doi.org/10.25593/issn.2191 ofthe24thACMSymposiumonOperatingSystemsPrin-
-5008/CS-2023-01,2023. ciples(SOSP),pages228–243,Farmington,PA,USA,
2013.
[6] AvailableFirstonGoogleCloud:IntelOptaneDCPer-
sistent Memory. https://cloud.google.com/blo [16] Diyu Zhou, Vojtech Aschenbrenner, Tao Lyu, Jian
g/topics/partners/available-first-on-googl Zhang,SudarsunKannan,andSanidhyaKashyap. En-
e-cloud-intel-optane-dc-persistent-memory., ablingHigh-PerformanceandSecureUserspaceNVM
2018. FileSystemswiththeTrioArchitecture. InProceedings
ofthe29thSymposiumonOperatingSystemsPrinciples
[7] ForEnterpriseStorage,PersistentMemoryisHereto
(SOSP),pages150–165,Koblenz,Germany,2023.
Stay. https://www.networkworld.com/article/3
398988/for-enterprise-storage-persistent-m
[17] Diyu Zhou,Yuchen Qian,Vishal Gupta,Zhifei Yang,
emory-is-here-to-stay.html,2019.
ChangwooMin,andSanidhyaKashyap. ODINFS:Scal-
ingPMPerformancewithOpportunisticDelegation. In
[8] TaoCai,YuemingMa,PeiyaoLiu,DejiaoNiu,andLei
Proceedingsofthe16thUSENIXSymposiumonOperat-
Li. A NewNVM Device DriverforIoT Time Series
ingSystemsDesignandImplementation(OSDI),pages
Database. Micromachines,13(3):385,2022.
179–193,Carlsbad,CA,USA,2022.
[9] Persistent Memory-based Storage Node forHPC Do-
[18] RohanKadedodi,SaurabhKadekodi,SoujanyaPonna-
main. https://www.snia.org/educational-libra
palli,HarshadShirwadkar,GregGanger,AasheeshKolli,
ry/persistent-memory-based-storage-node-hp
andVijayChidambaram. WineFS:aHugepage-aware
c-domain-2022,2022.
FileSystemforPersistentMemorythatAgesGracefully.
[10] LingfengXiang,XingshengZhao,JiaRao,SongJiang, InProceedingsofthe28thACMSymposiumonOperat-
and Hong Jiang. Characterizing the Performance of ingSystemsPrinciples(SOSP),VirtualEvent,Germany,
IntelOptanePersistentMemory:ACloseLookatItsOn- 2021.
DIMMBuffering. InProceedingsofthe17thEuropean
[19] EdwinH.-M.Sha,XianzhangChen,QingfengZhuge,
ConferenceonComputerSystems(EuroSys),pages488–
Liang Shi,and Weiwen Jiang. A New Design of In-
505,Rennes,France,2022.
Memory File System Based on File Virtual Address
[11] Jian Yang, Juno Kim, Morteza Hoseinzadeh, Joseph Framework. IEEE Transactions on Computers (TC),
Izraelevitz,andSteve Swanson. An EmpiricalGuide 65(10):2959–2972,2016.
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 873

<!-- PAGE 17 -->
[20] Rohan Kadekodi, Se Kwon Lee, Sanidhya Kashyap, UserspacePersistentMemoryFilesystems. InProceed-
TaesooKim,AasheeshKolli,andVijayChidambaram. ingsofthe21stUSENIXConferenceonFileandStorage
SplitFS:ReducingSoftwareOverheadinFileSystems Technologies(FAST),2023.
forPersistentMemory. InProceedingsofthe27thACM
[29] YoungjinKwon,HenriqueFingler,TylerHunt,Simon
Symposium on OperatingSystemsPrinciples(SOSP),
Peter,EmmettWitchel,andThomasAnderson. Strata:
pages494–508,Huntsville,Ontario,Canada,2019.
ACrossMediaFileSystem. InProceedingsofthe26th
[21] JianXuandStevenSwanson. NOVA:ALog-structured SymposiumonOperatingSystemsPrinciples,pages460–
File System for Hybrid Volatile/Non-volatile Main 477,2017.
Memories. InProceedingsofthe14thUSENIXConfer-
[30] HarshadShirwadkar,SaurabhKadekodi,andTheodore
enceonFileandStorageTechnologies(FAST),pages
Tso. FastCommit:Resource-efficient,Performantand
323–338,SantaClara,CA,USA,2016.
Cost-effectiveFileSystemJournaling.InProceedingsof
[22] SubramanyaR.Dulloor,SanjayKumar,AnilKeshava- 2024USENIXAnnualTechnicalConference(USENIX
murthy,PhilipLantz,DheerajReddy,RajeshSankaran, ATC),pages157–171,SantaClara,CA,2024.
andJeffJackson. SystemSoftwareforPersistentMem-
[31] Anthony Rebello, Yuvraj Patel, Ramnatthan Alagap-
ory. InProceedingsofthe9thEuropeanConferenceon
pan,AndreaC.Arpaci-Dusseau,andRemziH.Arpaci-
ComputerSystems(EuroSys),pages1–15,Amsterdam,
Dusseau. Canapplicationsrecoverfromfsyncfailures?
TheNetherlands,2014.
InProceedingsof2020USENIXAnnualTechnicalCon-
[23] R. Li, R. Xiang, Z. Xu, et al. ctFS: Replacing File ference(USENIXATC),pages753–767,VirtualEvent,
IndexingwithHardwareMemoryTranslationthrough USA,2020.
ContiguousFileAllocationforPersistentMemory. In
[32] TomasVondra.PostgreSQLvs.fsync.Howisitpossible
Proceedings of the 20th USENIX Conference on File
that PostgreSQL used fsync incorrectly for 20 years,
andStorageTechnologies(FAST),pages35–50,Santa
andwhatwe’lldo aboutit. https://archive.fosd
Clara,CA,USA,2022.
em.org/2019/schedule/event/postgresql_fsync
[24] JifeiYietal. HTMFS:StrongConsistencyComesfor /,2019.
Free with Hardware Transactional Memory in Persis-
[33] FilesystemsandCrashResistance. https://lwn.net/
tentMemoryFileSystems. InProceedingsofthe20th
Articles/788938/,2019.
USENIXConferenceonFileandStorageTechnologies
(FAST),pages17–34,SantaClara,CA,USA,2022. [34] MarshallKMcKusick,GregoryRGanger,etal.SoftUp-
dates:ATechniqueforEliminatingMostSynchronous
[25] HayleyLeBlanc,NathanTaylor,JamesBornholt,and
WritesintheFastFilesystem. InProceedingsof1999
VijayChidambaram. SquirrelFS:UsingtheRustCom-
USENIXAnnualTechnicalConference,FREENIXTrack
pilertoCheckFile-SystemCrashConsistency. InPro-
(USENIXATC),pages1–17,Monterey,CA,USA,1999.
ceedingsofthe18thUSENIXSymposiumonOperating
SystemsDesignandImplementation(OSDI),pages387– [35] Youmin Chen, Youyou Lu, Bohong Zhu, Andrea C
404,SantaClara,CA,USA,2024. Arpaci-Dusseau,Remzi H Arpaci-Dusseau,and Jiwu
Shu. Scalable Persistent Memory File System with
[26] MingkaiDong,HengBu,JifeiYi,BenchaoDong,and
Kernel-UserspaceCollaboration. InProceedingsofthe
HaiboChen. PerformanceandProtectionintheZoFS
19thUSENIXConferenceonFileandStorageTechnolo-
User-spaceNVMFileSystem. InProceedingsofthe
gies(FAST),pages81–95,VirtualEvent,USA,2021.
27thACMSymposiumonOperatingSystemsPrinciples
(SOSP),pages 478–493,Huntsville,Ontario,Canada, [36] Re:[PATCHv1000/21]Supportext4onNV-DIMMs.
2019. https://lwn.net/Articles/610184/,2014.
[27] Yanqi Pan, Hao Huang, Yifeng Zhang, Wen Xia, Xi- [37] VijayChidambarametal. ConsistencyWithoutOrder-
angyuZou,andCaiDeng. DelayingCrashConsistency ing. InProceedingsofthe10thUSENIXConferenceon
forBuildingAHigh-PerformancePersistentMemory FileandStorageTechnologies(FAST),pages1–16,San
File System. IEEE Transactions on Computer-Aided Jose,CA,USA,2012.
Design of Integrated Circuits and Systems (TCAD),
[38] RichardFackenthal,MakotoKitagawa,WataruOtsuka,
43(9):2620–2634,2024.
KirkPrall,DuaneMills,KeiichiTsutsui,JahanshirJa-
[28] ShawnZhong,ChenhaoYe,GuanzhouHu,SuyanQu, vanifard,KerryTedrow,TomohitoTsushima,Yoshiyuki
Andrea Arpaci-Dusseau,Remzi Arpaci-Dusseau,and Shibahara,andGlenHush. 19.7A16GbReRAMwith
Michael Swift. MadFS:Per-File Virtualization for 200MB/sWriteand1GB/sReadin27nmTechnology.
874 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 18 -->
InProceedingsof2014IEEEInternationalSolid-State [50] MustaqueAhamad,GilNeiger,JamesEBurns,Prince
CircuitsConferenceDigestofTechnicalPapers(ISSCC), Kohli,andPhillip W Hutto. CausalMemory: Defini-
pages338–339,SanFrancisco,CA,USA,2014. tions,Implementation,andProgramming. Distributed
Computing(DISC),9(1):37–49,1995.
[39] BenjaminC.Lee,EnginIpek,OnurMutlu,andDoug
Burger. ArchitectingPhaseChangeMemoryasaScal- [51] YanqiPan,YifengZhang,WenXia,XiangyuZou,and
ableDRAMAlternative.ACMSpecialInterestGroupon Cai Deng. HUNTER: Releasing Persistent Memory
ComputerArchitecture(SIGARCH),37(3):2–13,2009. WritePerformancewithANovelPM-DRAMCollabo-
rationArchitecture. InProceedingsofthe60thAnnual
[40] MohammadAlshboul,PrakashRamrakhyani,William DesignAutomationConference(DAC),pages1–6,San
Wang,JamesTuck,andYanSolihin. BBB:Simplifying Francisco,CA,USA,2023.
PersistentProgrammingusingBattery-BackedBuffers.
InProceedingsof2021IEEEInternationalSymposium [52] SplitFS-5.1. https://github.com/rohankadekodi
onHigh-PerformanceComputerArchitecture(HPCA), /SplitFS-5.1.git,2023.
pages111–124,Seoul,Korea(South),2021.
[53] Mingkai Dong and Haibo Chen. Soft Updates Made
Simple and Fast on Non-volatile Memory. In Pro-
[41] GyusunLee,SeokhaShin,WonsukSong,TaeJunHam,
ceedinsof2017USENIXAnnualTechnicalConference
JaeW.Lee,andJinkyuJeong. AsynchronousI/OStack:
(USENIXATC),pages719–731,SantaClara,CA,USA,
ALow-latencyKernelI/OStackforUltra-LowLatency
2017.
SSDs. InProceedingsof2019USENIXAnnualTechni-
calConference(USENIXATC),pages603–616,Renton,
[54] MuthianSivathanu,AndreaCArpaci-Dusseau,RemziH
WA,2019.
Arpaci-Dusseau,andSomeshJha. ALogicofFileSys-
tems. InProceedingsofthe3rdUSENIXConferenceon
[42] Vijayan Prabhakaran, Lakshmi N Bairavasundaram,
FileandStorageTechnologies(FAST),pages1–15,San
Nitin Agrawal,Haryadi S Gunawi,Andrea C Arpaci-
Francisco,CA,USA,2005.
Dusseau, and Remzi H Arpaci-Dusseau. IRON File
Systems. InProceedingsofthe20thACMSymposium
[55] VijayChidambarametal. ConsistencyWithoutOrder-
on Operating Systems Principles (SOSP),pages 206–
ing. TechnicalReport1709,University ofWisconsin-
220,Brighton,UnitedKingdom,2005.
MadisonComputerSciences,2012.
[43] DavidWoodhouse. JFFS: The Journalling FlashFile [56] Flexible I/O Tester. https://github.com/axboe/f
System. InProceedingsof2001OttawaLinuxSympo- io,2017.
sium(OLS),pages1–12,Ottawa,Canada,2001.
[57] Jiansheng Qiu, Yanqi Pan, Wen Xia, Xiaojia Huang,
[44] UBIFS:UnsortedBlockImagesFileSystem. http:// WenjunWu,XiangyuZou,ShiyiLi,andYuHua. Light-
www.linux-mtd.infradead.org/doc/ubifs.html, Dedup: A Light-weight Inline Deduplication Frame-
2006. workforNon-VolatileMemoryFileSystems. InPro-
ceedings of 2023 USENIX Annual Technical Confer-
[45] Changman Lee,Dongho Sim,Jooyoung Hwang,and
ence(USENIXATC),pages101–116,Boston,MA,USA,
Sangyeun Cho. F2FS: A New File System forFlash
2023.
Storage.InProceedingsofthe13thUSENIXConference
onFileandStorageTechnologies(FAST),pages273– [58] ChangwooMin,SanidhyaKashyap,SteffenMaass,and
286,SantaClara,CA,USA,2015. TaesooKim. UnderstandingManycoreScalabilityof
File Systems. In Proceedings of 2016 USENIX An-
[46] Ipmctl. https://github.com/intel/ipmctl,2018.
nualTechnicalConference(USENIXATC),pages71–
85,Denver,CO,USA,2016.
[47] Libfuse. https://github.com/libfuse/libfuse,
2023. [59] FilebenchFileSystemBenchmark. http://sourcefo
rge.net/projects/filebench,2016.
[48] linux/fs.h. https://elixir.bootlin.com/linux/v
6.10.7/source/include/linux/fs.h,2024. [60] Nitin Agrawal, Andrea C. Arpaci-Dusseau, and
RemziH.Arpaci-Dusseau. GeneratingRealisticImpres-
[49] Younghwan Go, Nitin Agrawal, Akshat Aranya, and
sionsforFile-systemBenchmarking.ACMTransactions
CristianUngureanu. Reliable,Consistent,andEfficient
onStorage(TOS),5(4):1–30,dec2009.
DataSyncforMobileApps. InProceedingsofthe13th
USENIXConferenceonFileandStorageTechnologies [61] Saurabh Kadekodi, Vaishnavh Nagarajan, and Gre-
(FAST),pages359–372,SantaClara,CA,USA,2015. goryR. Ganger. Geriatrix: AgingWhatYouSeeand
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 875

<!-- PAGE 19 -->
WhatYoudon’tSee. AFileSystemAgingApproach [73] Jeremy Condit, Edmund B. Nightingale, Christopher
forModernStorageSystems. InProceedingsof2018 Frost,EnginIpek,BenjaminLee,DougBurger,andDer-
USENIXAnnualTechnicalConference(USENIXATC), rickCoetzee. BetterI/OthroughByte-Addressable,Per-
pages691–704,Boston,MA,July2018. sistentMemory. InProceedingsoftheACMSIGOPS
22nd Symposium on Operating Systems Principles
[62] DavidDomingoandSudarsunKannan. pFSCK:Accel-
(SOSP),pages133–146,BigSky,Montana,USA,2009.
eratingFileSystemCheckingandRepairforModern
Storage. In Proceedingsofthe19thUSENIXConfer- [74] KaiRenandGarthGibson.TABLEFS:EnhancingMeta-
enceonFileandStorageTechnologies(FAST),pages dataEfficiencyintheLocalFileSystem. InProceed-
113–126,SantaClara,CA,USA,2021. ingsofthe2013USENIXAnnualTechnicalConference
(USENIX ATC),pages 145–156,San Jose,CA,USA,
[63] AoMa,CharlotteDragga,AndreaCArpaci-Dusseau,
2013.
and Remzi H Arpaci-Dusseau. ffsck: The Fast File
SystemChecker. InProceedingsofthe11thUSENIX [75] WilliamJannen,JunYuan,YangZhan,AmoghAkshin-
ConferenceonFileandStorageTechnologies(FAST), tala,JohnEsmet,YizhengJiao,AnkurMittal,Prashant
pages1–15,SanJose,CA,USA,2013. Pandey,PhaneendraReddy,LeifWalsh,etal. BetrFS:A
Right-OptimizedWrite-Optimizedfilesystem. InPro-
[64] MarshallKirkMcKusick. ImprovingthePerformance
ceedingsof13thUSENIXConferenceonFileandStor-
ofFSCKinFreeBSD. loginUsenixMag.,38(2),2013.
ageTechnologies(FAST),pages301–315,SantaClara,
[65] TheRapidGrowthofio_uring. https://lwn.net/Ar CA,USA,2015.
ticles/810414/,2020.
[76] JunYuan,YangZhan,WilliamJannen,PrashantPandey,
[66] Castle3CSeriesUPS(1020kVA).https://www.sant Amogh Akshintala, Kanchan Chandnani, Pooja Deo,
ak.com/product/online-ups-10~20k.html,2024. Zardosht Kasheff, Leif Walsh, Michael Bender, et al.
OptimizingEveryOperationinaWrite-OptimizedFile
[67] RemyCard. DesignandImplementationoftheSecond System.InProceedingsofthe14thUSENIXConference
ExtendedFilesystem. InProceedingsofthe1stDutch onFileandStorageTechnologies(FAST),pages1–14,
InternationalSymposiumonLinux(DISL),Amsterdam, SantaClara,CA,USA,2016.
TheNetherlands,1995.
[77] Dushyanth Narayanan and Orion Hodson. Whole-
[68] Dr.MarshallKirkMcKusick. KeynoteAddress:ABrief System Persistence. In Proceedings of the 17th In-
HistoryoftheBSDFastFilesystem. InProceedingsof ternational Conference on Architectural Support for
13thUSENIXConferenceonFileandStorageTechnolo- ProgrammingLanguagesandOperatingSystems(ASP-
gies(FAST),SantaClara,CA,2015. LOS),London,England,UK,2012.
[69] xxHash:ExtremelyFastNon-cryptographicHashAlgo-
A ProofofCrashConsistencyin WOLVES
rithm. https://github.com/Cyan4973/xxHash.g
it,2023.
WOLVESachievesfastandsynchronouscrashconsistency.In
termsofcrashconsistency,therearethreeadvancedlevels:
[70] VinayBanakar,KanWu,YuvrajPatel,KimberlyKee- (1)metadataconsistencythatavoidsdanglingfiles,duplicate
ton,Andrea CArpaci-Dusseau,andRemziH Arpaci- pointers,andstorageleaks[37],(2)dataconsistencythatfur-
Dusseau. WiscSort: External Sorting For Byte- therguaranteesafilewillnotcontaindatablocksbelongingto
Addressable Storage. Proceedings of VLDB Endow anotherfile[54],and(3)versionconsistencythatguarantees
(PVLDB),16(9):2103–2116,2023. theversionofmetadatamatcheswiththeversionofpointed
datablocks[37].Thisappendixfocusesonformallyproving
[71] WenhaoLv,YouyouLu,YimingZhang,PeileDuan,and
thattheproposedWOLVESbasedonthemetadatawrite-once
JiwuShu. InfiniFS:AnEfficientMetadataServicefor
schemecanachievebothdataconsistencyandversionconsis-
Large-Scale DistributedFilesystems. In Proceedings tency5byusingtheexistinglogicalframework[54,55].
of the 20th USENIX Conference on File and Storage
Technologies(FAST),pages313–328,SantaClara,CA, A.1 Notations
USA,2022.
Filesystementitiesarecontainers,pointers,andgenerations.
[72] DohyunKim,KwangwonMin,JoontaekOh,andYoujip
InWOLVES,packageanddatablocksarecontainers,which
canbefreedandreused.Containersarelinkedtoeachother
Won.ScaleXFS:GettingScalabilityofXFSBackonthe
bypointers(e.g.,write-pkgmapsdatablocks).Thegeneration
Ring. InProceedingsofthe20thUSENIXConference
ofacontainerisincrementedaftereachallocationwhilethe
onFileandStorageTechnologies(FAST),pages329–
344,SantaClara,CA,USA,2022. 5Dataconsistencyisastricterformofmetadataconsistency[37].
876 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 20 -->
epochofacontainerisincrementedwheneverthecontents Symbol Description
are modified. Table 7 lists the notations. Specifically, we &A setofentitiesthatpointtocontainerA
use belief to represent the in-memory and in-PM states of Ax thexthversionofepochofA
WOLVES,whicharedenotedas{} M and{} D,respectively; A k thekthversionofgenerationofA
weusewrite()topersistacontainer.Weusebefore((cid:28))and g(Ax) thegenerationofthexthepochofA
precedes (≺) to indicate the ordering,forexample,A(cid:28)B
{Ax}M thexthversionofAinthememory
meansAoccursbeforeB,whileA≺BmeansAoccursbefore
{Ax}D thexthversionofAinthePM
A→B AlogicallypointstoB
BandholdsuntilBoccurs.Therefore,A≺B⇒A(cid:28)B.
A(cid:57)(cid:57)(cid:75)B AphysicallypointstoB
A.2 Axioms ts(A) thetimestampofcontainerA(package)
ck(A) theverificationofchecksumofA
WereusemostrulesinSivathanu’slogicalframework[54]
denotedbyS#,aslistedbelow.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 14 -->
NOVA NOVA-RELAX PMFS WOLVES SplitFS EXT4-DAX XFS-DAX
(a) YCSB on LevelDB (b) RocksDB
1.0 49.7 88.3 173.2 208.9 278.8 49.6 20.1 143.1 1.0 569.2 393.8 462.0 430.3
0.8 0.8
0.6 0.6
0.4 0.4
0.2 0.2
0.0 0.0
LoadA RunA RunB RunC RunD LoadE RunE RunF FillSeq FillRnd AppdRnd UpdRnd
Figure13:Real-worldapplicationperformancecomparison.Wemeasuretheperformanceusingtheapplication’sbuilt-indb_bench
tool.ThenumbersabovethebarsindicatetheabsolutethroughputofWOLVES.
(a) FIO-SW (data fragmentation) (b) FIO-RW (pkg fragmentation) (a) FIO-SW (b) FIO-RW
2.8 NOVA PMFS WOLVES 2.4 NOVA PMFS WOLVES 2.5 XFS F2FS 2.5 EXT4 WOLVES
2.2 Topmost WOLVES throughput 1.8 Topmost WOLVES throughput 1.8 1.8
1.6 1.2
1.0 1.0
1.0 0.6
0.4 0.0 0.2 0.2
0 5 10 15 20 25 0 5 10 15 20 25 4 12 20 28 36 44 4 12 20 28 36 44
Time (s) Time (s) Per I/O Size (KiB) Per I/O Size (KiB)
Figure14:Aging/Fragmentationperformance.Wemeasure Figure16:PerformancecomparisoninMS-SSD.Wemea-
thesingle-threadedsequential/randomwritethroughputwith4KiB suresequential/random writethroughputin asinglethread. The
perI/OundertheAgrawal-profile-agedfilesystem. maximalwritethroughputofMS-SSDis∼1900MiB/s.
HUNTER-SSU SquirrelFS WOLVES HUNTER SoupFS
(a) FIO-SW (b) Fileserver (b) Varmail emergingcommercialPMbackedbySSD.TosimulateMS-
2.4 9.0 45.0
async async async SSD,weuseio_uring[65](with128depths)toemulatethe
1.8 6.8 33.8 byte-addressable interface, which allows the host to issue
1.2 4.5 22.5 I/Ototheio_uringbuffersusingloads/stores.Thebuff

</details>

---

### Table 1 (Page 3)

**Caption:** CrashconsistencytechniquesinPMfilesystems.
• WeproposeaWOFSmodelforfastandstrongcrashcon-
MOrdandMIOsdenotethenumberofmetadataorderingpointsand
sistency.WOFSgeneratesspecificmetadataforeachfile metadataI/Os.ThelinebelowCKseparatestechniquesw/andw/o
operationasachecksum-protectedpackageandwritesit additionalwrites.CKandSSUdenotetransactionalchecksumand
oncewithasingleorderingpoint.Aseriesoftechniquesare synchronoussoftupdate.WOFSisourproposedcrashconsistency
proposedtogenerate,organize,andrecoverfrompackages, method.Theparentheses,e.g.,(GC),indicatethattheI/Odoesnot
makingWOFSpractical,efficient,andreliable(§4). alwaysoccur.TheCopy-GCindicatesthatthefilesystemsrelyon
• We have implemented the WOLVES file system to real- datamigrationtoreclaiminvalidatedspace,whileReuse-GCindi-
catesthattheinvalidatedspaceissimplyreallocated.
izetheefficiencyofWOFS(§5). Experimentsshowthat
WOLVEScanreliablyrecoverfromsystemcrashes,outper-
Synchronouscrashconsistencywithadditionalwrites. Th-
formexistingPMfilesystemsacrossarangeofworkloads,
eseapproachesbackupmetadatabeforeupdatingthem,which
andpotentiallyreachPMI/Obandwidthupperlimits(§6).
aresimplebutincurredundantwrites.Themostrepresentative
2 Background oneisjournalingfilesystem(JFS).JFSfirstwritesdatablocks
(D),thenwrapsmetadataupdatesasatransactionandwrites
2.1 FastandSynchronousPMI/OStack
ittoajournalarea(J ).Afterward,JFSwritesacommitflag
M
PMcharacteristics. PMoffersperformancecomparableto (J C)atomicallytothejournal.Finally,JFSconductsorderless
DRAManddatapersistencesimilartostorage[1,2,4,38,39]. metadataupdatesinplace(M).ThisentailsanI/Oorderof
PMcanbeaccessedviaCPUload/storeinstructionsthrough D→J M→J C→M1.Asaresult,JFScanrecoverbychecking
specificprotocols(e.g.,DDR-T[10]).Comparedtotraditional andreplayingtransactionsaftercrashes[13,15].ManyPMfile
HDDs/SSDs,PMissuperiorduetotwouniquecharacteris- systems[22,23,36]leveragejournalingforcrashconsistency.
tics:(1)byte-addressabilitythatenablesfilesystemstouse TooptimizeJFSI/O,transactionalchecksum(CK)[42]is
directaccesstobypasstheblocklayer,and(2)apersistent proposed.Specifically,CKwritesJ M,J C,andtheirchecksum
buffer(e.g.,XPBufferinIntelPM[10])toensureimmediate togetherwithoutordering(i.e.,J M|J C2).Asaresult,incom-
durabilitywhenI/OsreachthePMinterface[11,40]. pletewritescanbeverifiedbyrecalculatingthechecksumof
J andJ andcomparingitwiththestoredone. Thus,CK
FastsynchronousPM I/O stack. The abovePM features M C
hasanI/OorderofD→J |J →M.RecentSplitFS[20]is
enablefastsynchronousI/Os[25]:foreachissuedI/Orequest, M C
arepresentativethatleveragesCKtoacceleratejournaling.
PMfilesystemsonlyrequireissuingaPCOMMIT(i.e.,CPU
flushplusamemorybarrier,suchasclwb+sfence)towaitfor Synchronouscrashconsistencywithoutadditionalwrites.
theI/Otoreachthepersistentbuffer(e.g.,50–300ns[11]).In Theseapproachescarefullyordermetadataupdatestoelim-
contrast,traditionalblock-basedfilesystemsrequirewaiting inateadditionalmetadatawrites.Log-structuredfilesystem
fordatatransferacrossmultiplelayerstothemedia[13,15], (LFS)isthemostrepresentativeoneusedinPMfilesystems,
whichistime-consuming(e.g.,tensofmicroseconds[41]). such as NOVA [21]. Specifically, LFS conducts metadata
writesinanappendmanner[21,43–45].LFSregardsthestor-
2.2 SynchronousCrashConsistency ageasalogandappendsfile/dirmetadatatothelogasalog
entry(m );itthenmaintainslogtail(m)topreservethecur-
WithitsfastsynchronousI/Os,PMfilesystemspursuesyn- e t
rentwritepointer.Asaresult,LFScanrecoverbyscanning
chronous crash consistency [16–29]: each file operation is
andcheckinglogentriesuntilthelogtail.Toaccommodate
durableafteritsreturnwithoutsynchronization.Thiscontrasts
theever-growingloglayout,LFSleveragesthecopy-based
withtheoptimisticapproachforslowdisks[13,15,37],which
garbagecollection(GC)tocompactthevalidlogentries.Asa
allowsoperationlossforhigherI/Othroughput.Achieving
result,theI/OorderofLFSisD→(GC)→m →m,where
synchronouscrashconsistencyisimportantandcharmingasit e t
theparenthesesindicatethattheGCisnotalwaystriggered.
cansimplifyapplicationcrashconsistencyefforts,especially
fordatabasesthatsufferincorrectfsyncbehaviors[31,32] Anotherapproachissynchronoussoftupdate(SSU)pro-
andthestrictNFSprotocolthatissuesfsyncforeveryopera- posedbySquirrelFS[25].SSUissimilartoLFSthatperforms
tion[30].ExistingPMfilesystemsfollowtwoconventional 1A→BindicatesthatthepersistenceofBoccursafterthatofA.
methodologiesforsynchronouscrashconsistency,asbelow. 2TheoverlineindicatesthatJMandJCcanbewrittenconcurrently.
860 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 4 -->
metadata objects
SB log data pages
ffil fieliele rra raadddixixix t tr tre reeeee ffil fieliele mmmmmmaaapppsss ffil fieliele dddyyn ynnaaammmicicic a aarrr rra raayyy
metadata objects
④ node Maycreate/swapfilesinEXT4 ①⑤ ② ④ metadataobjects metadataobjects InodeTable File W-node pa③ rse
tx i③ Data i③ ① Data writeentry ② ①Data ③EXT4 txforwirte ② ① Data write pkg ②
(a)writeforPMFS. (b)writeforNOVA. (c)writeforSplitFS. (d)writeforWOLVES(Ours).
metadata objects
SB log data pages dddiririr rre reeddd--b -bblalalacck ckk t tr tre reeeee ffil fieliele mmmmmmaaapppsss dddiririr ddyynnhaaammsi hcic t a aar brrra leayy
metadataobjects
③ dentry CreatefilesinEXT4 ①⑥ ③ ⑤ metadata objects metadata objects InodeTable Dir C-node p② arse
tx p④ i② dentry p⑤ i① tx ④ ② dentry ② EXT4 txfor create ① ① create pkg
(e)createforPMFS. (f)createforNOVA. (g)createforSplitFS. (h)createforWOLVES(Ours).

---

### Table 2 (Page 4)

**Caption:** Characteristicsoftheevaluatedsixworkloads.
rulesformanI/OorderasD→m →m ···m .
1 2 N The first two FIO workloads perform write operations. The last
Summary. Table 1 summarizes existing crashconsistency fourFilebenchworkloadsperformvariousopen/create/write/read/-
techniques,whichsuggeststhatthesetechniquesincurmulti- close/delete/fsyncfileoperationstoemulatereal-worldscenarios.
plemetadataI/Osandorderingpointsincriticalpaths.
needstocreateanewinode(see(cid:173)inFigure1e).Notethat
3 ObservationsandMotivations PMFSchangestheoriginalJFSordertoJ →M→D→J ,
M C
Nevertheless,unorchestratedI/Osandorderingpointsarees- butitsmetadataI/Osandorderingpointsremainthesame.
sentiallydeficientinPM:(1)thecoarseflushunitofpersistent NOVA I/O path analysis. NOVA [21] is the first LFS de-
buffers(e.g.,256-byteXPLine[10])mismatcheswithsmall signedforPM.Itassociateseachinodewithalinkedmetadata
metadata,andthuscanintroduceI/Oamplifications;(2)order- logandleveragesDRAMforfastindexing.Forwrite,asFig-
ingpointsleadtowaitforpreviousI/Ooperations,reducing ure1bshows,NOVA(cid:172)persiststhedata(D),(cid:173)appendsa
I/Oparallelism.Thus,weask:whatexactsthetollonmeta- writeentrytoitsinodelog(m ),(cid:174)updatesthelogtailinthe
e
dataI/OsincrashconsistencyprocessingforPM?Toanswer inode(m),(cid:175)createsaDRAMnodetoindextheentry.For
t
this,wemakeanin-depthanalysisofthreePMfilesystems. multi-inode operations,suchas create,NOVA introduces
journalstoprotecttheatomicityofaffectedlogtails.AsFig-
3.1 AnalyzingI/OPathofPMFileSystems ure1fshows,createinvolvesjournalwrites((cid:175)),inodeup-
WeanalyzePMFSandSplitFSforJFSandCKwithadditional dates((cid:172)and(cid:176)),anddentryappends((cid:173)).NOVAtriggersGC
writes,andNOVAforLFSwithoutadditionalwrites.Weomit wheneverthelogisfullandneedstobeextended.
SSUasitissimilartoLFS,andwereportSquirrelFSin§6.11. SplitFSI/Opathanalysis. SplitFSisauser-spacefilesystem
PMFSI/Opathanalysis. PMFSisaclassicJFSinPM[22]. thatutilizestransactionalchecksumsforfastjournaling[20].
ItreservesalogspaceatthestartofthePMforjournaling,and Itfurtheraccelerates data writes (D) via mmap providedby
theremainingspaceisorganizedasaB-treeforstoringinodes underlyingEXT4,andEXT4assistsitsmetadataupdates(M),
and data blocks. For write,as Figure 1a shows,(cid:172) PMFS asshowninFigures1c((cid:174))and1g((cid:173)).
wraps metadata updates as a transaction (J ),(cid:173) allocates
M
blocksbytraversingtheB-treeand(cid:174)updatestheinode(M). 3.2 AnalyzingCrashConsistencyOverheads
Finally,(cid:175) PMFS persists data (D) and (cid:176) writes a commit Methodology. WebreakdowntheI/OpathofPMFS,SplitFS,
entry to the log (J ). The create is similar to write but andNOVA(byinsertingtimingcodearoundI/Ooperations)to
C
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 861
MP
MP
xdi
xdi
MARD
MP
MARD
MP
MARD
MP
MARD
MP
MARD
MP
MARD
MP

<!-- PAGE 5 -->
D Time J M (or m e in LFS) Time J C (or m t in LFS) Time M Time J MjJ C Time GC Time
(a) JFS (i.e., PMFS) (b) JFS + Checksum (i.e., SplitFS) (c) LFS (i.e., NOVA)
SW 4.7 4.1 5.1
RW 5.3 4.9 5.4
FSR 13 29 13
VML 2.1 7.2 1.7
WSR 0.7 5.0 0.8
WPX 3.7 7.7 2.0
0 20 40 60 80 100 0 20 40 60 80 100 0 20 40 60 80 100
Per Operation Latency Breakdown (%) Per Operation Latency Breakdown (%) Per Operation Latency Breakdown (%)

---

### Table 2 (Page 5)

**Caption:** tionwrite,butitfailstoeliminatemultiple,random,orderless
Observation. Figure2suggeststhatmetadataI/Otimefor metadataupdates;(2)LFSsuccessfullyeliminatesredundant
synchronouscrashconsistencycanevenexceedthedataI/O journalwritesviaorderedlogentrywrites(m e)andtailcom-
time.Specifically,PMFS,SplitFS,andNOVAspend22.9%–
mit(m t).However,furtherattemptstoeliminateGCarefailed
76.5%,63.8%–97.4%,and11.3%–75.5%ofthetotalI/Otime asLFSmustuseacopy-basedGCtocompactthelayout;(3)
onmetadatainthesixevaluatedworkloads.Wefindthatthese althoughSSUdoesnothavetotriggerGC[25],itstillsuffers
metadataoverheadscomefromthreemainaspects: fromsmall,random,andorderedmetadataI/Osasexistingfile
• RandommetadataI/Osleadtopersistentbufferhitmisses,
systemsmanagemultiplemetadataobjects(e.g.,inode)for
whichcausesI/Oamplifications.WestudyI/Oamplifica- file/directoryabstractions,leadingtosignificantI/Ooverheads
tionsofPMFSintheSWworkload.Usingipmctl[46],we
(i.e.,∼30%degradationasshowninFigure15in§6.11).
findthatmetadataI/OsofPMFSareincreasedfromatheo- Insight. Wenotethatexistingcrashconsistencytechniques
retical∼2.9GiB(bycalculatingallissuedmetadataI/Os) struggletoorchestrateandoptimizeI/Osacrossarangeof
toameasured∼8.0GiB,leadingto2.8×amplifications. metadataobjects(e.g.,inode,logentry/tail,etc.).Thismethod-
• OrderedmetadataI/Osleadtowaitingforpreviousdata ology,however,misalignswiththegoalofminimalmetadata
transferandlimitPMI/Oconcurrency.AsFigure2aand2b I/Osandorderingpoints.Consequently,wearemotivatedto
show,PMFSspends6.73%–49.2%metadataI/Otimeon rethinkfilesystemmetadataitself.Intuitively,bydesigning
transactionwriteandcommit(steps(cid:172)and(cid:176)inFigure1a), specificmetadataforeachfileoperation(similartoJ )and
M
whiletheoverheadsarereducedto3.99%–6.27%inSplitFS attachingachecksumheadertoprotectit(similartoJ ),the
C
withtransactionalchecksumthateliminatesordering. filesystemcanwritethemetadata(i.e.,m =J |J )once
op M C
• IncreasingmetadataI/Osfurtherexacerbatetheoverheads. withasingleorderingpoint:D→J |J .
M C
ForNOVA,theGCexacerbatesmetadataI/Onumbers,caus-
Challenges. However,designingmetadataforeachoperation
ing an average of ∼13 metadata accesses per block I/O.
isnon-trivial,asreflectedinfourkeyquestions:(1)Howto
This,asshowninFigure2c,leadsto∼38.0%GCoverheads.
practicallydesign m considering various Linuxfile oper-
op
Meanwhile,metadataI/Osareincreasedfromatheoretical
ations [47,48]? (2) How to manage m to be compatible
op
∼4.2GiBtoameasured∼11.1GiB(2.8×).
withtraditionalfile/dirabstractions(e.g.,inode)?(3)Howto
Significance. Inanutshell,manysmall,random,andordered organizem inPMefficiently?(4)Howtorecoverfromm
op op
metadataI/Osleadtosevereoverheads.Consequently,inSW, reliably?WeanswerthesequestionsinthenextSection.
existingPMfilesystemsachievelessthan50%(notshown
in the figure) ofPM write bandwidth(∼2.26GiB/s on our 4 MetadataWrite-OnceFileSystemModel
machine).Thisobservationsignificantlychallengesexisting Motivatedby §3,we propose metadata write-once file sys-
crashconsistencytechniquesunderthesynchronouscontext. tem(WOFS).ThekeyideaofWOFSistogeneratespecific,
aggregatedmetadataforeachfileoperationasachecksum-
3.3 Motivation
protected package (corresponding to the m described in
op
Intuitively,onesolutiontotheabovedeficiencyistominimize
§3.3),andwritethepackageoncewithasingleorderingpoint.
metadataI/Osandorderingpointsforcrashconsistency.
Attempts. While manyexisting crashconsistencydesigns 4.1 OverviewandDesignPrinciples
attempttoachievethisgoal,theyultimatelyfallshort.Particu- TheWOFSoverviewisshowninFigure3,asdescribedbelow.
862 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association
)po/su(
taL
PO-reP

<!-- PAGE 6 -->
Applications hdr = pkg->hdr;
hdr->type = WRITE; hdr->ts = current_time();
Create File File Created Data Written Write Data
// fill other attributes inside pkg ...
①generate pkg ①generate pkg hdr->CRC32 = CRC32(pkg, pkg->size); // checksum
Inode Table Dir File
inonamehdr attr idx hdr // write package once with a single ordering point
PCOMMIT(pkg, pkg->size); // clwb+sfence
③parse pkgs as compatible metadata objects
②persist pkg rp ek ng a mfo er p ck reg a f to er p uk ng li nfo kr ②-(b)persist pkg Listing1:PackagewriteonceI/Oscheme.WOFSusesthe
WOFSLayout pkg for invalidated pkg pkg for ②-(a)datablock transactionalchecksumscheme[20,42]topersistthepackagewith
chmod truncate
asingleorderingpoint(i.e.,onePCOMMIT).

---

### Table 3 (Page 9)

**Caption:** Implementationof15typicalfilesystemopera-
(e.g., create two files under two different directories). For tions.Thistableshowsthefouratomicpackageabstractionsare
causallyrelatedpackages,suchasdeletingafileaftercreating fairlyenoughformostofthefileoperations.
it,WOLVESserializesthemforcorrectness.Thisisconsistent
withthevirtualfilesystem(VFS)framework. blocksandmodifiestheoldW-nodeto[d,b](or[a,c]);(3)
if[c,d]⊂[a,b],WOLVESmodifiestheoldW-nodeto[a,c],
5.2 HandlingFileSystemOperations andgeneratesanewwritepkgandW-nodefor[d,b].
Directoryabstractionandoperations. Overall,thefilesys- • Appendwrite.Foranappend-likeoperation(i.e.,offset=
temnamehierarchyisbasedonVFSdentry-formedtree,so size),insteadofcreatingawritepkg,WOLVESappends
thatWOLVESonlymaintainstheparent-childnamehierarchy: thenewdatatotheblocksthatarealreadyallocatedtothe
It deploys a 128-slot hash table for the directory inode to file,andwritesthechangedfilesizeinan8-byteatomicre-
reorganizedentlistbasedonnamehashes.Thetablesizeis servedfieldofthewritepkgheaderwithoutrecalculatingthe
configurabletomeetdifferentdemands.Giventhisorganiza- CRC32.Toverifythevalidityofawritepkg,WOLVESfirst
tion,theoperationsforcreatinganinode,suchasmkdir,can assignszerotothereservedfieldandthenchecksCRC32.
beachievedbywritingacreatepkgonceusingaPCOMMIT, Other operations. The implementations of 15 typical file
generatingaC-nodeinPTL,andupdatingtheparent’shashta- systemoperationswithpackagesareshowninTable3.Other
ble.Deletinganinodecanbesimilarlyachievedbywritingan operations,suchascp,areomittedastheyarehandledbyVFS
unlinkpkgandremovingrelatedmemoryobjects.Forinode onceWOLVEShasimplementedtheaboveoperations.Note
deletion/creation,ordermapshouldbeupdatedorcheckedto thattheimplementationofthesefileoperationsmayvary.For
trackandreclaimtheinvalidatedunlinkpkg;moreover,the example,ifa file system needs to maintain timestamps for
createpkgshouldbereclaimedafterinodedeletion(§4.4). read,itcansimplywriteanattrpkgtoupdatethetimestamps.
Fileabstractionandoperations. WOLVESadoptsdynamic
5.3 Recovery
arrays[16,51]forfilestoreorganizedatalist.Therefore,the
readoperationissimple:WOLVEScalculatesthearrayslot Atomicpackagerecovery. Foratomicpackages,WOLVES
forthegivenoffsetandcopiesthedatatotheuserbuffer.We reasons their causal ordering to fix inconsistencies and re-
nowintroducehowWOLVEShandlesthewriteoperations. build PTL: It first scans the create bitmap to locate create
pkgtorebuildtheinodetableandthentheunlinkbitmapto
• Non-overlapwrite.Typically,anon-overlapwriteisdone
reclaimtheinvalidatedinode.Dentlistisrebuiltalongwith
bywritingdatausingnon-temporalstores(i.e.,movnti)to
theinodetablebyparsingthenameentryinthecreatepkg.
bypassCPUcache[11],writingawritepkgonce,inserting
anewW-node,andupdatingthedynamicarray.
Next,WOLVESscansthewritebitmaptorecoverdatalists.
Whenconstructingdatalists,theoverlapsofwritepkgsare
• Overlapwrite.WOLVESwritesdatainaCOWmanner[21].
reasonedbasedontheirtimestamp,andW-nodesareupdated
Aftergeneratinganewwritepkg[c,d]andaW-node[c,d],
theoverlappedwritepkg(pointedbyW-noderanging[a,b])
accordingly.Finally,WOLVESscanstheattrbitmaptoupdate
theattributesoftheinodeandreclaimsthetruncateddata.
is handled in three ways: (1) if [c,d]⊃[a,b], WOLVES
reclaimstheoldwritepkganddatablocks;(2)ifc<a,d< Compoundpackagerecovery. Forthecompoundpackages,
b(orc>a,d>b),WOLVESreclaimstheoverlappeddata WOLVESverifiesintegritybycheckingtheforward-pointers:
866 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 10 -->
the compound package is valid unless all the linked pack- (a) SW (1 GB size) (b) RW (1 GB size)
2.2 2.2
agesarevalid.Thisverificationisintegratedintothepackage
scanningprocess.Asanexample,weconsidertherenameop- 1.6 1.6
eration,whichcombinescreateandunlinkpkgs.Forbrevity, 0.9 0.9
NOVA
wedenotethecreateandunlinkpkgsasP c|r andP u|r,respec- 0.2 P NM OVFS A-RELAX 0.2 W WO OL LV VE ES S-AVX
tively.Therecoveryofrenameproceedsintwophases. 256B 8 16 24 32 256B 8 16 24 32
First,validatethefirstpackageduringthecreatebitmap Per I/O size (KiB) Per I/O size (KiB)
(c) SR (1 GB size) (d) RR (1 GB size)
scan.IfaP isfound,followsitsforward-pointer.Ifitpoints
c|r 2.8 2.8
toavalidP ,therenameoperationissuccessful,andamap-
u|r
1.9 1.9
pingfromP toP isinsertedintoatemporaryhashtable.
u|r c|r
In this case,P is treatedlike a normalcreate pkg. Other- 1.1 1.1
c|r SplitFS XFS-DAX
wise,thepointedpackageisinvalid(e.g.,brokenchecksum) 0.2 EXT4-DAX 0.2 MadFS
or is not a P ,the pointer is deemed stale,and the P is 256B 8 16 24 32 256B 8 16 24 32
u|r c|r
Per I/O size (KiB) Per I/O size (KiB)
discarded. This is safe since a compound package can be
(e) SW (4 KiB per I/O) (f) RW (4 KiB per I/O)
reclaimedonlyifallitscomponentsarereclaimed.Second,
2.2 2.2
validatethesecondpackageduringtheunlinkbitmapscan.
1.6 1.6
IfaP isfoundbutnoP pointstoit(bycheckingthehash
u|r c|r
0.9 0.9
table),itisreclaimed.Otherwise,itisprocessednormally.
0.2 0.2
A similar process applies to other compound packages,
1 8 16 24 32 1 8 16 24 32
thoughitisintegratedintodifferentpackagescanningphases.
Total I/O size (GiB) Total I/O size (GiB)
Forexample,thesymlinkoperationrequiresfirstverifying
(g) SR (4 KiB per I/O) (h) RR (4 KiB per I/O)
the create pkg (i.e.,create pkg scanning),followed by the 2.2 2.2
writepkg(i.e.,writepkgscanning),toensureintegrity.
1.7 1.7
Allocatorrecovery. Duringpackagescanning,WOLVESre-
1.2 1.2
coverstheallocatorsbymarkingallspaceasfree,thenrestor-
0.7 0.7
ingtheallocatedspaceforvalidpackagesanddatablocks. 1 8 16 24 32 1 8 16 24 32
Total I/O size (GiB) Total I/O size (GiB)
5.4 OtherOptimizations

---

### Table 4 (Page 11)

**Caption:** Taillatencycomparison.Thetableismeasuredunder Threads (#.) Threads (#.)
thesingle-threaded32GiBSWworkloadwith4KiBperI/O. (c) SR (d) RR
6.6 6.6
loads,usingtheirprovidedconfigurations. 4.7 4.7
NOVA
Methodology. We ran each test at least five times and re- 2.9 N PMOV FSA-RELAX 2.9 S Ep Xl TitF 4-S DAX
WOLVES XFS-DAX
ported the average value. The standard deviation was less 1.0 WOLVES-bwr 1.0 MadFS
1 4 8 12 16 1 4 8 12 16
than5%,suggestingtheexperimentsarerepeatable.
Threads (#.) Threads (#.)
6.2 CrashConsistency Figure7:Concurrencyperformancecomparison.Theex-
Wehaveusedaformallogicalmodel[37,54,55]toprovethat perimentcomparesthe4KiBperI/Owritethroughputofdifferent
PMfilesystemsunder1–16threads.Eachthreadpopulatesadistinct
WOLVEScanproviderobustcrashconsistency.Theproofis
1GiBfileunderthesamedirectory.
attachedtotheAppendixA.Inthissubsection,wemeasure
ifWOLVESrecoverscorrectlyagainstcrashesviathreesteps: NOVA NOVA-RELAX PMFS WOLVES SplitFS MadFS
(1)runworkloadsforspecificI/Opatterns,(2)traceI/Osand 1491.81 1903.69 146.54 166.25 330.69
1.0
reorderthem,and(3)createimageswithrandomcrashpoints 0.8
and remount WOLVES. We manually trace PM I/Os at the 0.6
0.4
instructionlevel,includingstore+clwb,movnti,andsfence; 0.2
tracesarewrittentoafileforreordering(betweensfences) 0.0
DWTL MRPL MWCL MWUL MWRL
andreplaying(untilarandomcrashpoint).
Exhaustivecrashconsistencyverificationispracticallyin-

---

### Table 4 (Page 11)

**Caption:** shows,WOLVESachievesthelow-
6.3 I/OPerformance esttaillatencycomparedtoNOVAandPMFS,butSplitFS
WeleverageFIO[56]tostudyWOLVESI/Ocharacteristics. andMadFSoutperformWOLVESbeforethe99.0percentile
since theypersistdata in the userspace. However,SplitFS
I/Opatterns. AsFigures6a–6dshow,allfilesystemsramp
andMadFSsufferseveretaillatencyafterwardduetotheiroc-
upthroughputwiththe perI/O size increases untilthe PM
casionalkernelmetadataaccess,whichbecomesbottlenecks.
buffer is exhausted [10,57]. For SW/RW, WOLVES shows
significantbenefitswhentheperI/Osizeislessthan16KiB Concurrency. AsshowninFigure7,WOLVESoutperforms
sinceitwritespackageonce,butcollapsesafterwardduetothe competitorsin1–8threads.Nevertheless,WOLVES suffers
deficiencyofmovnti,makingdataI/Odominated[23].Wead- performancedegradationwhenthreadnumbers≥9.Theob-
dressthisbyintegratingvmovntdqintokernel(i.e.,WOLVES- servationisconsistentwithpriorreportsthatPMhaslimited
AVX),andthethroughputscalestoPMbandwidthlimitswith concurrencyduetoitshardwarecontentions[11,16,17,51,57].
the increasing I/O size. In SR/RR, WOLVES demonstrates Toaddressthis,wesampletheI/Olatencyandinsertdelay
the read performance of a kernel file system can even ex- whentheI/Olatency>3000nstoalleviatethecontention
868 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
)s/poK(
tupT
mroN deliaF
)s/BiG(
tuphguorhT
)s/BiG(
tuphguorhT
86.0 deliaF

<!-- PAGE 12 -->
(a) Fileserver (b) Varmail
18.0 180.0
Workload MadFS WOLVES Speedup
NOVA NOVA-RELAX PMFS WOLVES
13.5 135.0 Fileserver 5.57Kops/s 80.4Kops/s 14.4×
9.0 90.0 Varmail 7.13Kops/s 438Kops/s 61.4×
4.5 45.0 Webserver 63.6Kops/s 581Kops/s 9.14×
0.0 0.0 Webproxy 9.6Kops/s 344Kops/s 35.8×
1 4 8 12 16 1 4 8 12 16
Threads (#.) Threads (#.)

---

### Table 5 (Page 12)

**Caption:** FilebenchcomparisonwithMadFS.Here,wereport
(c) Webserver (d) Webproxy single-threadedFilebenchperformanceforMadFS.
220.0 160.0
SplitFS EXT4-DAX XFS-DAX WOLVES-bwr putunderbothwrite-andread-intensiveworkloads.InFile-
165.0 120.0
server,WOLVES canalleviateI/Ocontentionbyregulating
110.0 80.0
bandwidth(i.e.,WOLVES-bwr).Figure10studiesthelatency
55.0 40.0
breakdownofcriticalfileoperations.WOLVESachievesthe
0.0 0.0
1 4 8 12 16 1 4 8 12 16 lowestlatencywhenperformingfilecreation/deletiondueto
Threads (#.) Threads (#.) itsmetadatawrite-oncescheme.WeobservethatPMFShasa
similarappendperformanceasWOLVESbecausePMFSuses

---

### Table 5 (Page 12)

**Caption:** andfind
NOVA NOVA-RELAX PMFS WOLVES
thatMadFSsuffersextremelylowthroughputduetoitsheavy
1.0 115.0 3.0 5.0 4.0 1.0 5.0 9.0 4.0 5.0
metadataoverheads,whichisconsistentwithFxMarkresults.
0.8 0.8
0.6 0.6
0.4 0.4 6.6 PerformanceBreakdown
0.2 0.2
0.0 0.0 I/Obreakdown. ComparingFigure11withFigure2,WOL-
RdWr Appd. Create Delete Read Appd. Create Delete
VESreduceslatencyby5%–86%comparedtoNOVA,SplitFS,
(c) Webserver (d) Webproxy
andPMFS.Furthermore,CPoverheadislessthan0.5%.No-
SplitFS EXT4-DAX XFS-DAX
1.0 20.0 20.0 6.0 1.0 20.0 11.0 4.0 6.0
tably,inSW,WOLVESreducesdatatimeby42.2%;thereason
0.8 0.8 isthatthemetadatawrite-onceandHAreduceXPBufferpol-
0.6 0.6 lution;asaresult,eventhemetadatatimeaccountsfornearly
0.4 0.4
0.2 0.2 40%,itcan achieve more than 97% ofPM bandwidth. Us-
0.0 0.0 ingipmctl,weconfirmthatWOLVESreducesper-operation
Open Read Append Read Appd. Create Delete
metadataI/Oby70%–17.3×comparedtoPMFSandNOVA.

---

### Table 2 (Page 12)

**Caption:** ). RocksDB. Figure 13b runs RocksDB [23] (1M key-value
AsFigure9shows,WOLVES achievesthehighestthrough- pairs),whichisconfiguredwithnopreallocate.Despiteour
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 869
)401×(
SPO
)401×(
SPO
)po/su(
taL
mroN
)po/su(
taL
mroN
)401×(
SPO
)401×(
SPO

<!-- PAGE 13 -->
D Time J MjJ C Time (Package I/O) M Time (CP) Category Workload NOVA DR DR-OPT WOLVES
Largefile FIO-32G 24.2s 70.1s 60.4s 2.61s
SW 1.2
Writeintensive Fileserver 2.48s 71.9s 45.8s 3.99s
RW 3.1
FSR 8.6 Readintensive Webserver 2.52s 70.5s 43.1s 2.75s
VML 1.0

---

### Table 6 (Page 13)

**Caption:** Failurerecoverytime.DRdumpspackageaddresses
WSR 0.7
WPX 1.5 intobitmapswhenunmount;DR-OPTtagsunallocatedblocksdur-
0 20 40 60 80 100 ingformatandskipsscanningthemwhenrecovery.Notethat(write-
Per Operation Latency Breakdown (%) intensive)Varmailand(read-intensive)Webproxyhavesimilarre-
sultstoFileserverandWebserver,thusweomittheminthetable.

---

### Table 6 (Page 13)

**Caption:** comparesthefailurerecovery
PMFS NOVA SplitFS WO WO+HA WO+HA+RA timeofNOVA,DR,DR-OPT,andWOLVESunderthreerepre-
2.0
sentativeevaluatedworkloads.ThankstoCP(§4.5),WOLVES
1.5
canonlyscanbitmapsandpkg-groups,thusachievingafail-
1.0 urerecoverytimecomparabletothatofNOVA.Notethatthe
0.5 extremelyslowrecoveryofNOVAunderFIG-32Gisdueto
0.0 itsengineeringdeficiency:Forfileslargerthan1GiB,NOVA
SW (32 GiB) RW (32 GiB) SR (32 GiB) RR (32 GiB)
mustscanitsinode-logmultipletimes,asitcanonlyreplay

---

### Table 7 (Page 20)

**Caption:** lists the notations. Specifically, we &A setofentitiesthatpointtocontainerA
use belief to represent the in-memory and in-PM states of Ax thexthversionofepochofA
WOLVES,whicharedenotedas{} M and{} D,respectively; A k thekthversionofgenerationofA
weusewrite()topersistacontainer.Weusebefore((cid:28))and g(Ax) thegenerationofthexthepochofA
precedes (≺) to indicate the ordering,forexample,A(cid:28)B
{Ax}M thexthversionofAinthememory
meansAoccursbeforeB,whileA≺BmeansAoccursbefore
{Ax}D thexthversionofAinthePM
A→B AlogicallypointstoB
BandholdsuntilBoccurs.Therefore,A≺B⇒A(cid:28)B.
A(cid:57)(cid:57)(cid:75)B AphysicallypointstoB
A.2 Axioms ts(A) thetimestampofcontainerA(package)
ck(A) theverificationofchecksumofA
WereusemostrulesinSivathanu’slogicalframework[54]
denotedbyS#,aslistedbelow.

---

