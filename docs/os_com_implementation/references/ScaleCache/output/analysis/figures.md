# Figures & Tables

### Figure 1 (Page 1) ![fig-01](figures/fig-01.png)

**Caption:** ThroughputofbufferedI/OanddirectI/Owithdiverse
Keywords: Pagecache,Solid-statedrives,Scalability,Con-
filesystemsoneightNVMeSSDsinaRAID-0configuration.The
currency,Parallelism throughputofasingleSSDis2GB/s(i.e.,idealthroughput:16GB/s).
1 Introduction
SSDs[20].Figure1showstheperformanceofdiverseLinux
High-performance storage devices such as NVMe-based filesystemsandrawdeviceoneightNVMeSSDsrunning
solid-statedrives(SSDs)withGB/s-levelI/Obandwidthhave write-intensiveworkloads.Asshowninthefigure,theper-
been widely adopted in enterprise servers to satisfy ever- formanceofdirectI/Oinmostfilesystemsandthatofraw
increasingperformancerequirements[22,57,63].Forpro- deviceincreasesasthenumberofSSDsincreasesexceptfor
cessingmassiveamountsofdata,itisattractivetousemulti- thecasesofBTRFSandZFS.UnlikedirectI/O,evenifthe
pleSSDsinaRAIDconfiguration,whichincreasesI/Oper- numberofSSDsincreases,theperformanceofbufferedI/O
formance,reliability,andcapacity[19,20,29,41,42,57,62]. withmostfilesystemsdoesnotscalewellordecreases.This
Accordingly,multipleSSDshavebeenincreasinglydeployed result reveals that buffered I/O which provides many ad-
forlargedata-intensiveapplicationsinsupercomputing,big vantagestoapplications[27]canhindertheSSDscalability
dataanalytics,graphanalytics,enterprisestorage,machine whenweusemultipleSSDs.Accordingtoourperformance
learning,andcloudservices[6,28,29,36,37,40,54,56]. analysis,weobservetwokeybottlenecks:1)coarse-grained
AlthoughmultipleSSDsprovidevariousadvantagesfor locking to the data structure (i.e., XArray) of page cache
storage systems, the current Linux storage stack exhibits and2)adelayedandserializedflushoperation.Forexample,
poor performance scalability as it is equipped with more multipleapplicationthreadsconcurrentlytrytoinsertand
1Equallycontribution. deletepagesto/fromthepagecacheforI/Ooperationand
pagereclamationunderacoarse-grainedlock.Inaddition,
Permissiontomakedigitalorhardcopiesofallorpartofthisworkfor a single flusher thread flushes dirty pages to the storage
personalorclassroomuseisgrantedwithoutfeeprovidedthatcopies devices.
arenotmadeordistributedforprofitorcommercialadvantageandthat
ToimprovetheperformanceofmultipleSSDs,previous
copiesbearthisnoticeandthefullcitationonthefirstpage.Copyrights
studies[20,64]haveinvestigatedthepagecacheandblock
forcomponentsofthisworkownedbyothersthantheauthor(s)must
behonored.Abstractingwithcreditispermitted.Tocopyotherwise,or layer.Zhengetal.[64]provideaparalleluser-spacepage
republish,topostonserversortoredistributetolists,requirespriorspecific cacheanddedicatedI/OthreadsforeachSSD.Falcon[20]
permissionand/orafee.Requestpermissionsfrompermissions@acm.org. proposesadesignofper-driveI/Oprocessingintheblock
EuroSys’24,April22–25,2024,Athens,Greece
layer.Ourstudyisinlinewiththeseapproaches[20,64]in
©2024Copyrightheldbytheowner/author(s).Publicationrightslicensed
termsofinvestigatingtheperformanceofmultipleSSDs.In
toACM.
contrast,wefocusontheconcurrencyofdatastructure(i.e.,
ACMISBN979-8-4007-0437-6/24/04...$15.00
https://doi.org/10.1145/3627703.3629588 XArray)andI/OparallelismintheLinuxpagecache.
641
)s/BG(tuphguorhT

<!-- PAGE 2 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Application thread Page flusher thread
Application xa_lock
1 begin write 3 16 1 end write
VFS 2 grab cache pfi an gd e pa (Xge AS rc ra ac y)he d pe al get ee p1 7 e ra -d cpd u p pag ae g ein lit so t 2 mark page as dirty 1 s wta rr itt e d be al ca kyed
Page cache yes 4 ins1 e2 rt
pageP1 P2 ... Pn
1 5 remove page balance dirty pages 2 do writeback
cache hit? from page cache 3RDP is
no 1 1 add to page cache no high?
File system yes 1 4 flush page to yes 3 select a inode in a
mVo al nu am gee r 8 alloc page f ar vee a ip l1 a0 a bg le e ?is no make it clean a ip sa rg ue n 5 f nlu ins gh ?er yes 7 blocked inode list for writeback
5 get page 13 isolate page no 4 write data pages
Block layer from LRU list associated with the inode
6 copy from user 9 get free page slowpath a6 p aw ga ek fe luu sp h er
Device driver fastpath 5 mark page as clean
SSD1...SSDn 7 end write 4 complete write
(a)Beginwrite (b)Endwrite

<details>
<summary>Surrounding context</summary>

<!-- PAGE 1 -->
ScaleCache: A Scalable Page Cache for Multiple
Solid-State Drives
KietTuanPham∗1 , SeokjooCho∗1 , SangjinLee∗, LanAnhNguyen∗, HyeongiYeo∗
IpoomJeong‡, SungjinLee†, NamSungKim‡, andYongseokSon∗
∗Chung-AngUniversity, †DGIST, ‡UniversityofIllinoisUrbana-Champaign
Abstract EXT4(bufferedI/O) XFS(bufferedI/O) F2FS(bufferedI/O)
BTRFS(bufferedI/O) ZFS(bufferedI/O)
ThispaperpresentsascalablepagecachecalledScaleCache EXT4(directI/O) XFS(directI/O) F2FS(directI/O)
forimprovingSSDscalability.Specifically,wefirstpropose BTRFS(directI/O) ZFS(directI/O) RAW
10
aconcurrentdatastructureofpagecachebasedonXArray
(ccXArray)toenableaccessandupdatethepagecachecon-
8
currently.Second,weintroduceadirectpageflush(dflush)
whichdirectlyflushespagestostoragedevicesinaparallel 6
andopportunisticmanner.WeimplementScaleCachewith
4
twotechniquesintheLinuxkernelandevaluateitona64-
coremachinewitheightNVMeSSDs.Ourevaluationsshow 2
thatScaleCacheimprovestheperformanceofLinuxfilesys-
0
temsbyupto6.81×and4.50×comparedwiththeexisting 1 2 4 8
schemeandscalableschemeformultipleSSDs,respectively. ThenumberofSSDs
Figure1.ThroughputofbufferedI/OanddirectI/Owithdiverse
Keywords: Pagecache,Solid-statedrives,Scalability,Con-
filesystemsoneightNVMeSSDsinaRAID-0configuration.The
currency,Parallelism throughputofasingleSSDis2GB/s(i.e.,idealthroughput:16GB/s).
1 Introduction
SSDs[20].Figure1showstheperformanceofdiverseLinux
High-performance storage devices such as NVMe-based filesystemsandrawdeviceoneightNVMe

</details>

---

### Figure 2 (Page 2) ![fig-02](figures/fig-02.png)

**Caption:** Procedureofexistingpagereclamationandflushing(S:spinlock,RDP:ratioofdirtypages).
In this paper, we present a scalable page cache called exceedthepagecachesize,theperformanceofbufferedI/O
ScaleCache to improve SSD scalability. We first propose issuperiortothatofdirectI/O.Ontheotherhand,undera
aconcurrentdatastructureofpagecachebasedonXArray heavyI/Oworkload,theperformanceofdirectI/Ocanbe
called(ccXArray).Itenablesapplicationthreadstoconcur- betterthanthatofbufferedI/OasshowninFigure1since
rentlyperformXArrayoperationssuchasinsert,delete,and there may not be enough free pages in the page cache to
expandoperationswithoutlocking.Second,weintroducea support the buffered I/O operation effectively. In realistic
directpageflush(dflush)whichenablesapplicationthreads scenarios,thereareI/Ofluctuationsbetweennon-heavyand
toflushpagestostoragedevicesdirectlyinaparalleland heavyI/Oactivities[7,25,32,38,39,61].Thus,underthese
opportunisticmanner.Forexample,whentheratioofdirty scenarios, we aim to keep the advantages of buffered I/O
pages is high, the threads directly flush the pages to the whileprovidingacomparableperformancetodirectI/O.The
storagedeviceswithoutcompromisingconsistency.Weim- detailedprocedureofbufferedI/Oisasfollows.
plementScaleCachewithtwotechniquesinLinuxkernel Cachehit: AsshowninFigure2a,applicationthreadslook
5.4.147. We evaluate ScaleCache with EXT4 and XFS file upthepagecache(1,2).Toperformthelook-upoperations,
systems on a 64-core machine with 8 Intel Optane 900P threadstrytosearchforthepagesintheirtargetfile’sXArray
SSDs[47]usingthemicro/macrobenchmarks[13,45,60] via xas_load() using read-copy-update (RCU) read lock
and real-world application [10]. The experimental results to enable concurrent search operations (3). In this case,
showthatScaleCacheimprovestheperformancebyupto XArrayreceivesapageindexasinputforsearchingthepage
6.81×and4.50×comparedwiththeexistingschemeanda andreturnsthepagecorrespondingtotheindex.Ifthereare
scalablescheme(i.e.,Falcon[20])formultipleSSDs,respec- thetargetpages(i.e.,cachehit(4)),theapplicationthreads
tively.Tothebestofourknowledge,thisisthefirststudy getthepages(5)andcopytheirowncontentstothepages
thatproposesconcurrentXArraytoaccess/updatethepage withoutaccessingthestorage(6).Finally,theycontinueto
cache concurrently to achieve higher I/O performance of finishtheirwriteoperations(7).
multipleSSDsonmulti-cores.Finally,weopenthesource Fastpath: If there is no requested page, the application
codeathttps://github.com/syslab-cau/ScaleCache. threads request to allocate new free pages from a buddy
allocator(8,9).Iftheygetfreepages(10),theywillinsert
2 BackgroundandMotivation newpagesintotheirassociatedXArray(11).Forexample,if
2.1 PageManagementinPageCache
page0belongstofile 𝐴,page0isinsertedintoXArray 𝐴offile 𝐴.
To perform the insert operations, the threads try to hold
IntheLinuxkernel,asanimportantcomponent,thepage
an XArray spinlock (xa_lock). Thanks to the RCU-based
cache keeps data of files on the memory to minimize I/O
lookupdescribedabove,multiplereadersorasinglewriter
operationsandprovidelowlatency(i.e.,memorylatency)
withmultiplereaderscanaccessoraccess/updateXArray
anddoesnotrequireapplicationstoaligntheirI/Osizewhen
concurrently.However,wenotethatmultiplewritersrequire
performing file operations [27]. In addition, the buffered
holding a lock (xa_lock) to update the pages in XArray.
I/OcanbehelpfultoSSDlifespanbyreducingthenumber
Subsequently,afterathreadholdsthelock,itinsertsanew
ofI/Ogeneratedtostorageasmuchaspossiblecompared
pageintoXArrayviaxas_store()(12).
withdirectI/O.Withtheseadvantages,bufferedI/Ointhe
Slowpath: Ifapplicationthreadscannotgetfreepagesfrom
Linuxkernelisadoptedbydefault.Specifically,underanon-
thefreepagelists(10),thethreadswillfallintoslowpath
heavyI/Oworkloadwherethetotalworkloadsizedoesnot
642

<!-- PAGE 3 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
xa_lock Expanding xa_lock Shrinking xa_lock
S XArray S XArray S
xas_store() xas_store() xas_store()
Head
Node
Head 1 Head
Node 0 shift 6 offset 0 count 2 parent NULL Node
0
shift 0 offset 0 count 64 parent NULL Node slots[0] slots[1] slots[2] ... slots[63] Node shift 0 offset 0 count 64 parent NULL
0 2
slots[0] slots[1] slots[2] ... slots[63] sh si lf ot ts0 [0]offs se lot ts0 [1]cou .nt ..64pa sr le on tt s[N 6o 3d ]e1 shif st lo0 ts[o 0f ]fset slo1 ts[c 1o ]unt .1 ..pare sn lot tN s[o 6d 3e ]1 slots[0] slots[1] slots[2] ... slots[63]
Page0 Page1 Page2 Page63 Page0 Page63 P1 age64 2 NULL Page0 Page1 Page2 Page63
(a) Insert Page0-63 (Page index 0-63) (b) 1 Insert Page64 and 2 Delete Page64 (Page index 64) (c) Delete Node2 and Shrink XArray

<details>
<summary>Surrounding context</summary>

<!-- PAGE 2 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Application thread Page flusher thread
Application xa_lock
1 begin write 3 16 1 end write
VFS 2 grab cache pfi an gd e pa (Xge AS rc ra ac y)he d pe al get ee p1 7 e ra -d cpd u p pag ae g ein lit so t 2 mark page as dirty 1 s wta rr itt e d be al ca kyed
Page cache yes 4 ins1 e2 rt
pageP1 P2 ... Pn
1 5 remove page balance dirty pages 2 do writeback
cache hit? from page cache 3RDP is
no 1 1 add to page cache no high?
File system yes 1 4 flush page to yes 3 select a inode in a
mVo al nu am gee r 8 alloc page f ar vee a ip l1 a0 a bg le e ?is no make it clean a ip sa rg ue n 5 f nlu ins gh ?er yes 7 blocked inode list for writeback
5 get page 13 isolate page no 4 write data pages
Block layer from LRU list associated with the inode
6 copy from user 9 get free page slowpath a6 p aw ga ek fe luu sp h er
Device driver fastpath 5 mark page as clean
SSD1...SSDn 7 end write 4 complete write
(a)Beginwrite (b)Endwrite
Figure2.Procedureofexistingpagereclamationandflushing(S:spinlock,RDP:ratioofdirtypages).
In this paper, we present a scalable page cache called exceedthepagecachesize,theperformanceofbufferedI/O
ScaleCache to improve SSD scalability. We first propose issuperiortothatofdirectI/O.Ontheotherhand,undera
aconcurrentdatastructureofpagecachebasedonXArray heavyI/Oworkload,theperformanceofdirectI/Ocanbe
called(ccXArray).Itenablesapplicationthreadstoconcur- betterthanthatofbufferedI/OasshowninFigure1since
rentl

</details>

---

### Figure 3 (Page 3) ![fig-03](figures/fig-03.png)

**Caption:** XArraystructureanditsoperations.(a)and(c)denoteonedepthofXArrayand(b)denotestwodepthsofXArray.
andtrytheirbestefforttoreclaimnewpages.Inslowpath, devices(4).Theflusherthreadrepeatsthisprocedureina
thethreadsfirstscanandfetchreclaimablepagesfromLeast serializedmanneruntiltheinodelistbecomesempty.Finally,
RecentlyUsed(LRU)lists[2](13).Then,thethreadsflush itchangesthestateofpagestoclean(5).
the pages to make them clean pages (14). And then, the
2.2 DataStructureofPageCache
threadstrytoremovethecleanpagesfromthepagecache
XArrayhasbecomeamaindatastructurewithintheLinux
tousethemfortheirbufferedI/Ooperations(15).Likethe
kernel[59],replacingtheradix-treedatastructure[58].XAr-
insertoperation,XArrayislockedusingtheXArrayspin-
lock(xa_lock)toremovethepagefromthepagecachevia rayfunctionsasanextensivearrayofpointersandprovides
xas_store()(16).Notethatthethreadscanfetchanyre- animprovedinterface,iterations,andlockingmethodology
asapartofitsAPI.Specifically,XArrayisutilizedasaper-
claimablepagefromLRUlistsevenifthepagesarenotasso-
filedatastructureinthepagecacheandprovidesmemory
ciatedwiththeirXArray.Thus,thethreadscanremovethe
efficiency,cachefriendliness,andRCU-basedlookupforfast
pagesonanyXArrayunliketheinsertoperation.Forexam-
dataretrieval.Inthissection,weexplainhowXArrayman-
ple,𝑡ℎ𝑟𝑒𝑎𝑑0and𝑡ℎ𝑟𝑒𝑎𝑑1,whichtrytowrite𝑓𝑖𝑙𝑒
𝐴
and𝑓𝑖𝑙𝑒
𝐵
agesthepagecache.
associatedwith𝑋𝐴𝑟𝑟𝑎𝑦 and𝑋𝐴𝑟𝑟𝑎𝑦 ,respectively,cantry
𝐴 𝐵
XArrayconsistsofaheadandXArraynodes(xa_node)
toremovethepagesfrom𝑋𝐴𝑟𝑟𝑎𝑦 simultaneouslyfortheir
𝐶
whichareeitheraleafnodeoraninnernode.Aleafnode
bufferedI/O.Asaresult,thisinducesthelockcontentionon
storespagesasentrieswhileaninnernodestoresnodesas
XArray.AfterremovingthefreepagesfromXArray,each
entriestolinktoitschildnodes.Ona64-bitsystem,anXAr-
threadinsertsthemintoitsowntemporaryper-corepage
raynodesizeis576bytes,and7XArraynodesareallocated
liststousethepagesfreedbyitselfimmediately(17).Since
in a 4KB page. As shown in Figure 3, each XArray node
thethreadsperformthereclaimoperationsdirectlyinslow-
hasitsstateinformationsuchasslots,parent,offset,count,
path, this procedure is called direct reclaim. Finally, each
andshift.slotsisanarraytostorepagesornodes(i.e.,in-
threadgetsthefreepageforbufferedI/Ofromitsownper-
ner or leaf nodes). The number of slots (XA_CHUNK_SIZE)
corepagelists(9,10),insertsthepageintoitsownXArray
in a node is 64 which is determined by a chunk shift
withtheXArrayspinlock(11),andcontinuestofinishits
(XA_CHUNK_SHIFT). For example, XA_CHUNK_SHIFT is 6 by
ownwriteoperation(5,6,7).
defaultandXA_CHUNK_SIZEis64calculatedbyleftbitshift-
Balancingdirtypages: Whenthefreepagesareavailable,
ing1by6(1≪6).parentofanodepointstoaparentnode
theapplicationthreadsgetpagesandcopytheircontents
whileoffsetofthenodeindicatesitsoffsetintheparent
tothepages.Then,asshowninFigure2b,whentheytry
node’sslots.countisthenumberofentriesintheslots.
tofinishtheirwriteoperations(1),theyfirstchangethe
shiftindicatesthenumberofright-shiftoperationstobe
stateofthewrittenpagestodirty(2).Afterthen,theycheck
performedineachnodetoobtainthelocationinslotsfor
whethertheRDPexceedsagiventhresholdornot(3).Ifthe
a page index (the shift of a leaf node is 0). Whenever the
ratiodoesnotexceedthethreshold,theyfinishthewriteop-
depthofXArrayincreases,shiftinanewlycreatednodeis
eration(4).Otherwise,theycheckwhetherapageflusher
increasedbythechunkshift.Thismeansthatthelocationin
thread (kworker) is running (5). If the flusher thread is
slotsinthenodeforapageisdeterminedbyitspageindex
notrunning,applicationthreadstrytowakeuptheflusher
withshift.
thread(6).Duringtheflushoperations,applicationthreads

<details>
<summary>Surrounding context</summary>

<!-- PAGE 3 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
xa_lock Expanding xa_lock Shrinking xa_lock
S XArray S XArray S
xas_store() xas_store() xas_store()
Head
Node
Head 1 Head
Node 0 shift 6 offset 0 count 2 parent NULL Node
0
shift 0 offset 0 count 64 parent NULL Node slots[0] slots[1] slots[2] ... slots[63] Node shift 0 offset 0 count 64 parent NULL
0 2
slots[0] slots[1] slots[2] ... slots[63] sh si lf ot ts0 [0]offs se lot ts0 [1]cou .nt ..64pa sr le on tt s[N 6o 3d ]e1 shif st lo0 ts[o 0f ]fset slo1 ts[c 1o ]unt .1 ..pare sn lot tN s[o 6d 3e ]1 slots[0] slots[1] slots[2] ... slots[63]
Page0 Page1 Page2 Page63 Page0 Page63 P1 age64 2 NULL Page0 Page1 Page2 Page63
(a) Insert Page0-63 (Page index 0-63) (b) 1 Insert Page64 and 2 Delete Page64 (Page index 64) (c) Delete Node2 and Shrink XArray
Figure3.XArraystructureanditsoperations.(a)and(c)denoteonedepthofXArrayand(b)denotestwodepthsofXArray.
andtrytheirbestefforttoreclaimnewpages.Inslowpath, devices(4).Theflusherthreadrepeatsthisprocedureina
thethreadsfirstscanandfetchreclaimablepagesfromLeast serializedmanneruntiltheinodelistbecomesempty.Finally,
RecentlyUsed(LRU)lists[2](13).Then,thethreadsflush itchangesthestateofpagestoclean(5).
the pages to make them clean pages (14). And then, the
2.2 DataStructureofPageCache
threadstrytoremovethecleanpagesfromthepagecache
XArrayhasbecomeamaindatastructurewithintheLinux
tousethemfortheirbufferedI/Ooperations(15).Likethe
kern

</details>

---

### Figure 3 (Page 3) ![fig-03](figures/fig-03.png)

**Caption:** showsanexampleofhowXArraymanagespages
areblockedforacertainamountoftime(i.e.,throttlingmech-
with a locking mechanism. XArray performs insert and
anism)(7).Afterthetimehaselapsed,applicationthreads
deletepageoperationsviaxas_store()withxa_lock.As
wakeupandchecktheratioofdirtypagesagaintofinish
showninFigure3(a),whenapplicationthreadsinserttheir
their write operations (4). The woken-up flusher thread
triestoflushdirtypagesintheinodesviaadelayedwork
ownpages(𝑃𝑎𝑔𝑒0−63)1,thethreadstrytoholdxa_lock.If
(1,2).Then,theflusherthreadselectsaninodeintheinode
athreadholdsthelock,itcreatesanewnode(𝑁𝑜𝑑𝑒0)and
list(3)andwritesthedirtypagesintheinodetothestorage
1Page0meansthepageofpageindex0
643

<!-- PAGE 4 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
ScaleCache 8bytes 8bytes 8bytes 512bytes 16bytes 24bytes
1B1B1B1B1B1B 2B
Concurrent XArray private_list tags[..][..]
grab cache slots [0]Nod [e 11 ] ... slowpath SOCNDL ARF *parent *array *slots[..] rcu_head marks[..][..]
slots [0]Nod [1e ]0 ... [63] slots [0]Nod [1e ]2 ... [63] Figure5.ccXArraynodestructure(Thesizeis576byteswhich
search Page0 Page1 Page63 Page64 Page65 Page127 delete isidenticaltotheexistingXArraynode,S:shift,O:offset,C:count,
add to page cache insert balance dirty page N:nr_values,D:deleteflag,L:ldflag,RF:referencecount,A:align-
... ment).
Dflush
Direct flush Direct flush ... Direct flush Asdescribedabove,wehaveidentifiedtwomainbottle-
File system and storage stack necksandmeasuredtheiroverheadswhicharereportedin

<details>
<summary>Surrounding context</summary>

<!-- PAGE 3 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
xa_lock Expanding xa_lock Shrinking xa_lock
S XArray S XArray S
xas_store() xas_store() xas_store()
Head
Node
Head 1 Head
Node 0 shift 6 offset 0 count 2 parent NULL Node
0
shift 0 offset 0 count 64 parent NULL Node slots[0] slots[1] slots[2] ... slots[63] Node shift 0 offset 0 count 64 parent NULL
0 2
slots[0] slots[1] slots[2] ... slots[63] sh si lf ot ts0 [0]offs se lot ts0 [1]cou .nt ..64pa sr le on tt s[N 6o 3d ]e1 shif st lo0 ts[o 0f ]fset slo1 ts[c 1o ]unt .1 ..pare sn lot tN s[o 6d 3e ]1 slots[0] slots[1] slots[2] ... slots[63]
Page0 Page1 Page2 Page63 Page0 Page63 P1 age64 2 NULL Page0 Page1 Page2 Page63
(a) Insert Page0-63 (Page index 0-63) (b) 1 Insert Page64 and 2 Delete Page64 (Page index 64) (c) Delete Node2 and Shrink XArray
Figure3.XArraystructureanditsoperations.(a)and(c)denoteonedepthofXArrayand(b)denotestwodepthsofXArray.
andtrytheirbestefforttoreclaimnewpages.Inslowpath, devices(4).Theflusherthreadrepeatsthisprocedureina
thethreadsfirstscanandfetchreclaimablepagesfromLeast serializedmanneruntiltheinodelistbecomesempty.Finally,
RecentlyUsed(LRU)lists[2](13).Then,thethreadsflush itchangesthestateofpagestoclean(5).
the pages to make them clean pages (14). And then, the
2.2 DataStructureofPageCache
threadstrytoremovethecleanpagesfromthepagecache
XArrayhasbecomeamaindatastructurewithintheLinux
tousethemfortheirbufferedI/Ooperations(15).Likethe
kern

</details>

---

### Figure 4 (Page 4) ![fig-04](figures/fig-04.png)

**Caption:** OverallarchitectureofScaleCache. Table 2 in §4.7. As shown in the table, when considering
thesequenceofbottleneckpoints,theissueoflimitedI/O
insert its own page into the node (xas_create()). After
parallelismduetotheserializedI/Ostrategyisfirstinduced.
then,otherthreadstrytoinserttheirownpagesinthenode
WhenI/Oparallelismincreases,thebottleneckshiftstoXAr-
underthelock.SinceXA_CHUNK_SIZEis64bydefault,the
ray,resultinginthelimitedconcurrencybythenon-scalable
node’sslotscanstorethe64pageswhoseindicesfrom0to
spinlocktoprotectXArray.
63(𝑃𝑎𝑔𝑒0−63)(thecountcanbecomeupto64).
Ifapagewhoseindexislargerthan63isinserted,XArray
3 DesignandImplementation
shouldbeexpanded.AsshowninFigure3(b),whenanad-
3.1 OverallArchitecture
ditionalpage(𝑃𝑎𝑔𝑒64)isinserted(1),thereisnonode(i.e.,
𝑁𝑜𝑑𝑒2)for𝑃𝑎𝑔𝑒64.Thus,XArrayisexpandedbyincreasing ToachievehigherSSDscalabilityonmulti-cores,weaimto
itsdepthbyallocatinganewrootnode(𝑁𝑜𝑑𝑒1).Theprevi- reducethelockcontentionandmaximizeI/Oparallelismin
ousnode(𝑁𝑜𝑑𝑒0)andthenewnode(𝑁𝑜𝑑𝑒2)areallocated thepagecache.Todothis,weproposeaconcurrentandI/O
atslots[0]andslots[1]inthe𝑁𝑜𝑑𝑒1,respectively.Thus, parallelizedpagecachetoscalebufferedI/Operformance
the offsets of 𝑁𝑜𝑑𝑒0 and 𝑁𝑜𝑑𝑒2 are 0 and 1, respectively, closetodirectI/Operformancewhileobtainingtheadvan-
basedonthelocationinslotsintheparentnode(𝑁𝑜𝑑𝑒1). tagesofbufferedI/O.Figure4showsanoverallarchitecture
Thus,theshiftof𝑁𝑜𝑑𝑒1(rootnode)becomes6,andthecount of ScaleCache.InScaleCache,wefirstestablishaconcur-
in𝑁𝑜𝑑𝑒1increasesto2.Finally,thepage(𝑃𝑎𝑔𝑒64)isinserted rentdatastructureofpagecachebydevisingaconcurrent
into𝑁𝑜𝑑𝑒2.Notethatapageindexdeterminesitslocation XArray(ccXArray)viaaconcurrentmechanismwithatomic
inslots.XA_CHUNK_MASK,abit-maskusedforextractingan instructions.Thus,withccXArray,applicationthreadscan
offsetofanentryinslots,is63(XA_CHUNK_SIZE−1). updatethepagecacheconcurrentlywithouttheXArrayspin-
Whenremovingapage(𝑃𝑎𝑔𝑒64)fromXArray,theXArray lock(i.e.,xa_lock).Second,wepresentadirectpageflush
slotofthepagetoberemovedisupdatedwithadeletedmark (dflush)toenableapplicationthreadstobalancedirtypages
(e.g.,aNULLaddress),andthecountin𝑁𝑜𝑑𝑒2decreasesto0 directlywithoutblockingwhentheratioofdirtypagesis
(2).Ifthecountinthenodebecomeszero,thenode(𝑁𝑜𝑑𝑒2) high.Thus,insteadofaserializedflushoperation,thisen-
isdeleted,whichdecreasesthecountofrootnode(𝑁𝑜𝑑𝑒1)to ablesparallelflushoperationsinanopportunisticmanner.
1.Then,sincethecurrentrootnode(𝑁𝑜𝑑𝑒1)isnotnecessary
(i.e.,thecountoftherootnodeis1),XArrayisshrunkwhile To guarantee the correctness of our ScaleCache while
𝑁𝑜𝑑𝑒1isdeleted.Finally,𝑁𝑜𝑑𝑒0becomestherootnodeagain improvingconcurrencyandparallelism,wesatisfyfourprop-
asshowninFigure3(c). ertiesasfollows:
Property 1: All nodes created in ccXArray are always
2.3 ChallengesinPageCacheManagement unique.
AsshowninFigure1,underlargewrite-intensiveworkloads, Property2:AlogicallydeletednodeinccXArrayisinvisi-
adoptingbufferedI/OwiththepagecachehindersSSDscal- bletotheapplicationandthenodecanbevisibleagainonly
abilitywhenweusemultipleSSDsinaRAIDconfiguration. ifthenodeisreused.
Therearetherootcausesasfollows. Property3:AnemptynodeinccXArrayisdeletedphysi-
Limitedconcurrency: Applicationthreadsfrequentlyup- callyonlywhentherearenomoreinsert/searchoperations.
date(e.g.,insert/delete)thepagecachestructure(i.e.,XArray) Property4:dflushflushesdirtypageseveninparallelwith-
withanon-scalablespinlock(xa_lock)asshowninFigure2. outsacrificingtheconsistencyoffiles.
Thisspinlockpreventsconflictsbetweenmultiplewriterson WewilldescribeourScaleCachewiththesepropertiesin
XArray,resultinginhighlockcontention. moredetailinthefollowingsections.
LimitedI/Oparallelism: Onlyasingleflushercanper-
form the I/O operation at a time while blocking multiple 3.2 ConcurrentXArray
applicationthreads.ThisserializedI/Ostrategylimitsthe TodesignaconcurrentXArray,weleveragefourmainkey
I/OparallelismofferedbyagroupofSSDs. strategiesasfollows.
644

<!-- PAGE 5 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
Algorithm1Simplifiedprocedureofentryinsertionanddeletion Algorithm2Simplifiedprocedureofnodecreation
1: functioncc_xas_store(𝑖𝑛𝑑𝑒𝑥,𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦,ℎ𝑒𝑎𝑑) 1: functioncc_create_node(𝑖𝑛𝑑𝑒𝑥,ℎ𝑒𝑎𝑑)
2: {𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒,𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦}←cc_create_node(𝑖𝑛𝑑𝑒𝑥,ℎ𝑒𝑎𝑑)⊲Getleafnode 2: 𝑟𝑜𝑜𝑡←get_node(𝑐𝑐_𝑥𝑎𝑠_𝑒𝑥𝑝𝑎𝑛𝑑(𝑖𝑛𝑑𝑒𝑥,ℎ𝑒𝑎𝑑)) ⊲ExpandXArray
3: if𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦≠𝑁𝑈𝐿𝐿and𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦≠𝑁𝑈𝐿𝐿then 3: 𝑠ℎ𝑖𝑓𝑡←𝑟𝑜𝑜𝑡.𝑠ℎ𝑖𝑓𝑡+𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑆𝐻𝐼𝐹𝑇
4: return𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦 ⊲Pagealreadyexistsintheinsertioncase 4: 𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒←𝑟𝑜𝑜𝑡
5: endif 5: 𝑜𝑓𝑓𝑠𝑒𝑡←((𝑖𝑛𝑑𝑒𝑥≫𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠ℎ𝑖𝑓𝑡)&𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑀𝐴𝑆𝐾)
6: 𝑜𝑓𝑓𝑠𝑒𝑡←(𝑖𝑛𝑑𝑒𝑥&𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑀𝐴𝑆𝐾) 6: 𝑒𝑛𝑡𝑟𝑦←𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠𝑙𝑜𝑡𝑠[𝑜𝑓𝑓𝑠𝑒𝑡]
7: 𝑐𝑢𝑟𝑟𝑒𝑛𝑡←𝐶𝐴𝑆(𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒.𝑠𝑙𝑜𝑡𝑠[𝑜𝑓𝑓𝑠𝑒𝑡],𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦,𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦) 7: while𝑠ℎ𝑖𝑓𝑡≠0do ⊲Descenduntilreachingthetargetleafnode
8: if𝑐𝑢𝑟𝑟𝑒𝑛𝑡==𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦then 8: 𝑠ℎ𝑖𝑓𝑡←𝑠ℎ𝑖𝑓𝑡−𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑆𝐻𝐼𝐹𝑇
9: if𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦≠𝑁𝑈𝐿𝐿then ⊲Insertapage 9: if𝑒𝑛𝑡𝑟𝑦==𝑁𝑈𝐿𝐿then ⊲Createchildnode
10: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑎𝑑𝑑(𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒.𝑐𝑜𝑢𝑛𝑡,1) 10: 𝑛𝑒𝑤_𝑛𝑜𝑑𝑒←get_node(𝑎𝑙𝑙𝑜𝑐_𝑛𝑜𝑑𝑒())
11: elseif𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦==𝑁𝑈𝐿𝐿then ⊲Deleteapage 11: 𝑛𝑒𝑤_𝑛𝑜𝑑𝑒.𝑠ℎ𝑖𝑓𝑡←𝑠ℎ𝑖𝑓𝑡
12: 𝑐𝑜𝑢𝑛𝑡←𝑎𝑡𝑜𝑚𝑖𝑐_𝑠𝑢𝑏_𝑎𝑛𝑑_𝑟𝑒𝑎𝑑(𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒.𝑐𝑜𝑢𝑛𝑡,1) 12: 𝑒𝑛𝑡𝑟𝑦←𝐶𝐴𝑆(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠𝑙𝑜𝑡𝑠[𝑜𝑓𝑓𝑠𝑒𝑡],𝑁𝑈𝐿𝐿,𝑛𝑒𝑤_𝑛𝑜𝑑𝑒)
13: if𝑐𝑜𝑢𝑛𝑡==0then 13: if𝑒𝑛𝑡𝑟𝑦≠𝑁𝑈𝐿𝐿then
14: cc_logical_delete_node(𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒) 14: 𝑓𝑟𝑒𝑒_𝑛𝑜𝑑𝑒(𝑛𝑒𝑤_𝑛𝑜𝑑𝑒)
15: endif 15: 𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒←get_node(𝑒𝑛𝑡𝑟𝑦)
16: endif 16: else
17: endif 17: 𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒←𝑛𝑒𝑤_𝑛𝑜𝑑𝑒
18: put_all_nodes() 18: endif
19: return𝑐𝑢𝑟𝑟𝑒𝑛𝑡 19: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑎𝑑𝑑(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑐𝑜𝑢𝑛𝑡,1)
20: endfunction 20: else ⊲Followchildnode
21: 𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒←get_node(𝑒𝑛𝑡𝑟𝑦)
Winnerstrategy:Intheexistingpagecache,XArraycre- 22: while𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔)==𝑂𝑁do
23: Waitforlogicalnodedeletion
ates/inserts node(s) or inserts/deletes page(s) with a non-
24: endwhile
scalablelock.Toenableaconcurrentpageinsertion/deletion 25: if𝐶𝐴𝑆(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑑𝑒𝑙,𝑂𝑁,𝑂𝐹𝐹)==𝑂𝑁then ⊲Reuse
andnodecreation/insertion,ccXArrayadoptsawinnerstrat-
26: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑎𝑑𝑑(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑐𝑜𝑢𝑛𝑡,1)
27: endif
egyundercompetingthreads[1]whilekeepingProperty 28: endif
descend:
1.Withthisstrategy,weelectawinneramongthreadscon- 29: 𝑜𝑓𝑓𝑠𝑒𝑡←(𝑖𝑛𝑑𝑒𝑥≫𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠ℎ𝑖𝑓𝑡)&𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑀𝐴𝑆𝐾
currentlyrunningonccXArray,allowingthewinnertoin- 30: 𝑒𝑛𝑡𝑟𝑦←𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠𝑙𝑜𝑡𝑠[𝑜𝑓𝑓𝑠𝑒𝑡]
31: endwhile
sert/deleteapagewithinthenodeorcreate/insertanodein
32: return𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒and𝑒𝑛𝑡𝑟𝑦
ccXArray. 33: endfunction
Lazynodedeletionandreuse: ccXArraydeletesaleaf
Algorithm3Simplifiedprocedureofmanagingnodereferences
nodeoraninnernodeiftherearenopagesintheleafnode
ornochildnodesintheinnernode,respectively.Foracon- 1: functionget_node(𝑛𝑜𝑑𝑒)
2: Registerthis𝑛𝑜𝑑𝑒intoper-threadnodetrackinglist
current node deletion, we adopt a lazy node deletion and 3: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑎𝑑𝑑(𝑛𝑜𝑑𝑒.𝑟𝑒𝑓𝑐𝑛𝑡,1)
reusestrategy[9,31]whilekeepingProperty2and3.In 4: return𝑛𝑜𝑑𝑒
5: endfunction
thisstrategy,(1)lazydeletiondelaysdeletinganodephysi- 6: functionput_all_nodes()
callyand(2)thenodeisreusedifitisrequestedbeforebeing 7: whilelistisnotemptydo
8: Unregister𝑛𝑜𝑑𝑒fromper-threadnodetrackinglistinareverseorder
deleted physically. More specifically, the lazy deletion di- 9: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑠𝑢𝑏(𝑛𝑜𝑑𝑒.𝑟𝑒𝑓𝑐𝑛𝑡,1)
videsadeleteprocessintotwoseparatesteps.Inthefirst 10: endwhile
11: endfunction
step, instead of directly freeing the node, we once atomi-
callymarkthenodeaslogicallydeletedwhenthereareno ccXArraynodestructure: Torealizetheabovestrategies,
pagesinthenode[9].Thisallowsthenodetobenotvisible weintroducethreeindicatorsinccXArraynode.Asshown
toapplicationssothatccXArraycanalwayshaveaconsis- in Figure 5, to indicate a logically deleted node, we use a
tentviewduringsearchoperations.Inthesecondstep,we deleteflag(i.e.,del)byembeddingitinthenodestructure.
deletethenodephysicallyinacertainsituationwhereany Tonotifythatanodeisundergoinglogicaldeletion,weem-
pagecannotbeinserted/searchedinccXArray.Wenotethat ployalogicaldeletingflag(i.e.,ldflag).Totrackthreadsref-
this strategy can increase memory consumption in a par- erencingthenode,weadoptareferencecount(i.e.,refcnt).
ticularsituation,however,itcanbeeffectiveunderheavy By utilizing unused space within the node data structure
write-intensiveworkloadssincethepagescanbefrequently (i.e.,struct xa_node),thesizeoftheccXArraynodeisstill
deletedorinserted. thesameasthatoftheexistingXArraynode.Thisshows
Per-threadnodeaccesstracking:Toavoidread/writeand efficientspaceutilizationwhilerealizingourstrategiesand
write/writeconflictswhenaccessingnodes,wedeviseaper- keepingtheconsistencyofXArray.
threadnodetrackinglistwhichdoesnotrequireanylock.
Withthisstrategy,wheneverthethreadsaccessorupdate
3.2.1 PageInsertionandDeletion.
to ccXArray, we can track the access of all the nodes by
Inthissection,wedescribehowccXArraysupportsconcur-
insertingthenodeintotheper-threadlistinanaccessorder.
rentpageinsertanddeleteoperations.IncurrentXArray,
It enables catching how many threads using a particular
the pages are inserted/deleted into/from the slots of XAr-
node,andwecanpreventpagefaultsorcontroltheaccess
rayaccordingtotheirpageindexesviaxas_store()with
oneachnodeassistedbythisstrategy.
xa_lock,asdescribedin§2.2.Similartotheexistingscheme
645

<!-- PAGE 6 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Thread A Thread B
Head Head Head Head Head
Node1 Node1 Node1 Node1 Node1
slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]...
Node0 Node0 Node0
CAS
Node0 Node2A Node0 Node2A
slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]...
CAS CAS
Node2A Node2B Node2A Node2B
Page64 Page65
TA Insert Page64 Create Node2A Execute CAS CAS succeed Insert Page64 to Node2A
TB Insert Page65 Create Node2B Execute CAS CAS failed Insert Page65 to Node2A
P1: Try to insert pages P2: Each thread P3: Each thread P4: Thread 1 succeed, P5: Each thread inserts each page
Time
on the same node creates Node2 performs CAS Thead 2 failed into its slot by CAS

<details>
<summary>Surrounding context</summary>

<!-- PAGE 4 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
ScaleCache 8bytes 8bytes 8bytes 512bytes 16bytes 24bytes
1B1B1B1B1B1B 2B
Concurrent XArray private_list tags[..][..]
grab cache slots [0]Nod [e 11 ] ... slowpath SOCNDL ARF *parent *array *slots[..] rcu_head marks[..][..]
slots [0]Nod [1e ]0 ... [63] slots [0]Nod [1e ]2 ... [63] Figure5.ccXArraynodestructure(Thesizeis576byteswhich
search Page0 Page1 Page63 Page64 Page65 Page127 delete isidenticaltotheexistingXArraynode,S:shift,O:offset,C:count,
add to page cache insert balance dirty page N:nr_values,D:deleteflag,L:ldflag,RF:referencecount,A:align-
... ment).
Dflush
Direct flush Direct flush ... Direct flush Asdescribedabove,wehaveidentifiedtwomainbottle-
File system and storage stack necksandmeasuredtheiroverheadswhicharereportedin
Figure4.OverallarchitectureofScaleCache. Table 2 in §4.7. As shown in the table, when considering
thesequenceofbottleneckpoints,theissueoflimitedI/O
insert its own page into the node (xas_create()). After
parallelismduetotheserializedI/Ostrategyisfirstinduced.
then,otherthreadstrytoinserttheirownpagesinthenode
WhenI/Oparallelismincreases,thebottleneckshiftstoXAr-
underthelock.SinceXA_CHUNK_SIZEis64bydefault,the
ray,resultinginthelimitedconcurrencybythenon-scalable
node’sslotscanstorethe64pageswhoseindicesfrom0to
spinlocktoprotectXArray.
63(𝑃𝑎𝑔𝑒0−63)(thecountcanbecomeupto64).
Ifapagewhoseindexislargerthan63isinserted,XArray
3 DesignandImplementation
shouldbeexpanded.AsshowninFi

</details>

---

### Figure 6 (Page 6) ![fig-06](figures/fig-06.png)

**Caption:** ConcurrentpageinsertionandnodecreationinccXArray(T𝐴:ThreadA,T𝐵:ThreadB,Node2𝐴 denotesNode2 createdby
ThreadA,Node2𝐵 denotesNode2createdbyThreadB,P𝑋:PhaseX).
but without locking, ccXArray enables the slots to be up- atomically(lines11–12).Then,thethreadcheckswhether
datedconcurrentlywithincomingpagesorthedeletedmark thenodeisemptyornot(line13).Ifthenodeisempty,ittries
usingaconcurrentmechanismleveragingatomicinstruc- todeletethenodelogically(line14)whichwillbedescribed
tions.Inthismanner,ourmechanismresolvestheconflict inAlgorithm4.
issuebetweentheinsertanddeleteoperations.Algorithm1
showsourconcurrentpageinsertionanddeletionmecha- 3.2.2 NodeCreationandExpandingccXArray.
nismwithccXArray.
WeuseAlgorithm2andFigure6toelaboratenodeinsertion.
Pageinsertion: Wheneverapplicationthreadstrytoin- Nodecreation: AsshowninAlgorithm2,whenapplication
serttheirownpagesviacc_xas_store(),eachthreadhas threadstrytoinserttheirownpagetoccXArray,theycreate
itsownpageindex(index)whichdeterminestheslotloca-
nodesfortheirownpageindexes(Algorithm2,line1).First,
tion(offset).Thenewentry(new_entry)denotesapage eachthreadcheckswhetherccXArrayshouldbeexpanded
tobestoredintheslot(Algorithm1,line1).Startingfrom ornotviatheexpandoperation(cc_xas_expand())(line2).
the head, threads descend toward each leaf node contain- Notethat,toavoidconflicts,whenevereachthreadaccesses
ingtheirtargetslotsbycallingcc_create_node()inAlgo-
anode,itrecordsthenodeaccessbyinsertingthenode(i.e.,
rithm2(line2).Bydoingso,atthegivenpageindex,each pointer)tothenodetrackinglist(Algorithm3,lines1–5).
threadcancreateorfindoutitsownleafnode(leaf_node)
Aftergettingthenode,eachthreaddeterminestherequired
andgettheentry(old_entry)withintheleafnode.Ifthe numberofiterations(shift)todescendtothetargetleaf
entry(old_entry)alreadyexistsintheslot(line3),toavoid
node(line3).Then,eachthreadstartsdescendingfromthe
overwritingtheexistingpage,thethreaddoesnotinsertits rootnodetoitsleafnode(lines4–31).Ifatargetnode(e.g.,
ownpage(new_entry)andtriestosearchtheexistingpage
innerorleafnode)doesnotexist(line9),eachthreadcreates
(line4).Otherwise,eachthreadtriestostoreitsownpagein andgets(line10)itsownnodeandtriestoinsertitsownnode
theslotcorrespondingtothepageindex(lines6–7).Using attheslotusingaCASoperation(lines11–12).Bydoingso,
anatomicCompare-And-Swap(CAS)instruction,thethread onlytheCAS-succeededthreadcaninsertitscreatednodeto
comparesthecurrententryintheslotwiththeexistingentry theslot.TheCAS-failedthreadscannotinserttheirnode,free
(old_entry).Iftheyarethesame(CAS-succeeded),theCAS-
thecreatednodes,andusethenodeoftheCAS-succeeded
succeededthreadupdatestheslotbyitspageandincreases threadtodescend(lines13–15).
nodecount(leaf_node.count)(lines8–10).Otherwise,the
Ifanodealreadyexistsattheslot(line20),theygetthe
failedthreadstrytosearchtheexistingpage(line19). existingnode(line21)andcheckifthisnodeistriedtobe
Pagedeletion: InScaleCache,whenapplicationthreads deletedlogically(line22)accordingtoourlazynodedeletion
perform direct reclaim in slowpath, they delete the pages strategy(§3.2.3).Ifso,theywaitforthelogicalnodedeletion
inccXArrayconcurrentlybystoringdeletedmarks(e.g.,a
proceduretobefinished(line23).Itisnecessarytoavoidthe
NULLaddress)attheircorrespondingslots.Pagedeletionis conflictbetweenthreadsaccessingthenodeanddeletingthe
performedinthealmostsamemanneraspageinsertionvia node.Accessingtothenodeunderlogicaldeletionbeforethe
cc_xas_store()asshowninAlgorithm1.Instead,inthe
logicaldeletionisfinishedcanmakethreadsmisunderstand
caseofpagedeletion,eachthreadtriestostorethedeleted the node as not being deleted. By removing this conflict,
mark(new_entry)intheslotofthepageindex(line1).The
weensureconsistentnodedeletion.Accordingtoourreuse
followingprocedureisidenticaltothatofinsertion(lines strategy(§3.2.3),ifthenodeisalreadylogicallydeleted,the
2–7). After a thread succeeds in the CAS operation (line nodecanbereusedagainviaCASoperation(lines25–26).
8), it decreases the number of entries (leaf_node.count) This CAS operation protects the node to be reused again
646

<!-- PAGE 7 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
slowpath Algorithm4Simplifiedprocedureoflogicalnodedeletion
slowpath
T3: Delete Page1
T1: Delete Page0 a Td 2d
:
Ito
n
sp ea rg
t
e
P
c aa gc eh 65e 1 2:
:
fun wct hio iln ec 𝑛c 𝑜_ 𝑑l 𝑒og isic na ol t_ rd oe ol te nt oe d_ eno dd oe(𝑛𝑜𝑑𝑒)
cc_xas_store() cc_xas_store() 3: if𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑛𝑜𝑑𝑒.𝑐𝑜𝑢𝑛𝑡)≠0then
T2 2cE cXxp Aa rn rd a y Head 4: return
Head slotsN [0o ]de [1 1] ... slots[0N ]o [d 1e ]1 ...[63] 5 6: : else reif tu𝐶 r𝐴 n𝑆(𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔,𝑂𝐹𝐹,𝑂𝑁)≠𝑂𝐹𝐹then
T1 CAS T3 T2 7: elseif𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑟𝑒𝑓𝑐𝑛𝑡)>1then
slots[0N ]o [d 1e ]0 ...[63] slots[0N ]o [d 1e ]0 ...[63] slotsN [0o ]de [12 ] ... 8 9:
:
𝐶 re𝐴 tu𝑆 r( n𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔,𝑂𝑁,𝑂𝐹𝐹)
NULL 1Pa Dge e0 leteP va ig ae C1 AP Sage63 NULL P 3ag De e1 leteN vU iaL CL ASPage63 4Pag Ine6 s5 ert via CAS 1 10 1: : else reif tu𝐶 r𝐴 n𝑆(𝑛𝑜𝑑𝑒.𝑑𝑒𝑙,𝑂𝐹𝐹,𝑂𝑁)≠𝑂𝐹𝐹then
12: endif

<details>
<summary>Surrounding context</summary>

<!-- PAGE 6 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Thread A Thread B
Head Head Head Head Head
Node1 Node1 Node1 Node1 Node1
slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]...
Node0 Node0 Node0
CAS
Node0 Node2A Node0 Node2A
slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]...
CAS CAS
Node2A Node2B Node2A Node2B
Page64 Page65
TA Insert Page64 Create Node2A Execute CAS CAS succeed Insert Page64 to Node2A
TB Insert Page65 Create Node2B Execute CAS CAS failed Insert Page65 to Node2A
P1: Try to insert pages P2: Each thread P3: Each thread P4: Thread 1 succeed, P5: Each thread inserts each page
Time
on the same node creates Node2 performs CAS Thead 2 failed into its slot by CAS
Figure6.ConcurrentpageinsertionandnodecreationinccXArray(T𝐴:ThreadA,T𝐵:ThreadB,Node2𝐴 denotesNode2 createdby
ThreadA,Node2𝐵 denotesNode2createdbyThreadB,P𝑋:PhaseX).
but without locking, ccXArray enables the slots to be up- atomically(lines11–12).Then,thethreadcheckswhether
datedconcurrentlywithincomingpagesorthedeletedmark thenodeisemptyornot(line13).Ifthenodeisempty,ittries
usingaconcurrentmechanismleveragingatomicinstruc- todeletethenodelogically(line14)whichwillbedescribed
tions.Inthismanner,ourmechanismresolvestheconflict inAlgorithm4.
issuebetweentheinsertanddeleteoperations.Algorithm1
showsourconcurrentpageinsertionanddeletionmecha- 3.2.2 NodeCreationandExpandingccXArray.
nismwithccXArray.
WeuseAlgorithm2an

</details>

---

### Figure 7 (Page 7) ![fig-07](figures/fig-07.png)

**Caption:** Concurrentexpandoperation(T𝑋:Thread𝑋). 13: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑠𝑢𝑏(𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑐𝑜𝑢𝑛𝑡,1)
14: 𝐶𝐴𝑆(𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔,𝑂𝑁,𝑂𝐹𝐹)
until it is logically deleted again. After getting the node, 15: 𝑛𝑜𝑑𝑒←𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡
eachthreadrepeatsthisprocedureuntilreachingtheleaf 16: endwhile
17: endfunction
node(lines29–30andline7).Finally,theyacquiretheirleaf
nodesandentries(line32).Notethatafterthethreadsfinish expandsccXArray,𝑇3 triestodelete𝑃𝑎𝑔𝑒1 in𝑁𝑜𝑑𝑒0 while
theirwork(Algorithm1,line18),thethreadsputalloftheir 𝑇2 triestoinsert𝑃𝑎𝑔𝑒65.Unlike𝑇1 inleftsideofthefigure,
referencingnodesbydeletingtheaccessednodepointsfrom 𝑇3accessestheslotsof𝑃𝑎𝑔𝑒1through𝑁𝑜𝑑𝑒1,sincetheroot
thelistintheFILOmanneranddecreasingthenodereference nodehasbeenupdatedto𝑁𝑜𝑑𝑒1instantly.Evenif𝑇3arrives
countviaput_all_nodes()(Algorithm3,(lines6–11)). beforetherootnodeisupdated,thisissafesincethedelete

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
slowpath Algorithm4Simplifiedprocedureoflogicalnodedeletion
slowpath
T3: Delete Page1
T1: Delete Page0 a Td 2d
:
Ito
n
sp ea rg
t
e
P
c aa gc eh 65e 1 2:
:
fun wct hio iln ec 𝑛c 𝑜_ 𝑑l 𝑒og isic na ol t_ rd oe ol te nt oe d_ eno dd oe(𝑛𝑜𝑑𝑒)
cc_xas_store() cc_xas_store() 3: if𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑛𝑜𝑑𝑒.𝑐𝑜𝑢𝑛𝑡)≠0then
T2 2cE cXxp Aa rn rd a y Head 4: return
Head slotsN [0o ]de [1 1] ... slots[0N ]o [d 1e ]1 ...[63] 5 6: : else reif tu𝐶 r𝐴 n𝑆(𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔,𝑂𝐹𝐹,𝑂𝑁)≠𝑂𝐹𝐹then
T1 CAS T3 T2 7: elseif𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑟𝑒𝑓𝑐𝑛𝑡)>1then
slots[0N ]o [d 1e ]0 ...[63] slots[0N ]o [d 1e ]0 ...[63] slotsN [0o ]de [12 ] ... 8 9:
:
𝐶 re𝐴 tu𝑆 r( n𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔,𝑂𝑁,𝑂𝐹𝐹)
NULL 1Pa Dge e0 leteP va ig ae C1 AP Sage63 NULL P 3ag De e1 leteN vU iaL CL ASPage63 4Pag Ine6 s5 ert via CAS 1 10 1: : else reif tu𝐶 r𝐴 n𝑆(𝑛𝑜𝑑𝑒.𝑑𝑒𝑙,𝑂𝐹𝐹,𝑂𝑁)≠𝑂𝐹𝐹then
12: endif
Figure7.Concurrentexpandoperation(T𝑋:Thread𝑋). 13: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑠𝑢𝑏(𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑐𝑜𝑢𝑛𝑡,1)
14: 𝐶𝐴𝑆(𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔,𝑂𝑁,𝑂𝐹𝐹)
until it is logically deleted again. After getting the node, 15: 𝑛𝑜𝑑𝑒←𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡
eachthreadrepeatsthisprocedureuntilreachingtheleaf 16: endwhile
17: endfunction
node(lines29–30andline7).Finally,theyacquiretheirleaf
nodesandentries(line32).Notethatafterthethreadsfinish expandsccXArray,𝑇3 triestodelete𝑃𝑎𝑔𝑒1 in𝑁𝑜𝑑𝑒0 while
theirwork(Algorithm1,line18),thethreadsputalloftheir 𝑇2 triestoinsert𝑃𝑎𝑔𝑒65.Unlike𝑇1 inleftsideofthefigure,
referencingnodesbydeleting

</details>

---

### Figure 6 (Page 7) ![fig-06](figures/fig-06.png)

**Caption:** showsasimplifiedexampleofconcurrentpage operationby𝑇3isperformedin𝑁𝑜𝑑𝑒0throughℎ𝑒𝑎𝑑.Then,
insertionandnodecreationinccXArray.Asshowninthe 𝑇3deletes𝑃𝑎𝑔𝑒1byupdatingtheslotwiththeNULLaddress
figure, when application threads (𝑇
𝐴
and𝑇 𝐵) try to insert while𝑇2 inserts𝑃𝑎𝑔𝑒65 in the slot via the CAS operations
their pages (𝑃𝑎𝑔𝑒64 and𝑃𝑎𝑔𝑒65) in ccXArray, respectively, (3,4). By doing so, in spite of during expanding nodes,
there are twonodes (rootnode: 𝑁𝑜𝑑𝑒1, leafnode: 𝑁𝑜𝑑𝑒0). ccXArraydoesnotblocktheinsertordeleteoperations.
In Phase1,𝑇
𝐴
and𝑇
𝐵
get the root node (i.e., 𝑁𝑜𝑑𝑒1) from
3.2.3 NodeDeletionandShrinkingccXArray.
ccXArrayhead.Aftercalculatingtheslotoffsetsbasedon
Logicalnodedeletion: Algorithm4showshowccXArray
theirpageindexes,theyhavetodescendthroughslots[1]
deletesnodeslogically.Wheneverapplicationthreadsdelete
in𝑁𝑜𝑑𝑒1because𝑃𝑎𝑔𝑒64and𝑃𝑎𝑔𝑒65shouldbeinsertedinto
their pages, they check if there are no pages in the node
𝑁𝑜𝑑𝑒2 tobeallocated.InPhase2,sinceslots[1]doesnot
(Algorithm1,line13)andifso,theytrytodeletetheirnodes
haveitsnode,𝑇
𝐴
creates𝑁𝑜𝑑𝑒2𝐴 and𝑇
𝐵
creates𝑁𝑜𝑑𝑒2𝐵 si-
logically.AsshowninAlgorithm4,thethreadfirstrechecks
multaneously.Notethat𝑁𝑜𝑑𝑒2𝐴 and𝑁𝑜𝑑𝑒2𝐵 arethesame
for any potential page insertion (line 3). Once the thread
nodestobe𝑁𝑜𝑑𝑒2butonlyonenodefinallywillbeinserted
confirmsthatthetargetnodeisempty,itinformsotherup-
intotheslot.InPhase3,boththreadsexecutetheCASopera-
comingthreadsthetargetnodewillbetriedtobedeleted
tion.Then,inPhase4,since𝑇
𝐴
succeeds,𝑁𝑜𝑑𝑒2𝐴 becomesa
logicallybyusingtheCASoperation(line5).Thisguarantees
finalnodetobeinsertedintotheslot.Meanwhile,theCAS-
thatonlyasinglethreadcantrytodeletethenodelogically.
failed thread (𝑇 𝐵) destroys 𝑁𝑜𝑑𝑒2𝐵. This strategy demon-
Bydoingso,otherthreadswaitforthisdeletiontobefinished
stratesthatonlyawinnercangetanopportunitytoputthe
(Algorithm2,line22andAlgorithm5,line5).
nodetotheslot(Property1).Finally,inPhase5,eachthread
Note that, even if the target node is tried to be deleted
triestoinsertitsownpageintoitsslotin 𝑁𝑜𝑑𝑒2𝐴 viathe
logically, if there is a potential conflict, the logical dele-
CASoperation.
tion will not progress further. For example, if the parent
ExpandingccXArray: Whenapageindexisoutofrange
ofthetargetnodeisalreadyreferencedfromotherthreads
incurrentnodes,ccXArrayshouldbeexpandedlikeXAr-
(i.e., node.parent.refcnt>1) (line 7), the logical deletion
ray.UnlikeXArray,weconcurrentlyexpandthedepthof
stops(line8)sinceapotentialreferencetothetargetnode
ccXArrayviacc_xas_expand().Figure7showsaconcur-
cantakeplace.Ontheotherhand,ifnootherthreadsare
rent expand operation while delete and insert operations
concurrentlyreferencingtheparentofthetargetnode(i.e.,
are performed simultaneously. As shown in the left side
node.parent.refcnt=1),thedeletingthreadcandeletethe
of the figure, thread𝑇1 tries to delete 𝑃𝑎𝑔𝑒0 by updating
target(child)nodelogicallyandsafely.Thisisguaranteedby
slots[0]in𝑁𝑜𝑑𝑒0 withaNULLaddresswhile𝑇2 triestoex-
tworulesoftheaccessingnodeinccXArrayasfollows:1)
pand ccXArray to insert 𝑃𝑎𝑔𝑒65 (1,2). Since there is no
allthreads(i.e.,insert,search,delete)traversefromtheroot
nodefor𝑃𝑎𝑔𝑒65tobeinserted,𝑇2triestoincreasedepthof
nodetotheleafnode(i.e.,thenodereferencecountincreases
ccXArraybycreating𝑁𝑜𝑑𝑒1 concurrentlyviatheCASop-
inorderfromroottoleafnode)and2)deletethreadsstartto
eration(2).Meanwhile,𝑇1 deletes𝑃𝑎𝑔𝑒0 intherootnode
deletefromtheleafnodetotherootnode.
(𝑁𝑜𝑑𝑒0)throughℎ𝑒𝑎𝑑 rightbefore𝑇2performstheCASop-
Thetargetnodecanbedeletedlogicallyonlyifthesecon-
eration(1).Asshownintherightsideofthefigure,after𝑇2
ditions(line3,5,and7)aresatisfied(line10).Sincethetarget
647

<!-- PAGE 8 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Used node Logically deleted node Reused node Used node Node to be freed
slowpath add to page cache 1 T1: Close File0 2 Flush filemap 3 Release file
T1: Delete Page65 T2: Insert Page4097
4 Free logically deleted nodes
cc_xas_store() cc_xas_store() Head Head Head
Head Head
Node3 Node3 slots[N 0]o [d 1e ]1 . [. 6.
3]
slots[N 0]o [d 1e ]1...
[63]
slots[N 0]o [d 1e ]0...
[63]
[0] [1] ... [0] [1] ...
Node1 Node4 Node1 Node4
slots[N 0]o [d 1e ]0...
[63]
slots[N 0]o [d 1e ]2...
[63]
slots[N 0]o [d 1e ]0...
[63]
Page0 Page1 Page63
[0] [1] ... [0] [1] ... [0] [1] ... [0] [1] ...
Page0 Page1 Page63 Page0 Page1 Page63
... [0]Nod [1e ]2 ... [0]Nod [1e ]5 ... ... [0]Nod [1e ]2 ... [0]Nod [1e ]5 ... iF si pg hu yr se ic9 a. llP yh dy es li ec ta el dn ).odedeletionandccXArrayshrinkage(𝑁𝑜𝑑𝑒2
NPa Ug Le6 L5 deL leo tg ei c Na oll dy e2 Page4097 showninthefigure,inexistingfilesystems,thread𝑇1tries

<details>
<summary>Surrounding context</summary>

<!-- PAGE 7 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
slowpath Algorithm4Simplifiedprocedureoflogicalnodedeletion
slowpath
T3: Delete Page1
T1: Delete Page0 a Td 2d
:
Ito
n
sp ea rg
t
e
P
c aa gc eh 65e 1 2:
:
fun wct hio iln ec 𝑛c 𝑜_ 𝑑l 𝑒og isic na ol t_ rd oe ol te nt oe d_ eno dd oe(𝑛𝑜𝑑𝑒)
cc_xas_store() cc_xas_store() 3: if𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑛𝑜𝑑𝑒.𝑐𝑜𝑢𝑛𝑡)≠0then
T2 2cE cXxp Aa rn rd a y Head 4: return
Head slotsN [0o ]de [1 1] ... slots[0N ]o [d 1e ]1 ...[63] 5 6: : else reif tu𝐶 r𝐴 n𝑆(𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔,𝑂𝐹𝐹,𝑂𝑁)≠𝑂𝐹𝐹then
T1 CAS T3 T2 7: elseif𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑟𝑒𝑓𝑐𝑛𝑡)>1then
slots[0N ]o [d 1e ]0 ...[63] slots[0N ]o [d 1e ]0 ...[63] slotsN [0o ]de [12 ] ... 8 9:
:
𝐶 re𝐴 tu𝑆 r( n𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔,𝑂𝑁,𝑂𝐹𝐹)
NULL 1Pa Dge e0 leteP va ig ae C1 AP Sage63 NULL P 3ag De e1 leteN vU iaL CL ASPage63 4Pag Ine6 s5 ert via CAS 1 10 1: : else reif tu𝐶 r𝐴 n𝑆(𝑛𝑜𝑑𝑒.𝑑𝑒𝑙,𝑂𝐹𝐹,𝑂𝑁)≠𝑂𝐹𝐹then
12: endif
Figure7.Concurrentexpandoperation(T𝑋:Thread𝑋). 13: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑠𝑢𝑏(𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑐𝑜𝑢𝑛𝑡,1)
14: 𝐶𝐴𝑆(𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔,𝑂𝑁,𝑂𝐹𝐹)
until it is logically deleted again. After getting the node, 15: 𝑛𝑜𝑑𝑒←𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡
eachthreadrepeatsthisprocedureuntilreachingtheleaf 16: endwhile
17: endfunction
node(lines29–30andline7).Finally,theyacquiretheirleaf
nodesandentries(line32).Notethatafterthethreadsfinish expandsccXArray,𝑇3 triestodelete𝑃𝑎𝑔𝑒1 in𝑁𝑜𝑑𝑒0 while
theirwork(Algorithm1,line18),thethreadsputalloftheir 𝑇2 triestoinsert𝑃𝑎𝑔𝑒65.Unlike𝑇1 inleftsideofthefigure,
referencingnodesbydeleting

</details>

---

### Figure 8 (Page 8) ![fig-08](figures/fig-08.png)

**Caption:** Logical node deletion and reuse (𝑁𝑜𝑑𝑒2 is logically toclose𝐹𝑖𝑙𝑒0 (1).Duringthistask,𝑇1 flushesthefilemap,
deletedand𝑁𝑜𝑑𝑒4and𝑁𝑜𝑑𝑒5arereused). wherealldirtypagesof𝐹𝑖𝑙𝑒0 inthepagecachearebeing
nodeisnowconsidereddeleted,thenumberofnodesofthe flushed(2).Afterthen,𝑇1 releases𝐹𝑖𝑙𝑒0 onlywhenthere
targetnode’sparentcanbedecreased(line13).Finally,the arenootherthreadssharingthefileanymorewhilethewrite
logicaldeletionforthetargetnodeisfinalizedbyusingthe
counterofthefile’sinode(inode->i_writecount)becomes
CAS operation (line 14), and the thread moves on to the
1(3).ccXArrayusesthisfilereleasepointasasafepointto
parentnode(line15)untilitreachestherootnode(line2). deletethenodesphysicallysincetherearenoinsert/search

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Used node Logically deleted node Reused node Used node Node to be freed
slowpath add to page cache 1 T1: Close File0 2 Flush filemap 3 Release file
T1: Delete Page65 T2: Insert Page4097
4 Free logically deleted nodes
cc_xas_store() cc_xas_store() Head Head Head
Head Head
Node3 Node3 slots[N 0]o [d 1e ]1 . [. 6.
3]
slots[N 0]o [d 1e ]1...
[63]
slots[N 0]o [d 1e ]0...
[63]
[0] [1] ... [0] [1] ...
Node1 Node4 Node1 Node4
slots[N 0]o [d 1e ]0...
[63]
slots[N 0]o [d 1e ]2...
[63]
slots[N 0]o [d 1e ]0...
[63]
Page0 Page1 Page63
[0] [1] ... [0] [1] ... [0] [1] ... [0] [1] ...
Page0 Page1 Page63 Page0 Page1 Page63
... [0]Nod [1e ]2 ... [0]Nod [1e ]5 ... ... [0]Nod [1e ]2 ... [0]Nod [1e ]5 ... iF si pg hu yr se ic9 a. llP yh dy es li ec ta el dn ).odedeletionandccXArrayshrinkage(𝑁𝑜𝑑𝑒2
NPa Ug Le6 L5 deL leo tg ei c Na oll dy e2 Page4097 showninthefigure,inexistingfilesystems,thread𝑇1tries
Figure 8. Logical node deletion and reuse (𝑁𝑜𝑑𝑒2 is logically toclose𝐹𝑖𝑙𝑒0 (1).Duringthistask,𝑇1 flushesthefilemap,
deletedand𝑁𝑜𝑑𝑒4and𝑁𝑜𝑑𝑒5arereused). wherealldirtypagesof𝐹𝑖𝑙𝑒0 inthepagecachearebeing
nodeisnowconsidereddeleted,thenumberofnodesofthe flushed(2).Afterthen,𝑇1 releases𝐹𝑖𝑙𝑒0 onlywhenthere
targetnode’sparentcanbedecreased(line13).Finally,the arenootherthreadssharingthefileanymorewhilethewrite
logicaldeletionforthetargetnodeisfinalizedbyusingthe
counterofthefile’sinode(inode->i_writecount)becomes
CAS operation (line 14),

</details>

---

### Figure 8 (Page 8) ![fig-08](figures/fig-08.png)

**Caption:** showslogicallydeleteandreusenodes.Asshown operationstothefile(4).Thus,asshowninthefigure,𝑇1
intheleftsideofthefigure,𝑇1triestodeleteapage(𝑃𝑎𝑔𝑒65) candelete𝑁𝑜𝑑𝑒2physicallyandsafelyduringreleasingthe
and𝑇2triestoinsertanotherpage(𝑃𝑎𝑔𝑒4097)simultaneously. file (Property 3). Then, 𝑁𝑜𝑑𝑒1 becomes the root node by
Inthiscase,𝑇1 deletesthepagebyatomicallyupdatingits deletingthe𝑁𝑜𝑑𝑒2.Afterdeleting𝑁𝑜𝑑𝑒2,𝑇1startstoshrink
slotbyaNULLaddress.Meanwhile,inthecaseof𝑇2,there
ccXArrayofthefilesincetherootnode(𝑁𝑜𝑑𝑒1)hasonly
arelogicallydeletednodes(𝑁𝑜𝑑𝑒4 and𝑁𝑜𝑑𝑒5).Afterthen, onechildnode(𝑁𝑜𝑑𝑒0).ByshrinkingccXArray,𝑁𝑜𝑑𝑒0 fi-
asshownintherightsideofthefigure,𝑁𝑜𝑑𝑒2 islogically nallybecomestherootbydeletingthe𝑁𝑜𝑑𝑒1.Consequently,
deleted sincethere is no pagein the node. Meanwhile,𝑇2
ccXArraycanperformtheshrinkoperationwhileavoiding
re-activates𝑁𝑜𝑑𝑒4asaninnernodeand𝑁𝑜𝑑𝑒5asaleafnode thelockcontentionviathelazydeletionandreusestrategy.
andinsertsitspageintheslotin𝑁𝑜𝑑𝑒5(Property2).
ShrinkingccXArray: Whenafileisnotusedanymore,the 3.2.4 NodeandPageSearch.
lazynodedeletionstrategyphysicallyremovesthelogically UnlikeexistingXArray,sinceccXArrayadoptsthelazydele-
deleted nodes of the file at the safe point. For example, a tionandreusestrategy,alogicallydeletednodeshouldbe
filecanbeopenedandsharedbymultiplethreads.Afterfile invisiblewhenthenodeissearched.Algorithm5showshow
operations,thefilecanalsobeclosedbymultiplethreads. ccXArray deals with deleted nodes when searching for a
Whileclosingthefile,whenthefileisnotsharedwiththe page.Asshowninthealgorithm,applicationthreadsstart
otherthreads,thelastthreadreleasesthefile.Atthispoint, searchingfortheirpagesfromthehead(line2).Thesearch-
therewillbenofurtherpageinsertion/searchandnodeinser- ingthreadsfirstgettherootnodewheretheyincreasethe
tion/reuseoperationsinccXArray.Asaresult,thereisonly
referencecountinthenodeandregisterittotheirownnode
page/nodedeletion.Byusingthispropertyoffilerelease,we trackinglist(line4).Afterthat,theywaitforthedeleting
candeletethenodesphysicallyintwocases.First,thelast threadifoneexists(lines5–7).Thisensuresthatthesearch-
closingthreadwhichreleasesthefiledeletesallthelogically ingthreaddoesnotproceedfurtheruntilthedeletingthread
deletednodesinccXArrayphysically.Second,eventhough
finishesitswork.Onlyafterthenodeisnotoccupiedbythe
thefileisreleased,thepagesofthefilecanbestilldeleted deletingthread,thesearchingthreadscheckifthenodeis
fromslowpath asdescribedin§2.1.Thus,inthiscase,the logicallydeleted(lines8–10).Ifthenodehasbeendeleted
threaddeletingthelastpageinthenodedeletesthenode logically(i.e.,node.delis𝑂𝑁),thethreadsstopdescending.
physically.Inbothcases,wecanaccomplishthesafenode Bydoingso,thenodeisinvisibletotheapplication(Property
deletionbycheckingwhethertherearestillworkingthreads 2).Otherwise,theydescendtowardchildnodestosearch
onthetargetnodebycheckingthenode’sreferencecount. fortheirpagesbyatomicallyfetchingthenexttargetnode
Ifthereisanythread,afterwewaitforthethreadtofinish at a lower depth (lines 11–12). They repeat this iteration
itswork,wedeletethelogicallydeletednodesphysically.By whiletheyfindoutthenodeintheirdescendingslots(line
doingso,wecallthesepointssafepointwherewecansafely 3).Finally,iftheyhavereachedtheleafnode,theygettheir
removethenodesphysicallyorshrinkccXArray.
targetpages(lines13–15).Finally,eachthreaduntracksall

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Used node Logically deleted node Reused node Used node Node to be freed
slowpath add to page cache 1 T1: Close File0 2 Flush filemap 3 Release file
T1: Delete Page65 T2: Insert Page4097
4 Free logically deleted nodes
cc_xas_store() cc_xas_store() Head Head Head
Head Head
Node3 Node3 slots[N 0]o [d 1e ]1 . [. 6.
3]
slots[N 0]o [d 1e ]1...
[63]
slots[N 0]o [d 1e ]0...
[63]
[0] [1] ... [0] [1] ...
Node1 Node4 Node1 Node4
slots[N 0]o [d 1e ]0...
[63]
slots[N 0]o [d 1e ]2...
[63]
slots[N 0]o [d 1e ]0...
[63]
Page0 Page1 Page63
[0] [1] ... [0] [1] ... [0] [1] ... [0] [1] ...
Page0 Page1 Page63 Page0 Page1 Page63
... [0]Nod [1e ]2 ... [0]Nod [1e ]5 ... ... [0]Nod [1e ]2 ... [0]Nod [1e ]5 ... iF si pg hu yr se ic9 a. llP yh dy es li ec ta el dn ).odedeletionandccXArrayshrinkage(𝑁𝑜𝑑𝑒2
NPa Ug Le6 L5 deL leo tg ei c Na oll dy e2 Page4097 showninthefigure,inexistingfilesystems,thread𝑇1tries
Figure 8. Logical node deletion and reuse (𝑁𝑜𝑑𝑒2 is logically toclose𝐹𝑖𝑙𝑒0 (1).Duringthistask,𝑇1 flushesthefilemap,
deletedand𝑁𝑜𝑑𝑒4and𝑁𝑜𝑑𝑒5arereused). wherealldirtypagesof𝐹𝑖𝑙𝑒0 inthepagecachearebeing
nodeisnowconsidereddeleted,thenumberofnodesofthe flushed(2).Afterthen,𝑇1 releases𝐹𝑖𝑙𝑒0 onlywhenthere
targetnode’sparentcanbedecreased(line13).Finally,the arenootherthreadssharingthefileanymorewhilethewrite
logicaldeletionforthetargetnodeisfinalizedbyusingthe
counterofthefile’sinode(inode->i_writecount)becomes
CAS operation (line 14),

</details>

---

### Figure 9 (Page 8) ![fig-09](figures/fig-09.png)

**Caption:** describes the example of deleting nodes phys- accessednodes(line17).Bydoingso,thelogicallydeleted
ically and shrinking ccXArray when calling close(). As nodescannotbeaccessedunlessitisreused.
648

<!-- PAGE 9 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
Algorithm5Simplifiedsearchprocedure operationswithoutblockingbyeliminatingthisthrottling
mechanismbutusestheexistingbalancingalgorithmwith
1: functioncc_xas_load(𝑖𝑛𝑑𝑒𝑥,ℎ𝑒𝑎𝑑)
2: 𝑒𝑛𝑡𝑟𝑦←ℎ𝑒𝑎𝑑 ⊲Topofthetree:rootnodeorNULL theexistingRDP.
3: while𝑒𝑛𝑡𝑟𝑦isanodedo Directflush(dflush): Directflush(dflush)techniquein
4: 𝑛𝑜𝑑𝑒←get_node(𝑒𝑛𝑡𝑟𝑦)
5: while𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔)==𝑂𝑁do ScaleCacheallowstheapplicationthreadstodirectlyflush
6: Waitforlogicalnodedeletion the dirty pages to the storage devices in parallel instead
7: endwhile
8: if𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑛𝑜𝑑𝑒.𝑑𝑒𝑙)==𝑂𝑁then ⊲Logicallydeletednode ofblockingthem.Intheexistingpagecache,asinglepage
9: return𝑁𝑈𝐿𝐿 flusherthread(kworker)existsperaRAIDofSSDsandit
10: endif
11: 𝑜𝑓𝑓𝑠𝑒𝑡←(𝑖𝑛𝑑𝑒𝑥≫𝑛𝑜𝑑𝑒.𝑠ℎ𝑖𝑓𝑡)&𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑀𝐴𝑆𝐾 is in charge of flushing dirty pages. The flusher is woken
12: 𝑒𝑛𝑡𝑟𝑦←𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑛𝑜𝑑𝑒.𝑠𝑙𝑜𝑡𝑠[𝑜𝑓𝑓𝑠𝑒𝑡]) upbyapplicationthreadswhenthecurrentdirtypageratio
13: if𝑛𝑜𝑑𝑒.𝑠ℎ𝑖𝑓𝑡==0then ⊲Leafnode
14: gotofound inthesystemexceedsathresholdcalculatedbyaspecific
15: endif ratio(vm.dirty_background_ratio).Thus,ifthedirtyra-
16: endwhile
found: tioincreasesquickly,theflusherthreadcannotcatchupand
17: put_all_nodes() exceed the threshold. In this case, the page cache blocks
18: return𝑒𝑛𝑡𝑟𝑦
19: endfunction theapplicationthreadssincethethreadscannotobtainfree
pagesanymore(throttled).Inaddition,thebalancingdirty
3.3 DirectFlush
pagealgorithmdeterminespauseintervalsforthethreads
Throttlingandbalancingmechanism: Sincepagesare to be blocked and reduces the current dirty page ratio in
limited resources, the written pages should be reclaimed thesystem.Thisserializedandblocking-basedI/Omecha-
atsomepointforotherpurposesoruses.Whenthedirty nismissuitableandenoughforaRAIDofmultipleHDDs
pageratioishighandtherearemanyrequestsforfreepages, whichhaslowparallelism.However,formultipleSSDs,since
thesystemshouldquicklyflushdirtypagestothebacking theyprovidehighparallelism,onlyasingleflusherthreadis
deviceinordertofulfilltherequestspromptly.Accordingly, insufficient.
anefficientandfastpageflushingmechanismisrequired. Toexploittheparallelism,weadoptmultipleconsumers
Thus,forflushingthepagestoHDD,theLinuxkerneladopts andmultipleproducersstrategywhilekeepingProperty4
athrottlingmechanismwithapageflusherwhichadjusts insteadofasingleconsumer(kworker)/multipleproducers.
thenumberofI/Os,collectstheI/Os,andsubmitsthemby Whenevertheratioofdirtypagesishigh,dflushenables
consideringthedirtypageratiointhepagecache.Thisleads parallelandopportunisticI/Owithapplicationthreads(i.e.,
tomanybenefitsforsingle-channelHDD.Specifically,the multiple consumers) similar to the existing direct reclaim
throttlingmechanismmakesserializedI/Oandsequential schemeinslowpath.Bydoingso,thethreadscanflushthe
I/O patterns and reduces the amount of I/Os to HDD as dirtypagesasaco-workerwhenneeded.Figure10showsthe
much as possible. In addition, the mechanism blocks the timelineofbalancingdirtypagesbetweentheexistingpage
applicationthreadsfortheflushingoperations.Thereare cacheandScaleCache.AsshowninFigure10a,intheexist-
two reasons for the blocking operation as follows. (1) It ingpagecache,thethreadsperformbalancingdirtypagesby
prevents application threads from generating dirty pages wakingupapageflusherthread(kworker).Later,thethreads
anymoretogetfreepages.(2)Multipleflushingoperations areblockedbycallingio_scheduler_timeout()whichin-
withmultipleflusherscannegativelyaffecttheperformance duces the blocking time and context switching overhead.
ofasingle-channeldevice. Finally,theflusherthreadstartsadelayedworktoperform
Aswediscussedabove,theexistingthrottlingmechanism writeback.Todothis,itfetchesdirtyinodesandflushestheir
isusefulforflushingthepagestoblockdeviceswithlong dirtypagestostoragedevices(i.e.,writedatapages,BIOsub-
latency.However,thethrottlingmechanismcannegatively mit,andI/Osubmit).Aftertheinterrupthandlercompletes,
throttletheparallelismofSSDs,especiallyformultipleSSDs theflusherthreadfinishesthepost-I/Oprocessing.Finally,
inaRAIDconfigurationwhichprovidehighparallelismwith the application threads wake up after the pause interval
multiplechannels.Therearethreepotentialnegativeeffects passesandtrytogetthefreepages.
of throttling mechanism on multiple SSDs as follows. (1) AsshowninFigure10b,indflush,liketheexistingflush-
Even if the multiple channels are supported by multiple ing operation, when the ratio of dirty pages is high, the
SSDs, since the existing throttling provides a single page applicationthreadsstartbalancingdirtypagesbywaking
flusher,theflusheronlyusesachannelutilizationatatime. uptheflusherthreadwhichstartsthedelayedworkofflush-
(2)Theexistingblockingoperationwhichblockstheappli- ingoperations.However,unliketheexistingscheme,they
cationthreadshinderstheopportunitytoflushmoredirty directlyperformtheflushingoperationsinsteadofthede-
pages per unit time. (3) The blocking time which blocks layedworkwhilethreadsarenotblockedwithoutcalling
application threads can be longer than the time required io_scheduler_timeout().Atthistime,dflushenablesto
for I/O operation in the case of low-latency SSDs. Conse- mapeachconsumerthreadforeachinodebyfetchingthe
quently,ScaleCacheaimstoenabledirectandparallelflush
dirtyinodes.Thus,eachconsumercompletelyflushesthe
649

<!-- PAGE 10 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
pause interval calculated based on the dirty ratio
Ap thp rli ec aa dti son bala pn ac ge e d sirty w fla uk sheu erp blocked wake up
F thlu rs eh ae dr Start delayed work do writeback write data pages BIO submit I/O submit
I/O submit Interrupt
Request completion
Device Device Time
(a)Existingflushingoperations
Ap thp rli ec aa dti son bala pn ac ge e d sirty w fla uk sheu erp dod wod rwoi trweibtreaibtceakbcakcwkrwitrwei trdeia tdetaa d tpaaa tpaga epgsaegses BIBOIB OsIu Osbu msbuimbtimtit I/OI/ OIs/u Osbu msbuimbtimtit Request completion
F thlu rs eh ae dr Start delayed work do writeback write data pages BIO submit I/O submit
I/O submit Interrupt
Request completion
Device DeDveiDcveeiDc vTeeic v iTmeic iTeme iTemieme
(b)Flushingoperationsof dflush

<details>
<summary>Surrounding context</summary>

<!-- PAGE 8 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Used node Logically deleted node Reused node Used node Node to be freed
slowpath add to page cache 1 T1: Close File0 2 Flush filemap 3 Release file
T1: Delete Page65 T2: Insert Page4097
4 Free logically deleted nodes
cc_xas_store() cc_xas_store() Head Head Head
Head Head
Node3 Node3 slots[N 0]o [d 1e ]1 . [. 6.
3]
slots[N 0]o [d 1e ]1...
[63]
slots[N 0]o [d 1e ]0...
[63]
[0] [1] ... [0] [1] ...
Node1 Node4 Node1 Node4
slots[N 0]o [d 1e ]0...
[63]
slots[N 0]o [d 1e ]2...
[63]
slots[N 0]o [d 1e ]0...
[63]
Page0 Page1 Page63
[0] [1] ... [0] [1] ... [0] [1] ... [0] [1] ...
Page0 Page1 Page63 Page0 Page1 Page63
... [0]Nod [1e ]2 ... [0]Nod [1e ]5 ... ... [0]Nod [1e ]2 ... [0]Nod [1e ]5 ... iF si pg hu yr se ic9 a. llP yh dy es li ec ta el dn ).odedeletionandccXArrayshrinkage(𝑁𝑜𝑑𝑒2
NPa Ug Le6 L5 deL leo tg ei c Na oll dy e2 Page4097 showninthefigure,inexistingfilesystems,thread𝑇1tries
Figure 8. Logical node deletion and reuse (𝑁𝑜𝑑𝑒2 is logically toclose𝐹𝑖𝑙𝑒0 (1).Duringthistask,𝑇1 flushesthefilemap,
deletedand𝑁𝑜𝑑𝑒4and𝑁𝑜𝑑𝑒5arereused). wherealldirtypagesof𝐹𝑖𝑙𝑒0 inthepagecachearebeing
nodeisnowconsidereddeleted,thenumberofnodesofthe flushed(2).Afterthen,𝑇1 releases𝐹𝑖𝑙𝑒0 onlywhenthere
targetnode’sparentcanbedecreased(line13).Finally,the arenootherthreadssharingthefileanymorewhilethewrite
logicaldeletionforthetargetnodeisfinalizedbyusingthe
counterofthefile’sinode(inode->i_writecount)becomes
CAS operation (line 14),

</details>

---

### Figure 10 (Page 10) ![fig-10](figures/fig-10.png)

**Caption:** Flushingoperationsinexistingflushanddflush.
dirtypagesofeachinodeandmakesthemcleaninparallel performance as the number of SSDs increases. For ran-
withoutstoppinginthemiddleoftheflushingwork.There- dom writes, ScaleCache-EXT4/ScaleCache-XFS improve
fore,theflushingprocedureisstillconsistentevenifourI/O the performance by up to 3.87×/3.30× compared with
operationsareparallelized(Property4).Thisdemonstrates EXT4/XFSinthecaseof8SSDs,respectively.Theseresults
dflushopportunisticallyallowstheapplicationthreadsto showthathighconcurrencyandI/Oparallelismatthepage
performtheflushoperationdirectlyandparallelizetheI/O cacheincreasetheperformancealmostlinearlyasthenum-
operations.Asaresult,dflushreducesthethreadblocking berofSSDsincreases.Weachievehigherperformanceupto
timeandcontextswitchingoverheadwhenbalancingdirty 8221MB/sand10.7GB/sinthecaseofrandomandsequen-
pages. tialwrites,respectively.ScaleCachedemonstratesbuffered
I/OcanreachtoorevenoutperformdirectI/O(9488MB/s
4 Evaluation and9753MB/s)inthecaseofrandomandsequentialwrites,
respectively,whilewestillobtaintheadvantagesofbuffered
Werunallexperimentsona64-coremachinewithfourIn-
I/O.
tel Xeon Gold 6242 processors (with hyperthreading dis-
Variousrequestsizes: Figure11cshowstherandomwrite
abled)and64GBDRAM.Forstorage,themachinehas8Intel
performancewithdifferentrequestsizeson8SSDs.Asex-
Optane900PNVMeSSD[47](2GB/sstablewritethrough-
pected, the throughput of ScaleCache and existing page
putperSSD)andrunsUbuntu20.04LTSdistributionwith
cacheincreasesastherequestsizebecomeslarger.Inour
Linuxkernel5.4.147.Toevaluatetheexistingpagecacheand
evaluation, the throughput in both schemes is saturated
ScaleCache,weusetwocommonfilesystems:EXT4[30]
at128KB.ScaleCache-EXT4andScaleCache-XFSimprove
and XFS [53] since they are popular file systems used by
thethroughputbyupto2.08×and2.06×comparedwiththe
many Linux distributions and storage backends [15, 17].
existingpagecachewithEXT4andXFSat128KB,respec-
WerunrandomandsequentialwritesusingFIO[13]asa
tively.IntermsofthedirectI/Operformance,startingfrom
micro-benchmark,filebenchworkloads[60]andFFSB[45]
an8KBrequestsize,directI/Ohasalreadyreachedthemaxi-
asmacro-benchmarks,andYCSBworkloadswithRocksDB
mumthroughputofmultipleSSDs(i.e.,theidealthroughput
asareal-worldapplicationunderthedifferentnumberof
with8devicesis16GB/s).ItisbecausedirectI/Oimmedi-
SSDsusingLinuxsoftwareRAID(MD-RAID)[24].Werun
atelywritesthe8KB-sizedI/Orequests(i.e.,larger-sizedI/O
eachtesttentimesandreporttheaverageresults.
requests)withoutbuffering,reducingtheoverallnumberof
4.1 Microbenchmark I/Ooperations.Meanwhile,sincebufferedI/Oselectsdirt-
We present the performance results of the existing page ied 4KB pages buffered in the page cache when flushing,
cacheandScaleCachewithtwofilesystemsinaRAID-0 theselectedpagescannotbecombinedunlesstheyarecon-
configuration.WeuseFIObenchmarkwith64threads(the tinuous[49,51].Thus,bufferedI/Ocangeneraterelatively
numberofcores),3GBfilesizeperthread,4KBrequestsize2. smaller-sizedI/Orequests,increasingtheoverallnumberof
Weusethedefaultstripesize(512KB)inallcasesexceptfor I/Ooperations.
evaluatingtheperformanceonvariousstripesizes.Weuse Variousstripesizes: Figure11dshowstheresultsofthe
thisFIOconfigurationinalltheevaluationsunlessstated randomwriteworkloadwithdifferentstripesizeson8SSDs.
otherwise. Theperformanceisalmostthesameordecreasedevenifthe
Random and sequential writes: As shown in Fig- stripesizeincreases.Generally,thedefault512KBstripesize
ures 11a and 11b, ScaleCache scales well while the exist- showsthebestthroughputinboththeexistingpagecache
ingpagecacheshowsalmostthesameorevendecreased andScaleCache.ScaleCacheachieveshigherperformance
byupto3.87×and3.31×thantheexistingpagecachewith
EXT4andXFSinthecaseof512KBstripesize,respectively.
2Wemostlyuse4KBasarequestsizesinceitisthedefaultsizeandusually
usedinmostOSandapplications[16,21,44].
650

<!-- PAGE 11 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
EXT4(directI/O) XFS(directI/O) EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
10 12 10
16
8 10 8
8 12
6 6
6
8
4 4
4
2 2 4 2
0 0 0 0
1 2 4 8 1 2 4 8 4 8 16 32 64 128 256 512 64 128 256 512 1024 2048
ThenumberofSSDs ThenumberofSSDs Requestsize(KB) Stripesize(KB)
(a)Randomwrite (b)Sequentialwrite (c)Variousrequestsizes (d)Variousstripesizes

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
pause interval calculated based on the dirty ratio
Ap thp rli ec aa dti son bala pn ac ge e d sirty w fla uk sheu erp blocked wake up
F thlu rs eh ae dr Start delayed work do writeback write data pages BIO submit I/O submit
I/O submit Interrupt
Request completion
Device Device Time
(a)Existingflushingoperations
Ap thp rli ec aa dti son bala pn ac ge e d sirty w fla uk sheu erp dod wod rwoi trweibtreaibtceakbcakcwkrwitrwei trdeia tdetaa d tpaaa tpaga epgsaegses BIBOIB OsIu Osbu msbuimbtimtit I/OI/ OIs/u Osbu msbuimbtimtit Request completion
F thlu rs eh ae dr Start delayed work do writeback write data pages BIO submit I/O submit
I/O submit Interrupt
Request completion
Device DeDveiDcveeiDc vTeeic v iTmeic iTeme iTemieme
(b)Flushingoperationsof dflush
Figure10.Flushingoperationsinexistingflushanddflush.
dirtypagesofeachinodeandmakesthemcleaninparallel performance as the number of SSDs increases. For ran-
withoutstoppinginthemiddleoftheflushingwork.There- dom writes, ScaleCache-EXT4/ScaleCache-XFS improve
fore,theflushingprocedureisstillconsistentevenifourI/O the performance by up to 3.87×/3.30× compared with
operationsareparallelized(Property4).Thisdemonstrates EXT4/XFSinthecaseof8SSDs,respectively.Theseresults
dflushopportunisticallyallowstheapplicationthreadsto showthathighconcurrencyandI/Oparallelismatthepage
performtheflushoperationdirectlyandparallelizetheI/O cacheincreasetheperformancealmostlinearly

</details>

---

### Figure 11 (Page 11) ![fig-11](figures/fig-11.png)

**Caption:** ThroughputofdifferentI/OconfigurationswithdifferentnumberofSSDs.
EXT4(directI/O) XFS(directI/O) EXT4 EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
XFS ScaleCache-EXT4 ScaleCache-XFS 10 8
160 100
8
6
80
120 6
60 4
80 4
40
2
40 2
20
0 0 0 0
1 2 4 8 1 2 4 8
1SSD 2SSDs 4SSDs 8SSDs 8SSDs
ThenumberofSSDs ThenumberofSSDs
(a)Averagelatency (b)AverageCPUutilization (a)Randomread (b)Sequentialread

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
EXT4(directI/O) XFS(directI/O) EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
10 12 10
16
8 10 8
8 12
6 6
6
8
4 4
4
2 2 4 2
0 0 0 0
1 2 4 8 1 2 4 8 4 8 16 32 64 128 256 512 64 128 256 512 1024 2048
ThenumberofSSDs ThenumberofSSDs Requestsize(KB) Stripesize(KB)
(a)Randomwrite (b)Sequentialwrite (c)Variousrequestsizes (d)Variousstripesizes
Figure11.ThroughputofdifferentI/OconfigurationswithdifferentnumberofSSDs.
EXT4(directI/O) XFS(directI/O) EXT4 EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
XFS ScaleCache-EXT4 ScaleCache-XFS 10 8
160 100
8
6
80
120 6
60 4
80 4
40
2
40 2
20
0 0 0 0
1 2 4 8 1 2 4 8
1SSD 2SSDs 4SSDs 8SSDs 8SSDs
ThenumberofSSDs ThenumberofSSDs
(a)Averagelatency (b)AverageCPUutilization (a)Randomread (b)Sequentialread
Figure12.AveragelatencyandCPUutilization. Figure13.Throughputofread-onlyworkloads.
#ofSSDs
1 2 4 8 Read-onlyworkloads: Tofurtherdemonstratethebene-
Pagecache
fitsof ccXArray,wemeasuretheperformanceofbuffered
EXT4 60031𝜇s 58459𝜇s 59507𝜇s 55837𝜇s
XFS 60556𝜇s 60556𝜇s 60556𝜇s 60031𝜇s read-onlyworkloadsinFigure13whichdoesnotperform
ScaleCache-EXT4 221𝜇s 155𝜇s 204𝜇s 161𝜇s flushing operations since pages remain clean. In the case
ScaleCache-XFS 92𝜇s 123𝜇s 258𝜇s 449𝜇s
of8SSDs,ScaleCache-EXT4/ScaleCache-XFSimprovethe
Table1.Taillatency(99.9th)undermultipleSSDs.
throughput by up to 1.12×/1.09× compared with existing
Average and tail latency: As shown in Figur

</details>

---

### Figure 12 (Page 11) ![fig-12](figures/fig-12.png)

**Caption:** AveragelatencyandCPUutilization. Figure13.Throughputofread-onlyworkloads.
#ofSSDs
1 2 4 8 Read-onlyworkloads: Tofurtherdemonstratethebene-
Pagecache
fitsof ccXArray,wemeasuretheperformanceofbuffered
EXT4 60031𝜇s 58459𝜇s 59507𝜇s 55837𝜇s
XFS 60556𝜇s 60556𝜇s 60556𝜇s 60031𝜇s read-onlyworkloadsinFigure13whichdoesnotperform
ScaleCache-EXT4 221𝜇s 155𝜇s 204𝜇s 161𝜇s flushing operations since pages remain clean. In the case
ScaleCache-XFS 92𝜇s 123𝜇s 258𝜇s 449𝜇s
of8SSDs,ScaleCache-EXT4/ScaleCache-XFSimprovethe

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
EXT4(directI/O) XFS(directI/O) EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
10 12 10
16
8 10 8
8 12
6 6
6
8
4 4
4
2 2 4 2
0 0 0 0
1 2 4 8 1 2 4 8 4 8 16 32 64 128 256 512 64 128 256 512 1024 2048
ThenumberofSSDs ThenumberofSSDs Requestsize(KB) Stripesize(KB)
(a)Randomwrite (b)Sequentialwrite (c)Variousrequestsizes (d)Variousstripesizes
Figure11.ThroughputofdifferentI/OconfigurationswithdifferentnumberofSSDs.
EXT4(directI/O) XFS(directI/O) EXT4 EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
XFS ScaleCache-EXT4 ScaleCache-XFS 10 8
160 100
8
6
80
120 6
60 4
80 4
40
2
40 2
20
0 0 0 0
1 2 4 8 1 2 4 8
1SSD 2SSDs 4SSDs 8SSDs 8SSDs
ThenumberofSSDs ThenumberofSSDs
(a)Averagelatency (b)AverageCPUutilization (a)Randomread (b)Sequentialread
Figure12.AveragelatencyandCPUutilization. Figure13.Throughputofread-onlyworkloads.
#ofSSDs
1 2 4 8 Read-onlyworkloads: Tofurtherdemonstratethebene-
Pagecache
fitsof ccXArray,wemeasuretheperformanceofbuffered
EXT4 60031𝜇s 58459𝜇s 59507𝜇s 55837𝜇s
XFS 60556𝜇s 60556𝜇s 60556𝜇s 60031𝜇s read-onlyworkloadsinFigure13whichdoesnotperform
ScaleCache-EXT4 221𝜇s 155𝜇s 204𝜇s 161𝜇s flushing operations since pages remain clean. In the case
ScaleCache-XFS 92𝜇s 123𝜇s 258𝜇s 449𝜇s
of8SSDs,ScaleCache-EXT4/ScaleCache-XFSimprovethe
Table1.Taillatency(99.9th)undermultipleSSDs.
throughput by up to 1.12×/1.09× compared with existing
Average and tail latency: As shown in Figur

</details>

---

### Figure 12 (Page 11) ![fig-12](figures/fig-12.png)

**Caption:** a, pagecachewithEXT4/XFS.Theperformanceimprovement
ScaleCache reduces the average latency by up to 67.7% is not as pronounced as seen in the write scenarios since
compared with the existing page cache under the ran- existingfilesystemshavealreadyreachedtheupperlimit
domwriteworkload.Especially,ScaleCache-XFSshowsthe ofbufferedI/Operformance.Eventhoughthreadsalsoper-
shortestlatency(31.63𝜇s)on8SSDs.Inthecaseof99.9th- form direct reclaim, this read operation induces less lock
percentiletaillatencyasshowninTable1,thetaillatencyof contentionintheoverallbufferedI/Opath.Forexample,in
ScaleCache-EXT4andScaleCache-XFSdecreasesby99.7% aread-onlyscenario,thereisnoneedtomarkpagesasdirty,
and99.8%oftheexistingpagecachewithEXT4andXFS, whichrequiresthepagecachetoholdalock.
respectively.ThisresultshowsScaleCacheoutperformsthe
4.2 Macrobenchmark
existingpagecachesignificantlyintermsoftaillatencyas
Weusefilebench(fileserver,varmail,andvideoserver)and
wellasthroughput.
flexiblefilesystembenchmark(FFSB)withdifferentnumber
CPU Utilization: We measure the CPU utilization with
ofSSDs.Weuse64threads,64files,3GBfilesize,4KBrequest
8 SSDs under random writes as shown in Figure 12b. As
size,anddefaultstripesize(512KB).
expected,thefilesystemswithScaleCacheincurahigher
Fileserver: Figure 14a shows the result of fileserver.
CPUutilizationcomparedwithexistingfilesystemswiththe
ScaleCachescaleswellandimprovestheperformanceby
pagecache.EXT4andXFSintheexistingpagecacheutilize
upto6.81×comparedwiththeexistingpagecache.Espe-
muchfewerCPUresources(4.65%and7.49%)comparedwith
cially, ScaleCache-XFS shows more linear improvement
ScaleCache and direct I/O due to the long blocking time.
than ScaleCache-EXT4 as the number of SSDs increases.
Meanwhile,sinceScaleCacheeliminatesthebottleneckof
As a result, ScaleCache yields a significant performance
the existing page cache, it enables to accelerate the page
gaininfileserver.
reclamation and writeback with almost no blocking and
Varmail: Figure14bshowstheresultofvarmail.Theex-
spinning,resultinginhighCPUutilization.Asaresult,our
istingpagecacheshowsalmostthesameperformanceeven
ScaleCachefocusesonandachieveshigherI/Oscalability
ifthenumberofSSDsincreases.ScaleCacheexhibitsless
atthecostofhighCPUutilization.
scalabilityinthevarmailcasecomparedwiththefileserver
651
)s/BG(tuphguorhT
)sµ(ycnetaL
)%(noitazilitUUPC
)s/BG(tuphguorhT )s/BG(tuphguorhT
)s/BG(tuphguorhT
)s/BG(tuphguorhT
)s/BG(tuphguorhT

<!-- PAGE 12 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
EXT4(directI/O) XFS(directI/O) EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
0.8 1.2 2 3
)s
/s p o0.6
)s
/sp o0.8 1.5 2
M0.4 M
1
(
S P0.2
(
S P0.4 1
O O 0.5
I I
0 0
1 2 4 8 1 2 4 8 0 1 2 4 8 0 1 2 4 8
The number of SSDs The number of SSDs ThenumberofSSDs ThenumberofSSDs
(a)Fileserver (b)Varmail (c)Videoserver (d)FFSB

<details>
<summary>Surrounding context</summary>

<!-- PAGE 11 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
EXT4(directI/O) XFS(directI/O) EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
10 12 10
16
8 10 8
8 12
6 6
6
8
4 4
4
2 2 4 2
0 0 0 0
1 2 4 8 1 2 4 8 4 8 16 32 64 128 256 512 64 128 256 512 1024 2048
ThenumberofSSDs ThenumberofSSDs Requestsize(KB) Stripesize(KB)
(a)Randomwrite (b)Sequentialwrite (c)Variousrequestsizes (d)Variousstripesizes
Figure11.ThroughputofdifferentI/OconfigurationswithdifferentnumberofSSDs.
EXT4(directI/O) XFS(directI/O) EXT4 EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
XFS ScaleCache-EXT4 ScaleCache-XFS 10 8
160 100
8
6
80
120 6
60 4
80 4
40
2
40 2
20
0 0 0 0
1 2 4 8 1 2 4 8
1SSD 2SSDs 4SSDs 8SSDs 8SSDs
ThenumberofSSDs ThenumberofSSDs
(a)Averagelatency (b)AverageCPUutilization (a)Randomread (b)Sequentialread
Figure12.AveragelatencyandCPUutilization. Figure13.Throughputofread-onlyworkloads.
#ofSSDs
1 2 4 8 Read-onlyworkloads: Tofurtherdemonstratethebene-
Pagecache
fitsof ccXArray,wemeasuretheperformanceofbuffered
EXT4 60031𝜇s 58459𝜇s 59507𝜇s 55837𝜇s
XFS 60556𝜇s 60556𝜇s 60556𝜇s 60031𝜇s read-onlyworkloadsinFigure13whichdoesnotperform
ScaleCache-EXT4 221𝜇s 155𝜇s 204𝜇s 161𝜇s flushing operations since pages remain clean. In the case
ScaleCache-XFS 92𝜇s 123𝜇s 258𝜇s 449𝜇s
of8SSDs,ScaleCache-EXT4/ScaleCache-XFSimprovethe
Table1.Taillatency(99.9th)undermultipleSSDs.
throughput by up to 1.12×/1.09× compared with existing
Average and tail latency: As shown in Figur

</details>

---

### Figure 14 (Page 12) ![fig-14](figures/fig-14.png)

**Caption:** ThroughputofvariousfilebenchworkloadsandFFSBunderdifferentnumberofSSDs.
EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
25 25 90 0.6
20 20
60 0.4
15 15
10 10
30 0.2
5 5
0 0 0 0
1 2 4 8 1 2 4 8 3 4 8 4 8
ThenumberofSSDs ThenumberofSSDs ThenumberofSSDs ThenumberofSSDs
(a)WorkloadAresults (b)WorkloadFresults (a)RAID-5 (b)RAID-10

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
EXT4(directI/O) XFS(directI/O) EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
0.8 1.2 2 3
)s
/s p o0.6
)s
/sp o0.8 1.5 2
M0.4 M
1
(
S P0.2
(
S P0.4 1
O O 0.5
I I
0 0
1 2 4 8 1 2 4 8 0 1 2 4 8 0 1 2 4 8
The number of SSDs The number of SSDs ThenumberofSSDs ThenumberofSSDs
(a)Fileserver (b)Varmail (c)Videoserver (d)FFSB
Figure14.ThroughputofvariousfilebenchworkloadsandFFSBunderdifferentnumberofSSDs.
EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
25 25 90 0.6
20 20
60 0.4
15 15
10 10
30 0.2
5 5
0 0 0 0
1 2 4 8 1 2 4 8 3 4 8 4 8
ThenumberofSSDs ThenumberofSSDs ThenumberofSSDs ThenumberofSSDs
(a)WorkloadAresults (b)WorkloadFresults (a)RAID-5 (b)RAID-10
Figure15.ThroughputofYCSBworkloadswithRocksDBunder Figure16.FileserverresultsunderdifferentRAIDconfigurations.
differentnumberofSSDs.
wellasthenumberofSSDsincreases,duetotheoverhead
case due to the higher read ratio in varmail. ScaleCache ofRocksDBitself[14].However,ScaleCachecanachieve
improvestheperformancebyupto1.92×inthecaseof8 higherperformancethantheexistingpagecache.Specifi-
SSDs compared with the existing page cache. This result cally,ScaleCacheimprovestheperformancebyupto2.17×
demonstratesScaleCachecanbeeffectiveinvarmailaswell and2.06×comparedwiththeexistingpagecacheinthecase
asfileserver. ofworkloadA(update-heavy)andworkloadF(read/read-
Videoserver: Figure14cshowstheresultsofvideoserver. modify-write).Thisresultdemonstrates

</details>

---

### Figure 15 (Page 12) ![fig-15](figures/fig-15.png)

**Caption:** ThroughputofYCSBworkloadswithRocksDBunder Figure16.FileserverresultsunderdifferentRAIDconfigurations.
differentnumberofSSDs.
wellasthenumberofSSDsincreases,duetotheoverhead
case due to the higher read ratio in varmail. ScaleCache ofRocksDBitself[14].However,ScaleCachecanachieve
improvestheperformancebyupto1.92×inthecaseof8 higherperformancethantheexistingpagecache.Specifi-
SSDs compared with the existing page cache. This result cally,ScaleCacheimprovestheperformancebyupto2.17×
demonstratesScaleCachecanbeeffectiveinvarmailaswell and2.06×comparedwiththeexistingpagecacheinthecase
asfileserver. ofworkloadA(update-heavy)andworkloadF(read/read-
Videoserver: Figure14cshowstheresultsofvideoserver. modify-write).ThisresultdemonstratesScaleCachecanbe
ScaleCache achieves higher performance by up to 2.85× alsoeffectiveinthereal-worldapplicationsuchaskey-value
comparedwiththeexistingpagecacheon8SSDs.Comparing store.
casesoffileserverandvarmail,theperformancedoesnot
4.4 DifferentRAIDconfigurations
scalewellinthecaseoftwoormoreSSDssincevideoserver
alsoincludesaheavyreadworkload.

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
EXT4(directI/O) XFS(directI/O) EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
0.8 1.2 2 3
)s
/s p o0.6
)s
/sp o0.8 1.5 2
M0.4 M
1
(
S P0.2
(
S P0.4 1
O O 0.5
I I
0 0
1 2 4 8 1 2 4 8 0 1 2 4 8 0 1 2 4 8
The number of SSDs The number of SSDs ThenumberofSSDs ThenumberofSSDs
(a)Fileserver (b)Varmail (c)Videoserver (d)FFSB
Figure14.ThroughputofvariousfilebenchworkloadsandFFSBunderdifferentnumberofSSDs.
EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
25 25 90 0.6
20 20
60 0.4
15 15
10 10
30 0.2
5 5
0 0 0 0
1 2 4 8 1 2 4 8 3 4 8 4 8
ThenumberofSSDs ThenumberofSSDs ThenumberofSSDs ThenumberofSSDs
(a)WorkloadAresults (b)WorkloadFresults (a)RAID-5 (b)RAID-10
Figure15.ThroughputofYCSBworkloadswithRocksDBunder Figure16.FileserverresultsunderdifferentRAIDconfigurations.
differentnumberofSSDs.
wellasthenumberofSSDsincreases,duetotheoverhead
case due to the higher read ratio in varmail. ScaleCache ofRocksDBitself[14].However,ScaleCachecanachieve
improvestheperformancebyupto1.92×inthecaseof8 higherperformancethantheexistingpagecache.Specifi-
SSDs compared with the existing page cache. This result cally,ScaleCacheimprovestheperformancebyupto2.17×
demonstratesScaleCachecanbeeffectiveinvarmailaswell and2.06×comparedwiththeexistingpagecacheinthecase
asfileserver. ofworkloadA(update-heavy)andworkloadF(read/read-
Videoserver: Figure14cshowstheresultsofvideoserver. modify-write).Thisresultdemonstrates

</details>

---

### Figure 16 (Page 12) ![fig-16](figures/fig-16.png)

**Caption:** showstheperformanceofScaleCacheonmultiple
FFSB: FFSBisamulti-threadedbenchmarkthatprovides SSDsconstructedbydifferentRAIDconfigurations:RAID5
a mix of read and write operations. As shown in Fig- andRAID10.AsshowninFigure16a,inthecaseofRAID-
ure14d,theexistingpagecachescalesuntiltwoSSDswhile
5ScaleCache-EXT4andScaleCache-XFSoutperformthe
ScaleCachescaleswelluntil8SSDs.ScaleCache-EXT4and pagecachewithEXT4andXFSbyupto4.72×and1.61×in
ScaleCache-XFSshowbetterperformancebyupto2.04× thecaseof8SSDs.RAID-5provideslowerperformancethan
and1.68×thantheexistingpagecachewithEXT4andXFS other RAID configurations since there is the overhead of
on8SSDs,respectively. calculatingtheparity[57].InthecaseofRAID-5,XFSshows
Consequently,ourScaleCacheincreasestheperformance betterscalableperformancethanEXT4.Figure16bshows
andscalabilityoffilesystemsbyreducingthelockcontention RAID-10 performance results in the case of 4 and 8 SSDs.
andparallelizingtheI/Ooperationsinthepagecacheineven
ScaleCacheincreasesperformancebyupto6.81×and5.45×
morerealisticworkloads. comparedwiththeexistingpagecacheinthecaseofEXT4
andXFS,respectively.ThisresultdemonstratesScaleCache
4.3 Real-worldApplication canbeeffectiveinvariousRAIDconfigurations.
ToevaluateourScaleCachewithreal-worldapplication,we
useakey-valuestore,RocksDB[10]andYCSB[8]workloads. 4.5 CoreScalability
Weuse64threads,1000recordcounts,1000operationcounts, To examine the core scalability as well as SSD scalability,
an8KBrecordsize,andaRAID-0configurationwithitsde- weevaluatetheperformanceonthedifferentnumbersof
faultstripesize(512KB).Figure15showstheresultsofYCSB cores by fixing the number of SSDs to 8 as shown in Fig-
workloadAandFonRocksDB.Generally,theperformance ure17.AsshowninFigure17ainthecaseofrandomwrites,
ofbothScaleCacheandexistingpagecachedoesnotscale ScaleCache-EXT4scalestheperformancelinearlywhilethe
652
)s/spo(SPO )s/spo(SPO
)s/spoM(SPOI
)s/spoK(SPOI
)s/xtM(SPT
)s/spoM(SPOI

<!-- PAGE 13 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS 8 SSDs with RAID-0 by running FIO with the same con-
10 0.6
figuration. In the existing page cache, the blocking time
8
(io_schedule_timeout())takesalargeportionofthetotal
0.4
6
executiontime.dflushreducesthisblockingtime.However,
4 0.2 theoverheadismovedtothelockcontentiononxa_lock
2 of XArray. ccXArray eliminates the lock contention, and
0 0 subsequently,theoverheadismovedtodo_writepages()
1 2 4 8 16243240485664 1 2 4 8 16243240485664
Thenumberofcores Thenumberofcores andothers.Morespecifically,thesoftwareMD-RAIDdriver
(a)FIOresults (b)Fileserverresults (e.g.,md_handle_request())accountsfor38%oftotalexe-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 12 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
EXT4(directI/O) XFS(directI/O) EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
0.8 1.2 2 3
)s
/s p o0.6
)s
/sp o0.8 1.5 2
M0.4 M
1
(
S P0.2
(
S P0.4 1
O O 0.5
I I
0 0
1 2 4 8 1 2 4 8 0 1 2 4 8 0 1 2 4 8
The number of SSDs The number of SSDs ThenumberofSSDs ThenumberofSSDs
(a)Fileserver (b)Varmail (c)Videoserver (d)FFSB
Figure14.ThroughputofvariousfilebenchworkloadsandFFSBunderdifferentnumberofSSDs.
EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
25 25 90 0.6
20 20
60 0.4
15 15
10 10
30 0.2
5 5
0 0 0 0
1 2 4 8 1 2 4 8 3 4 8 4 8
ThenumberofSSDs ThenumberofSSDs ThenumberofSSDs ThenumberofSSDs
(a)WorkloadAresults (b)WorkloadFresults (a)RAID-5 (b)RAID-10
Figure15.ThroughputofYCSBworkloadswithRocksDBunder Figure16.FileserverresultsunderdifferentRAIDconfigurations.
differentnumberofSSDs.
wellasthenumberofSSDsincreases,duetotheoverhead
case due to the higher read ratio in varmail. ScaleCache ofRocksDBitself[14].However,ScaleCachecanachieve
improvestheperformancebyupto1.92×inthecaseof8 higherperformancethantheexistingpagecache.Specifi-
SSDs compared with the existing page cache. This result cally,ScaleCacheimprovestheperformancebyupto2.17×
demonstratesScaleCachecanbeeffectiveinvarmailaswell and2.06×comparedwiththeexistingpagecacheinthecase
asfileserver. ofworkloadA(update-heavy)andworkloadF(read/read-
Videoserver: Figure14cshowstheresultsofvideoserver. modify-write).Thisresultdemonstrates

</details>

---

### Figure 17 (Page 13) ![fig-17](figures/fig-17.png)

**Caption:** Corescalabilityon8SSDs.
cutiontime.Thisisoutofscopeinthispaper,andweleave
ScaleCache-EXT4 ScaleCache-XFS Falcon-EXT4 Falcon-XFS it as future work. Consequently, this result demonstrates
10 0.6
dflush improves the throughput/latency by 2.57×/2.61×,
8 andccXArrayfurtherimprovesthethroughput/latencyby
0.4
6 1.50×/1.72×.
4
0.2
2 4.8 MemoryConsumption
0 0 Weexaminetheextramemoryconsumptionthatcanbein-
1 2 4 8 1 2 4 8
ThenumberofSSDs ThenumberofSSDs ducedbyScaleCache.Wemeasurethepeakmemoryusage
(a)FIOresults (b)Fileserverresults whenrunningfileserver.AsshowninTable3,ScaleCache

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS 8 SSDs with RAID-0 by running FIO with the same con-
10 0.6
figuration. In the existing page cache, the blocking time
8
(io_schedule_timeout())takesalargeportionofthetotal
0.4
6
executiontime.dflushreducesthisblockingtime.However,
4 0.2 theoverheadismovedtothelockcontentiononxa_lock
2 of XArray. ccXArray eliminates the lock contention, and
0 0 subsequently,theoverheadismovedtodo_writepages()
1 2 4 8 16243240485664 1 2 4 8 16243240485664
Thenumberofcores Thenumberofcores andothers.Morespecifically,thesoftwareMD-RAIDdriver
(a)FIOresults (b)Fileserverresults (e.g.,md_handle_request())accountsfor38%oftotalexe-
Figure17.Corescalabilityon8SSDs.
cutiontime.Thisisoutofscopeinthispaper,andweleave
ScaleCache-EXT4 ScaleCache-XFS Falcon-EXT4 Falcon-XFS it as future work. Consequently, this result demonstrates
10 0.6
dflush improves the throughput/latency by 2.57×/2.61×,
8 andccXArrayfurtherimprovesthethroughput/latencyby
0.4
6 1.50×/1.72×.
4
0.2
2 4.8 MemoryConsumption
0 0 Weexaminetheextramemoryconsumptionthatcanbein-
1 2 4 8 1 2 4 8
ThenumberofSSDs ThenumberofSSDs ducedbyScaleCache.Wemeasurethepeakmemoryusage
(a)FIOresults (b)Fileserverresults whenrunningfileserver.AsshowninTable3,ScaleCache
Figure18.ComparisonwithFalcon. increases the memory consumption of slab by up to 4.5%
existing page cache does not scale even if the number of 

</details>

---

### Figure 18 (Page 13) ![fig-18](figures/fig-18.png)

**Caption:** ComparisonwithFalcon. increases the memory consumption of slab by up to 4.5%
existing page cache does not scale even if the number of and4.9%comparedwiththeexistingpagecacheinthecase
coresincreases.AsshowninFigure17b,until4cores,both ofEXT4andXFS,respectively.Itisbecausethenodeisal-
schemes do not scale but ScaleCache-XFS increases core located via the slab allocator, and the lazy node deletion
scalabilityfrom4coresinthecaseoffileserver.Theseresults
strategyinScaleCachedelaysthenodedeletion,resulting
showthatScaleCachealsoachieveshighcorescalabilityon inincreasingtheslabmemoryusage.However,thisresult
multipleSSDs.
showsthatthememoryoverheadinducedbyScaleCache
canbeminor(lessthan5%)underaheavy-intensivewrite
4.6 ComparisonwithaScalableScheme workloadsincethenodecanbereusedinstantly.
WecompareScaleCachewithFalcon[20],ascalablescheme 5 Discussion
formultipleSSDs.FalconparallelizesI/Ooperationsinthe
In this section, we discuss the potential scalability of
blocklayerformultipleSSDsusingper-driveI/Oprocess- ScaleCachewhenusingmanymorecores.Asthenumber
ing.AsshowninFigure18,generally,ScaleCacheshows
ofcoresincreases,weexpectthatScaleCachecanmeetcon-
betterSSDscalabilitythanFalcon.Meanwhile,inthecase
tentionsfromitselforothersystemcomponents,whichis
offileserver,theperformancewithFalcon-EXT4scaleswell
not exposed in our evaluation, resulting in degrading the
until4SSDs,however,itsharplydropson8SSDs.Also,the
performance and scalability. In this discussion, we focus
performancewithFalcon-XFSdropswhenthenumberof onexaminingpotentialcontentioninScaleCacheitselfas
SSDsismorethan2.Eventually,ScaleCacheoutperforms
follows.
Falconbyupto2.59×and4.5×on8SSDsinthecaseofFIO
Asthenumberofcoresandthreadsincreases,atomicin-
andfileserver,respectively.Therearetworeasonsforthe
structions such as atomic-read and compare-and-swap in
performancegapasfollows.(1)EveniftheI/Ooperationis ScaleCachearemorefrequentlyexecuted.Thus,frequent
parallelizedintheblocklayer,thereisstillonlyoneflusher
executions of atomic instructions with many cores may
threadwhenbalancingdirtypagesforaRAIDofmultiple
incur a non-negligible performance overhead due to the
SSDs.(2)AlthoughtheparallelschemecanaccelerateI/O
cachecoherencycostbythemultiplyingeffectofcache-line
operations,thelock-basedXArraylimitstheconcurrencyof
ping-pongingandserializationcausedbymemorybuslock-
thepagecachelevel.Consequently,thisresultshowsthat ing[11,12,34,43].Specifically,inScaleCache,CASopera-
ourschemecandeliverbetterperformancecomparedwith
tionsmaybeperformedexcessivelytodeterminewhethera
theschemewhichparallelizesI/Ooperationsintheblock
nodeisnewlycreatedornotinAlgorithms2and5.However,
layer.
thisCASoperationmaynottakemuchtimesincenodecre-
ationinAlgorithm4accompaniesafinitenumberofatomic
4.7 PerformanceBreakdown instructionsforasinglenodecreationwithoutwaitingfor

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS 8 SSDs with RAID-0 by running FIO with the same con-
10 0.6
figuration. In the existing page cache, the blocking time
8
(io_schedule_timeout())takesalargeportionofthetotal
0.4
6
executiontime.dflushreducesthisblockingtime.However,
4 0.2 theoverheadismovedtothelockcontentiononxa_lock
2 of XArray. ccXArray eliminates the lock contention, and
0 0 subsequently,theoverheadismovedtodo_writepages()
1 2 4 8 16243240485664 1 2 4 8 16243240485664
Thenumberofcores Thenumberofcores andothers.Morespecifically,thesoftwareMD-RAIDdriver
(a)FIOresults (b)Fileserverresults (e.g.,md_handle_request())accountsfor38%oftotalexe-
Figure17.Corescalabilityon8SSDs.
cutiontime.Thisisoutofscopeinthispaper,andweleave
ScaleCache-EXT4 ScaleCache-XFS Falcon-EXT4 Falcon-XFS it as future work. Consequently, this result demonstrates
10 0.6
dflush improves the throughput/latency by 2.57×/2.61×,
8 andccXArrayfurtherimprovesthethroughput/latencyby
0.4
6 1.50×/1.72×.
4
0.2
2 4.8 MemoryConsumption
0 0 Weexaminetheextramemoryconsumptionthatcanbein-
1 2 4 8 1 2 4 8
ThenumberofSSDs ThenumberofSSDs ducedbyScaleCache.Wemeasurethepeakmemoryusage
(a)FIOresults (b)Fileserverresults whenrunningfileserver.AsshowninTable3,ScaleCache
Figure18.ComparisonwithFalcon. increases the memory consumption of slab by up to 4.5%
existing page cache does not scale even if the number of 

</details>

---

### Table 2 (Page 4)

**Caption:** in §4.7. As shown in the table, when considering
thesequenceofbottleneckpoints,theissueoflimitedI/O
insert its own page into the node (xas_create()). After
parallelismduetotheserializedI/Ostrategyisfirstinduced.
then,otherthreadstrytoinserttheirownpagesinthenode
WhenI/Oparallelismincreases,thebottleneckshiftstoXAr-
underthelock.SinceXA_CHUNK_SIZEis64bydefault,the
ray,resultinginthelimitedconcurrencybythenon-scalable
node’sslotscanstorethe64pageswhoseindicesfrom0to
spinlocktoprotectXArray.
63(𝑃𝑎𝑔𝑒0−63)(thecountcanbecomeupto64).
Ifapagewhoseindexislargerthan63isinserted,XArray
3 DesignandImplementation
shouldbeexpanded.AsshowninFigure3(b),whenanad-
3.1 OverallArchitecture
ditionalpage(𝑃𝑎𝑔𝑒64)isinserted(1),thereisnonode(i.e.,
𝑁𝑜𝑑𝑒2)for𝑃𝑎𝑔𝑒64.Thus,XArrayisexpandedbyincreasing ToachievehigherSSDscalabilityonmulti-cores,weaimto
itsdepthbyallocatinganewrootnode(𝑁𝑜𝑑𝑒1).Theprevi- reducethelockcontentionandmaximizeI/Oparallelismin
ousnode(𝑁𝑜𝑑𝑒0)andthenewnode(𝑁𝑜𝑑𝑒2)areallocated thepagecache.Todothis,weproposeaconcurrentandI/O
atslots[0]andslots[1]inthe𝑁𝑜𝑑𝑒1,respectively.Thus, parallelizedpagecachetoscalebufferedI/Operformance
the offsets of 𝑁𝑜𝑑𝑒0 and 𝑁𝑜𝑑𝑒2 are 0 and 1, respectively, closetodirectI/Operformancewhileobtainingtheadvan-
basedonthelocationinslotsintheparentnode(𝑁𝑜𝑑𝑒1). tagesofbufferedI/O.Figure4showsanoverallarchitecture
Thus,theshiftof𝑁𝑜𝑑𝑒1(rootnode)becomes6,andthecount of ScaleCache.InScaleCache,wefirstestablishaconcur-
in𝑁𝑜𝑑𝑒1increasesto2.Finally,thepage(𝑃𝑎𝑔𝑒64)isinserted rentdatastructureofpagecachebydevisingaconcurrent
into𝑁𝑜𝑑𝑒2.Notethatapageindexdeterminesitslocation XArray(ccXArray)viaaconcurrentmechanismwithatomic
inslots.XA_CHUNK_MASK,abit-maskusedforextractingan instructions.Thus,withccXArray,applicationthreadscan
offsetofanentryinslots,is63(XA_CHUNK_SIZE−1). updatethepagecacheconcurrentlywithouttheXArrayspin-
Whenremovingapage(𝑃𝑎𝑔𝑒64)fromXArray,theXArray lock(i.e.,xa_lock).Second,wepresentadirectpageflush
slotofthepagetoberemovedisupdatedwithadeletedmark (dflush)toenableapplicationthreadstobalancedirtypages
(e.g.,aNULLaddress),andthecountin𝑁𝑜𝑑𝑒2decreasesto0 directlywithoutblockingwhentheratioofdirtypagesis
(2).Ifthecountinthenodebecomeszero,thenode(𝑁𝑜𝑑𝑒2) high.Thus,insteadofaserializedflushoperation,thisen-
isdeleted,whichdecreasesthecountofrootnode(𝑁𝑜𝑑𝑒1)to ablesparallelflushoperationsinanopportunisticmanner.
1.Then,sincethecurrentrootnode(𝑁𝑜𝑑𝑒1)isnotnecessary
(i.e.,thecountoftherootnodeis1),XArrayisshrunkwhile To guarantee the correctness of our ScaleCache while
𝑁𝑜𝑑𝑒1isdeleted.Finally,𝑁𝑜𝑑𝑒0becomestherootnodeagain improvingconcurrencyandparallelism,wesatisfyfourprop-
asshowninFigure3(c). ertiesasfollows:
Property 1: All nodes created in ccXArray are always
2.3 ChallengesinPageCacheManagement unique.
AsshowninFigure1,underlargewrite-intensiveworkloads, Property2:AlogicallydeletednodeinccXArrayisinvisi-
adoptingbufferedI/OwiththepagecachehindersSSDscal- bletotheapplicationandthenodecanbevisibleagainonly
abilitywhenweusemultipleSSDsinaRAIDconfiguration. ifthenodeisreused.
Therearetherootcausesasfollows. Property3:AnemptynodeinccXArrayisdeletedphysi-
Limitedconcurrency: Applicationthreadsfrequentlyup- callyonlywhentherearenomoreinsert/searchoperations.
date(e.g.,insert/delete)thepagecachestructure(i.e.,XArray) Property4:dflushflushesdirtypageseveninparallelwith-
withanon-scalablespinlock(xa_lock)asshowninFigure2. outsacrificingtheconsistencyoffiles.
Thisspinlockpreventsconflictsbetweenmultiplewriterson WewilldescribeourScaleCachewiththesepropertiesin
XArray,resultinginhighlockcontention. moredetailinthefollowingsections.
LimitedI/Oparallelism: Onlyasingleflushercanper-
form the I/O operation at a time while blocking multiple 3.2 ConcurrentXArray
applicationthreads.ThisserializedI/Ostrategylimitsthe TodesignaconcurrentXArray,weleveragefourmainkey
I/OparallelismofferedbyagroupofSSDs. strategiesasfollows.
644

<!-- PAGE 5 -->
ScaleCache:AScalablePageCacheforMultipleSolid-StateDrives EuroSys’24,April22–25,2024,Athens,Greece
Algorithm1Simplifiedprocedureofentryinsertionanddeletion Algorithm2Simplifiedprocedureofnodecreation
1: functioncc_xas_store(𝑖𝑛𝑑𝑒𝑥,𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦,ℎ𝑒𝑎𝑑) 1: functioncc_create_node(𝑖𝑛𝑑𝑒𝑥,ℎ𝑒𝑎𝑑)
2: {𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒,𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦}←cc_create_node(𝑖𝑛𝑑𝑒𝑥,ℎ𝑒𝑎𝑑)⊲Getleafnode 2: 𝑟𝑜𝑜𝑡←get_node(𝑐𝑐_𝑥𝑎𝑠_𝑒𝑥𝑝𝑎𝑛𝑑(𝑖𝑛𝑑𝑒𝑥,ℎ𝑒𝑎𝑑)) ⊲ExpandXArray
3: if𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦≠𝑁𝑈𝐿𝐿and𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦≠𝑁𝑈𝐿𝐿then 3: 𝑠ℎ𝑖𝑓𝑡←𝑟𝑜𝑜𝑡.𝑠ℎ𝑖𝑓𝑡+𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑆𝐻𝐼𝐹𝑇
4: return𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦 ⊲Pagealreadyexistsintheinsertioncase 4: 𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒←𝑟𝑜𝑜𝑡
5: endif 5: 𝑜𝑓𝑓𝑠𝑒𝑡←((𝑖𝑛𝑑𝑒𝑥≫𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠ℎ𝑖𝑓𝑡)&𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑀𝐴𝑆𝐾)
6: 𝑜𝑓𝑓𝑠𝑒𝑡←(𝑖𝑛𝑑𝑒𝑥&𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑀𝐴𝑆𝐾) 6: 𝑒𝑛𝑡𝑟𝑦←𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠𝑙𝑜𝑡𝑠[𝑜𝑓𝑓𝑠𝑒𝑡]
7: 𝑐𝑢𝑟𝑟𝑒𝑛𝑡←𝐶𝐴𝑆(𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒.𝑠𝑙𝑜𝑡𝑠[𝑜𝑓𝑓𝑠𝑒𝑡],𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦,𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦) 7: while𝑠ℎ𝑖𝑓𝑡≠0do ⊲Descenduntilreachingthetargetleafnode
8: if𝑐𝑢𝑟𝑟𝑒𝑛𝑡==𝑜𝑙𝑑_𝑒𝑛𝑡𝑟𝑦then 8: 𝑠ℎ𝑖𝑓𝑡←𝑠ℎ𝑖𝑓𝑡−𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑆𝐻𝐼𝐹𝑇
9: if𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦≠𝑁𝑈𝐿𝐿then ⊲Insertapage 9: if𝑒𝑛𝑡𝑟𝑦==𝑁𝑈𝐿𝐿then ⊲Createchildnode
10: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑎𝑑𝑑(𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒.𝑐𝑜𝑢𝑛𝑡,1) 10: 𝑛𝑒𝑤_𝑛𝑜𝑑𝑒←get_node(𝑎𝑙𝑙𝑜𝑐_𝑛𝑜𝑑𝑒())
11: elseif𝑛𝑒𝑤_𝑒𝑛𝑡𝑟𝑦==𝑁𝑈𝐿𝐿then ⊲Deleteapage 11: 𝑛𝑒𝑤_𝑛𝑜𝑑𝑒.𝑠ℎ𝑖𝑓𝑡←𝑠ℎ𝑖𝑓𝑡
12: 𝑐𝑜𝑢𝑛𝑡←𝑎𝑡𝑜𝑚𝑖𝑐_𝑠𝑢𝑏_𝑎𝑛𝑑_𝑟𝑒𝑎𝑑(𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒.𝑐𝑜𝑢𝑛𝑡,1) 12: 𝑒𝑛𝑡𝑟𝑦←𝐶𝐴𝑆(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠𝑙𝑜𝑡𝑠[𝑜𝑓𝑓𝑠𝑒𝑡],𝑁𝑈𝐿𝐿,𝑛𝑒𝑤_𝑛𝑜𝑑𝑒)
13: if𝑐𝑜𝑢𝑛𝑡==0then 13: if𝑒𝑛𝑡𝑟𝑦≠𝑁𝑈𝐿𝐿then
14: cc_logical_delete_node(𝑙𝑒𝑎𝑓_𝑛𝑜𝑑𝑒) 14: 𝑓𝑟𝑒𝑒_𝑛𝑜𝑑𝑒(𝑛𝑒𝑤_𝑛𝑜𝑑𝑒)
15: endif 15: 𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒←get_node(𝑒𝑛𝑡𝑟𝑦)
16: endif 16: else
17: endif 17: 𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒←𝑛𝑒𝑤_𝑛𝑜𝑑𝑒
18: put_all_nodes() 18: endif
19: return𝑐𝑢𝑟𝑟𝑒𝑛𝑡 19: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑎𝑑𝑑(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑐𝑜𝑢𝑛𝑡,1)
20: endfunction 20: else ⊲Followchildnode
21: 𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒←get_node(𝑒𝑛𝑡𝑟𝑦)
Winnerstrategy:Intheexistingpagecache,XArraycre- 22: while𝑎𝑡𝑜𝑚𝑖𝑐_𝑟𝑒𝑎𝑑(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑙𝑑𝑓𝑙𝑎𝑔)==𝑂𝑁do
23: Waitforlogicalnodedeletion
ates/inserts node(s) or inserts/deletes page(s) with a non-
24: endwhile
scalablelock.Toenableaconcurrentpageinsertion/deletion 25: if𝐶𝐴𝑆(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑑𝑒𝑙,𝑂𝑁,𝑂𝐹𝐹)==𝑂𝑁then ⊲Reuse
andnodecreation/insertion,ccXArrayadoptsawinnerstrat-
26: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑎𝑑𝑑(𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑝𝑎𝑟𝑒𝑛𝑡.𝑐𝑜𝑢𝑛𝑡,1)
27: endif
egyundercompetingthreads[1]whilekeepingProperty 28: endif
descend:
1.Withthisstrategy,weelectawinneramongthreadscon- 29: 𝑜𝑓𝑓𝑠𝑒𝑡←(𝑖𝑛𝑑𝑒𝑥≫𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠ℎ𝑖𝑓𝑡)&𝑋𝐴_𝐶𝐻𝑈𝑁𝐾_𝑀𝐴𝑆𝐾
currentlyrunningonccXArray,allowingthewinnertoin- 30: 𝑒𝑛𝑡𝑟𝑦←𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒.𝑠𝑙𝑜𝑡𝑠[𝑜𝑓𝑓𝑠𝑒𝑡]
31: endwhile
sert/deleteapagewithinthenodeorcreate/insertanodein
32: return𝑐𝑢𝑟𝑟_𝑛𝑜𝑑𝑒and𝑒𝑛𝑡𝑟𝑦
ccXArray. 33: endfunction
Lazynodedeletionandreuse: ccXArraydeletesaleaf
Algorithm3Simplifiedprocedureofmanagingnodereferences
nodeoraninnernodeiftherearenopagesintheleafnode
ornochildnodesintheinnernode,respectively.Foracon- 1: functionget_node(𝑛𝑜𝑑𝑒)
2: Registerthis𝑛𝑜𝑑𝑒intoper-threadnodetrackinglist
current node deletion, we adopt a lazy node deletion and 3: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑎𝑑𝑑(𝑛𝑜𝑑𝑒.𝑟𝑒𝑓𝑐𝑛𝑡,1)
reusestrategy[9,31]whilekeepingProperty2and3.In 4: return𝑛𝑜𝑑𝑒
5: endfunction
thisstrategy,(1)lazydeletiondelaysdeletinganodephysi- 6: functionput_all_nodes()
callyand(2)thenodeisreusedifitisrequestedbeforebeing 7: whilelistisnotemptydo
8: Unregister𝑛𝑜𝑑𝑒fromper-threadnodetrackinglistinareverseorder
deleted physically. More specifically, the lazy deletion di- 9: 𝑎𝑡𝑜𝑚𝑖𝑐_𝑠𝑢𝑏(𝑛𝑜𝑑𝑒.𝑟𝑒𝑓𝑐𝑛𝑡,1)
videsadeleteprocessintotwoseparatesteps.Inthefirst 10: endwhile
11: endfunction
step, instead of directly freeing the node, we once atomi-
callymarkthenodeaslogicallydeletedwhenthereareno ccXArraynodestructure: Torealizetheabovestrategies,
pagesinthenode[9].Thisallowsthenodetobenotvisible weintroducethreeindicatorsinccXArraynode.Asshown
toapplicationssothatccXArraycanalwayshaveaconsis- in Figure 5, to indicate a logically deleted node, we use a
tentviewduringsearchoperations.Inthesecondstep,we deleteflag(i.e.,del)byembeddingitinthenodestructure.
deletethenodephysicallyinacertainsituationwhereany Tonotifythatanodeisundergoinglogicaldeletion,weem-
pagecannotbeinserted/searchedinccXArray.Wenotethat ployalogicaldeletingflag(i.e.,ldflag).Totrackthreadsref-
this strategy can increase memory consumption in a par- erencingthenode,weadoptareferencecount(i.e.,refcnt).
ticularsituation,however,itcanbeeffectiveunderheavy By utilizing unused space within the node data structure
write-intensiveworkloadssincethepagescanbefrequently (i.e.,struct xa_node),thesizeoftheccXArraynodeisstill
deletedorinserted. thesameasthatoftheexistingXArraynode.Thisshows
Per-threadnodeaccesstracking:Toavoidread/writeand efficientspaceutilizationwhilerealizingourstrategiesand
write/writeconflictswhenaccessingnodes,wedeviseaper- keepingtheconsistencyofXArray.
threadnodetrackinglistwhichdoesnotrequireanylock.
Withthisstrategy,wheneverthethreadsaccessorupdate
3.2.1 PageInsertionandDeletion.
to ccXArray, we can track the access of all the nodes by
Inthissection,wedescribehowccXArraysupportsconcur-
insertingthenodeintotheper-threadlistinanaccessorder.
rentpageinsertanddeleteoperations.IncurrentXArray,
It enables catching how many threads using a particular
the pages are inserted/deleted into/from the slots of XAr-
node,andwecanpreventpagefaultsorcontroltheaccess
rayaccordingtotheirpageindexesviaxas_store()with
oneachnodeassistedbythisstrategy.
xa_lock,asdescribedin§2.2.Similartotheexistingscheme
645

<!-- PAGE 6 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Thread A Thread B
Head Head Head Head Head
Node1 Node1 Node1 Node1 Node1
slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]...
Node0 Node0 Node0
CAS
Node0 Node2A Node0 Node2A
slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]... slots[0][1]...
CAS CAS
Node2A Node2B Node2A Node2B
Page64 Page65
TA Insert Page64 Create Node2A Execute CAS CAS succeed Insert Page64 to Node2A
TB Insert Page65 Create Node2B Execute CAS CAS failed Insert Page65 to Node2A
P1: Try to insert pages P2: Each thread P3: Each thread P4: Thread 1 succeed, P5: Each thread inserts each page
Time
on the same node creates Node2 performs CAS Thead 2 failed into its slot by CAS

---

### Table 1 (Page 11)

**Caption:** Taillatency(99.9th)undermultipleSSDs.
throughput by up to 1.12×/1.09× compared with existing
Average and tail latency: As shown in Figure 12a, pagecachewithEXT4/XFS.Theperformanceimprovement
ScaleCache reduces the average latency by up to 67.7% is not as pronounced as seen in the write scenarios since
compared with the existing page cache under the ran- existingfilesystemshavealreadyreachedtheupperlimit
domwriteworkload.Especially,ScaleCache-XFSshowsthe ofbufferedI/Operformance.Eventhoughthreadsalsoper-
shortestlatency(31.63𝜇s)on8SSDs.Inthecaseof99.9th- form direct reclaim, this read operation induces less lock
percentiletaillatencyasshowninTable1,thetaillatencyof contentionintheoverallbufferedI/Opath.Forexample,in
ScaleCache-EXT4andScaleCache-XFSdecreasesby99.7% aread-onlyscenario,thereisnoneedtomarkpagesasdirty,
and99.8%oftheexistingpagecachewithEXT4andXFS, whichrequiresthepagecachetoholdalock.
respectively.ThisresultshowsScaleCacheoutperformsthe
4.2 Macrobenchmark
existingpagecachesignificantlyintermsoftaillatencyas
Weusefilebench(fileserver,varmail,andvideoserver)and
wellasthroughput.
flexiblefilesystembenchmark(FFSB)withdifferentnumber
CPU Utilization: We measure the CPU utilization with
ofSSDs.Weuse64threads,64files,3GBfilesize,4KBrequest
8 SSDs under random writes as shown in Figure 12b. As
size,anddefaultstripesize(512KB).
expected,thefilesystemswithScaleCacheincurahigher
Fileserver: Figure 14a shows the result of fileserver.
CPUutilizationcomparedwithexistingfilesystemswiththe
ScaleCachescaleswellandimprovestheperformanceby
pagecache.EXT4andXFSintheexistingpagecacheutilize
upto6.81×comparedwiththeexistingpagecache.Espe-
muchfewerCPUresources(4.65%and7.49%)comparedwith
cially, ScaleCache-XFS shows more linear improvement
ScaleCache and direct I/O due to the long blocking time.
than ScaleCache-EXT4 as the number of SSDs increases.
Meanwhile,sinceScaleCacheeliminatesthebottleneckof
As a result, ScaleCache yields a significant performance
the existing page cache, it enables to accelerate the page
gaininfileserver.
reclamation and writeback with almost no blocking and
Varmail: Figure14bshowstheresultofvarmail.Theex-
spinning,resultinginhighCPUutilization.Asaresult,our
istingpagecacheshowsalmostthesameperformanceeven
ScaleCachefocusesonandachieveshigherI/Oscalability
ifthenumberofSSDsincreases.ScaleCacheexhibitsless
atthecostofhighCPUutilization.
scalabilityinthevarmailcasecomparedwiththefileserver
651
)s/BG(tuphguorhT
)sµ(ycnetaL
)%(noitazilitUUPC
)s/BG(tuphguorhT )s/BG(tuphguorhT
)s/BG(tuphguorhT
)s/BG(tuphguorhT
)s/BG(tuphguorhT

<!-- PAGE 12 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
EXT4(directI/O) XFS(directI/O) EXT4 XFS ScaleCache-EXT4 ScaleCache-XFS
0.8 1.2 2 3
)s
/s p o0.6
)s
/sp o0.8 1.5 2
M0.4 M
1
(
S P0.2
(
S P0.4 1
O O 0.5
I I
0 0
1 2 4 8 1 2 4 8 0 1 2 4 8 0 1 2 4 8
The number of SSDs The number of SSDs ThenumberofSSDs ThenumberofSSDs
(a)Fileserver (b)Varmail (c)Videoserver (d)FFSB

---

### Table 3 (Page 13)

**Caption:** ,ScaleCache

---

### Table 2 (Page 13)

**Caption:** showstheperformancebreakdownbymeasuring otherthreads.Inaddition,excessiveatomic-readoperations
the time of main functions and locks using a kernel time maybeperformedinwaitingforwhetheranodeisdeleted
functionforhigheraccuracyandloweroverhead.Weuse logicallyornotinAlgorithms2and5.However,thecostof
653

<!-- PAGE 14 -->
EuroSys’24,April22–25,2024,Athens,Greece PhamandChoetal.
Pagecacheschemes Throughput Avglatency io_schedule_timeout() i_rwsem xa_lock do_writepages() Others
ExistingpagecachewithEXT4 2123MB/s 114.65𝜇s 90.24% 0.05% 0.05% 1.67% 7.99%
ScaleCache(dflush)-EXT4 5463MB/s 43.93𝜇s 0% 0.11% 9.25% 38.43% 52.21%
ScaleCache(dflush+ccXArray)-EXT4 8221MB/s 25.48𝜇s 0% 0.13% 0% 43.88% 55.99%

---

### Table 2 (Page 14)

**Caption:** Performancebreakdownof ScaleCacheandexistingpagecache(i_rwsemistheinodelock).
Pagecache EXT4 SC-EXT4 XFS SC-XFS approachtoalleviatetheperformanceinterferencecaused
Benchmark
MemoryTotal 62.55GB(100%) byGC.Shinetal.[48]eliminatebottomhalfcontextsand
Anonymouspage 0.15GB(0.24%) 0.15GB(0.24%) 0.15GB(0.24%) 0.15GB(0.24%)
backgroundqueuerunningcontextsbyacooperativeI/O
File-backedpage 60.86GB(97.3%) 60.05GB(96.0%) 61.38GB(98.13%) 61.21GB(97.86%)
Slab 2.61GB(4.17%) 2.73GB(4.36%) 1.27GB(2.03%) 1.33GB(2.13%) processing model for flash SSDs. stRAID [57] proposes a

---

