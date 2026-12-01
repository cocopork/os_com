# References

The PDF uses a two-column bibliography. The extracted text below preserves all 47 entries, although the two columns are interleaved by the PDF text layer.

References onArchitecturalSupportforProgrammingLanguagesand
OperatingSystems,pages399–411.ACM,2016.
[1] V. Aurora. Soft update, hard problems.
https://lwn.net/Articles/339337/,2009. [17] R.Konishi,Y.Amagai,K.Sato,H.Hifumi,S.Kihara,and
S. Moriai. The linuximplementationof a log-structured
[2] V.Chidambaram,T.S.Pillai,A.C.Arpaci-Dusseau,and
file system. ACM SIGOPS Operating Systems Review,
R. H. Arpaci-Dusseau. Optimistic crash consistency.
40(3):102–107,2006.
In Proceedings of the Twenty-Fourth ACM Symposium
on Operating Systems Principles, pages 228–243. ACM, [18] E. Kustarz. Zfs-the last word in file systems.
2013. http://www.opensolaris.org/os/community/zfs/,2008.
[3] V. Chidambaram,T. Sharma, A. C. Arpaci-Dusseau,and [19] C.Lee,D.Sim,J.Hwang,andS.Cho. F2fs:Anewfile
R.H.Arpaci-Dusseau. Consistencywithoutordering. In systemforflashstorage. In13thUSENIXConferenceon
FAST,page9,2012. FileandStorageTechnologies(FAST15),pages273–286,
2015.
[4] J. Condit, E. B. Nightingale, C. Frost, E. Ipek, B. Lee,
D. Burger, and D. Coetzee. Better i/o through byte- [20] E.Lee,H.Bahn,andS.H.Noh. Unioningofthebuffer
addressable, persistent memory. In Proceedings of the cacheandjournalinglayerswithnon-volatilememory. In
ACM SIGOPS 22nd symposium on Operating systems USENIX Conference on File and Storage Technologies,
principles,pages133–146.ACM,2009. pages73–80,2013.
[5] Supporting filesystems in persistent memory. [21] R. Liu and H. Chen. Ssmalloc: a low-latency, locality-
https://lwn.net/Articles/610174/,2014. consciousmemoryallocatorwithstableperformancescal-
ability. In Proceedings of the Asia-Pacific Workshop on
[6] Support ext4 on nv-dimms.
Systems,page15.ACM,2012.
http://lwn.net/Articles/588218/,2014.
[22] K.McKusick. Journalingsoftupdates. InBSDCan,2010.
[7] M.Dong,Q.Yu,X.Zhou,Y.Hong,H.Chen,andB.Zang.
Rethinkingbenchmarkingfornvm-basedfilesystems. In [23] M. K. McKusick, G. R. Ganger, et al. Soft updates: A
Proceedingsofthe7thACMSIGOPSAsia-PacificWork- techniqueforeliminatingmostsynchronouswritesinthe
shoponSystems,pages20:1–20:7,2016. fastfilesystem. InUSENIXAnnualTechnicalConference,
FREENIXTrack,pages1–17,1999.
[8] S. R. Dulloor, S. Kumar, A. Keshavamurthy, P. Lantz,
D.Reddy,R.Sankaran,andJ.Jackson. Systemsoftware [24] C.Min,K.Kim,H.Cho,S.-W.Lee,andY.I.Eom. Sfs:
forpersistentmemory. InProceedingsoftheNinthEuro- randomwriteconsideredharmfulinsolidstatedrives. In
peanConferenceonComputerSystems,2014. FAST,page12,2012.
[9] C. Frost, M. Mammarella, E. Kohler, A. de los Reyes, [25] J.Ou,J.Shu,andY.Lu. Ahighperformancefilesystem
S. Hovsepian, A. Matsuoka, and L. Zhang. Generalized for non-volatilemain memory. In European Conference
filesystemdependencies.InSOSP,pages307–320.ACM, onComputerSystems,2016.
2007. [26] S.Pelley,P.M.Chen,andT.F.Wenisch. Memorypersis-
[10] G.R.Ganger,M.K.McKusick,C.A.Soules,andY.N. tency. InISCA,pages265–276.ACM,2014.
Patt. Soft updates: a solution to the metadata update [27] C.PM,N.WT,S.Chandra,C.Aycock,G.Rajamani,and
probleminfilesystems. ACMTransactionsonComputer D.Lowell. Theriofilecache:Survivingoperatingsystem
Systems(TOCS),18(2):127–153,2000. crashes. InASPLOS,1996.
[11] G.R.GangerandY.N.Patt.Metadataupdateperformance [28] V. Prabhakaran, L. N. Bairavasundaram, N. Agrawal,
infilesystems. InProceedingsofthe1stUSENIXconfer- H. S. Gunawi, A. C. Arpaci-Dusseau, and R. H. Arpaci-
ence on Operating Systems Design and Implementation. Dusseau. Ironfilesystems. InProceedingsoftheTwen-
USENIXAssociation,1994. tieth ACM Symposium on Operating Systems Principles,
[12] R.Hagmann. Reimplementingthecedarfilesystemusing SOSP’05,pages206–220.ACM,2005.
loggingandgroupcommit. InSOSP.ACM,1987. [29] V.Prabhakaran,T.L.Rodeheffer,andL.Zhou. Transac-
[13] V. Henson. Khb: A filesystems reading list. tionalflash. InOSDI,pages147–160,2008.
https://lwn.net/Articles/196292/,2006. [30] O.Rodeh,J.Bacik,andC.Mason. Btrfs:Thelinuxb-tree
[14] D.Hitz,J.Lau,andM.A.Malcolm.Filesystemdesignfor filesystem. ACMTransactionsonStorage(TOS),9(3):9,
annfsfileserverappliance.InUSENIXwinter,volume94, 2013.
1994. [31] M.RosenblumandJ.K.Ousterhout. Thedesignandim-
[15] H. Kimura. Foedus: Oltp engine for a thousand cores plementationofalog-structuredfilesystem. ACMTrans-
and nvram. In Proceedings of the 2015 ACM SIGMOD actionsonComputerSystems(TOCS),10(1):26–52,1992.
InternationalConferenceonManagementofData,pages [32] A. M. Rudoff. Deprecating the pcom-
691–706.ACM,2015. mit instruction. https://software.intel.com/en-
[16] A.Kolli,S.Pelley,A.Saidi,P.M.Chen,andT.F.Wenisch. us/blogs/2016/09/12/deprecate-pcommit-instruction,
High-performancetransactionsforpersistentmemories.In 2016.
ProceedingsoftheTwenty-FirstInternationalConference [33] S. M. Rumble, A. Kejriwal, and J. Ousterhout. Log-
structured memory for dram-based storage. In Proceed-
730 2017 USENIX Annual Technical Conference USENIX Association

<!-- PAGE 14 -->
ingsofthe12thUSENIXConferenceonFileandStorage volatile byte-addressable memory. In FAST, volume 11,
Technologies(FAST14),pages1–16,2014. pages61–75,2011.
[34] M.Seltzer,K.Bostic,M.K.McKusick,andC.Staelin.An [41] H. Volos, S. Nalli, S. Panneerselvam, V. Varadarajan,
implementationofalog-structuredfilesystemforunix.In P.Saxena,,andM.M.Swift. Aerie:Flexiblefile-system
ProceedingsoftheUSENIXWinter1993ConferencePro- interfacestostorage-classmemory. InProceedingsofthe
ceedings on USENIX Winter 1993 Conference Proceed- NinthEuro-peanConferenceonComputerSystems(Eu-
ings,pages3–3.USENIXAssociation,1993. roSys14),page14:114:14,2014.
[35] M.I.Seltzer,G.R.Ganger,M.K.McKusick,K.A.Smith, [42] H. Volos, A. J. Tack, and M. M. Swift. Mnemosyne:
C.A.Soules,andC.A.Stein. Journalingversussoftup- Lightweightpersistentmemory. ACMSIGPLANNotices,
dates:Asynchronousmeta-dataprotectioninfilesystems. 46(3):91–104,2011.
InUSENIXAnnualTechnicalConference,GeneralTrack,
[43] M. Wu and W. Zwaenepoel. envy: A non-volatile,main
pages71–84,2000.
memorystoragesystem. InASPLOS,1994.
[36] M.I.Seltzer,G.R.Ganger,M.K.McKusick,K.A.Smith,
[44] X.WuandA.Reddy.Scmfs:afilesystemforstorageclass
C.A.N.Soules,andC.A.Stein.Journalingversussoftup-
memory.InProceedingsof2011InternationalConference
dates:Asynchronousmeta-dataprotectioninfilesystems.
for High Performance Computing, Networking, Storage
InUsenixATC,2000.
andAnalysis,page39.ACM,2011.
[37] D. Sengupta, Q. Wang, H. Volos, L. Cherkasova, J. Li,
[45] J. Xu and S. Swanson. Nova: A log-structured file sys-
G.Magalhaes,andK.Schwan.Aframeworkforemulating
tem for hybrid volatile/non-volatile main memories. In
non-volatile memory systemswith different performance
USENIX Conference on File and Storage Technologies,
characteristics. In Proceedings of the 6th ACM/SPEC
pages323–338,2016.
International Conference on Performance Engineering,
[46] J.Yang,Q.Wei,C.Chen,C.Wang,K.L.Yong,andB.He.
pages317–320.ACM,2015.
Nv-tree:Reducingconsistencycostfornvm-basedsingle
[38] E. Sha, X. Chen, Q. Zhuge, L. Shi, and W. Jiang. De-
level systems. In 13th USENIX Conference on File and
signingan efficient persistent in-memory filesystem. In
StorageTechnologies(FAST15),pages167–181,2015.
IEEENon-VolatileMemorySystemandApplicationsSym-
[47] J.Zhao,S.Li,D.H.Yoon,Y.Xie,andN.P.Jouppi. Kiln:
posium,pages1–6,2015.
Closing the performance gap between systems with and
[39] Silicon Graphics International Corp. Xfs: without persistence support. In Proceedings of the 46th
A high-performance journaling file system. AnnualIEEE/ACMInternationalSymposiumonMicroar-
http://oss.sgi.com/projects/xfs,2012. chitecture,pages421–432.ACM,2013.
[40] S.Venkataraman,N.Tolia,P.Ranganathan,R.H.Camp-
bell,etal. Consistentanddurabledatastructuresfornon-
USENIX Association 2017 USENIX Annual Technical Conference 731

