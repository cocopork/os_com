# Extracted Text

<!-- PAGE 1 -->
Barrier-Enabled IO Stack for Flash Storage
Youjip Won, Hanyang University; Jaemin Jung, Texas A&M University;
Gyeongyeol Choi, Joontaek Oh, and Seongbae Son, Hanyang University;
Jooyoung Hwang and Sangyeun Cho, Samsung Electronics
https://www.usenix.org/conference/fast18/presentation/won
This paper is included in the Proceedings of the
16th USENIX Conference on File and Storage Technologies.
February 12–15, 2018 • Oakland, CA, USA
ISBN 978-1-931971-42-3
Open access to the Proceedings of
the 16th USENIX Conference on
File and Storage Technologies
is sponsored by USENIX.

<!-- PAGE 2 -->
Barrier-Enabled IO Stack for Flash Storage
YoujipWon1 JaeminJung2∗ GyeongyeolChoi1
JoontaekOh1 SeongbaeSon1 JooyoungHwang3 SangyeunCho3
1HanyangUniversity 2TexasA&MUniversity 3SamsungElectronics
Abstract 30 A C E G
B D F HDD This work is dedicated to eliminating the overhead re- 25
1351
quired for guaranteeing the storage order in the mod- 20 supercap
ern IO stack. The existing block device adopts a pro-
15 2131 X
hibitivelyexpensiveapproachinensuringthestorageor- -1.1
10 y = (3.4 10 ) x
deramongwriterequests:interleavingthewriterequests
with Transfer-and-Flush. Exploiting the cache barrier 5 2297 403 584 2296
HDD
command for Flash storage, we overhaul the IO sched- 0
0 50 100 150 200 250
uler,thedispatchmodule,andthefilesystemsothatthese
layers are orchestrated to preserve the ordering condi- Orderless IO (IOPSX10 3 )
tion imposed by the application with which the associ-
Figure 1: Ordered write vs. Orderless write, Except
ated data blocks are made durable. The key ingredients
‘HDD’, all are Flash storages; A: (1ch)/eMMC5.0, B:
ofBarrier-EnabledIOstackareEpoch-basedIOschedul-
(1ch)/UFS2.0, C: (8ch)/SATA3.0, D: (8ch)/NVMe, E:
ing, Order-Preserving Dispatch, and Dual-Mode Jour-
(8ch)/SATA3.0 (supercap), F: (8ch)/PCIe, G: (32ch)
naling.Barrier-enabledIOstackcancontrolthestorage
Flash array, The number next to each point is the IOPS
order without Transfer-and-Flush overhead. We imple-
ofwrite()followedbyfdatasync().
ment the barrier-enabled IO stack in server as well as
in mobile platforms. SQLite performance increases by
270% and 75%, in server and in smartphone, respec- after the data block associated with the preceding re-
tively. In a server storage, BarrierFS brings as much as questiscompletelytransferredtothestoragedeviceand
by 43× and by 73× performance gain in MySQL and ismadedurable.WecallthismechanismaTransfer-and-
SQLite,respectively,againstEXT4viarelaxingthedura- Flush. For decades, interleaving the write requests with
bilityofatransaction.
aTransfer-and-Flushhasbeenthefundamentalprinciple
toguaranteethestorageorderinasetofrequests[24,16].
1 Motivation Weobserveaphenomenalincreaseintheperformance
and the capacity of the Flash storage. The performance
The modern Linux IO stack is a collection of the ar-
increase owes much to the concurrency and the paral-
bitration layers; the IO scheduler, the command queue
lelism in the Flash storage, e.g. the multi-channel/way
manager, and the writeback cache manager shuffle the
controller [73, 6], the large size storage cache [48], and
incoming requests at their own disposal before pass-
the deep command queue [19, 27, 72]. A state of the
ing them to the next layers. Despite the compound un-
art NVMe SSD reportedly exhibits up to 750 KIOPS
certainties from the multiple layers of arbitration, it
random read performance [72]. It is nearly 4,000× of
is essential for the software writers to enforce a cer-
a HDD’s performance. The capacity increase is due to
tain order in which the data blocks are reflected to the
theadoptionofthefinermanufacturingprocess(sub-10
storage surface, storage order, in many cases such as
nm)[25,36],andthemulti-bitspercell(MLC,TLC,and
in guaranteeing the durability and the atomicity of a
QLC) [5, 11]. Meanwhile, the time to program a Flash
database transaction [47, 26, 35], in filesystem journal-
cell has barely improved, and is even deteriorating in
ing[67,41,65,4],insoft-update[42,63],orincopy-on-
somecases[22].
write or log-structure filesystems [61, 35, 60, 31]. En-
TheTransfer-and-Flushbasedorder-preservingmech-
forcing a storage order is achieved by an extremely ex-
anismconflictswiththeparallelismandtheconcurrency
pensiveapproach:dispatchingthefollowingrequestonly
in the Flash storage. It disables the parallelism and the
∗Thisworkwasdonewhiletheauthorwasagraduatestudentat concurrency feature of the Flash storage and exposes
HanyangUniversity. therawFlashcellprogramminglatencytothehost.The
USENIX Association 16th USENIX Conference on File and Storage Technologies 211
)%(
OI
sselredrO
/
OI
deredrO

<!-- PAGE 3 -->
overhead of the Transfer-and-Flush mechanism will be- rier enabled filesystem. For cache barrier-aware storage
come more significant as the Flash storage employs a device, we exploit the “cache barrier” command [28].
higher degree of parallelism and the denser Flash de- The barrier-enabled IO stack is built upon the founda-
vice. Fig. 1 illustrates an important trend. We measure tion that the host can control a certain partial order in
thesustainedthroughputoforderlessrandomwrite(plain which the cache contents are flushed. The “cache bar-
buffered write) and the ordered random write in EXT4 rier” command precisely serves this purpose. For the
filesystem.Inorderedrandomwrite,eachwriterequestis order-preserving block device layer, the command dis-
followedbyfdatasync().X-axisdenotesthethrough- patchmechanismandtheIOschedulerareoverhauledso
put of orderless write which corresponds to the rate at that the block device layer ensures that the IO requests
whichthestoragedeviceservicesthewriterequestsatits fromthefilesystemareservicedpreservingacertainpar-
full throttle. This usually matches the vendor published tial order. For the barrier-enabled filesystem, we define
performance of the storage device. The number next to new interfaces, fbarrier() and fdatabarrier(), to
each point denotes the sustained throughput of the or- separatetheorderingguaranteefromthedurabilityguar-
dered write. The Y-axis denotes the ratio between the antee. They are similar to fsync() and fdatasync(),
two. In a single channel mobile storage for smartphone respectively, except that they return without waiting for
(SSD A), the performance of ordered write is 20% of the associated blocks to become durable. We modify
that of unordered write (1351 IOPS vs. 7000 IOPS). In EXT4 for the order-preserving block device layer. We
a thirty-two channel Flash array (SSD G), this ratio de- develop dual-mode journaling for the order-preserving
creasesto1%(2296IOPSvs.230KIOPS).InSSDwith blockdevice.Baseduponthedual-modejournaling,we
supercap(SSDE),theorderedwriteperformanceis25% newly implement fbarrier() and fdatabarrier()
ofthatoftheunorderedwrite.TheFlashstorageusessu- andrewritefsync().
percap to hide the flush latency from the host. Even in Barrier-enabled IO stack removes the flush overhead
aFlashstoragewithsupercap,theoverheadofTransfer- as well as the transfer overhead in enforcing the stor-
and-Flushissignificant. age order. While large body of the works have focused
Manyresearchershaveattemptedtoaddresstheover- on eliminating the flush overhead, few works have ad-
head of storage order guarantee. The techniques de- dressedtheoverheadofDMAtransfertoenforcethestor-
ployed in the production platforms include non-volatile age order. The benefits of the barrier-enabled IO stack
writeback cache at the Flash storage [23], no-barrier includethefollowings;
mount option at the EXT4 filesystem [15], and transac- • Theapplicationcancontrolthestorageordervirtually
tional checksum [56, 32, 64]. Efforts such as transac- without any overheads, including the flush overhead,
tional filesystem [50, 18, 54, 35, 68] and transactional DMAtransferoverhead,andcontextswitch.
block device [30, 74, 43, 70, 52] save the application
• The latency of a journal commit decreases signifi-
from the overhead of enforcing the storage order asso-
cantly.Thejournalingmodulecanenforcethestorage
ciated with filesystem journaling. A school of work ad-
order between the journal logs and the journal com-
dress more fundamental aspects in controlling the stor-
mitblockwithoutinterleavingthemwithflushorwith
age order, such as separating the ordering guarantee
DMAtransfer.
fromdurabilityguarantee[9],providingaprogramming
model to define the ordering dependency among the set • Throughputofthefilesystemjournalingimprovessig-
ofwrites[20],andpersistingadatablockonlywhenthe nificantly. The dual-mode journaling commits multi-
resultneedstobeexternallyvisible[49].Despitetheirel- pletransactionsconcurrentlyandyetcanguaranteethe
egance, these works rely on Transfer-and-Flush when it durabilityoftheindividualjournalcommit.
isrequiredtoenforcethestorageorder.OptFS[9]relies By eliminating the Transfer-and-Flush overhead, the
onTransfer-and-Flushinenforcingtheorderbetweenthe barrier-enabled IO stack successfully exploits the con-
journal commit and the associated checkpoint. Feather- currencyandtheparallelisminmodernFlashstorage.
stitch[20]reliesonTransfer-and-Flushtoimplementthe
orderingdependencybetweenthepatchgroups. 2 Background
In this work, we revisit the issue of eliminating the
2.1 OrdersinIOstack
Transfer-and-FlushoverheadinthemodernIOstack.We
developaBarrier-EnabledIOstack,inwhichthefilesys- A write request travels a complicated route until the
tem can issue the following request before the preced- data blocks reach the storage surface. The filesystem
ing request is serviced and yet the IO stack can enforce puts the request to the IO scheduler queue. The block
thestorageorderbetweenthem.Thebarrier-enabledIO device driver removes one or more requests from the
stackconsistsofthecachebarrier-awarestoragedevice, queue and constructs a command. It probes the device
the order-preserving block device layer, and the bar- and dispatches the command if the device is available.
212 16th USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 4 -->
2.2 Transfer-and-Flush
Enforcing a storage order corresponds to preserving a
I D X P partial order between the order in which the filesystem
Dispatch Command
Queue Queue issuestherequests,I,andtheorderinwhichtheassoci-
Writeback Flash
IO Scheduler Cache ateddatablocksaremadedurable,P.Itisequivalentto
Host Storage collectivelyenforcingthepartialordersbetweenthepair
Figure2:IOstackOrganization of the orders in the adjacent layers in Fig. 2. It can be
formallyrepresentedasinEq.1.
Thedeviceisavailableifthecommandqueueisnotfull.
The storage controller inserts the incoming command (I =P)≡(I =D)∧(D =X)∧(X =P) (1)
at the command queue. The storage controller removes
thecommandfromthecommandqueueandservicesit( ThemodernIOstackhasevolvedundertheassumption
i.e. transfers the associated data block between the host that the host cannot control the persist order, i.e. X (cid:54)=
and the storage). When the transfer finishes, the device P. This is due to the physical characteristics of the ro-
signalsthehost.Thecontentsofthewritebackcacheare tating media. For rotating media such as HDDs, a per-
committedtothestoragesurfaceeitherperiodicallyorby sistorderisgovernedbydiskschedulingalgorithm.The
anexplicitrequestfromthehost. disk scheduling is entirely left to the storage controller
We define four types of orders in the IO stack; Issue due to its complicated sector geometry which is hidden
Order,I,DispatchOrder,D,TransferOrder,X,and fromoutside[21].Whenthehostblindlyenforcesacer-
PersistOrder,P.TheissueorderI ={i ,i ,...,i }is tainpersistorder,itmayexperienceanomalousdelayin
1 2 n
asetofwriterequestsissuedbythefilesystem.Thesub- IO service. Due to this constraint of X (cid:54)=P, Eq. 1 is
scriptdenotestheorderinwhichtherequestsentertheIO unsatisfiable.Theconstraintthatthehostcannotcontrol
scheduler. The dispatch order D ={d ,d ,...,d } de- the persist order is a fundamental limitation in modern
1 2 n
notes a set of the write requests dispatched to the stor- IOstackdesign.
age device. The subscript denotes the order in which Theblockdevicelayeradoptstheindirectandtheex-
the requests leave the IO scheduler. The transfer order, pensive approach to control the storage order in spite
X ={x ,x ,...,x }, is the set of transfer completions. of the constraint X (cid:54)= P. First, after dispatching the
1 2 n
Thepersistorder,P ={p ,p ,...,p },isasetofoper- write command to the storage device, the caller post-
1 2 n
ations that make the data blocks in the writeback cache ponesdispatchingthefollowingcommanduntilthepre-
durable. We say that a partial order is preserved if the ceding command is serviced, i.e. until the associated
relativeposition ofthe requestsagainst adesignatedre- DMAtransfercompletes.Werefertothismechanismas
quest,barrier,arepreservedbetweentwodifferenttypes Wait-on-Transfer. Wait-on-Transfer mechanism ensures
oforders.Weusethenotation‘=’todenotethatapartial that the commands are serviced in order and to satisfy
orderispreserved.Thepartialordersbetweenthediffer- D = X. Wait-on-Transfer is expensive; it blocks the
enttypesofordersmaynotcoincideduetothefollowing caller and interleaves the requests with DMA transfer.
reasons. Second, when the preceding command is serviced, the
• I (cid:54)= D. The IO scheduler reorders and coalesces caller issues the flush command and waits for its com-
pletion. The caller issues the following command only
the IO requests subject to the scheduling principle,
after the flush command returns. This is to ensure that
e.g.CFQ,DEADLINE,etc.Whenthereisnoschedul-
the associated data blocks are persisted in order and to
ing mechanism, e.g. NO-OP scheduler [3] or NVMe
satisfy X =P. We refer to this mechanism as Wait-
[13]interface,thedispatchordermaybeequaltothe
on-Flush.ThemodernblockdevicelayerusesWait-on-
issueorder.
TransferandWait-on-Flushinpairwhenitneedstoen-
• D (cid:54)=X. The storage controller can freely schedule force the storage order between the write requests. We
thecommandsinitscommandqueue.Inaddition,the callthismechanismasTransfer-and-Flush.
commandscanbeservicedout-of-orderduetotheer- The cost of Transfer-and-Flush is prohibitive. It neu-
rors,thetime-outs,andtheretry. tralizestheinternalparallelismoftheFlashstoragecon-
• X (cid:54)=P. The writeback cache of the storage is not troller,stallsthecommandqueue,andexposesthecaller
FIFO. In Flash storage, persist order is governed not toDMAtransferandrawcellprogrammingdelays.
bytheorderinwhichthedatablocksaremadedurable
2.3 Analysis:fsync()inEXT4
butbytheorderinwhichtheassociatedmappingtable
entriesareupdated.Thetwomaynotcoincide. WeexaminehowtheEXT4filesystemcontrolsthestor-
age order in an fsync(). In Ordered journaling mode
Duetoalltheseuncertainties,themodernIOstackissaid (default),thedatablocksarepersistedbeforethejournal
tobeorderless[8].
USENIX Association 16th USENIX Conference on File and Storage Technologies 213

<!-- PAGE 5 -->
DMA Transfer Context Switch Execution naltransaction[15].Inthisapproach,theflushcommand
fsync() fsync()
start return blocks not only the caller but also the other requests in
thesamedispatchqueue.SinceLinux2.6.37,thefilesys-
Filesystem tem (JBD) implicitly issues a flush command [16]. In
JBD writingJC,JBDtagsthewriterequestwithREQ FLUSH
Block Layer and REQ FUA. Most storage controllers have evolved to
supportthesetwoflags;withthesetwoflags,thestorage
Storage
D JD Flush JC Flush controller flushes the writeback cache before servicing
Figure3:DMA,flush,andcontextswitchesinfsync(),
the command and in servicing the command it directly
‘D’,‘JC’and‘JC’denotetheDMAtransfertimeforD,
persists JC to storage surface bypassing the writeback
JDandJC,respectively.‘Flush’denotesthetimetoser-
cache.Inthisapproach,onlytheJBDthreadblocksand
vicetheflushrequest.
theotherthreadsthatsharethesamedispatchqueuecan
proceed. Our effort can be thought as a continuation to
transaction.Fig.3illustratesthebehaviorofanfsync().
thisevolutionoftheIOstack.WemitigatetheTransfer-
Thefilesystemissuesthewriterequestsforasetofdirty
and-Flush overhead by making the storage device more
pages, D. D may consist of the data blocks from dif-
capable:supportingabarriercommandandbyredesign-
ferent files. After issuing the write requests, the appli-
ingthehostsideIOstackaccordingly.
cation thread blocks waiting for the completion of the
DMA transfer. When the DMA transfer completes, the 3 Order-PreservingBlockDeviceLayer
application thread resumes and triggers the JBD thread
to commit the journal transaction. After triggering the 3.1 Design
JBD thread, the application thread sleeps again. When The order-preserving block device layer consists of the
the JBD thread makes journal transaction durable, the newly defined barrier write command, order-preserving
fsync() returns. It should be emphasized that the ap- dispatch module, and Epoch-based IO scheduler. We
plication thread triggers the JBD thread only after D is overhaultheIOscheduler,thedispatchmodule,andthe
transferred. Otherwise, the storage controller may ser- writecommandsothattheycanpreservethepartialorder
vice the write request for D and the write requests for betweenthedifferenttypesoforders,I =D,D =X,
journalcommitinanout-of-ordermanner,andthestor- and X = P, respectively. Order-preserving dispatch
agecontrollermaypersistthejournaltransactionprema- module eliminates the Wait-on-Transfer overhead and
turely(beforeDistransferred). thenewlydefinedbarrierwritecommandeliminatesthe
A journal transaction is usually committed using two wait-on-flush overhead. They collectively together pre-
writerequests:oneforwritingthecoalescedchunkofthe servethepartialorderbetweentheissueorderI andthe
journaldescriptorblockandthelogblocksandtheother persistorderP withoutTransfer-and-Flush.
for writing the commit block. In the rest of the paper, The order-preserving block device layer categorizes
wewilluseJDandJCtodenotethecoalescedchunkof the write requests into two categories, orderless write
the journal descriptor and the log blocks, and the com- and order-preserving write. The order-preserving re-
mit block, respectively. In committing a journal trans- quests are the ones that are subject to the storage or-
action, JBD needs to enforce the storage orders in two dering constraint. Orderless request is the one which
relations: within a transaction and between the transac- is irrelevant to the ordering dependency and which can
tions.Withinatransaction,JBDneedstoensurethatJD be scheduled freely. We distinguish the two to avoid
ismadedurableaheadofJC.Betweenthejournaltrans- imposing unnecessary ordering constraint in scheduling
actions, JBD has to ensure that journal transactions are the requests. The details are to come shortly. We re-
madedurableinorder.Wheneitherofthetwoconditions fer to a set of the order-preserving requests that can
are violated, the file system may recover incorrectly in
caseofunexpectedfailure[67,9].Forthestorageorder
within a transaction, JBD interleaves the write request fbarrier() fdatabarrier()
for JD and the write request for JC with Transfer-and-
File BarrierFS File
Flush.Tocontrolthestorageorderbetweenthetransac- System (Dual Mode Journaling) System
tions,JBDthreadwaitsforJCtobecomedurablebefore Block Order Preserving Epoch Based Block
itstartscommittingthefollowingtransaction.JBDuses Layer Dispatch IO Scheduler Layer
Transfer-and-Flush mechanism in enforcing both intra- BW AR RI RT IE ERw fit lah
g
BARRIER
transactionandinter-transactionstorageorder.
Barrier Compliant Storage Device
In earlier days of Linux, the block device layer ex-
plicitly issued a flush command in committing a jour- Figure4:Organizationofthebarrier-enabledIOstack
214 16th USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 6 -->
be reordered with each other as an epoch [14]. We epochmaynotbelargeenoughtofullyutilizetheparal-
define a special type of order-preserving write as a lelismoftheFlashstorage.Thein-orderwritebackstyle
barrier write. A barrier write is used to delimit an ofthebarrierwriteimplementationcanbringtheperfor-
epoch. We introduce two new attributes REQ ORDERED mancedegradationincacheflush.Intransactionalwrite-
and REQ BARRIER for the bio object and the request back, the storage controller flushes the writeback cache
object to represent an order-preserving write and a bar- contentsasasingleunit[57,39].Sinceallepochsinthe
rier write. REQ ORDERED attribute is used to specify the writeback cache are flushed together, the persist order
order-preserving write. Barrier write request has both imposedbythebarriercommandissatisfied.Thetrans-
REQ ORDERED and REQ BARRIER attributes. The order- actionalwritebackcanbeimplementedwithoutanyper-
preservingblockdevicelayerhandlestherequestdiffer- formance overhead if the controller exploits the spare
entlybaseduponitscategory.Fig.4illustratestheorga- area of the Flash page to represent a set of pages in
nizationofBarrier-EnabledIOstack. a transaction [57]. The in-order recovery method relies
on a crash recovery routine to control the persist order.
3.2 Barrier Write,theCommand When multiple controller cores concurrently write the
The “cache barrier,” or “barrier” for short, command is datablockstomultiplechannels,onemayhavetouseso-
defined in the standard command set for mobile Flash phisticated crash recovery protocol such as ARIES [46]
storage[28].Withbarriercommand,thehostcancontrol to recover the storage to consistent state. If the entire
the persist order without explicitly invoking the cache Flash storage is treated as a single log device, we can
flush. When the storage controller receives the barrier use simple crash recovery algorithm used in LFS [61].
command,thecontrollerguaranteesthatthedatablocks Sincethepersistorderisenforcedbythecrashrecovery
transferredbeforethebarriercommandbecomesdurable logic,thestoragecontrollercanflushthewritebackcache
after the ones that follow the barrier command do. A atthefullthrottleasifthereisnoorderingdependency.
few eMMC products in the market support cache bar- Thecontrollerissavedfromperformancepenaltyatthe
rier command [1, 2]. The barrier command can satisfy costofcomplexityintherecoveryroutine.
the condition X =P in Eq. 1 which has been unsat- Inthiswork,wemodifythefirmwareoftheUFSstor-
isfiable for several decades due to the mechanical char- agedevicetosupportthebarrierwritecommand.Weuse
acteristicsoftherotatingmedia.Thenaivewayofusing asimpleLFSstylein-orderrecoveryscheme.Themod-
barrieristoreplacetheexistingflushoperation[66].This ifiedfirmwareisloadedatthecommercialUFSproduct
simplereplacementstillleavesthecallerundertheWait- of the Galaxy S6 smartphone1. The modified firmware
on-Transferoverheadtoenforcethestorageorder. treatstheentirestoragedeviceasasinglelogstructured
Implementing a barrier as a separate command oc- device. It maintains an active segment in memory. FTL
cupies one entry in the command queue and costs the appends incoming data blocks to the active segment in
hostthelatencyofdispatchingacommand.Toavoidthis the order in which they are transferred. When an active
overhead,wedefineabarrierasacommandflag.Wedes- segment becomes full, the controller stripes the active
ignate one unused bit in the SCSI command for a bar- segmentacrossthemultipleFlashchipsinlog-structured
rierflag.Wesetthebarrierflagofthewritecommandto manner.Incrashrecovery,theUFScontrollerlocatesthe
make itself a barrier write. When the storage controller beginningofthemostrecentlyflushedsegment.Itscans
receivesabarrierwritecommand,itservicesthebarrier the pages in the segment from the beginning till it en-
write command as if the barrier command has arrived countersthepagethathasnotbeenprogrammedsuccess-
immediatelyfollowingthewritecommand. fully.Thestoragecontrollerdiscardstherestofthepages
Withreasonablecomplexity,theFlashstoragecanbe includingtheincompleteone.
made to support a barrier write command [30, 57, 39]. Developingabarrier-enabledSSDcontrollerisanen-
WhentheFlashstoragehasPowerLossProtection(PLP) gineeringexercise.Itisgovernedbyanumberofdesign
feature, e.g. a supercapacitor, the writeback cache con- choicesandshouldbeaddressedinaseparatecontext.In
tentsareguaranteedtobedurable.Thestoragecontroller this work, we demonstrate that the performance benefit
can flush the writeback cache fully utilizing its paral- achievedbythebarriercommandwelldeservesitscom-
lelism and yet can guarantee the persist order. In Flash plexity if the host side IO stack can properly exploit it.
storage with PLP, we expect that the performance over-
headofthebarrierwriteisinsignificant.
3.3 Order-PreservingDispatch
For the devices without PLP, the barrier write com-
Order-preservingdispatchisafundamentalinnovationin
mandcanbesupportedinthreeways;in-orderwriteback,
thiswork.Inorder-preservingdispatch,theblockdevice
transactionalwriteback,orin-orderrecovery.Inin-order
writeback, the storage controller flushes the data blocks 1SomeoftheauthorsarefirmwareengineersatSamsungElectron-
in epoch granularity. The amount of data blocks in an icsandhaveanaccesstotheFTLfirmwareofFlashstorageproducts.
USENIX Association 16th USENIX Conference on File and Storage Technologies 215

<!-- PAGE 7 -->
Wi Wi+1(WoD) Wi+1(WoT) ingfromtheperspectiveofensuringthestorageorder.In
submit I/O the emergence of the barrier write, the ordered priority
Filesystem WoD WoT
plays an essential role in making the entire IO stack an
re-run order-preservingone.
Block Layer
reordering dispatch finish I/O The importance of order-preserving dispatch cannot
& merge IRQ be emphasized further. With order-preserving dispatch,
Device
receive decode DMA the host can control the transfer order without releas-
CMD CMD transfer ing the CPU and without stalling the command queue.
Figure 5: Wait-on-Dispatch vs Wait-on-Transfer,W i: ith IOlatencycanbecomemorepredictablesincethereex-
write request,W i+1(WoD): (i+1)th write request under ists less chance that the CPU scheduler interferes with
Wait-on-Dispatch,W i+1(WoT):(i+1)thwriterequestun- thecaller’sexecution.∆
WoT
and∆ WoDinFig.5illustrate
derWait-on-Transfer thedelaysbetweentheconsecutiverequestsinWait-on-
TransferandWait-on-Dispatch,respectively.InWait-on-
layerdispatchesthefollowingcommandimmediatelyaf- Dispatch,thehostissuesthenextrequestW (WoD)im-
i+1
ter it dispatches the preceding one (Fig. 5) and yet the mediatelyafteritissuesW.InWait-on-Transfer,thehost
i
host can ensure that the two commands are serviced in issues the next requestW (WoT) only afterW is ser-
i+1 i
order. We refer to this mechanism as Wait-on-Dispatch. viced.∆ isanorderofmagnitudesmallerthan∆ .
WoD WoT
Theorder-preservingdispatchistosatisfythecondition
D =X inEq.1withoutWait-on-Transferoverhead. 3.4 Epoch-BasedIOscheduling
The dispatch module constructs a command from Epoch-based IO scheduling is designed to preserve the
the requests. The dispatch module constructs the bar- partialorderbetweentheissueorderandthedispatchor-
rierwritecommandwhenitencountersthebarrierwrite der.ItsatisfiestheconditionI =D.Itisdesignedwith
request, i.e. the write request with REQ ORDERED and threeprinciples;(i)itpreservesthepartialorderbetween
REQ BARRIERflags.Fortheotherrequests,itconstructs theepochs,(ii)therequestswithinanepochcanbefreely
thecommandsasitusedtodointhelegacyblockdevice. scheduledwitheachother,and(iii)anorderlessrequest
Implementing an order-preserving dispatch is rather canbescheduledacrosstheepochs.
simple;theblockdevicedriversetsthepriorityofabar- WhenanIOrequestenterstheschedulerqueue,theIO
rierwritecommandasordered.Then,theSCSIcompli- schedulerdeterminesifitisabarrierwrite.Iftherequest
ant storage device services the command satisfying the is a barrier write, the IO scheduler removes the barrier
ordering constraint. The following is the reason. SCSI flag from the request and inserts it into the queue. Oth-
standard defines three command priority levels: head of erwise,theschedulerinsertsittothequeueasis.When
thequeue,ordered,andsimple[59].Witheach,thestor- theschedulerinsertsabarrierwritetothequeue,itstops
agecontrollerputstheincomingcommandattheheadof accepting more requests. Since the scheduler blocks
the command queue, at the tail of the command queue the queue after it inserts the barrier write, all order-
oratanarbitrarypositiondeterminedatitsdisposal,re- preserving requests in the queue belong to the same
spectively.Thedefaultpriorityissimple.Thecommand epoch.Therequestsinthequeuecanbefreelyre-ordered
withsimpleprioritycannotbeinsertedinfrontoftheex- and merged with each other. The IO scheduler uses the
isting ordered or head of the queue command. Exploit- existingschedulingdiscipline,e.g.CFQ.Themergedre-
ingthecommandpriorityofexistingSCSIinterface,the questwillbeorder-preservingifoneofthecomponents
order-preserving dispatch module ensures that the bar- isorder-preservingrequest.TheIOschedulerdesignates
rier write is serviced only after the existing requests in thelastorder-preservingrequestthatleavesthequeueas
the command queue are serviced and before any of the a new barrier write. This mechanism is called Epoch-
commandsthatfollowthebarrierwriteareserviced. Based Barrier Reassignment. When there are not any
The device can temporarily be unavailable or the order-preserving requests in the queue, the IO sched-
caller can be switched out involuntarily after dispatch- uler starts accepting the IO requests again. When the
ingawriterequest.Theorder-preservingdispatchmod- IO scheduler unblocks the queue, there can be one or
ule uses the same error handling routine of the existing moreorderlessrequestsinthequeue.Theseorderlessre-
block device driver; the kernel daemon inherits the task quests are scheduled with the requests in the following
andretriesthefailedrequestafteracertaintimeinterval, epoch.Differentiatingorderlessrequestsfromtheorder-
e.g. 3 msec for SCSI devices [59]. The ordered priority preserving ones, we avoid imposing unnecessary order-
commandhasrarelybeenusedintheexistingblockde- ingconstraintontheirrelevantrequests.
viceimplementations.Thisisbecausewhenthehostcan- Fig. 6 illustrates an example. The circle and the
not control the persist order, enforcing a transfer order rectangle that enclose the write request denote the
withorderedprioritycommandbarelycarriesanymean- order-preserving flag and barrier flag, respectively. An
216 16th USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 8 -->
REQ_ORDERED: REQ_BARRIER: blocks associated with the write requests that precede
Wi: Write Request i fdatabarrier() are made durable ahead of the data
fsynWc 4() W6 Epoch I/O Scheduler Epoch blocks associated with the write requests that follow
W2 W5 fdatabarrier().Itplaysthesameroleasmfencefor
W1 W3
{W1,W2, W4}
W5
{W1,W2, W4}
memorybarrier[53].Refertothefollowingcodelet.Us-
W6W4W5W3W2W1 W W4 1WW 23 W1W5W4W3W2 DB elo vc ick
e
ing fdatabarrier(), the application ensures that the
”world”ismadedurableonlyafter”Hello”does.
Figure6:EpochBasedBarrierReassignment
write(fileA, "Hello") ;
fdatasync() creates three write requests: w ,w , and fdatabarrier(fileA) ;
1 2
w . The barrier-enabled filesystem, which will be de- write(fileA, "World") ;
4
tailed shortly, marks the write requests as ordering pre-
Theorder-preservingblockdevicelayerisfilesystemag-
serving ones. The last request, w , is designated as
4 nostic.Inourwork,wemodifyEXT4forbarrierenabled
a barrier write and an epoch, {w ,w ,w }, is estab-
1 2 4 IOstack.
lished. A pdflush creates three write requests w ,w ,
3 5
and w . They are all orderless writes. The requests
6 4.2 DualModeJournaling
from the two threads are fed to the IO scheduler as
w ,w ,w ,w ,wbarrier,w . When the barrier write, w ,
1 2 3 5 4 6 4
enters the queue, the scheduler stops accepting the new DMA Transfer Context Switch Execution
request.Thus,w 6 cannotenterthequeue.TheIOsched- fsync()
Filesystem
uler reorders the requests in the queue and dispatches
them as w ,w ,w ,w ,wbarrier order. The IO scheduler
2 3 4 5 1 JBD
relocates the barrier flag from w to w . The epoch is
4 1
preservedafterIOscheduling. Storage
D JD Flush JC Flush
The order-preserving block device layer now satis-
fies all three conditions, I =D,D =X and X =P (a) fsync()inEXT4;JBDwritesJCwithFLUSH/FUA.Thelatter
’Flush’forpersisting’JC’directlytothestoragesurface.
in Eq. 1 with an Epoch-based IO scheduling, an order-
preservingdispatchandabarrierwrite,respectively.The
fsync()
order-preserving block device layer successfully elimi-
Filesystem ()
natestheTransfer-and-Flushoverheadincontrollingthe
Commit
storageorderandcancontrolthestorageorderwithonly
Flush
Wait-on-Dispatchoverhead.
Storage D JD JC Flush
4 Barrier-EnabledFilesystem (b) fsync()andfbarrier()inBarrierFS
Figure7:Detailsoffsync()andfbarrier()
4.1 ProgrammingModel
The barrier-enabled IO stack offers four synchroniza- Committing a journal transaction essentially consists
tion primitives: fsync(), fdatasync(), fbarrier(), oftwosaparatetasks:(i)dispatchingthewritecommands
and fdatabarrier(). We propose two new filesys- for JD and JC and (ii) making JD and JC durable. Ex-
tem interfaces, fbarrier() and fdatabarrier(), to ploiting the order-preserving nature of the underlying
separatelysupportorderingguarantee.fbarrier()and blockdevice,wephysicallyseparatethecontrolplaneac-
fdatabarrier() synchronize the same set of blocks tivity(dispatchingthewriterequests)andthedataplane
withfsync()andfdatasync(),respectively,butthey activity (persisting the associated data blocks and jour-
return without ensuring that the associated blocks be- nal transaction) of a journal commit operation. Further,
comedurable.fbarrier()bearsthesamesemanticsas we allocate the separate threads to each task so that the
osync() in OptFS [9] in that it writes the data blocks twoactivitiescanproceedinparallelwithminimumde-
andthejournaltransactionsinorderbutreturnswithout pendency. The two threads are called as commit thread
ensuringthattheybecomedurable. and flush thread, respectively. We refer to this mecha-
fdatabarrier() synchronizes the modified blocks, nism as Dual Mode Journaling. Dual Mode Journaling
but not the journal transaction. Unlike fdatasync(), mechanismcansupporttwojournalingmodes,durability
fdatabarrier() returns without persisting the as- guaranteemodeandorderingguaranteemode,inversa-
sociated blocks. fdatabarrier() is a generic stor- tilemanner.
age barrier. By interleaving the write() calls with The commit thread is responsible for dispatching the
fdatabarrier(), the application ensures that the data writerequestsforJDandJC.Thecommitthreadwrites
USENIX Association 16th USENIX Conference on File and Storage Technologies 217

<!-- PAGE 9 -->
each of the two with a barrier write so that JD and JC JC with the barrier writes. In this manner, BarrierFS
arepersistedinorder.Thecommitthreaddispatchesthe forms two epochs {D,JD} and {JC} in an fsync() or
writerequestswithoutanydelayinbetween(Fig.7(b)). inanfbarrier()andensuresthestorageorderbetween
InEXT4,JBDthreadinterleavesthewriterequestforJC thesetwoepochs.fbarrier()returnswhenthefilesys-
and JD with Transfer-and-Flush (Fig. 7(a)). After dis- temdispatchesthewriterequestforJC.fsync()returns
patchingthewriterequestforJC,thecommitthreadin- afteritensuresthatJCismadedurable.Order-preserving
serts the journal transaction to the committing transac- blockdevicesatisfiesprefixconstraint[69].WhenJCbe-
tionlistandhandsoverthecontroltotheflushthread. comes durable, the order-preserving block device guar-
Theflushthreadisresponsiblefor(i)issuingtheflush antees that all blocks associated with preceding epochs
command,(ii)handlingerrorandretryand(iii)removing havebeenmadedurable.Anapplicationmayrepeatedly
thetransactionfromthecommittingtransactionlist.The call fbarrier() committing multiple transactions si-
behavior of the flush thread varies subject to the dura- multaneously.BywritingJC withabarrierwrite,Barri-
bility requirement of the journal commit. If the journal erFSensuresthatthesecommittingtransactionsbecome
commitistriggeredbyfbarrier(),theflushthreadre- durableinorder.Thelatencyofanfsync()reducessig-
turnsafterremovingthetransactionfromthecommitting nificantly in BarrierFS. It reduces the number of flush
transactionlist.Itreturnswithoutissuingtheflushcom- operations from two in EXT4 to one and eliminates the
mand.Ifthejournalcommitistriggeredbyfsync(),the Wait-on-Transferoverheads(Fig.7).
flush thread involves more steps. It issues a flush com- In fdatabarrier() and fdatasync(), BarrierFS
mand and waiting for the completion. When the flush writes D with a barrier write. If there are more than
completes,itremovesthetheassociatedtransactionfrom one write requests in writing D, only the last one is set
the committing transaction list and returns. BarrierFS as a barrier write and the others are set as the order-
supportsalljournalmodesinEXT4;WRITEBACK,OR- preserving writes. An fdatasync() returns after the
DEREDandDATA. data blocks, D, become durable. An fdatabarrier()
The dual thread organization of BarrierFS journaling returns immediatelyafter dispatching the write requests
bears profound implications in filesystem design. First, for D. fdatabarrier() is the crux of the barrier-
the separate support for the ordering guarantee and the enabled IO stack. With fdatabarrier(), the applica-
durability guarantee naturally becomes an integral part tion can control the storage order virtually without any
of the filesystem. Ordering guarantee involves only the overheads: without waiting for the flush, without wait-
control plane activity. Durability guarantee requires the ing for DMA completion, and even without the context
controlplaneactivityaswellasdataplaneactivity.Bar- switch.fdatabarrier()isaverylight-weightstorage
rierFS partitions the journal commit activity into two barrier.
independent components, control plane and data plane Anfdatabarrier()(orfdatasync())maynotfind
anddedicatesseparatethreadstoeach.Thismodularde- any dirty pages to synchronize upon its execution. In
signenablesthefilesystemprimitivestoadaptivelyadjust this case, BarrierFS explicitly triggers the journal com-
the activity of the data plane thread with respect to the mit.ItforcesBarrierFStoissuethebarrierwritesforJD
durability requirement of the journal commit operation; and JC. Through this mechanism, fdatabarrier() or
fsync() vs. fbarrier(). Second, the filesystem jour- fdatasync()candelimitanepochasdesiredbytheap-
naling becomes concurrent activity. Thanks to the dual plicationevenintheabsenceofanydirtypages.
threaddesign,therecanbemultiplecommittingtransac-
tionsinflight.Inmostjournalingfilesystemsthatweare 4.4 HandlingPageConflicts
awareof,thefilesystemjournalingisaserialactivity;the A buffer page may have been held by the committing
journalingthreadcommitsthefollowingtransactiononly transaction when an application tries to insert it to the
aftertheprecedingtransactionbecomesdurable.Indual running transaction. We refer to this situation as page
threaddesign,thecommitthreadcancommitanewjour- conflict. Blindly inserting a conflict page into the run-
nal transaction without waiting for the preceding com- ningtransactionyieldsitsremovalfromthecommitting
mitting transaction to become durable. The flush thread transactionbeforeitbecomesdurable.TheEXT4filesys-
asynchronouslynotifiestheapplicationthreadaboutthe temchecksforthepageconflictwhenitinsertsabuffer
completionofthejournalcommit. page to the running transaction [67]. If the filesystem
finds a conflict, the thread delegates the insertion to the
4.3 SynchronizationPrimitives
JBDthreadandblocks.Whenthecommittingtransaction
In fbarrier() and fsync(), BarrierFS writes D, JD, becomes durable, the JBD thread identifies the conflict
and JC in a piplelined manner without any delays in pages in the committed transaction and inserts them to
between (Fig. 7(b)). BarrierFS writes D with one or the running transaction. In EXT4, there can be at most
more order-preserving writes whereas it writes JD and one committing transaction. The running transaction is
218 16th USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 10 -->
guaranteed to be free from page conflict when the JBD order. We examine this configuration to illustrate the
threadhasmadeitdurableandfinishesinsertingthecon- filesystemjournalingbehaviorwhentheflushcommand
flictpagestotherunningtransaction. isremovedinthejournalcommitoperation.
InBarrierFS,therecanbemorethanonecommitting In Fig. 8, each horizontal line segment represents a
transactions. The conflict pages may be associated with journalcommitactivity.Itconsistsofthesolidlineseg-
different committing transactions. We refer to this sit- ment and the dashed line segment. The end of the hor-
uation as multi-transaction page conflict. As in EXT4, izontal line segment denotes the time when the transac-
BarrierFSinsertstheconflictpagestotherunningtrans- tion reaches the disk surface. The end of the solid line
action when it makes a committing transaction durable. segment represents the time when the journal commit
However,tocommitarunningtransaction,BarrierFShas returns. If they do not coincide, it means that the jour-
to scan all buffer pages in the committing transactions nal commit finishes before the transaction reaches the
forpageconflictsandensurethatitisfreefromanypage disk surface. In EXT4 (full flush), EXT4 (quick flush),
conflicts.Whenthereexistslargenumberofcommitting and EXT4 (no flush), the filesystem commits a new
transactions,thescanningoverheadtocheckforthepage transactiononlyafterprecedingjournalcommitfinishes.
conflictcanbeprohibitiveinBarrierFS. The journal commit is a serial activity. In EXT4 (full
Toreducethisoverhead,weproposetheconflict-page flush), the journal commit finishes only after all associ-
list forarunningtransaction.Theconflict-pagelistrep- atedblocksaremadedurable.InEXT4(quickflush),the
resentsthesetofconflictpagesassociatedwitharunning journalcommitfinishesmorequicklythaninEXT4(full
transaction.Thefilesysteminsertsthebufferpagetothe flush)sincetheSSDreturnstheflushcommandwithout
conflict-page list when it finds that the buffer page that persistingthedatablocks.InEXT4(noflush),thejour-
itneedstoinserttotherunningtransactionissubjectto nalcommitfinishesmorequicklythanEXT(quickflush)
thepageconflict.Whenthefilesystemhasmadeacom- since it does not issue the flush command. In journal-
mittingtransactiondurable,itremovestheconflictpages ingthroughput,BarrierFSprevailstheremaindersbyfar
fromtheconflict-pagelistinadditiontoinsertingthemto since the interval between the consecutive journal com-
the running transaction. A running transaction can only mitsisassmallasthedispatchlatency,t D.
becommittedwhentheconflict-pagelistisempty. The concurrencies in journaling in EXT4 (no flush)
andinEXT4(quickflush)havetheirprice.EXT4(quick
4.5 ConcurrencyinJournaling flush) requires the additional hardware component, su-
percap, in the SSD. EXT4 (quick flush) guarantees nei-
ther durability or ordering in the journal commit. Bar-
tD tX t tF rierFS commits multiple transactions concurrently and
BarrierFS tD Tx iTx i+1 yetcanguaranteethedurabilityoftheindividualjournal
commitwithouttheassistanceofadditionalhardware.
(nE o X flT u4 sh) tD+tX Tx i Tx i+1 ThebarrierenabledIOstackdoesnotrequireanyma-
jor changes in the existing in-memory or on-disk struc-
(quiE cX k T fl4 ush) tD+tX+t Tx i Tx i+1 tureoftheIOstack.Theonlynewdatastructurewein-
troduce is the “conflict-page-list” for a running transac-
(fuE llX flT u4
sh)
tD+tX+tF Tx i tion.BarrierenabledIOstackconsistsofapproximately
3KLOCchangesintheIOstackoftheLinuxkernel.
Figure 8: Concurrency in filesystem journaling under
4.6 ComparisonwithOptFS
varying storage order guarantee mechanisms, t : dis-
D
patchlatency,t :transferlatency,t :flushlatencyinsu- As the closest approach of our sort, OptFS deserves an
X ε
percapSSD,t :flushlatency elaboration. OptFS and barrier-enabled IO stack differ
F
mainly in three aspects; the target storage media, the
Weexaminethedegreeofconcurrencyinjournalcom- technology domain, and the programming model. First,
mit operation under different storage order guarantee OptFS is not designed for the Flash storage but the
mechanisms:BarrierFS,EXT4withno-barrieroption barrier-enabledIOstackis.OptFSisdesignedtoreduce
(EXT4 (no flush)), EXT4 with supercap SSD (EXT4 the disk seek overhead in a filesystem journaling; via
(quickflush)),andplainEXT4(EXT4(fullflush)).With committingmultipletransactionstogether(delayedcom-
no-barrier mount option, the JBD thread omits the mit) and via making the disk access sequential (selec-
flushcommandincommittingajournaltransaction.With tivedatamodejournaling).Second,OptFSisthefilesys-
this option, the EXT4 guarantees neither durability nor tem technique while the barrier enabled IO stack deals
ordering in journal commit operation since the storage with the entire IO stack; the storage device, the block
controller may make the data blocks durable out-of- device layer and thefilesystem. OptFS isbuilt uponthe
USENIX Association 16th USENIX Conference on File and Storage Technologies 219

<!-- PAGE 11 -->
l he eg aa dcy asb tl ho eck exd ie sv tii nc ge fila ley se yr. stI et msu sff de or .s Ofr po tm FSth ue ses sam We aio t-v oe nr- - 1 80 00 30.7 29.6 30.8 29.5X XnF B P 223 482
TransfertocontrolthetransferorderbetweenDandJD. 60 14.8 20
OptFS relies on Transfer-and-Flush to control the stor- 40 0.80 0.84 7.03 11 26
20 0.51 0.63 8
ageorderbetweenthejournalcommitandtheassociated 0.02 0.17 4
0 0
checkpoint in osync(). Barrier-enabled IO stack elim-
plain-SSD supercap-SSD UFS
inates the overhead of Wait-on-Transfer and Transfer-
Figure 9: 4KB Randwom Write; XnF: write() fol-
and-Flushincontrollingthestorageorder.Third,OptFS
lowed by fdatasync(), X: write() followed by
focusesonrevisingthefilesystemjournalingmodel.Bar-
fdatasync()(no-barrier option), B: write() fol-
rierFSisnotlimitedtorevisingthefilesystemjournaling
lowedbyfdatabarrier(),P:orderlesswrite()
modelbutalsoexportsgenericstoragebarrierwithwhich
theapplicationcangroupasetofwritesintoanepoch.
32 32
24 24
5 Applications 16 16
8 8
0 0
To date, fdatasync() has been the sole resort to en- 0 0.05 0.1 0.15 0.2 0 0.05 0.1 0.15 0.2
force the storage order between the write requests. The time (sec) time (sec)
virtual disk managers for VM disk image, e.g., qcow2, (a) Wait-on-Transfer,plainSSD (b) BarrierWrite,plainSSD
use fdatasync() to enforce the storage order among
16 16
the writes to the VM disk image [7]. SQLite uses 12 12
fdatasync() to control the storage order between the 8 8
4 4
undo-log and the journal header and between the up- 0 0
0.2 0.25 0.3 0.35 0.4 0.2 0.25 0.3 0.35 0.4
dateddatabasenodeandthecommitblock[37].Inasin-
time (sec) time (sec)
gle insert transaction, SQLite calls fdatasync() four
(c) Wait-on-Transfer,UFS (d) BarrierWrite,UFS
times,threeofwhicharetocontrolthestorageorder.In
Figure10:QueueDepth,4KBRandomWrite
these cases, fdatabarrier() can be used in place of
fdatasync(). In some modern applications, e.g. mail
6.1 Order-PreservingBlockLayer
server[62]orOLTP,fsync()accountsforthedominant
fractionofIO.InTPC-Cworkload,90%ofIOsarecre- We examine the performance of 4 KByte random write
atedbyfsync()[51].Withimprovedfsync()ofBar- with different ways of enforcing the storage order: P
rierFS, the performance of the application can increase (orderless write [i.e. plain buffered write]), B (barrier
significantly.Someapplicationsprefertotradethedura- write), X (Wait-on-Transfer) and XnF (Transfer-and-
bilityandthefreshnessoftheresultfortheperformance Flush).Fig.9illustratestheresult.
andscalabilityoftheoperation[12,17].Onecanreplace The overhead of Transfer-and-Flush is severe. With
all fsync() and fdatasync() with ordering guaran- Transfer-and-Flush, the IO performances of the ordered
tee counterparts, fbarrier() and fdatabarrier(), writeare0.5%and10%oforderlesswriteinplain-SSD
respectively,intheseapplications. andUFS,respectively.InsupercapSSD,theperformance
overheadislesssignificant,butisstillconsiderable;the
6 Experiment performanceoftheorderedwriteis35%oftheorderless
write in UFS. The overhead of DMA transfer is signifi-
We implement a barrier-enabled IO stack on three dif- cant. When we interleave the write requests with DMA
ferent platforms, enterprise server (12 cores, Linux transfer, the IO performance is less than 40% of the or-
3.10.61), PC server (4 cores, Linux 3.10.61) and smart- derlesswriteineachofthethreestoragedevices.
phone (Galaxy S6, Android 5.0.2, Linux 3.10). We test Theoverheadofbarrierwriteisnegligible.Whenus-
three storage devices: 843TN (SATA 3.0, QD2=32, 8 ingabarrierwrite,theorderedwriteexhibits90%perfor-
channels, supercap), 850PRO (SATA 3.0, QD=32, 8 manceoftheorderlesswriteinplain-SSDandsuper-cap
channels),andmobilestorage(UFS2.0,QD=16,single SSD.ForUFS,itexhibits80%performanceoftheorder-
channel). We compare the BarrierFS against EXT4 and lesswrite.Thebarrierwritedrivesthequeuetoitsmaxi-
OptFS [9]. We refer to each of these as supercap-SSD, muminallthreeFlashstorages.Thestorageperformance
plain-SSD,andUFS,respectively.Weimplementbarrier iscloselyrelatedtothecommandqueueutilization[33].
writecommandinUFSdevice.Inplain-SSDandsuper- InWait-on-Transfer,thequeuedepthnevergoesbeyond
cap SSD, we assume that the performance overhead of one(Fig.10(a)andFig.10(c)).Inbarrierwrite,thequeue
barrierwriteis5%andnone,repsectively. depth grows near to its maximum in all storage devices
2QD:queuedepth (Fig.10(b)andFig.10(d)).
220 16th USENIX Conference on File and Storage Technologies USENIX Association
) 3 01X(
SPOI
DQ
DQ
DQ
DQ
htpeD
eueuQ

<!-- PAGE 12 -->
EXT4-DR BFS-DR EXT4-OD BFS-OD
3 16 16
2.00 2.001.99 2.001.98 12 12
2 1 1.32 1.01 1.01 1.02 48 f ssytanrct() next 48 dispatch
0.16 0.21 0.12 0 fsync() 0 complete
0 0 0.2 0.4 0.6 0.8 0 0.2 0.4 0.6 0.8
plain-SSD supercap-SSD UFS time (msec) time (msec)
Figure11:AverageNumberofContextSwitches,EXT4- (a) DurabilityGuarantee (b) OrderingGuarantee
DR: fsync(), BFS-DR: fsync(), EXT-OD: fsync()
Figure 12: Queue Depth in BarrierFS: fsync() and
withno-barrier,BFS-OD:fbarrier(),‘DR’=dura-
fbarrier()
bilityguarantee,‘OD’=orderingguarantee,‘EXT4-OD’
guaranteesonlythetransferorder,butnotstorageorder.
upthecallertwice,asinthecaseoffsync()ofEXT4.
However, the reasons are entirely different. In UFS and
6.2 FilesystemJournaling
supercap-SSD,theintervalsbetweenthesuccessivewrite
Weexaminethelatency,thenumberofcontextswitches requestsaremuchsmallerthanthetimerinterruptinter-
and the queue depth in filesystem journaling in EXT4 valduetosmallflushlatency.Awrite()requestrarely
and BarrierFS. We use Mobibench [26]. For latency, findstheupdatedmetadataandanfsync()oftenresorts
we perform 4 KByte allocating write() followed by to an fdatasync(). fdatasync() wakes up the caller
fsync(). With this, an fsync() always finds the up- (theapplicationthread)twiceinBarrierFS:aftertransfer-
datedmetadatatojournalandthefsync()latencyprop- ringDandafterflushcompletes.InplainSSD,fsync()
erlyrepresentsthetimetocommitajournaltransaction. of BarrierFS wakes up the caller once: after the trans-
For context switch and queue depth, we use 4 KByte actionismadedurable.Theplain-SSDusesTLCFlash.
non-allocating random write followed by different syn- Theintervalbetweenthesuccessivewrite()sislonger
chronizationprimitives. than the timer interrupt interval. The application thread
Latency:Inplain-SSDandsupercap-SSD,theaverage blocksaftertriggeringthejournalcommitandandwakes
fsync()latencydecreasesby40%whenweuseBarri- upafterthejournalcommitoperationcompletes.
erFSagainstwhenweuseEXT4(Table2).InUFS,the BFS-OD manifests the benefits of BarrierFS. The
fsync() latency decreases by 60% in BarrierFS com- fbarrier() rarely finds updated metadata since it re-
pared against EXT4. UFS experiences more significant turnsquicklyandasaresult,mostfbarrier()callsare
reductioninfsync()latencythantheotherSSDsdo. serviced as fdatabarrier(). fdatabarrier() does
BarrierFS makes the fsync() latency less variable. not block the caller and therefore does not accompany
In supercap-SSD and UFS, the fsync() latencies at anyinvoluntarycontextswitch.
the 99.99th percentile are 30× of the average fsync()
CommandQueueDepth:InBarrierFS,thehostdis-
latency (Table 2). In BarrierFS, the tail latencies at
patches the write requests for D, JD, and JC in tan-
99.99th percentile decrease by 50%, 20%, and 70%
dem. Ideally, there can be as many as three commands
in UFS, plain-SSD, and supercap-SSD, respectively,
in the queue. We observe only up to two commands in
againstEXT4.
the queue in servicing an fsync() (Fig. 12(a)). This
is due to the context switch between the application
UFS plain-SSD supercap-SSD
(%) thread and the commit thread. Writing D and writing
EXT4 BFS EXT4 BFS EXT4 BFS
JD are 160 µsec apart, but it takes 70µsec to service
µ 1.29 0.51 5.95 3.52 0.15 0.09
Median 1.20 0.44 5.43 3.01 0.15 0.09 thewriterequestforD.Infbarrier(),BarrierFSsuc-
99th 4.15 3.51 11.41 8.96 0.16 0.10 cessfully drives the command queue to its full capacity
99.9th 22.83 9.02 16.09 9.30 0.28 0.24 (Fig.12(b)).
99.99th 33.10 17.60 17.26 14.19 4.14 1.35
ThroughputandScalability:Thefilesystemjournal-
Table1:fsync()latencystatistics(msec) ingisamainobstacleagainstbuildinganmanycorescal-
ablesystem[44].Weexaminethethroughputoffilesys-
Context Switches: We examine the number of ap- tem journaling in EXT4 and BarrierFS with a varying
plication level context switches in different journaling numberofCPUcoresina12coremachine.Weusemod-
modes(Fig.11).InEXT4,fsync()wakesupthecaller ified DWSL workload in fxmark [45]; each thread per-
twice:afterDistransferredandafterthejournaltransac- formsa4-Kbyteallocatingwritefollowedbyfsync().
tionismadedurable(EXT4-DR).Thisappliestoallthree Each thread operates on its own file. BarrierFS exhibits
storages. In BarrierFS, the number of context switches much more scalable behavior than EXT4 (Fig. 13). In
in an fsync() varies subject to the storage device. In plain-SSD, BarrierFS exhibits 2× performance against
UFS and supercap SSD, fsync() of BarrierFS wakes EXT4inallnumbersofcores(Fig.13(a)).Insupercap-
USENIX Association 16th USENIX Conference on File and Storage Technologies 221
xtC
fo .oN DQ DQ

<!-- PAGE 13 -->
SSD, the performance saturates with six cores in both 6.4 MobileWorkload:SQLite
EXT4 and BarrierFS. BarrierFS exhibits 1.3× journal-
Weexaminetheperformancesofthelibararybasedem-
ingthroughputagainstEXT4(Fig.13(b)).
bedded DBMS, SQLite, under the durability guarantee
and the ordering guarantee, respectively. We examine
6.3 ServerWorkload
two journal modes, PERSIST and WAL. We use ’Full
We run two workloads: varmail [71] and OLTP- Sync’andtheWALfilesizeissetto1,000pages,bothof
insert [34]. OLTP-insert workload uses MySQL whicharedefaultsettings[58].Inasingleinserttrans-
DBMS[47].varmailisametadata-intensiveworkload. action, SQLite calls fdatasync() four times. Three of
Itisknownfortheheavyfsync()traffic.Therearetotal them are to control the storage order and the last one is
four combinations of the workload and the SSD (plain- formakingtheresultofatransactiondurable.
SSD and supercap-SSD) pair. For each combination, For durability guarantee mode, We replace the first
we examine the benchmark performances for durability three fdatasync()’s with fdatabarrier()’s and
guaranteeandorderingguarantee,respectively.Fordura- leavethelastone.Inmobilestorage,BarrierFSachieves
bility guarantee, we leave the application intact and use 75% performance improvement against EXT4 in de-
twofilesystems,theEXT4andtheBarrierFS(EXT4-DR fault PERSIST journal mode under durability guar-
and BFS-DR). The objective of this experiment is to antee (Fig. 15). In ordering guarantee, we replace
examine the efficiency of fsync() implementations all four fdatasync()’s with fdatabarrier()’s. In
in EXT4 and BarrierFS, respectively. For ordering UFS, SQLite exhibits 2.8× performance gain in BFS-
guarantee, we test three filesystems, OptFS, EXT4 and OD against EXT4-DR. The benefit of eliminating the
BarrierFS. In OptFS and BarrierFS, we use osync() Transfer-and-Flush becomes more dramatic as the stor-
and fdatabarrier() in place of fsync(), respec- age controller employs higher degree of parallelism. In
tively.InEXT4,weusenobarriermountoption.This plain-SSD, SQLite exhibits 73× performance gain in
experiment examines the benefit of Wait-on-Dispatch. BFS-ODagainstEXT4-DR(73vs.5300ins/sec).
Fig.14illustratestheresult. NotesonOptFS:OptFSdoesnotperformwellinour
Let us examine the performances of varmail work- experiment (Fig. 14 and Fig. 15), unlike that in [9]. We
load. In plain-SSD, BFS-DR brings 60% performance findtworeasons.First,thebenefitofdelayedcheckpoint
gain against EXT4-DR in varmail workload. In andselectivedatamodejournalingbecomesmarginalin
supercap-SSD, BFS-DR brings 10% performance gain Flash storage. Second, in Flash storage (i.e. the storage
againstEXT4-DR.Theexperimentalresultofsupercap- with short IO latency) the delayed checkpoint and the
SSD case clearly shows the importance of eliminating selective data mode journaling negatively interact with
the Wait-on-Transfer overhead in controlling the stor- eachotherandbringsubstantialincreaseinthememory
ageorder.ThebenefitofBarrierFSmanifestsitselfwhen pressure. The increased memory pressure severely im-
we relax the durability guarantee. In ordering guaran- pactstheperformanceofosync().Theosync()scans
tee, BarrierFS achieves 80% performance gain against alldirtypagesforthecheckpointatitsbeginning.Selec-
EXT4-OD. Compared to the baseline, EXT4-DR, Bar- tivedatamodejournalinginsertstheupdateddatablocks
rierFS achieves 36× performance (1.0 vs. 35.6 IOPS) to the journal transaction. Delayed checkpoint prohibits
whenweenforceonlyorderingguaranteewithBarrierFS the data blocks in the journal transaction from being
(BFS-OD)inplainSSD. checkpointeduntiltheassociatedADNarrives.Asare-
In MySQL, BFS-OD prevails EXT4-OD by 12%. sult,osync()checkpointsonlyasmallfractionofdirty
Compared to the baseline, EXT4-DR, BarrierFS pageseachtimeitiscalled.Thedirtypagesinthejour-
achieves 43× performance (1.3 vs. 56.0 IOPS) when nal transactions are scanned multiple times before they
we enforce only ordering guarantee with BarrierFS arecheckpointed.Theosync()showsparticularlypoor
(BFS-OD)inplainSSD. performance in OLTP workload (Fig. 14), where most
5
4 EXT4-DR BFS-DR 25 EXT4-DR BFS-DR (X10 3 )EXT4-DR BFS-DR OptFS EXT4-OD BFS-OD
20 60 56.0
3 51.9
15 50
2 10 40 35.8 36.3 33.339.2
01 05 23 00 19.421.1 18.621. 17 8.2 30.3 28.929.3
0 2 4 6 8 10 12 0 2 4 6 8 10 12 10 7.0 7.9
#core #core 0 1.01.6 1.31.3
Varmail OLTP-insert Varmail OLTP-insert
(a) plain-SSD (b) supercap-SSD plain-SSD supercap-SSD
Figure13:fxmark:scalabilityoffilesystemjournaling Figure14:varmail(ops/s)andOLTP-insert(Tx/s)
222 16th USENIX Conference on File and Storage Technologies USENIX Association
)301X(
ces/spo
)301X(
ces/spo

<!-- PAGE 14 -->
EXT4-DR BFS-DR OptFS EXT4-OD BFS-OD nalregionintomultiplepartitionsandallocatescommit-
2 12
tingtransactionsforeachpartition.CCFS[55]allocates
9.1 1.5 1.31.4 9 separate running transactions for individual threads. In
6.5
0 .1 5 0.30.40.60.7 0.60.6 36 0.8 3.5 5.3 0.9 t Th re as ne sfs ey rs -t ae nm d-s F, le ua sc hh mjo eu cr hn aa nl ii sn mg .sessionstillreliesonthe
0 0 0.1 0.3 0.30.3
Anumberoffilesystemsprovideamulti-blockatomic
PERSIST WAL PERSIST WAL
writefeature[18,35,54,68]torelieveapplicationsfrom
(a) UFS (b) plain-SSD
the overhead of logging and journaling. These file sys-
Figure15:SQLitePerformance:ins/sec,100Kinserts
tems internally use the Transfer-and-Flush mechanism
to enforce the storage order in writing the data blocks
updatesaresubjecttodatamodejournaling. andtheassociatedmetadatablocks.Exploitingtheorder-
preserving block device layer, these filesystems can use
6.5 CrashConsistency
Wait-on-Dispatch mechanism to enforce the storage or-
derbetweenthedatablocksandthemetadatablocksand
We test if the BarrierFS recovers correctly against the
canbesavedfromtheTransfer-and-Flushoverhead.
unexpected system failure. We use CrashMonkey for
the test [40]. We modify CrashMonkey to understand

## 8 Conclusion
the barrier write so that the CrashMonkey can prop-
erly delimit an epoch when it encounters a barrier
TheFlashstorageprovidesthecachebarriercommandto
write.Weruntwoworkloads;rename root to suband
allow the host to control the persist order. HDD cannot
create delete. For durability guarantee (fsync()),
provide this feature. It is time for designing the new IO
BarrierFS passes all 1,000 test cases as EXT4 does in
stack for the Flash storage that is free from the unnec-
both workloads. For ordering guarantee (fsync() in
essary constraint inherited from the old legacy that the
EXT4-OD and fbarrier() in BarrierFS), BarrierFS
host cannot control the persist order. We built a barrier-
passes all 1,000 test cases whereas EXT4-OD fails in
enabled IO stack based upon the foundation that the
some cases. This is not surprising since EXT4 with
host can control the persist order. In the barrier-enabled
nobarrieroptionguaranteesneitherthetransferorders
IOstack,thehostcandispensewithTransfer-and-Flush
northepersistordersincommittingthefilesystemjour-
overhead in controlling the storage order and can suc-
naltransaction.
cessfully saturate the underlying Flash storage. We like
to conclude this work with two key observations. First,
Scenario - EXT4-DR BFS-DR EXT4-OD BFS-OD
clean 1000 1000 547 1000 the “cache barrier” command is a necessity rather than
A fixed 0 0 0 0 a luxury. It should be supported in all Flash storage
failed 0 0 453 0
clean 1000 1000 109 1000 products ranging from the mobile storage to the high-
B fixed 0 0 891 0 performance Flash storage with supercap. Second, the
failed 0 0 0 0
block device layer should be designed to eliminate the
Table 2: Crash Consistency Test of EXT4 and Barri- DMAtransferoverheadincontrollingthestorageorder.
erFS, Scenario A: rename root to sub, Scenario B: As the Flash storage becomes quicker, the relative cost
create delete of tardy “Wait-on-Transfer” will become more substan-
tial.TosaturatetheFlashstorage,thehostshouldbeable
7 RelatedWork to control the transfer order without interleaving the re-
questswithDMAtransfer.
Featherstitch [20] proposes a programming model to
We hope that this work provides a useful foundation
specify the set of requests that can be scheduled to-
indesigninganewIOstackfortheFlashstorage3.
gether, patchgroup, and the ordering dependency be-
tween them, pg depend(). While xsyncfs [49] miti-
9 Acknowledgement
gatestheoverheadoffsync(),itneedstomaintaincom-
plexcausaldependenciesamongbufferedupdates.NoFS We would like to thank our shepherd Vijay Chi-
(no order file system) [10] introduces “backpointer” to dambaram and the anonymous reviewers for their valu-
eliminate the Transfer-and-Flush based ordering in the able feedback. We also would like to thank Jayashree
filesystem.Itdoesnotsupporttransaction. Mohan for her help in CrashMonkey. This work is
A few works proposed to use multiple running trans- funded by Basic Research Lab Program (NRF, No.
actions or multiple committing transactions to circum- 2017R1A4A1015498),theBK21plus(NRF),ICTR&D
venttheTransfer-and-Flushoverheadinfilesystemjour- program(IITP,R7117-16-0232)andSamsungElec.
naling[38,29,55].IceFS[38]allocatesseparaterunning 3ThesourcecodeforbarrierenabledIOstackisavailableathttps:
transactionforeachcontainer.SpanFS[29]splitsajour- //github.com/ESOS-Lab/barrieriostack.
USENIX Association 16th USENIX Conference on File and Storage Technologies 223
) 3 01X(
s/xT
)3 01X(
s/xT

<!-- PAGE 15 -->
References [15] CORBET, J. Barriersandjournalingfilesystems. http:
//lwn.net/Articles/283161/,August2010.
[1] emmc5.1solutioninskhynix.https://www.skhynix.
[16] CORBET, J. Theendofblockbarriers. https://lwn.
com/kor/product/nandEMMC.jsp.
net/Articles/400541/,August2010.
[2] Toshiba expands line-up of e-mmc version 5.1 com-
[17] CUI, H., CIPAR, J., HO, Q., KIM, J. K., LEE, S., KU-
pliant embedded nand flash memory modules. http:
MAR,A.,WEI,J.,DAI,W.,GANGER,G.R.,GIBBONS,
//toshiba.semicon-storage.com/us/company/
P. B., ET AL. Exploiting bounded staleness to speed
taec/news/2015/03/memory-20150323-1.html.
up big data analytics. In Proc. of USENIX ATC 2014
[3] AXBOE,J.LinuxblockIOpresentandfuture.InProc.of (Philadelihia,PA,USA,Jun2014).
OttawaLinuxSymposium(Ottawa,Ontario,Canada,Jul
[18] DABEK,F.,KAASHOEK,M.F.,KARGER,D.,MORRIS,
2004).
R.,ANDSTOICA,I.Wide-areaCooperativeStoragewith
[4] BEST, S. JFSOverview. http://jfs.sourceforge. CFS. InProc.ofACMSOSP2001(Banff,Canada,Oct
net/project/pub/jfs.pdf,2000. 2001).
[5] CHANG, Y.-M., CHANG, Y.-H., KUO, T.-W., LI, Y.- [19] DEES, B. Native command queuing-advanced perfor-
C., AND LI, H.-P. Achieving SLC Performance with manceindesktopstorage. IEEEPotentialsMagazine24,
MLCFlashMemory. InProc.ofDAC2015(SanFran- 4(2005),4–7.
cisco,CA,USA,2015).
[20] FROST, C., MAMMARELLA, M., KOHLER, E., DE LOS
[6] CHEN, F., LEE, R., AND ZHANG, X. Essential roles REYES, A., HOVSEPIAN, S., MATSUOKA, A., AND
ofexploitinginternalparallelismofflashmemorybased ZHANG, L. GeneralizedFileSystemDependencies. In
solidstatedrivesinhigh-speeddataprocessing. InProc. Proc. of ACM SOSP 2007 (Stevenson, WA, USA, Oct
ofIEEEHPCA2011(SanAntonio,TX,USA,Feb2011).
2007).
[7] CHEN, Q., LIANG, L., XIA, Y., CHEN, H., AND KIM, [21] GIM, J., AND WON, Y. Extractandinferquickly:Ob-
H. Mitigatingsyncamplificationforcopy-on-writevir- tainingsectorgeometryofmodernharddiskdrives.ACM
tualdisk. InProc.ofUSENIXFAST2016 (SantaClara, TransactionsonStorage(TOS)6,2(2010).
CA,2016),pp.241–247.
[22] GRUPP, L. M., DAVIS, J. D., AND SWANSON, S. The
[8] CHIDAMBARAM, V. Orderless and Eventually
bleakfutureofnandflashmemory. InProc.ofUSENIX
Durable File Systems. PhD thesis, UNIVIRSITY OF
FAST2012(Berkeley,CA,USA,2012).
WISCONSIN–MADISON,2015.
[23] GUO, J., YANG, J., ZHANG, Y., AND CHEN, Y. Low
[9] CHIDAMBARAM,V.,PILLAI,T.S.,ARPACI-DUSSEAU,
cost power failure protection for mlc nand flash storage
A.C.,ANDARPACI-DUSSEAU,R.H. OptimisticCrash
systemswithpram/dramhybridbuffer. InProc.ofDATE
Consistency. In Proc. of ACM SOSP 2013 (Farming-
2013(AlpexpoGrenoble,France,2013),pp.859–864.
ton, PA, USA, Nov 2013). https://github.com/
utsaslab/optfs.
[24] HELLWIG, C. Patchwork block: update documentation
forreq flush/req fua. https://patchwork.kernel.
[10] CHIDAMBARAM,V.,SHARMA,T.,ARPACI-DUSSEAU,
org/patch/134161/.
A. C., AND ARPACI-DUSSEAU, R. H. Consistency
WithoutOrdering. InProc.ofUSENIXFAST2012(San [25] HELM, M., PARK, J.-K., GHALAM, A., GUO, J., WAN
Jose,CA,USA,Feb2012).
HA, C., HU, C., KIM, H., KAVALIPURAPU, K., LEE,
E., MOHAMMADZADEH, A., ET AL. 19.1 A 128Gb
[11] CHO, Y. S., PARK, I. H., YOON, S. Y., LEE, N. H.,
MLC NAND-Flash device using 16nm planar cell. In
JOO, S. H., SONG, K.-W., CHOI, K., HAN, J.-M.,
Proc.ofIEEEISSCC2014(SanFrancisco,CA,USA,Feb
KYUNG, K. H., AND JUN, Y.-H. Adaptivemulti-pulse 2014).
programschemebasedontunnelingspeedclassification
for next generation multi-bit/cell NAND flash. IEEE [26] JEONG, S., LEE, K., LEE, S., SON, S., AND WON, Y.
I/O Stack Optimization for Smartphones. In Proc. of
JournalofSolid-StateCircuits(JSSC)48,4(2013),948–
USENIXATC2013(SanJose,CA,USA,Jun2013).
959.
[27] JESD220C,J.S. UniversalFlashStorage(UFS)Version
[12] CIPAR, J., GANGER, G., KEETON, K., MORREY III,
2.1.
C. B., SOULES, C. A., AND VEITCH, A. LazyBase:
tradingfreshnessforperformanceinascalabledatabase. [28] JESD84-B51, J. S. Embedded Multi-Media
InProc.ofACMEuroSys2012(Bern,Switzerland,Apr Card(eMMC)ElectricalStandard(5.1).
2012). [29] KANG, J., ZHANG, B., WO, T., YU, W., DU, L., MA,
[13] COBB, D., AND HUFFMAN, A. NVM express and the S., AND HUAI, J. SpanFS: A Scalable File System on
PCIexpressSSDRevolution. InProc.ofIntelDeveloper Fast Storage Devices. In Proc. of USENIX ATC 2015
Forum(SanFrancisco,CA,USA,2012). (SantaClara,CA,USA,Jul2015).
[14] CONDIT, J., NIGHTINGALE, E. B., FROST, C., IPEK, [30] KANG, W.-H., LEE, S.-W., MOON, B., OH, G.-H.,
E.,LEE,B.,BURGER,D.,ANDCOETZEE,D.BetterI/O AND MIN, C. X-FTL: Transactional FTL for SQLite
throughbyte-addressable,persistentmemory. InProc.of Databases. InProc.ofACMSIGMOD2013(NewYork,
ACMSOSP2009(BigSky,MT,USA,Oct2009). NY,USA,Jun2013).
224 16th USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 16 -->
[31] KESAVAN,R.,SINGH,R.,GRUSECKI,T.,ANDPATEL, [44] MIN,C.,KASHYAP,S.,MAASS,S.,ANDKIM,T. Un-
Y. Algorithmsanddatastructuresforefficientfreespace derstanding Manycore Scalability of File Systems. In
reclamation in wafl. In Proc. of USENIX FAST 2017 Proc. of USENIX ATC 2016 (Denver, CO, USA, Jun
(SantaClara,CA,2017),USENIXAssociation,pp.1–14. 2016).
[32] KIM, H.-J., AND KIM, J.-S. Tuning the ext4 filesys- [45] MIN,C.,KASHYAP,S.,MAASS,S.,ANDKIM,T. Un-
temperformanceforandroid-basedsmartphones.InProc. derstanding manycore scalability of file systems. In
of ICFCE 2011 (2011), S. Sambath and E. Zhu, Eds., Proc.ofUSENIXATC2016(Denver,CO,2016),pp.71–
vol.133ofAdvancesinIntelligentandSoftComputing, 85.
Springer,pp.745–752.
[46] MOHAN, C., HADERLE, D., LINDSAY, B., PIRAHESH,
[33] KIM, Y. Anempiricalstudyofredundantarrayofinde-
H., AND SCHWARZ, P. ARIES: a transaction recov-
pendentsolid-statedrives(RAIS).SpringerClusterCom-
ery method supporting fine-granularity locking and par-
puting18,2(2015),963–977.
tialrollbacksusingwrite-aheadlogging. ACMTransac-
[34] KOPYTOV, A. SysBench manual. http: tionsonDatabaseSystems(TODS)17,1(1992),94–162.
//imysql.com/wp-content/uploads/2014/10/
sysbench-manual.pdf,2004.
[47] MYSQL,A.Mysql5.1referencemanual.SunMicrosys-
tems(2007).
[35] LEE, C., SIM, D., HWANG, J., AND CHO, S. F2FS:A
NewFileSystemforFlashStorage. InProc.ofUSENIX [48] NARAYANAN,D.,DONNELLY,A.,ANDROWSTRON,A.
FAST2015(SantaClara,CA,USA,Feb2015). WriteOff-loading:PracticalPowerManagementforEn-
terpriseStorage. ACMTransactionsonStorage(TOS)4,
[36] LEE, S., LEE, J.-Y., PARK, I.-H., PARK, J., YUN, S.-
3(2008),10:1–10:23.
W., KIM, M.-S., LEE, J.-H., KIM, M., LEE, K., KIM,
T.,ETAL. 7.5A128Gb2b/cellNANDflashmemoryin [49] NIGHTINGALE, E. B., VEERARAGHAVAN, K., CHEN,
14nm technology with tPROG=640us and 800MB/s I/O P. M., AND FLINN, J. Rethink the Sync. In Proc. of
rate. InProc.ofIEEEISSCC2016(SanFrancisco,CA, USENIXOSDI2006(Seattle,WA,USA,Nov2006).
USA,Feb2016).
[50] OKUN,M.,ANDBARAK,A. Atomicwritesfordatain-
[37] LEE, W., LEE, K., SON, H., KIM, W.-H., NAM, B., tegrityandconsistencyinsharedstoragedevicesforclus-
ANDWON,Y.WALDIO:eliminatingthefilesystemjour- ters.InProc.ofICA3PP2002(Beijing,China,Oct2002).
nalinginresolvingthejournalingofjournalanomaly. In
Proc.ofUSENIXATC2015(SantaClara,CA,USA,Jul [51] OU, J., SHU, J., AND LU, Y. A high performance file
2015). systemfornon-volatilemainmemory. InProc.ofACM
EuroSys2016(London,UK,Apr2016).
[38] LU, L., ZHANG, Y., DO, T., AL-KISWANY, S.,
ARPACI-DUSSEAU, A. C., AND ARPACI-DUSSEAU, [52] OUYANG,X.,NELLANS,D.,WIPFEL,R.,FLYNN,D.,
R. H. Physical Disentanglement in a Container-Based AND PANDA, D. K. BeyondblockI/O:Rethinkingtra-
File System. In Proc. of USENIX OSDI 2014 (Broom- ditionalstorageprimitives. InProc.ofIEEEHPCA2011
field,CO,USA,Oct2014). (SanAntonio,TX,USA,Feb2011).
[39] LU, Y., SHU, J., GUO, J., LI, S., AND MUTLU, O. [53] PALANCA, S., FISCHER, S. A., MAIYURAN, S., AND
Lighttx:Alightweighttransactionaldesigninflash-based QAWAMI, S. Mfenceandlfencemicro-architecturalim-
ssds to support flexible transactions. In Proc. of IEEE plementationmethodandsystem,July52016.USPatent
ICCD2013. 9,383,998.
[40] MARTINEZ, A., AND CHIDAMBARAM, V. Crashmon- [54] PARK, S., KELLY, T., AND SHEN, K. Failure-atomic
key:Aframeworktoautomaticallytestfile-systemcrash
Msync():ASimpleandEfficientMechanismforPreserv-
consistency. In 9th USENIX Workshop on Hot Top-
ingtheIntegrityofDurableData. InProc.ofACMEu-
ics in Storage and File Systems (HotStorage 17) (Santa
roSys2013(Prague,CzechRepublic,Apr2013).
Clara, CA, 2017). https://github.com/utsaslab/
crashmonkey. [55] PILLAI, T. S., ALAGAPPAN, R., LU, L., CHI-
DAMBARAM, V., ARPACI-DUSSEAU, A. C., AND
[41] MATHUR,A.,CAO,M.,BHATTACHARYA,S.,DILGER,
ARPACI-DUSSEAU,R.H.Applicationcrashconsistency
A.,TOMAS,A.,ANDVIVIER,L. Thenewext4filesys-
and performance with ccfs. In Proc.of USENIX FAST
tem: current status and future plans. In Proc. of Linux
2017(SantaClara,CA,2017),pp.181–196.
symposium2007(Ottawa,Ontario,Canada,Jun2007).
[42] MCKUSICK, M. K., GANGER, G. R., ET AL. SoftUp- [56] PRABHAKARAN, V., BAIRAVASUNDARAM, L. N.,
dates: A Technique for Eliminating Most Synchronous AGRAWAL, N., GUNAWI, H. S., ARPACI-DUSSEAU,
WritesintheFastFilesystem. InProc.ofUSENIXATC A. C., AND ARPACI-DUSSEAU, R. H. IRONFileSys-
1999(Monterey,CA,USA,Jun1999). tems. InProc.ofACMSOSP2005(Brighton,UK,Oct
2005).
[43] MIN, C., KANG, W.-H., KIM, T., LEE, S.-W., AND
EOM, Y. I. Lightweight application-level crash consis- [57] PRABHAKARAN, V., RODEHEFFER, T. L., AND ZHOU,
tencyontransactionalflashstorage. InProc.ofUSENIX L. Transactionalflash. InProc.ofUSENIXOSDI2008
ATC2015(SantaClara,CA,USA,Jul2015). (Berkeley,CA,USA,2008),pp.147–160.
USENIX Association 16th USENIX Conference on File and Storage Technologies 225

<!-- PAGE 17 -->
[58] PUROHITH, D., MOHAN, J., AND CHIDAMBARAM, V. [71] WILSON,A. ThenewandimprovedFileBench. InProc.
Thedangersandcomplexitiesofsqlitebenchmarking. In ofUSENIXFAST2008(SanJose,CA,USA,Feb2008).
Proceedingsofthe8thAsia-PacificWorkshoponSystems
[72] XU, Q., SIYAMWALA, H., GHOSH, M., SURI, T.,
(NewYork,NY,USA,2017),APSys’17,ACM,pp.3:1–
AWASTHI, M., GUZ, Z., SHAYESTEH, A., AND BAL-
3:6.
AKRISHNAN, V. PerformanceAnalysisofNVMeSSDs
[59] REV, H. SCSI Commands Reference Manual. andTheirImplicationonRealWorldDatabases. InProc.
http://www.seagate.com/files/staticfiles/ ofACMSYSTOR2015(Haifa,Israel,May2015).
support/docs/manual/Interface%20manuals/
[73] Y. PARK, S., SEO, E., SHIN, J. Y., MAENG, S., AND
100293068h.pdf/,Jul2014. Seagate.
LEE, J. Exploiting Internal Parallelism of Flash-based
[60] RODEH, O., BACIK, J., AND MASON, C. Btrfs: The SSDs. IEEE Computer Architecture Letters(CAL) 9, 1
linux b-tree filesystem. ACM Transactions on Storage (2010),9–12.
(TOS)9,3(2013). [74] ZHANG, C., WANG, Y., WANG, T., CHEN, R., LIU,
[61] ROSENBLUM,M.,ANDOUSTERHOUT,J.K.Thedesign D., AND SHAO, Z. Deterministic crash recovery
andimplementationofalog-structuredfilesystem. ACM for NAND flash based storage systems. In Proc. of
Transactions on Computer Systems (TOCS) 10, 1 (Feb. ACM/EDAC/IEEEDAC2014(SanFrancisco,CA,USA,
1992),26–52. Jun2014).
[62] SEHGAL, P., TARASOV, V., AND ZADOK, E. Evaluat-
ingPerformanceandEnergyinFileSystemServerWork-
loads. In Proc. of USENIX FAST 2010 (San Jose, CA,
USA,Feb2010).
[63] SELTZER,M.I.,GANGER,G.R.,MCKUSICK,M.K.,
SMITH,K.A.,SOULES,C.A.,ANDSTEIN,C.A.Jour-
naling Versus Soft Updates: Asynchronous Meta-data
ProtectioninFileSystems.InProc.ofUSENIXATC2000
(SanDiego,CA,USA,Jun2000).
[64] SHILAMKAR, G. Journal Checksums. http:
//wiki.old.lustre.org/images/4/44/Journal-\
checksums.pdf,May2007.
[65] SWEENEY, A., DOUCETTE, D., HU, W., ANDERSON,
C., NISHIMOTO, M., AND PECK, G. Scalabilityinthe
xfsfilesystem.InProc.ofUSENIXATC1996(Berkeley,
CA,USA,1996).
[66] TS’O, T. Using Cache barrier in liue of REQ FLUSH.
http://www.spinics.net/lists/linux-ext4/
msg49018.html,September2015.
[67] TWEEDIE, S. C. Journalingthelinuxext2fsfilesystem.
InProc.ofTheFourthAnnualLinuxExpo(Durham,NC,
USA,May1998).
[68] VERMA, R., MENDEZ, A. A., PARK, S., MANNAR-
SWAMY, S., KELLY, T., AND MORREY, C. Failure-
AtomicUpdatesofApplicationDatainaLinuxFileSys-
tem. InProc.ofUSENIXFAST2015(SantaClara,CA,
USA,Feb2015).
[69] WANG, Y., KAPRITSOS, M., REN, Z., MAHAJAN, P.,
KIRUBANANDAM, J., ALVISI, L., AND DAHLIN, M.
Robustnessinthesalusscalableblockstore. InProceed-
ingsofthe10thUSENIXConferenceonNetworkedSys-
tems Design and Implementation (Berkeley, CA, USA,
2013),nsdi’13,USENIXAssociation,pp.357–370.
[70] WEISS,Z.,SUBRAMANIAN,S.,SUNDARARAMAN,S.,
TALAGALA, N., ARPACI-DUSSEAU, A., AND ARPACI-
DUSSEAU,R.ANViL:AdvancedVirtualizationforMod-
ernNon-VolatileMemoryDevices. InProc.ofUSENIX
FAST2015(SantaClara,CA,USA,Feb2015).
226 16th USENIX Conference on File and Storage Technologies USENIX Association