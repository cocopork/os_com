# References

1. of2MB.Thelog-structureddesignofNOVAfragmentsfree
space;NOVAdoesnotseektopreventthis.Thefree-space [1] 1996. XFSFilesystemStructure. https://xfs.org/docs/xfsdocs-xml-
allocatorinotherPMfilesystemsignoresfragmentationand dev/XFS_Filesystem_Structure//tmp/en-US/html/index.html.
physicalalignment,causingadecreaseinhugepages.WineFS [2] 2012. SymasLightningMemory-MappedDatabase. https://symas.
com/products/lightning-memory-mapped-database/.
isthefirstPMfilesystemthathashugepage-friendlinessas

2. [3] 2015.XFS:DAXsupport.https://lwn.net/Articles/635514/.
aprimarydesignconcernandshowsthathugepagescanbe

3. [4] 2017.RocksDB|Apersistentkey-valuestore.http://rocksdb.org.
achievedwithouthighspaceamplification. [5] 2019.Redis:In-memorydatastructurestore.https://pmem.io/2020/
AginginPMfilesystems.Priorworkhasstudiedaging 09/25/memkeydb.html.

4. [6] 2020. Intel Optane DC Persistent Memory. https://www.intel.
infilesystemsonmagneticharddrives[43]andSSDs[13,
com/content/www/us/en/architecture-and-technology/optane-dc-
14, 26]. While prior work has studied aging on emulated persistent-memory.html
persistent memory [26], our work is the first to not only [7] Nitin Agrawal, Andrea C Arpaci-Dusseau, and Remzi H Arpaci-
understand the problems that occur with aging on actual Dusseau.2009.Generatingrealisticimpressionsforfile-systembench-
marking.ACMTransactionsonStorage(TOS)5,4(2009),1–30.
PM,butalsoaddressitviaWineFS.

5. [8] NitinAgrawal,WilliamJBolosky,JohnRDouceur,andJacobRLorch.
TLBeffects.Thecorrelationofincreasedperformancedue
2007.Afive-yearstudyoffile-systemmetadata.ACMTransactionson
tolargerTLBreachandcoarserTLBmappingsonPMwas Storage(TOS)3,3(2007),9–es.
notedbypriorwork[32],butWineFSisthefirsttoexplain [9] NadavAmit,AmyTai,andMichaelWei.2020.Don’tshootdownTLB
shootdowns!.InProceedingsoftheFifteenthEuropeanConferenceon
thereasonbehindtheseobservations.Recentwork[9]also
ComputerSystems.1–14.
speaksabouttheperilsofTLBshootdowns,thoughnotin

6. [10] Thomas E Anderson, Marco Canini, Jongyul Kim, Dejan Kostić,
thecontextofPM. YoungjinKwon,SimonPeter,WaleedReda,HenryNSchuh,andEm-
Fsyncoverhead.PMfilesystemslikeBPFS[12],PMFS[40], mettWitchel.2020.Assise:PerformanceandAvailabilityviaClient-
local{NVM}inaDistributedFileSystem.In14th{USENIX}Sympo-
NOVA[49],Strata[28],andSplitFS[25]havereducedthe
siumonOperatingSystemsDesignandImplementation({OSDI}20).
overheadof fsync().However,thelog-structuringorcopy- 1011–1027.
on-writedesignofNOVA,Strata,andSplitFScausesfragmen- [11] JungsikChoi,JiwonKim,andHwansooHan.2017.EfficientMemory
tationandreduceshugepages.PMFSusesasinglejournal MappedFileI/OforIn-MemoryFileSystems.In9thUSENIXWork-
shoponHotTopicsinStorageandFileSystems,HotStorage2017,Santa
thatbecomesthebottleneckinmulti-threadedapplications.
Clara,CA,USA,July10-11,2017. https://www.usenix.org/conference/
WineFSusesfine-grainedper-CPUundojournalwhichmini-
hotstorage17/program/presentation/choi
mizesfsync()overheadwithouttradingoffhugepages. [12] JeremyCondit,EdmundB.Nightingale,ChristopherFrost,EnginIpek,
BenjaminLee,DougBurger,andDerrickCoetzee.2009. BetterI/O
ThroughByte-addressable,PersistentMemory.InProceedingsofthe
7 Conclusion ACMSIGOPS22ndSymposiumonOperatingSystemsPrinciples(SOSP
’09).133–146.
ThispaperpresentsWineFS,ahugepage-awarePMfilesys-

7. [13] AlexanderConway,AineshBakshi,YizhengJiao,WilliamJannen,Yang
tem.WineFSdemonstratesthatitispossibletodesignafile Zhan,JunYuan,MichaelA.Bender,RobJohnson,BradleyC.Kuszmaul,
systemthatachievesgoodperformanceforapplicationsac- DonaldE.Porter,JunYuan,andMartinFarach-Colton.2017. File
cessingPMviaeithermemory-mappedfilesorsystemcalls. SystemsFatedforSenescence?Nonsense,SaysScience!.InProceedings
ofthe15thUSENIXConferenceonFileandStorageTechnologies(FAST
WineFS revisits a number of file-system design choices in
17).45–58.
thelightofhugepage-awareness.Thedesignof WineFSal-

8. [14] AlexConway,EricKnorr,YizhengJiao,MichaelABender,William
lows it to resist aging, offering the same performance in Jannen,RobJohnson,DonaldPorter,andMartinFarach-Colton.2019.
theagedandunagedsetting.WineFSispubliclyavailableat Filesystemaging:It’smoreusagethanfullness.In11thUSENIXWork-
https://github.com/utsaslab/winefs. shoponHotTopicsinStorageandFileSystems(HotStorage19).

9. [15] BrianF.Cooper,AdamSilberstein,ErwinTam,RaghuRamakrishnan,
andRussellSears.2010. Benchmarkingcloudservingsystemswith
Acknowledgments YCSB.InProceedingsofthe1stACMsymposiumonCloudcomputing.
ACM,143–154.
Wethankourshepherd,HaiboChen,andtheanonymous [16] MingkaiDong,HengBu,JifeiYi,BenchaoDong,andHaiboChen.
2019. Performance and Protection in the ZoFS User-Space NVM
reviewersatSOSP21andOSDI21fortheirinsightfulcom-
FileSystem.InProceedingsofthe27thACMSymposiumonOperat-
mentsandsuggestions.ThisworkwassupportedbyNSF
ingSystemsPrinciples(Huntsville,Ontario,Canada)(SOSP’19).As-
CAREER#1751277,theUTAustin-PortugalBigHPCproject sociationforComputingMachinery,NewYork,NY,USA,478–493.
(POCI-01-0247-FEDER-045924) We thank Intel for gener- https://doi.org/10.1145/3341301.3359637
ouslyprovidingaccesstothetestbedusedinourevaluation. [17] JohnRDouceurandWilliamJBolosky.1999. Alarge-scalestudy
offile-systemcontents. ACMSIGMETRICSPerformanceEvaluation
WethankthemembersandcompaniesofthePDLConsor-
Review27,1(1999),59–70.
tium(Amazon,Facebook,Google,HPE,Hitachi,IBM,Intel,

10. [18] Facebook.2017.RocksDB|Apersistentkey-valuestore.http://rocksdb.
Microsoft, NetApp, Oracle, Pure Storage, Salesforce, Sam- org.
sung,Seagate,TwoSigma,andWesternDigital)andVMware [19] AlexandraFedorova,CraigMustard,IvanBeschastnikh,JuliaRubin,
fortheirinterest,insights,feedback,andsupport. AugustineWong,SvetozarMiucin,andLouisYe.2018.Performance
817

<!-- PAGE 15 -->
WineFS:ahugepage-awarefilesystemforpersistentmemorythatagesgracefully SOSP’21,October26–29,2021,VirtualEvent,Germany
comprehensionatWiredTiger.InProceedingsofthe2018ACMJoint boundedblack-boxcrashtesting.In13th {USENIX}Symposiumon
MeetingonEuropeanSoftwareEngineeringConferenceandSymposium OperatingSystemsDesignandImplementation({OSDI}18).33–50.
ontheFoundationsofSoftwareEngineering,ESEC/SIGSOFTFSE2018, [38] PostgreSQL.1996. PostgreSQL:TheWorld’sMostAdvancedOpen
LakeBuenaVista,FL,USA,November04-09,2018.83–94. https://doi. SourceRelationalDatabase.https://www.postgresql.org/.
org/10.1145/3236024.3236081 [39] Memhive PostgreSQL. 2020. Announcing Memhive PostgreSQL.

11. [20] Google.2021.Colossusunderthehood:apeekintoGoogle’sscalable https://www.postgresql.org/about/news/announcing-memhive-
storagesystem.https://cloud.google.com/blog/products/storage-data- postgresql-2088/.
transfer/a-peek-behind-colossus-googles-file-system. [40] DulloorSubramanyaRao,SanjayKumar,AnilKeshavamurthy,Philip

12. [21] ChristophHellwig.2009. XFS:thebigstoragefilesystemforLinux. Lantz,DheerajReddy,RajeshSankaran,andJeffJackson.2014.System
login::themagazineofUSENIX&SAGE34,5(OCT)(2009),10–18. softwareforpersistentmemory.InNinthEurosysConference2014,
https://dialnet.unirioja.es/servlet/articulo?codigo=4957012 EuroSys2014,Amsterdam,TheNetherlands,April13-16,2014.15:1–

13. [22] Intel.2018.PersistentMemoryDevelopmentKit.http://pmem.io. 15:15. https://doi.org/10.1145/2592798.2592814

14. [23] Intel.2018. PmemKV|Key/ValueDatastoreforPersistentMemory. [41] StorageReview.2019. IntelOptaneDCPersistentMemoryModule
https://github.com/pmem/pmemkv. (PMM).https://www.storagereview.com/intel_optane_dc_persistent_

15. [24] JosephIzraelevitz,JianYang,LuZhang,JunoKim,XiaoLiu,Amir- memory_module_pmm.
saman Memaripour, Yun Joon Soh, Zixuan Wang, Yi Xu, Subra- [42] DenisSerenyi.2017.Cluster-LevelStorage@Google.Keynoteatthe
manya R. Dulloor, Jishen Zhao, and Steven Swanson. 2019. Ba- 2ndJointInternationalWorkshoponParallelDataStorageandData
sicPerformanceMeasurementsoftheIntelOptaneDCPersistent IntensiveScalableIntensiveComputingSystems.
Memory Module. CoRR abs/1903.05714 (2019). arXiv:1903.05714 [43] KeithASmithandMargoISeltzer.1997.Filesystemaging-increasing
http://arxiv.org/abs/1903.05714 therelevanceoffilesystembenchmarks.InProceedingsofthe1997ACM

16. [25] RohanKadekodi,SeKwonLee,SanidhyaKashyap,TaesooKim,and SIGMETRICSinternationalconferenceonMeasurementandmodelingof
VijayChidambaram.2019.SplitFS:AFileSystemthatMinimizesSoft- computersystems.ACM,203–213.
wareOverheadinFileSystemsforPersistentMemory.InProceedings [44] StevenSwanson.2019.RedesigningFileSystemsforNonvolatileMain
ofthe27thACMSymposiumonOperatingSystemsPrinciples(SOSP’19). Memory.IEEEMicro39,1(2019),62–64. https://doi.org/10.1109/MM.
Ontario,Canada. 2018.2886443

17. [26] SaurabhKadekodi,VaishnavhNagarajan,andGregoryRGanger.2018. [45] AdamSweeney,DougDoucette,WeiHu,CurtisAnderson,MikeNishi-
Geriatrix:Agingwhatyouseeandwhatyoudon’tsee.Afilesystem moto,andGeoffPeck.1996. ScalabilityintheXFSFileSystem..In
agingapproachformodernstoragesystems.In2018{USENIX}Annual USENIXAnnualTechnicalConference,Vol.15.
TechnicalConference({USENIX}{ATC}18).691–704. [46] VasilyTarasov,ErezZadok,andSpencerShepler.2016.Filebench:A

18. [27] Linuxkerneldevelopers.2008. LinuxPOSIXfilesystemtestsuite. flexibleframeworkforfilesystembenchmarking.login:TheUSENIX
https://lwn.net/Articles/276617/. Magazine41,1(2016),6–12.

19. [28] YoungjinKwon,HenriqueFingler,TylerHunt,SimonPeter,Emmett [47] YifanWang.2012.Astatisticalstudyforfilesystemmetadataonhigh
Witchel,andThomasE.Anderson.2017.Strata:ACrossMediaFile performancecomputingsites. Master’sthesis,SoutheastUniversity
System.InProceedingsofthe26thSymposiumonOperatingSystems (2012).
Principles,Shanghai,China,October28-31,2017.460–477. https://doi. [48] AndrewWilson.2008.ThenewandimprovedFileBench.In6thUSENIX
org/10.1145/3132747.3132770 ConferenceonFileandStorageTechnologies(FAST08).

20. [29] SeKwonLee,JayashreeMohan,SanidhyaKashyap,TaesooKim,and [49] JianXuandStevenSwanson.2016.NOVA:ALog-structuredFileSys-
VijayChidambaram.2019. Recipe:convertingconcurrentDRAM temforHybridVolatile/Non-volatileMainMemories.In14thUSENIX
indexestopersistent-memoryindexes.InProceedingsofthe27thACM ConferenceonFileandStorageTechnologies,FAST2016,SantaClara,
SymposiumonOperatingSystemsPrinciples,SOSP2019,Huntsville,ON, CA,USA,February22-25,2016.323–338. https://www.usenix.org/
Canada,October27-30,2019,TimBrechtandCareyWilliamson(Eds.). conference/fast16/technical-sessions/presentation/xu
ACM,462–477. https://doi.org/10.1145/3341301.3359635 [50] JianXu,LuZhang,AmirsamanMemaripour,AkshathaGangadharaiah,

21. [30] Linux.2019. DirectAccessforfiles. https://www.kernel.org/doc/ AmitBorase,TamiresBritoDaSilva,StevenSwanson,andAndyRudoff.
Documentation/filesystems/dax.txt. 2017.NOVA-Fortis:AFault-TolerantNon-VolatileMainMemoryFile

22. [31] LMDB.2012. DatabaseMicrobenchmarks. http://www.lmdb.tech/ System.InProceedingsofthe26thSymposiumonOperatingSystems
bench/microbench/. Principles,Shanghai,China,October28-31,2017.ACM,478–496. https:

23. [32] Tony Mason, Thaleia Dimitra Doudali, Margo Seltzer, and Ada //doi.org/10.1145/3132747.3132761
Gavrilovska.2020. UnexpectedperformanceofIntel®OptaneDC [51] JianYang,JunoKim,MortezaHoseinzadeh,JosephIzraelevitz,and
PersistentMemory. IEEEComputerArchitectureLetters19,1(2020), StevenSwanson.2020.AnEmpiricalGuidetotheBehaviorandUse
55–58. ofScalablePersistentMemory.In18thUSENIXConferenceonFileand

24. [33] AvantikaMathur,MingmingCao,SuparnaBhattacharya,AlexTomas StorageTechnologies,FAST2020,SantaClara,CA,USA,February24-27,
AndreasDilgeand,andLaurentVivier.2007.TheNewExt4filesystem: 2020,SamH.NohandBrentWelch(Eds.).USENIXAssociation,169–
CurrentStatusandFuturePlans.InOttawaLinuxSymposium(OLS 182. https://www.usenix.org/conference/fast20/presentation/yang
’07).Ottawa,Canada. [52] JunchengYang,YaoYue,andKVRashmi.2021.Segcache:amemory-

25. [34] AvantikaMathur,MingmingCao,SuparnaBhattacharya,Andreas efficientandscalablein-memorykey-valuecacheforsmallobjects.In
Dilger,AlexTomas,andLaurentVivier.2007.Thenewext4filesystem: 18th{USENIX}SymposiumonNetworkedSystemsDesignandImple-
currentstatusandfutureplans.InProceedingsoftheLinuxsymposium, mentation({NSDI}21).
Vol.2.Citeseer,21–33. [53] ShenganZheng,MortezaHoseinzadeh,andStevenSwanson.2019.

26. [35] Memcached.2019.TheVolatileBenefitofPersistentMemory.https: Ziggurat:ATieredFileSystemforNon-VolatileMainMemoriesand
//memcached.org/blog/persistent-memory/. Disks.In17thUSENIXConferenceonFileandStorageTechnologies,

27. [36] DutchTMeyerandWilliamJBolosky.2012. Astudyofpractical FAST2019,Boston,MA,February25-28,2019.207–219. https://www.
deduplication.ACMTransactionsonStorage(ToS)7,4(2012),1–20. usenix.org/conference/fast19/presentation/zheng

28. [37] JayashreeMohan,AshlieMartinez,SoujanyaPonnapalli,PandianRaju,
andVijayChidambaram.2018.Findingcrash-consistencybugswith
818

