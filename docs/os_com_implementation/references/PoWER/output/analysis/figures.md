# Figures & Tables

### Figure 1 (Page 10) ![fig-01](figures/fig-01.png)

**Caption:** illustratesthisforthecasewhere
0 0 1 0 1
westartinstep 1 withD asthevalidversion. Instep 2
0

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
pub open spec fn maybe_corrupted(self, bytes: Seq<u8>, true_bytes: Seq<u8>, addrs: Seq<int>) -> bool {
1
&&& bytes.len() == true_bytes.len() == addrs.len()
2
&&& forall |i: int| 0 <= i < bytes.len()
3
==> exists |mask: u8| bytes[i] == (true_bytes[i] ^ (mask & self.corruption[addrs[i]]))
4
}
5
pub exec fn read(&self, addr: u64, num_bytes: u64) -> (bytes: Vec<u8>)
6
requires self.inv(), addr + num_bytes <= self@.len(),
7
ensures ({
8
let true_bytes = self@.read_state.subrange(addr as int, addr + num_bytes);
9
let addrs = Seq::<int>::new(true_bytes.len(), |i: int| i+addr);
10
self.constants().maybe_corrupted(bytes@, true_bytes, addrs) })
11
Listing6:Readmethodspecificationdescribingpossiblecorruptionofreturnedbytes
mutabledatastructureD.Reservespaceforan8-byteCDB
1 2 3
CDB CDB CDB
andtwoversionsofDplustheirCRCs.TheCDBindicates
CRC(0) CRC(0) CRC(1) whichversionisconsideredvalidatrecoverytime.Toupdate,
tentatively write a new version and its CRC to the invalid
CRC(D) ??? CRC(D) CRC(D) CRC(D) CRC(D) location,thenflush,thenuseacommittingwritetoflipthe
0 0 1 0 1
D ??? D D D D CDB,thenflush.Figure1illustratesthisforthecasewhere
0 0 1 0 1
westartinstep 1 withD asthevalidversion. Instep 2
0
Figure1:OnewaytouseaCDBtoatomicallyupdateadata
we write the new version to D and its CRC to CRC(D ),
1 1
structureanditsCRC
then flush. In step 3 we update the CDB to CRC(1) then
flush.Forthenextupdate(notshowninthefigure),wewill
gotheotherway:storethenewversionandCRCinD and
copies(a

</details>

---

### Figure 1 (Page 10) ![fig-01](figures/fig-01.png)

**Caption:** OnewaytouseaCDBtoatomicallyupdateadata
we write the new version to D and its CRC to CRC(D ),
1 1
structureanditsCRC
then flush. In step 3 we update the CDB to CRC(1) then
flush.Forthenextupdate(notshowninthefigure),wewill
gotheotherway:storethenewversionandCRCinD and
copies(aprimaryandareplica)ofeachpersistentdatastruc- 0
CRC(D ),thenflush,thenupdatetheCDBtoCRC(0).
ture,eachwithitsownCRC.Toupdatethedatastructure,it 0
updatestheprimary,thenflushes,thenupdatesthereplica.On WefindtheCDBtobeausefulprimitive,anduseitinsev-
recovery,ituseswhichevercopyhasamatchingCRC,prefer- eralplacesinCAPYBARAKVandCAPYBARANStofacilitate
ringtheprimary.However,CRCalgorithmsaredesignedto atomicupdates.Forinstance,weuseitinCAPYBARANSto
defendagainstmediacorruptionintheformofapositiveand atomicallyupdatethecounterandlasthash,usingthestepsin
boundednumberofbitflips,nottodistinguishbetweendif- Figure1.Toourknowledge,oursisthefirstproven-correctal-
ferentuser-levelvalues.CRCcollisionsbetweensuchvalues, gorithmforatomicupdatesonPMwithcorruptiondetection.
whichcandifferarbitrarily,areplausible(andindeedlikely
inscenarioswhereadversariescanmanipulatevalues).
5 Verifiedsystems
Forexample,supposewebeginupdatingadatastructure
withvalueD toD .Tick-TockwritesD andCRC(D )to
0 1 1 1
Todemonstrateoursupportformultipleverificationtools,we
theprimary;supposeacrashoccursafterD becomesdurable
1
butbeforeCRC(D )becomesdurable,sotheprimaryCRC
implementCAPYBARAKV,thefirstverifiedPMkey-value
1
remains CRC(D ). Also suppose thatthe storedversion of
(KV) store,in Verus and CAPYBARANS,the first verified
0
D is corrupted into D′ and that, by chance, CRC(D ) = persistentnotaryservice,inDafny.
1 1 0
CRC(D′).Tick-Tock’sprimaryCRCcheckwillpassandit
1
willnotdetectthecorruption.Thisisplausibleinbothourand
5.1 CAPYBARAKV
VeriBetrKV’smodels,sinceD′ andD mayhaveanarbitrary
1 0
numberofbitdifferences. CAPYBARAKVisanembeddedPMkey-valuestorewithver-
Toaddressthischallenge,weproposethefollowingnew ifiedfunctionalcorrectness,crashconsistency,andcorruption
primitivethatenablesatomicupdatesonPM.Thecorruption- detection.Itmapskeystovalues,whereeachvalueconsists
detectingBoolean(CDB)isan8-byteintegerthatcanonly ofanitemandalistofelements.Itisparameterizedbykey,
takeontwospecificvalues,onerepresentingfalseandone item,andlist-elementtypes,witheachofthesetypeshavinga
representingtrue.Thesetwovaluesshouldbechosencare- fixedsize.Itsupportsstandardcreate,read,update,anddelete
fullysuchthatneitherislikelytobecorruptedintotheother; operationsonkey-itempairs,aswellasoperationsthatup-
weuseCRC(0)andCRC(1).SinceaCDBis8bytes,itcan datethelistassociatedwithakey.Theselistoperationscan
bewrittentoPMatomicallywithrespecttocrashes. Since appendanelement,trimagivennumberofelementsfromthe
its valid values are statically known,it can be checked for front,orupdatetheelementatagivenindex.CAPYBARAKV
corruptionwithoutneedingtomaintainaseparateCRC. supportscrash-atomictransactionsinwhichoperationsare
HereisonewaytouseaCDBtoimplementanatomically visibleimmediatelybutnotdurableuntilcommitted.
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 847

<!-- PAGE 11 -->
Trait Description Generatedcode
PmSafe Ensuressafetyofcopyingtostorage Nomethods;trivialPmSafetraitboundsonfieldtypes
PmSized Ensuressizeknownatverificationtime Specandexecsize_ofandalign_ofmethods,andstaticasser-
tionsthattheiroutputmatchescompiler-generatedtypelayout
Clone Implementsexplicitcopymethod Specificationthatcopyequalsoriginal
PartialEq Implementsequalityoperator SpecificationthatoperatorisconsistentwithVerusequality

<details>
<summary>Surrounding context</summary>

<!-- PAGE 10 -->
pub open spec fn maybe_corrupted(self, bytes: Seq<u8>, true_bytes: Seq<u8>, addrs: Seq<int>) -> bool {
1
&&& bytes.len() == true_bytes.len() == addrs.len()
2
&&& forall |i: int| 0 <= i < bytes.len()
3
==> exists |mask: u8| bytes[i] == (true_bytes[i] ^ (mask & self.corruption[addrs[i]]))
4
}
5
pub exec fn read(&self, addr: u64, num_bytes: u64) -> (bytes: Vec<u8>)
6
requires self.inv(), addr + num_bytes <= self@.len(),
7
ensures ({
8
let true_bytes = self@.read_state.subrange(addr as int, addr + num_bytes);
9
let addrs = Seq::<int>::new(true_bytes.len(), |i: int| i+addr);
10
self.constants().maybe_corrupted(bytes@, true_bytes, addrs) })
11
Listing6:Readmethodspecificationdescribingpossiblecorruptionofreturnedbytes
mutabledatastructureD.Reservespaceforan8-byteCDB
1 2 3
CDB CDB CDB
andtwoversionsofDplustheirCRCs.TheCDBindicates
CRC(0) CRC(0) CRC(1) whichversionisconsideredvalidatrecoverytime.Toupdate,
tentatively write a new version and its CRC to the invalid
CRC(D) ??? CRC(D) CRC(D) CRC(D) CRC(D) location,thenflush,thenuseacommittingwritetoflipthe
0 0 1 0 1
D ??? D D D D CDB,thenflush.Figure1illustratesthisforthecasewhere
0 0 1 0 1
westartinstep 1 withD asthevalidversion. Instep 2
0
Figure1:OnewaytouseaCDBtoatomicallyupdateadata
we write the new version to D and its CRC to CRC(D ),
1 1
structureanditsCRC
then flush. In step 3 we update the CDB to CRC(1) then
flush.Forthenextupdate(notshowninthefigure),wewill
gotheotherway:storethenewversionandCRCinD and
copies(a

</details>

---

### Figure 2 (Page 13) ![fig-02](figures/fig-02.png)

**Caption:** (a)givestheaveragelatencyof
Thissectionaddressesthefollowingquestions:Howmuchef-
variousoperationsonitemsinthefourevaluatedKVstores
fortdoesittaketobuildandverifyanewsystemwithPoWER
withbothsequentialandrandomaccesspatterns.Figure2(b)
(§6.1)? How does CAPYBARAKV compare to similar,but
givestheaveragelatencyofoperationsonlistsinpmem-Redis
unverified,PMkey-valuestores(§6.2)?
andCAPYBARAKV;theothersystemsdonotsupportlists.
Each experiment uses 25M records with 64-byte keys,
6.1 Verificationeffort 1KiBvalues,and8-bytelistelements.Thelist“append”ex-
periment appends a total of 16 list elements to all records,

<details>
<summary>Surrounding context</summary>

<!-- PAGE 13 -->
Trusted Spec+Proof Impl ofbothverificationexpertsandnewcomers.WebuiltCAPY-
BARANSwhenCAPYBARAKVwasmostlycomplete,soits
CAPYBARAKV
developmentbenefittedfromlessonslearnedwhenbuilding
PoWERframework 1698 1079 138
CAPYBARAKV.Ittooklessthanoneperson-hourtoportthe
pmcopycrate 964 0 0
PMspecificationtoDafny,aboutonehourtoportthelibrary
Journal 0 2234 611
supportingreasoningabouttentativeandcommittingwrites,
Concurrencylayer 1142 473 620
andaboutninehourstoimplementandverifyCAPYBARANS
Shardinglayer 395 265 332
inDafnyafterwritingitsspecificationandC#wrapper.
KVstore 1045 10204 3830
Verification time. On one of our development machines
Total 5244 14255 5531
(Linuxv6.9.3,IntelCorei7-11850HCPU,8physicalcores,
CAPYBARANS
32GBmemory),ittakes54secondstoverifyCAPYBARAKV
PoWERframework 266 118 4
with1threadand23secondswith8threads.Ittakes12sec-
Notaryserver 148 555 274
ondstoverifyCAPYBARANSwith1thread;Dafnydoesnot
Total 414 673 278
supportmulti-threadedverification.
Table2:Linesofcodeineachverifiedsystem
6.2 CAPYBARAKV performance
Second,our model considers states including those that
WeevaluateCAPYBARAKVagainstthreeunverifiedPMkey-
value stores: pmem-Redis [28],pmem-RocksDB [29],and
areonlyreachablebyreordering8-bytechunksonthesame
cacheline.CurrentIntelsystemsguaranteethatsuchupdates
Viper[3].CAPYBARAKVisthefirstverifiedPMKVstore,so
wecannotcomparetopriorverifiedsystems.VeriBetrKV[21],
will not be reordered by hardware, making some of these
themostsimilarverifiedsystem,i

</details>

---

### Figure 2 (Page 14) ![fig-02](figures/fig-02.png)

**Caption:** Averageoperationlatencyinmicroseconds.Notethelogscale.Errorbarsshow95%confidenceintervals.
pmem-Redis pmem-RocksDB Viper CapybaraKV
35 35
30 30
25 25
20 20
15 15
10 10
5 5
1 1
LoadARunA RunB RunC RunDLoadE RunF LoadXRunX LoadARunA RunB RunC RunDLoadE RunF LoadXRunX
(a) 1 thread (b) 16 threads

<details>
<summary>Surrounding context</summary>

<!-- PAGE 14 -->
pmem-Redis pmem-RocksDB Viper CapybaraKV
102
101
101
10−1
100
Seq Seq Seq Seq Rand Rand Rand Rand Append Len Read list Trim
put get update delete put get update delete (b) List operations
(a) Item operations
Figure2:Averageoperationlatencyinmicroseconds.Notethelogscale.Errorbarsshow95%confidenceintervals.
pmem-Redis pmem-RocksDB Viper CapybaraKV
35 35
30 30
25 25
20 20
15 15
10 10
5 5
1 1
LoadARunA RunB RunC RunDLoadE RunF LoadXRunX LoadARunA RunB RunC RunDLoadE RunF LoadXRunX
(a) 1 thread (b) 16 threads
Figure3:YCSBthroughputrelativetopmem-Redis.Numbersabovepmem-Redisbarsshowabsolutethroughputinkops/s.
complicatedin-memoryMemTableandcachestructures.Key
LoadA RunB RunD LoadX RunY
lookupsinpmem-RocksDBinvolvesearchingtheMemTable RunA RunC RunF RunX RunZ
andpotentiallymultipledurablefiles.
CAPYBARAKV’srandomgetlatencyisapproximately2× 3
its sequential get latency in this microbenchmark because
2 sequential loads are faster than random loads on Optane
PM[31].Thesequentialgetworkloadrunsonrecordsthat 1
wereinsertedsequentially,whereasrandomgetaccesseskeys
thatwereinsertedinadifferentrandomorder. 1 2 4 8 16
Thread count
Battery-backedDRAM.WealsoevaluateCAPYBARAKV
inatestingenvironmentinAzureStoragerunningWindows Figure 4: Sharded CAPYBARAKV YCSB throughputwith
with20GiBbattery-backedDRAM.Werunthemicrobench- differentthreadcounts
marks shown in Figure 2(a) on CAPYBARAKV in this en-
erage throughput of each system using one thread relative
vironment and find that op

</details>

---

### Figure 3 (Page 14) ![fig-03](figures/fig-03.png)

**Caption:** YCSBthroughputrelativetopmem-Redis.Numbersabovepmem-Redisbarsshowabsolutethroughputinkops/s.
complicatedin-memoryMemTableandcachestructures.Key
LoadA RunB RunD LoadX RunY
lookupsinpmem-RocksDBinvolvesearchingtheMemTable RunA RunC RunF RunX RunZ
andpotentiallymultipledurablefiles.
CAPYBARAKV’srandomgetlatencyisapproximately2× 3
its sequential get latency in this microbenchmark because
2 sequential loads are faster than random loads on Optane
PM[31].Thesequentialgetworkloadrunsonrecordsthat 1
wereinsertedsequentially,whereasrandomgetaccesseskeys
thatwereinsertedinadifferentrandomorder. 1 2 4 8 16
Thread count
Battery-backedDRAM.WealsoevaluateCAPYBARAKV
inatestingenvironmentinAzureStoragerunningWindows Figure 4: Sharded CAPYBARAKV YCSB throughputwith
with20GiBbattery-backedDRAM.Werunthemicrobench- differentthreadcounts
marks shown in Figure 2(a) on CAPYBARAKV in this en-
erage throughput of each system using one thread relative
vironment and find that operations are up to 2× faster on
to pmem-Redis. CAPYBARAKV significantly outperforms
battery-backedDRAMandfollowsimilarperformancepat-
pmem-Redisandpmem-RocksDBandachievessimilarper-
terns. We are unable to evaluate the other systems in this
formance to Viperon these workloads. Pmem-Redis is un-
environmentastheydonotsupportWindows.
abletoachievehighthroughputontheseoperationsdueto
Macrobenchmark:YCSB.Wealsomeasureeachsystem’s itshighper-operationlatency.Multiplefactorscontributeto
performance on several workloads from the widely-used pmem-RocksDB’slowerperformance:backgroundthreads
YCSBbenchmarksuite[10].CAPYBARAKVandViperdo performingLSMtreecompactionslowdownclientthreads;
not currently support range queries,so we skip the YCSB lookupsandupdatesinitsin-memoryMemTableindextake
workload that includes them (RunE). Several workloads longerthaninViperandCAPYBARAKV’shashmaps;pmem-
(RunAandRunB)involvepartialvalueupdates,whichthese RocksDBusesper-blockCRCsthattakelongertocompute
systems also do not support,so we modify the workloads thanCAPYBARAKV’ssmallerper-structureCRCs;and,un-
toalwaysupdatefullvalues.WealsointroduceworkloadX, likeViperandCAPYBARAKV,itlogsallkeysandvalues.
whichisbasedonatraceoftraffictoaproductionservicesim- ViperandCAPYBARAKVachievesimilarperformanceon
ilartoCAPYBARAKVatAzureStorageandconsistsof75% theseworkloadsbecausetheyhavesimilararchitectures.Both
updates,5% read-modify-write operations,and 20% reads use in-memory hash map indexes and use simple durable
withauniformaccessdistribution.AllYCSBworkloadsuse datastructures.Viperalsoincludesoptimizationsforrunning
15M keys and are executed 5 times on each system. The concurrentworkloadsoninterleavedPM,butourexperiments
CAPYBARAKVinstancesintheseexperimentsuse24-byte useasinglenon-interleavedNVDIMM.
keysand1140-bytevalues,bothstructuredasbytearrays.
Shardedperformance.Figure3(b)givesaveragethrough-
Single-threaded performance. Figure 3(a) gives the av- putusing16threads(thenumberofphysicalcoresineach
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 851
)su(
ycnetaL
evitaler
tuphguorht
sideR-memp
ot 21 31 81 91 91 21 01 51 41
)s/spoM(
tupguorhT
95 26 99
801 311
95 05 58 57

<!-- PAGE 15 -->
Startuptime Utilization(GiB) andPMutilizationinYCSB’sLoadAworkload.Weusethe
Empty Full Memory Storage sameconfigurationsasbeforeforallsystemsbutViper,which
startswitha1GiBpoolandgrowsaskeysareadded.CAPY-
pmem-Redis 142ms - 12.3 22
BARAKVusesmorememorythanpmem-RocksDBbecause
pmem-RocksDB 9ms 7ms 2.0 17
itmaintainsallkeysinDRAM.Viperonlykeepshashesof
Viper 9s 75s 1.1 23
keysinDRAM,whichreducesitsmemoryfootprint.Pmem-
CAPYBARAKV 7s 53s 2.8 18
Redis also keeps all keys in DRAM,but has high per-key
overhead(almost700bytesasreportedbytheserver).

<details>
<summary>Surrounding context</summary>

<!-- PAGE 14 -->
pmem-Redis pmem-RocksDB Viper CapybaraKV
102
101
101
10−1
100
Seq Seq Seq Seq Rand Rand Rand Rand Append Len Read list Trim
put get update delete put get update delete (b) List operations
(a) Item operations
Figure2:Averageoperationlatencyinmicroseconds.Notethelogscale.Errorbarsshow95%confidenceintervals.
pmem-Redis pmem-RocksDB Viper CapybaraKV
35 35
30 30
25 25
20 20
15 15
10 10
5 5
1 1
LoadARunA RunB RunC RunDLoadE RunF LoadXRunX LoadARunA RunB RunC RunDLoadE RunF LoadXRunX
(a) 1 thread (b) 16 threads
Figure3:YCSBthroughputrelativetopmem-Redis.Numbersabovepmem-Redisbarsshowabsolutethroughputinkops/s.
complicatedin-memoryMemTableandcachestructures.Key
LoadA RunB RunD LoadX RunY
lookupsinpmem-RocksDBinvolvesearchingtheMemTable RunA RunC RunF RunX RunZ
andpotentiallymultipledurablefiles.
CAPYBARAKV’srandomgetlatencyisapproximately2× 3
its sequential get latency in this microbenchmark because
2 sequential loads are faster than random loads on Optane
PM[31].Thesequentialgetworkloadrunsonrecordsthat 1
wereinsertedsequentially,whereasrandomgetaccesseskeys
thatwereinsertedinadifferentrandomorder. 1 2 4 8 16
Thread count
Battery-backedDRAM.WealsoevaluateCAPYBARAKV
inatestingenvironmentinAzureStoragerunningWindows Figure 4: Sharded CAPYBARAKV YCSB throughputwith
with20GiBbattery-backedDRAM.Werunthemicrobench- differentthreadcounts
marks shown in Figure 2(a) on CAPYBARAKV in this en-
erage throughput of each system using one thread relative
vironment and find that op

</details>

---

### Figure 3 (Page 15) ![fig-03](figures/fig-03.png)

**Caption:** (b)shows
metadataforuseincrashrecovery.Toachievedurabilityguar-
thatwithoursimpleshardingprotocol,CAPYBARAKVout-
anteessimilartotheothersystems,weconfigurepmem-Redis
performstheothersystemsonconcurrentworkloadsinclud-
tostoremappingsfromkeystodurablevaluesaswellasthe
ing,suprisingly,Viper.CAPYBARAKVusescoarser-grained
valuesthemselves,whichaddsadditionalstorageoverhead.
concurrencycontrolwithloweroverheadthanViper.Wealso
findthatViper’sperformanceintheseworkloadsisimpacted
bytheuseofsemaphoresinitsin-memoryhashmapimple-
7 Conclusion
mentation,CCEH[49].CCEHprotectshashbucketsusing
per-bucketsemaphores,andweobserveviatracescollected
This paper presents new techniques for proving crash con-
usingmagic-trace[27]thatusingthesesemaphoresbecomes
sistency and corruption detection in storage systems. We
slowerwithmoreworkloadthreads(nearlydoublingwhen
introducePoWER,awaytoprovethatasystemiscrashcon-
going from 1 to 16 threads). CAPYBARAKV uses Rust’s
sistent using only basic verifier features like Hoare logic,
standardlibraryRwLock,whichdoesnothavethisissue.
and a new model of storage corruption that forces devel-

<details>
<summary>Surrounding context</summary>

<!-- PAGE 15 -->
Startuptime Utilization(GiB) andPMutilizationinYCSB’sLoadAworkload.Weusethe
Empty Full Memory Storage sameconfigurationsasbeforeforallsystemsbutViper,which
startswitha1GiBpoolandgrowsaskeysareadded.CAPY-
pmem-Redis 142ms - 12.3 22
BARAKVusesmorememorythanpmem-RocksDBbecause
pmem-RocksDB 9ms 7ms 2.0 17
itmaintainsallkeysinDRAM.Viperonlykeepshashesof
Viper 9s 75s 1.1 23
keysinDRAM,whichreducesitsmemoryfootprint.Pmem-
CAPYBARAKV 7s 53s 2.8 18
Redis also keeps all keys in DRAM,but has high per-key
overhead(almost700bytesasreportedbytheserver).
Table3:Startuptimesandmemoryandstorageutilizationon 18GiBistheminimumspacerequiredbyCAPYBARAKV
YCSBLoadAon128GiBOptanePM to store these records; note that unlike the other systems,
thisCAPYBARAKVinstancecannotgrowanyfurther.Inan
NUMA node on ourtestmachine) and16 CAPYBARAKV
optimally-provisionedinstance,CAPYBARAKVhaslowstor-
shards.Eachrecordisplacedinashardbasedonahashofits
age space overheads due to its simple durable layout and
key,whichresultsinaroughlyuniformdistribution.Wedo
doesnotusemuchmorestoragethanpmem-RocksDB.Viper
notshardtheotherthreesystemsinthisexperiment,astheyal-
usesmorestoragespacebecauseitcheckpointssomesystem
readysupportmultipleconcurrentclients.Figure3(b)shows
metadataforuseincrashrecovery.Toachievedurabilityguar-
thatwithoursimpleshardingprotocol,CAPYBARAKVout-
anteessimilartotheothersystems,weconfigurepmem-Redis
performstheothersystemsonconcurrentworkloadsinclud-
tostoremappingsfromkeystodurableva

</details>

---

### Figure 4 (Page 15) ![fig-04](figures/fig-04.png)

**Caption:** givesaveragethroughputofCAPYBARAKVon
opers to properly perform corruption detection while giv-
eachYCSBworkloadwithdifferentthreadcounts.Weomit
ing them flexibility in how to do so. We develop a new
LoadE for readability and because it has the same perfor-
primitive,thecorruption-detectingBoolean,andshowhow
manceasLoadA.Weintroducetwonewworkloads,Y(50%
to use it to implement a novel algorithm for atomic up-
reads,50%updates)andZ(5%reads,95%updates),which
dates to PM data structures. To demonstrate that our ap-
bothuseahotspotaccessdistributionwhere90%oftheop-
proach is useful and tool-agnostic, we build two verified
erationsaccess10%oftherecords.Read-heavyworkloads
PM storage systems, CAPYBARAKV in Verus and CAPY-
(Runs B,C,andD) scale wellbecause the per-shardlocks
BARANS in Dafny. We evaluate CAPYBARAKV and find
allowconcurrentreads.Themorewrite-heavyworkloadsex-
thatitsperformanceiscompetitivewithunverifiedPMKV
periencemorelockcontentionanddonotscaleaswell.Since
stores.CAPYBARAKVandCAPYBARANSareavailableat
ourshardingpolicyevenlydistributeskeysacrossshards,Y
https://github.com/microsoft/verified-storage.
andZperformsimilarlytothenon-hotspotworkloads.
Startuptimes.Table3compareshowlongittakesforeach
key-valuestoretostartuponbothanemptyinstanceanda Acknowledgments
completelyfullinstanceona128GiBPMdevice.Tomeasure
fullstartup times,we insertrecords with64-byte keys and
Wewouldliketoexpressourgreatappreciationtoouranony-
1KiBvaluesintoeachsystemuntilitreturnsanout-of-space
mousshepherdandreviewersfortheirhelpfulfeedbackon
error,thenrepeatedlystarteachsystemonthoserecords.At-
thepaper.Theirdisappointmentwithalackofconcurrency
temptingtostartthepmem-Redisserveronafullinstancefails
supportmovedustodevise,implement,andverifyconcur-
withamemoryallocationerror. CAPYBARAKV andViper
rencymechanisms,whichwefeelhavesubstantiallyimproved
takemuchlongertostartonbothemptyandfullsystemsthan
thework.WearealsogratefultoTejChajed,TravisHance,
pmem-Redisorpmem-RocksDBbecausetheyneedtoinitial-
JonHowell,JialinLi,BryanParno,UpamanyuSharma,and
izeorreconstructtheirin-memorydatastructures.Vipertakes
JosephTassarotti,withwhom we hadusefulconversations
longerthanCAPYBARAKVbecauseitmemory-mapsmore
abouttheworkanditsrelationtoPerennialandVeriBetrKV.
filesandhasheseachkeybeforeinsertingitintotheindex.
Hayley LeBlanc and Vijay Chidambaram were partially
Memoryandstorageutilization.Table3alsoreportsDRAM fundedbydonationsfromToyota.
852 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 16 -->
A ArtifactAppendix artifact and the osdi25 directory in the osdi25-artifact
branch on GitHub have the same contents and contain the
Abstract version of the artifact used during the artifact-evaluation
process.
TheartifactforthispaperincludesthesourcecodeforCAPY-
BARAKVandCAPYBARANSandproofsofcorrespondence
between PoWER and other crash-consistency verification
Requirements
techniques.Italsoincludesinstructionsandcodetorunthe
experimentsdescribedin§6andgeneratethecorresponding

<details>
<summary>Surrounding context</summary>

<!-- PAGE 15 -->
Startuptime Utilization(GiB) andPMutilizationinYCSB’sLoadAworkload.Weusethe
Empty Full Memory Storage sameconfigurationsasbeforeforallsystemsbutViper,which
startswitha1GiBpoolandgrowsaskeysareadded.CAPY-
pmem-Redis 142ms - 12.3 22
BARAKVusesmorememorythanpmem-RocksDBbecause
pmem-RocksDB 9ms 7ms 2.0 17
itmaintainsallkeysinDRAM.Viperonlykeepshashesof
Viper 9s 75s 1.1 23
keysinDRAM,whichreducesitsmemoryfootprint.Pmem-
CAPYBARAKV 7s 53s 2.8 18
Redis also keeps all keys in DRAM,but has high per-key
overhead(almost700bytesasreportedbytheserver).
Table3:Startuptimesandmemoryandstorageutilizationon 18GiBistheminimumspacerequiredbyCAPYBARAKV
YCSBLoadAon128GiBOptanePM to store these records; note that unlike the other systems,
thisCAPYBARAKVinstancecannotgrowanyfurther.Inan
NUMA node on ourtestmachine) and16 CAPYBARAKV
optimally-provisionedinstance,CAPYBARAKVhaslowstor-
shards.Eachrecordisplacedinashardbasedonahashofits
age space overheads due to its simple durable layout and
key,whichresultsinaroughlyuniformdistribution.Wedo
doesnotusemuchmorestoragethanpmem-RocksDB.Viper
notshardtheotherthreesystemsinthisexperiment,astheyal-
usesmorestoragespacebecauseitcheckpointssomesystem
readysupportmultipleconcurrentclients.Figure3(b)shows
metadataforuseincrashrecovery.Toachievedurabilityguar-
thatwithoursimpleshardingprotocol,CAPYBARAKVout-
anteessimilartotheothersystems,weconfigurepmem-Redis
performstheothersystemsonconcurrentworkloadsinclud-
tostoremappingsfromkeystodurableva

</details>

---

### Table 1 (Page 11)

**Caption:** Traitsimplementedbythe#[derive(PmCopy)]macrointhepmcopycrate
Specification.Itsabstractstateistwomapsfromkeystoval- Thesevolatilestructuresarerebuiltatstartupafterlogreplay.
ues:theon-abortmapandtheon-commitmap.Theon-abort
map represents what should result if an abort is requested
5.1.1 Safereadsandwrites
orthesystemcrashes.Theon-commitmaprepresentswhat
shouldresultifacommitcompletes.Theabstractstate’sop- In PM systems like CAPYBARAKV, PM’s low access la-
erationsincludeabort,commit,create,read,update,delete, tency makes minimizing overhead essential. In particular,
andvariouslist-updatingoperations.Theabortoperationsets I/Olatencycaneasilybeeclipsedbysoftwareoverheads,so
theon-commitstatetotheon-abortstate,representingboth manysystemsmemcpydatastructuresbetweenDRAMand
theexpectedbehaviorifatransactionabortsorifthesystem PMwithnoserialization.However,suchlow-leveloperations
crashes.Thecommitoperationsetstheon-abortstatetothe riskcrashsafetyandcanleadtoundefinedbehavior.Forex-
on-commitstate,andeveryotheroperationaffectsonlythe ample,structuresthatcontainreferences(e.g.,filehandlesor
on-commitstate.Intheeventofacrash,thecommitoperation virtualaddresses)cannotsafelybestoredonPM,asarefer-
mayeitherabortorcommitthecurrenttransaction;allother encemaybeinvalidafteracrash.And,whenreadingstored
pendingoperationsmustabort. data,wemustensurethatdataisplacedinaproperlylaid-out
bufferandcheckedforcorruptionbeforecastingtoamore
Implementation.CAPYBARAKVhasfourmaindurablecom-
usefuldatastructuretoavoidundefinedbehavior.
ponents:amaintable,anitemtable,alist-elementtable,anda
Unfortunately,these properties are difficult to verify be-
journal.Eachrowinthemaintablecontainsakey,theaddress
causecompiler-generatedtypeandlayoutinformationisnot
ofthecorrespondingrowintheitemtable,theaddressofthe
availabletoverifiers.Wetacklethisissuebyusingthepower-
rowinthelist-elementtablecontainingthefirstlistelement,
fulRustcompilertocheckpropertiesthatVeruscannot.We
aCRCofthekey,aCRCoftheaddressfields,andaCDB
areinspiredbyCorundum[26],aRustcratethatusesvarious
(§4.2)indicatingiftherowisvalid.Eachrowintheitemtable
Rust language features to enforce safety properties in PM
containsanitemanditsCRC.Eachrowinthelist-element
storagesystems,andSquirrelFS[44],aPMfilesystemwith
tablecontainsalistelement,theaddressofthenextitemin
crash-consistencypropertiescheckedbytheRustcompiler.
thelistifany,andaCRCofeachofthesefields.Anitemrow
Wehavedevelopedpmcopy,atrustedRustcratethatpro-
isconsideredvalidifitispointedtobyavalidmaintablerow.
videsamacrotohelpdeveloperscheckthesecrucialsafety
Alist-elementrowisconsideredvalidifitispointedtobya
properties.ItgeneratesVerusghostcodetofacilitateproofs
validmaintableroworlist-elementrow.
thatrelyontypelayoutinformationandprovidesexecutable
CAPYBARAKVusesaphysicalredojournal.Whenatrans-
functionsspecifiedbythisghostcode.Italsoaddscompile-
actioniscommitted,wetentativelyappendasingleCRCfor
time assertions that are checked by the Rust compiler,not
allpendingentries,thencommitbyupdatingaCDB.Logen-
Verus,to checkthataxioms itsynthesizes matchcompiler-
triesarereplayedusingrecoverywrites.Onceallentrieshave
generatedinformation. CAPYBARAKV uses pmcopy to en-
beeninstalled,weclearthejournal.Thejournalisdesigned
forcesafetypropertiesaboutalldurabledatastructures.We
tobeofgeneralusebeyondCAPYBARAKV.
expectpmcopy willalso be valuable in the developmentof
NewrecordsarecreatedinCAPYBARAKVbytentatively otherPMstoragesystemsinVerus.
writing new main and item table entries to free rows,then Tousepmcopy,adeveloperneedonlyincludetwoannota-
journalinganupdatetothemaintableentry’sCDB.Deletions tionsonthedefinitionsofdurabledatastructures.Thefirstis
onlyrequirejournalingtheinvalidationofthetarget’sCDB. thedirectivetousetheCrepresentation(#[repr(C)]),asthe
CAPYBARAKVusescopy-on-writetoupdateanexistingitem defaultRustrepresentation is intentionally under-specified
orlistelement,i.e.,itallocatesanewrowintheappropriate andisnotsafeforoperationsthatrelyonaknowntypelay-
tableandjournalsanupdatetotherowthatpointstoit. out[56].Thesecondis#[derive(PmCopy)],whichcauses
CAPYBARAKValsohasavolatileindex,implementedasa pmcopy to generate an implementation of the PmCopy trait
RustHashMap,thatmapsallkeystotheirmaintableaddresses. andseveralsupertraits.RoutinesthatcopytoandfromPM
Eachtablealsomaintainsavolatilefreelistusedforallocation. requirethattheirparametersimplementthistrait.Table1de-
848 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 12 -->
scribesfoursupertraitsofPmCopyimplementedbypmcopy. 5.1.3 Discussion
WeassumethatallRustnumerictypes,bool,andcharare
CAPYBARAKVisdesignedforaparticularusecase,storing
safetostoreonPMandmarkthemPmSafe.PmCopycanonly
smallkeys,items,andlistelementsonasmallamount(tensof
bederivedonstructsandenumsmadeupofPmSafetypes.
GiB)ofdedicatedPM,inaproductioncloudstorageservice.
PartwaythroughdevelopmentofCAPYBARAKV,anup-
Intargetingthisusecase,wemakeseveralsimplifyingdesign
date to the Rust compiler changed the layout of u128 and
decisionsthatstreamlinebothimplementationandverification
i128,whichcausedaninconsistencybetweencompiler-and
butimposelimitationsonfunctionality.
pmcopy-generated layouts. Thanks to the static assertions
CAPYBARAKVrequiresuserstostaticallyallocatestorage
pmcopygenerated,thisdiscrepancywasimmediatelyflagged.
spaceandspecifyatinitializationthemaximumnumberand
size of keys,items,and list elements. It does not currently
supportdynamicresizingandwillwastespaceifthenumber
5.1.2 Concurrentvariants ofrecordsissmallerthaninitiallyspecified.CAPYBARAKV
uses a volatile index thatkeeps allkeys in memory,which
Inadditiontothesingle-threadedCAPYBARAKV,webuild growsitsmemoryfootprint(especiallyiflargekeysareused)
twoconcurrentvariants,onethatusesareader-writerlockto andmustberebuilteachtimethesystemisstarted.
enable concurrentreads andone thatuses sharding to also
enableconcurrentwrites,representingthetwoformsofcon- 5.2 CAPYBARANS
currencydescribedin§3.4.TheAPIsharedbythetwovari-
ants is a linearizable specification that is formalized using CAPYBARANS is a notary service similar to the verified
logicalatomicity[32,60]andencodedusingproofcallbacks notaryinIroncladApps[23].Itsecurelyassignslogicaltime-
inVerus.ThissharedAPIisnon-transactional,consistingof stamps to hashes so they can be conclusively ordered,and
singleatomicoperationsthatcreate,read,update,etc. storesitsstateonpersistentstorage.Webuildandverifyit
in Dafny,witha trustedC# wrapperthatprovides external
All three implementations use a single component,
methodsforCRCs,cryptography,andserialization.
UntrustedKvStoreImpl, to implement the main KV-store
Itsabstractstateconsistsofacurrentlogicaltimestamp(a
functionality. This includes nearly all of the code, includ-
64-bitunsignedinteger)andalasthash.Itsinterfacehastwo
ingsetup,recovery,transactions,andindividualoperations.
mainoperations:(1)Advanceincrementsthetimestampand
ThatcomponentexportsatransactionalAPIthatusesatomic
updatesthelasthash.(2)Signusestheservice’sprivatekey
PoWER. That is, it only stores and recovers state via a
to sign a binding between the lasthashandthe timestamp.
PoWERStorage objectsuppliedby its wrapper,so itcannot
CAPYBARANSusestheCDBalgorithmfrom§4.2toatomi-
performwritesunlessgrantedpermissionforallpossiblere-
callyupdateitsstoragestateduringanAdvanceoperation.
sultingcrashstates.Thatwrapper,eitherthesingle-threaded
CAPYBARAKVoroneofitstwoconcurrentvariants,creates
permissionsandpassesthemtotheUntrustedKvStoreImpl 5.3 Persistentmemorymodel
as needed. The sharded variant uses multiple instances of
WehavewrittenamodelofPMinVerusandDafnyanduse
UntrustedKvStoreImpl,one pershard,eachusing a sepa-
it to reason about potential crash states in CAPYBARAKV
ratePMfileasastorageregion.
andCAPYBARANS.Thismodelusestheprophecyapproach
Atstartuptime,eachwrapperprovidesablanketpermis- described in §3.1 and represents a PM resource using two
sionallowinganynumberofwritesthatdonotchangetheab- sequencesofbytes,areadstateandadurablestate.Ourmodel
stractpost-recoverystate.TheUntrustedKvStoreImplsaves
isconsistentwithastorageAPIimplementationthatprovides
thisforrepeatedusethroughoutitslifetime,forrecoveryand writeandflushmethodssuchthat8-bytechunksofabuffer
foralloperationsexceptcommit.Forcommitoperations,the writtenwithwritemaybereordereduntilthenextflushcall.
wrappersuppliesaone-shotpermissionpermittingtransition- In ourimplementation,writecallsaPMDK[30]function
ingfromtheon-abortstatetotheon-commitstate. thatusesnon-temporalstoresormovfollowedbyclflushopt
ThereuseofUntrustedKvStoreImpldemonstratesade- orclwb,andflushperformsansfence.
velopment advantage of using PoWER for systems with Therearetwosituationsinwhichthismodelmayoverap-
coarse-grained concurrency like the two we describe here. proximatecrashstates.First,ourmodelconsidersreorderings
Nearlyallthecode,includingallthecomplexmechanismsfor thatareimpossibleiftheimplementationusesthestrongly-
recoveryandtransactions,canbewrittenwithincomponents ordered clflush instruction to flush cache lines. clflush
implementingaPoWERspecification.Asaresult,mostofthe islessperformantthantheweakly-orderedinstructionsde-
time,developersonlyneedtothinkabouthowtosatisfythat scribed above,so typically PMDK will not use it. Even if
simplespecification.Theyonlyhavetodeviseatomicinvari- itdoes,the instructions PMDK uses foreachwrite are not
antsandreasonaboutcrash-consistentconcurrencyoutside knownatverificationtime,soourmodelconsidersthesere-
ofthecomponent,intherelativelysmallwrappers. orderingstoensureitdoesnotunderapproximatecrashstates.
USENIX Association 19th USENIX Symposium on Operating Systems Design and Implementation 849

<!-- PAGE 13 -->
Trusted Spec+Proof Impl ofbothverificationexpertsandnewcomers.WebuiltCAPY-
BARANSwhenCAPYBARAKVwasmostlycomplete,soits
CAPYBARAKV
developmentbenefittedfromlessonslearnedwhenbuilding
PoWERframework 1698 1079 138
CAPYBARAKV.Ittooklessthanoneperson-hourtoportthe
pmcopycrate 964 0 0
PMspecificationtoDafny,aboutonehourtoportthelibrary
Journal 0 2234 611
supportingreasoningabouttentativeandcommittingwrites,
Concurrencylayer 1142 473 620
andaboutninehourstoimplementandverifyCAPYBARANS
Shardinglayer 395 265 332
inDafnyafterwritingitsspecificationandC#wrapper.
KVstore 1045 10204 3830
Verification time. On one of our development machines
Total 5244 14255 5531
(Linuxv6.9.3,IntelCorei7-11850HCPU,8physicalcores,
CAPYBARANS
32GBmemory),ittakes54secondstoverifyCAPYBARAKV
PoWERframework 266 118 4
with1threadand23secondswith8threads.Ittakes12sec-
Notaryserver 148 555 274
ondstoverifyCAPYBARANSwith1thread;Dafnydoesnot
Total 414 673 278
supportmulti-threadedverification.

---

### Table 2 (Page 13)

**Caption:** Linesofcodeineachverifiedsystem
6.2 CAPYBARAKV performance
Second,our model considers states including those that
WeevaluateCAPYBARAKVagainstthreeunverifiedPMkey-
value stores: pmem-Redis [28],pmem-RocksDB [29],and
areonlyreachablebyreordering8-bytechunksonthesame
cacheline.CurrentIntelsystemsguaranteethatsuchupdates
Viper[3].CAPYBARAKVisthefirstverifiedPMKVstore,so
wecannotcomparetopriorverifiedsystems.VeriBetrKV[21],
will not be reordered by hardware, making some of these
themostsimilarverifiedsystem,isdesignedforblockdevices.
crashstatesimpossibleinpractice[55].Wechoosethecur-
rent model because it is simpler and more portable than a Experimentalsetup.Werunexperimentsonatwo-socket
modelthatistiedtospecificinstructionsorlow-levelhard- machinewith32physicalcores,128GBmemory,andone
wareguarantees.Italsoaccountsforthepossibilitythatthe 128GBIntelOptaneDCPMM.Theevaluationmachineruns
compilermayreorderindependentmovinstructions. DebianTrixieandLinux6.12.10.Werunthepmem-Redis
WenotethatPoWERisnottiedtoanyparticularstorage server and client on the same machine, enable its pointer-
model,sotheseoverapproximationsarenotfundamentalto basedappend-onlyfile,andconfigureittostoretheAOFand
thetechnique. Adevelopercoulduseadifferentmodelfor allvaluesonPM.Weconfigurepmem-RocksDBtomemory-
asystemthatalwaysusesclflushand/orthatnevercauses map files for reading and writing and to use non-temporal
reorderingsonthesamecacheline. storeswhenappendingtoitslog.WesetVipertopreallocate
enoughspaceforeachexperimentthatdynamicresizingdoes
not impact its performance. We use the sharded variant of
6 Evaluation
CAPYBARAKVforallexperiments,withoneshardperthread.
Microbenchmarks.Figure2(a)givestheaveragelatencyof
Thissectionaddressesthefollowingquestions:Howmuchef-
variousoperationsonitemsinthefourevaluatedKVstores
fortdoesittaketobuildandverifyanewsystemwithPoWER
withbothsequentialandrandomaccesspatterns.Figure2(b)
(§6.1)? How does CAPYBARAKV compare to similar,but
givestheaveragelatencyofoperationsonlistsinpmem-Redis
unverified,PMkey-valuestores(§6.2)?
andCAPYBARAKV;theothersystemsdonotsupportlists.
Each experiment uses 25M records with 64-byte keys,
6.1 Verificationeffort 1KiBvalues,and8-bytelistelements.Thelist“append”ex-
periment appends a total of 16 list elements to all records,

---

### Table 2 (Page 13)

**Caption:** givesthenumberoflinesofcodeinmajorcomponents accessingtherecordsinarandomorder.The“readlist”op-
ofCAPYBARAKVandCAPYBARANS,organizedintotrusted erationreturnstheentirecontentsofthelistasavector,and
(i.e.,unverified),specification/proof,andexecutablecode.We “trim”removesallelementsfromthelist.Alloperationsex-
counttheunverifiedpmcopycratetowardsCAPYBARAKV’s ceptforlistappendarerunonceoneachrecord.
trustedcode,butwedonotcountthelinesofcodeitgenerates. Pmem-Redishasthehighestlatencyonalloperationsdue
TheCAPYBARAKVPoWERtrustedlinecountalsoincludes to communication overhead between its client and server.
amockPMregionusingabytevectorandPMbackendsfor CAPYBARAKVachievessimilarorbetterlatencytopmem-
WindowsandLinux.Bothsystemshavealowproof-to-code RocksDB on all measured operations primarily due to its
ratio(2.6forCAPYBARAKVand2.4forCAPYBARANS). tiny (<64 B) journal entries and its fast hash-map index.
Designing,implementing,andverifyingCAPYBARAKV Pmem-RocksDBspendsmoretimeappendinglargerentries
tookapproximately1.5yearsofworkbyateamconsisting to its write-ahead log and managing its smaller but more
850 19th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 14 -->
pmem-Redis pmem-RocksDB Viper CapybaraKV
102
101
101
10−1
100
Seq Seq Seq Seq Rand Rand Rand Rand Append Len Read list Trim
put get update delete put get update delete (b) List operations
(a) Item operations

---

### Table 3 (Page 15)

**Caption:** Startuptimesandmemoryandstorageutilizationon 18GiBistheminimumspacerequiredbyCAPYBARAKV
YCSBLoadAon128GiBOptanePM to store these records; note that unlike the other systems,
thisCAPYBARAKVinstancecannotgrowanyfurther.Inan
NUMA node on ourtestmachine) and16 CAPYBARAKV
optimally-provisionedinstance,CAPYBARAKVhaslowstor-
shards.Eachrecordisplacedinashardbasedonahashofits
age space overheads due to its simple durable layout and
key,whichresultsinaroughlyuniformdistribution.Wedo
doesnotusemuchmorestoragethanpmem-RocksDB.Viper
notshardtheotherthreesystemsinthisexperiment,astheyal-
usesmorestoragespacebecauseitcheckpointssomesystem
readysupportmultipleconcurrentclients.Figure3(b)shows
metadataforuseincrashrecovery.Toachievedurabilityguar-
thatwithoursimpleshardingprotocol,CAPYBARAKVout-
anteessimilartotheothersystems,weconfigurepmem-Redis
performstheothersystemsonconcurrentworkloadsinclud-
tostoremappingsfromkeystodurablevaluesaswellasthe
ing,suprisingly,Viper.CAPYBARAKVusescoarser-grained
valuesthemselves,whichaddsadditionalstorageoverhead.
concurrencycontrolwithloweroverheadthanViper.Wealso
findthatViper’sperformanceintheseworkloadsisimpacted
bytheuseofsemaphoresinitsin-memoryhashmapimple-
7 Conclusion
mentation,CCEH[49].CCEHprotectshashbucketsusing
per-bucketsemaphores,andweobserveviatracescollected
This paper presents new techniques for proving crash con-
usingmagic-trace[27]thatusingthesesemaphoresbecomes
sistency and corruption detection in storage systems. We
slowerwithmoreworkloadthreads(nearlydoublingwhen
introducePoWER,awaytoprovethatasystemiscrashcon-
going from 1 to 16 threads). CAPYBARAKV uses Rust’s
sistent using only basic verifier features like Hoare logic,
standardlibraryRwLock,whichdoesnothavethisissue.
and a new model of storage corruption that forces devel-

---

