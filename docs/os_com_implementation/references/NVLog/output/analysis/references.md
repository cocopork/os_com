# References

1. YCSB [13,25],a common benchmark fordatabase perfor-
mance. YCSB includes six different workloads, labeled A
throughF,tocoveravarietyofapplicationscenarios.Inthis [1] DAX. https://www.kernel.org/doc/Documenta
test,SQLiteisinFULLsynchronousmode,andtherecord
tion/filesystems/dax.txt.
sizeis4KB.Theuserspacecacheissetto0tofullydemon-

2. [2] eADR:NewOpportunitiesforPersistentMemoryAp-
stratetheperformanceoftheunderlyingsoftwarestack.The
plications. https://www.intel.com/content/www/
resultofSQLite’sperformanceisillustratedinFigure13.
us/en/developer/articles/technical/eadr-ne
InworkloadsA,B,D,andF,whichinvolvewritingtothe
w-opportunities-for-persistent-memory-appl
database,NVLogoutperformsbothExt4andNOVA.NVLog
ications.html.
acceleratesExt-4byupto1.91xduetothehighpersistence
speedofNVM.NVLogalsosurpassesNOVAbyupto1.33x

3. [3] Filebench. https://github.com/filebench/fileb
because its arbitrary-length log structure and active sync
ench.
mechanism efficiently handle small metadata updates. In
workloads C and E, which are read-only, the performance [4] Intel®Optane™PersistentMemory. https://www.in
differences among the tested systems are minimal. Since tel.com/content/www/us/en/products/docs/me
we have eliminated the impact of user cache,this is likely mory-storage/optane-persistent-memory/over
becausethequeryexecutiontimedominates,makingtheper- view.html.
formancedifferencesinpagecacheandstoragemedialess
significant. SPFS did not appear in this experiment due to [5] JEDEC. https://www.jedec.org/.
recurringcrashesduringtesting.

4. [6] Journal(jbd2)—TheLinuxKerneldocumentation. ht
tps://www.kernel.org/doc/html/latest/files
7 Conclusion ystems/ext4/journal.html#external-journal.
Inthispaper,weproposeNVLog,anNVM-basedwrite-ahead [7] MigratePagesinlieuofdiscard. https://lwn.net/
logdesignedtotransparentlyacceleratetraditionaldiskfile Articles/860215/.
USENIX Association 23rd USENIX Conference on File and Storage Technologies 31

<!-- PAGE 15 -->

5. [8] MS-SSD–Samsung–MemorySolutionsLab. https: Wang,YiXu,SubramanyaR.Dulloor,JishenZhao,and
//samsungmsl.com/cmmh/. StevenSwanson. BasicPerformanceMeasurementsof
theIntelOptaneDCPersistentMemoryModule,August

6. [9] RocksDB. http://rocksdb.org/.
2019.

7. [10] SQLiteHomePage. https://www.sqlite.org/.

8. [20] Zhicheng Ji, Kang Chen, Leping Wang, Mingxing

9. [11] ComputeExpressLink. https://computeexpressli Zhang,andYongweiWu. Falcon:FastOLTPEngine
nk.org/,September2023. forPersistentCacheandNon-VolatileMemory. InPro-
ceedingsofthe29thSymposiumonOperatingSystems

10. [12] Youmin Chen, Youyou Lu, Bohong Zhu, Andrea C. Principles,SOSP’23,pages531–544,NewYork,NY,
Arpaci-Dusseau,RemziH.Arpaci-Dusseau,andJiwu USA,October 2023. Association for Computing Ma-
Shu. Scalable Persistent Memory File System with chinery.
Kernel-UserspaceCollaboration. In19thUSENIXCon-
ference on File and Storage Technologies (FAST 21), [21] YoungjinKwon,HenriqueFingler,TylerHunt,Simon
pages81–95,2021. Peter,EmmettWitchel,andThomasAnderson. Strata:
ACrossMediaFileSystem. InProceedingsofthe26th

11. [13] Brian Cooper. Brianfrankcooper/YCSB. https:
SymposiumonOperatingSystemsPrinciples,SOSP’17,
//github.com/brianfrankcooper/YCSB,September
pages 460–477, New York, NY, USA, October 2017.
2024.
AssociationforComputingMachinery.

12. [14] Lixiao Cui, Kewen He, Yusen Li, Peng Li, Jiachen

13. [22] BenjaminC.Lee,EnginIpek,OnurMutlu,andDoug
Zhang,GangWang,andXiaoguangLiu. SwapKV:A
Burger.Architectingphasechangememoryasascalable
HotnessAwareIn-MemoryKey-ValueStoreforHybrid
MemorySystems. IEEETransactionsonKnowledge dramalternative. InProceedingsofthe36thAnnualIn-
andDataEngineering,35(1):917–930,January2023.
ternationalSymposiumonComputerArchitecture,ISCA
’09,pages2–13,NewYork,NY,USA,June2009.Asso-

14. [15] MingkaiDong,HengBu,JifeiYi,BenchaoDong,and ciationforComputingMachinery.
HaiboChen. PerformanceandprotectionintheZoFS
user-space NVM file system. In Proceedings of the [23] EunjiLee,HyokyungBahn,andSamH.Noh. Union-
27thACMSymposiumonOperatingSystemsPrinciples, ing of the Buffer Cache and Journaling Layers with
pages 478–493, Huntsville Ontario Canada, October Non-volatileMemory. In11thUSENIXConferenceon
2019.ACM. FileandStorageTechnologies(FAST13),pages73–80,
2013.

15. [16] SubramanyaR.Dulloor,SanjayKumar,AnilKeshava-
murthy,PhilipLantz,DheerajReddy,RajeshSankaran, [24] Geonhee Lee, Hyeon Gyu Lee, Juwon Lee, Bryan S.
andJeffJackson. Systemsoftwareforpersistentmem- Kim,andSangLyulMin. AnEmpiricalStudyonNVM-
ory. InProceedingsoftheNinthEuropeanConference based Block I/O Caches. In Proceedings of the 9th
onComputerSystems-EuroSys’14,pages1–15,Ams- Asia-Pacific Workshop on Systems,APSys ’18,pages
terdam,TheNetherlands,2014.ACMPress. 1–8,NewYork,NY,USA,August2018.Associationfor
ComputingMachinery.

16. [17] ZhiyuanGuo,ZijianHe,andYiyingZhang. Mira: A
Program-Behavior-GuidedFarMemorySystem. InPro-

17. [25] YoungjaeLee. Ls4154/YCSB-cpp. https://github
ceedingsofthe29thSymposiumonOperatingSystems
.com/ls4154/YCSB-cpp,September2024.
Principles,SOSP’23,pages692–708,NewYork,NY,
USA,October 2023. Association for Computing Ma-

18. [26] Zhen Lin, Lingfeng Xiang, Jia Rao, and Hui Lu.
chinery.
P2CACHE: Exploring Tiered Memory for In-Kernel
FileSystemsCaching. In2023USENIXAnnualTech-

19. [18] M. Hosomi,H. Yamagishi,T. Yamamoto,K. Bessho,
nical Conference (USENIX ATC 23),pages 801–815,
Y.Higo,K.Yamane,H.Yamada,M.Shoji,H.Hachino,
2023.
C. Fukumoto,H. Nagao,and H. Kano. A novel non-
volatilememorywithspintorquetransfermagnetization

20. [27] Yubo Liu,Yuxin Ren,Mingrui Liu,Hongbo Li,Han-
switching: Spin-ram. In IEEE InternationalElectron
junGuo,XieMiao,XinweiHu,andHaiboChen. Op-
DevicesMeeting,2005.IEDMTechnicalDigest.,pages
timizing File Systems on Heterogeneous Memory by
459–462,Tempe,Arizon,USA,2005.IEEE.
IntegratingDRAMCachewithVirtualMemoryMan-

21. [19] JosephIzraelevitz,JianYang,LuZhang,JunoKim,Xiao agement. In 22nd USENIX Conference on File and
Liu,Amirsaman Memaripour,Yun Joon Soh,Zixuan StorageTechnologies(FAST24),pages71–87,2024.
32 23rd USENIX Conference on File and Storage Technologies USENIX Association

<!-- PAGE 16 -->

22. [28] Teng Ma, Mingxing Zhang, Kang Chen, Zhuo Song, onPersistentMemory. In2022USENIXAnnualTech-
Yongwei Wu,and Xuehai Qian. AsymNVM: An Ef- nical Conference (USENIX ATC 22),pages 773–788,
ficient Framework for Implementing Persistent Data 2022.
StructuresonAsymmetricNVMArchitecture. InPro-
ceedingsoftheTwenty-FifthInternationalConference [35] JohannesWeiner,NiketAgarwal,DanSchatzberg,Leon
onArchitecturalSupportforProgrammingLanguages Yang, Hao Wang, Blaise Sanouillet, Bikash Sharma,
andOperatingSystems,ASPLOS’20,pages757–773, Tejun Heo,Mayank Jain,Chunqiang Tang,and Dim-
NewYork,NY,USA,March2020.AssociationforCom- itriosSkarlatos. TMO:transparentmemoryoffloading
putingMachinery. indatacenters. InProceedingsofthe27thACMInterna-
tionalConferenceonArchitecturalSupportforProgram-

23. [29] Hasan Al Maruf,Hao Wang,Abhishek Dhanotia,Jo- mingLanguagesandOperatingSystems,ASPLOS’22,
hannes Weiner, Niket Agarwal, Pallab Bhattacharya, pages609–621,NewYork,NY,USA,February2022.
ChrisPetersen,MosharafChowdhury,ShobhitKanaujia, AssociationforComputingMachinery.
andPrakashChauhan. TPP: Transparent Page Place-
mentforCXL-EnabledTiered-Memory. InProceedings [36] H.-S.PhilipWong,Heng-YuanLee,ShimengYu,Yu-
ofthe28thACMInternationalConferenceonArchitec- Sheng Chen,Yi Wu,Pang-Shiu Chen,Byoungil Lee,
turalSupportforProgrammingLanguagesandOperat- FrederickT.Chen,andMing-JinnTsai. Metal–Oxide
ingSystems,Volume3,ASPLOS2023,pages742–755, RRAM. ProceedingsoftheIEEE,100(6):1951–1970,
NewYork,NY,USA,March2023.AssociationforCom- June2012.
putingMachinery.

24. [37] HobinWoo,DaegyuHan,SeungjoonHa,SamH.Noh,

25. [30] Amanda Raybuck, Tim Stamler, Wei Zhang, Mattan
andBeomseokNam. OnStackingaPersistentMemory
Erez,andSimonPeter. HeMem:ScalableTieredMem- FileSystemonLegacyFileSystems. In21stUSENIX
ory ManagementforBig Data Applications andReal ConferenceonFileandStorageTechnologies(FAST23),
NVM. InProceedingsoftheACMSIGOPS28thSympo-
pages281–296,2023.
siumonOperatingSystemsPrinciples,pages392–407,
VirtualEventGermany,October2021.ACM. [38] Chengwen Wu,Guangyan Zhang,and Keqin Li. Re-
thinkingComputerArchitecturesandSoftwareSystems

26. [31] JieRen,DongXu,JunheeRyu,KwangsikShin,Daewoo
forPhase-ChangeMemory. ACMJournalonEmerging
Kim,andDongLi. MTM:RethinkingMemoryProfil-
TechnologiesinComputingSystems,12(4):33:1–33:40,
ingandMigrationforMulti-TieredLargeMemory. In
May2016.
ProceedingsoftheNineteenthEuropeanConferenceon
ComputerSystems,EuroSys’24,pages803–817,New

27. [39] LingfengXiang,XingshengZhao,JiaRao,SongJiang,
York,NY,USA,April2024.AssociationforComputing
and Hong Jiang. Characterizing the performance of
Machinery.
inteloptanepersistentmemory:acloselookatitson-
DIMM buffering. In Proceedings of the Seventeenth

28. [32] ChaoyiRuan,YingqiangZhang,ChaoBi,XiaosongMa,
EuropeanConferenceonComputerSystems,pages488–
Hao Chen,Feifei Li,Xinjun Yang,Cheng Li,Ashraf
505,RennesFrance,March2022.ACM.
Aboulnaga,andYinlongXu. PersistentMemoryDis-
aggregationforCloud-NativeRelationalDatabases. In

29. [40] JianXuandStevenSwanson. NOVA:alog-structured
Proceedingsofthe28thACMInternationalConference
filesystemforhybridvolatile/non-volatilemainmem-
onArchitecturalSupportforProgrammingLanguages
ories. In Proceedings of the 14th Usenix Conference
andOperatingSystems,Volume3,ASPLOS2023,pages
onFileandStorageTechnologies,FAST’16,pages323–
498–512,NewYork,NY,USA,March2023.Associa-
338,USA,February2016.USENIXAssociation.
tionforComputingMachinery.

30. [33] HarisVolos,SankethNalli,SankarlingamPanneersel- [41] GuangyanZhang,DanFeng,KeqinLi,ZiliShao,Nong
vam,VenkatanathanVaradarajan,PrashantSaxena,and Xiao,JinXiong,andWeiminZheng. Designandappli-
MichaelM.Swift. Aerie:flexiblefile-systeminterfaces cationofnewstoragesystems. FrontiersofInformation
tostorage-classmemory. InProceedingsoftheNinth Technology&ElectronicEngineering,24(5):633–636,
EuropeanConferenceonComputerSystems,EuroSys May2023.
’14,pages1–14,NewYork,NY,USA,April2014.As-

31. [42] Xiaoyi Zhang, Dan Feng, Yu Hua, and Jianxi Chen.
sociationforComputingMachinery.
A Cost-Efficient NVM-Based Journaling Scheme for

32. [34] JingWang,YouyouLu,QingWang,MinhuiXie,Keji FileSystems. In2017IEEEInternationalConference
Huang, and Jiwu Shu. Pacman: An Efficient Com- onComputerDesign(ICCD),pages57–64,November
pactionApproachforLog-StructuredKey-ValueStore 2017.
USENIX Association 23rd USENIX Conference on File and Storage Technologies 33

<!-- PAGE 17 -->

33. [43] Shengan Zheng, Morteza Hoseinzadeh, and Steven Evaluation
Swanson. Ziggurat: A Tiered File System for Non-
Due to the large amountofexperimentaldata presentedin
VolatileMainMemoriesandDisks. In17thUSENIX
the paper and the slow performance of standard Ext-4 in
ConferenceonFileandStorageTechnologies(FAST19),
synchronizationtestcases,reproducingallexperimentsduring
pages207–219,2019.
artifactevaluationcouldincursignificanttimecost.Toaddress

34. [44] ShawnZhong,ChenhaoYe,GuanzhouHu,SuyanQu, this,we have streamlined the experiments into three main
Andrea Arpaci-Dusseau,Remzi Arpaci-Dusseau,and claims and provided the necessary experimental scripts to
Michael Swift. MadFS: Per-File Virtualization for validatetheseclaims.Thefollowingarethethreeclaims:
Userspace Persistent Memory Filesystems. In 21st
USENIXConferenceonFileandStorageTechnologies C1: NVLogcanleverageNVMandDRAMtoseparately
(FAST23),pages265–280,2023. handlesynchronouswritesandotherrequests,achiev-
ingoptimalperformanceundercomplexmixedread,
asynchronous write, and synchronous write work-
A ArtifactAppendix
loads.Tovalidatethisclaim,wedesignedperformance
testswithdifferentread/writeratios(R/W=0/10,3/7,5/5,
Abstract
7/3),where 50% of the writes are set as synchronous.
TheartifactprovidesthesourcecodeofourNVLogprototype. NVLog is expected to outperform NOVA,SPFS,and
ItincludesamodifiedLinuxkernelthatimplementsNVLog, Ext4inthesetests.
andaseriesofutilitiesforconfigurationandevaluation.
C2: Whenperformingsub-pagegranularitysynchronous
writes,NVLogcanachieveoptimalperformanceby
Scope fullyutilizingthebyte-granularitycharacteristicsof
NVM.Tovalidatethisclaim,weconductedsynchronous
ThisartifactincludesaLinuxkernelwiththeimplementation
writeperformancetestsata64Bgranularity.NVLogis
ofdesignsdescribedinthepaper,alongwithrelevantscripts
expectedtooutperformNOVA,SPFS,andExt4inthese
anddocumentation.Itsupportsperformanceevaluationand
tests.
facilitatesadeeperunderstandingofthepaper’sdesigndetails.
C3: DuetoNVLog’sdesign,whichsupportsgarbagecol-
Contents lection,ittemporarilyoccupiesonlyasmallamount
ofNVM.Tovalidatethisclaim,weconductedan80GB
TheNVLogartifactconsistsofthreemaincomponents:
synchronouswritetestonNVLog.Duringmostofthe
1. ModifiedLinuxKernel(/linux-5.15.125):This process,theNVMusageshouldbelessthanthewrite
isthecoreoftheartifact,containingtheimplementation volume,andaftergarbagecollectioniscompleted,the
ofNVLog’sdesign. NVM usage shouldbe less than 1% ofthe totalwrite
volume.
2. Utility Scripts: These include scripts for setting up
the environment and compiling the kernel (/dev_vm),
aswellasscriptsforconfiguringNVLoginuserspace
(/utils).
3. Documentation:Thisincludes/README.mdandaddi-
tionalREADMEfileslinkedwithin.
Additionally,theartifactprovidesinstructionsandscriptsfor
performanceevaluationofNVLogin/ae,supportingartifact
evaluationandfuturework.
Hosting
TheartifactisavailableonGitHub: https://github.com
/BugJLU/NVLog.
Requirements
Torunthisprototypeandreproducetheexperimentalresults
inthispaper,IntelOptanePMEMisrequired.
34 23rd USENIX Conference on File and Storage Technologies USENIX Association

