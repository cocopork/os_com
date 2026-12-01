# References

1. soft-updates-esqueupdatesforsimpleoperations(e.g.,cre-
atingafile)andundojournalinginmorecomplicatedcases. [1] BTRFS documentation. https://
Unlike ArckFS, SQUIRRELFS uses only synchronous soft btrfs.readthedocs.io/en/latest/.
400 18th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 16 -->

2. [2] Compute Express Link (CXL) specification. [16] JamesBornholt,AntoineKaufmann,JialinLi,Arvind
https://www.computeexpresslink.org/download- Krishnamurthy,EminaTorlak,andXiWang.Specifying
the-specification. andcheckingfilesystemcrash-consistencymodels. In
ProceedingsoftheTwenty-FirstInternationalConfer-

3. [3] Direct Access for files. https://www.kernel.org/
ence on ArchitecturalSupportforProgramming Lan-
doc/Documentation/filesystems/dax.txt.
guagesandOperatingSystems,ASPLOS,pages83–98,

4. [4] Filebench. https://sourceforge.net/projects/ Atlanta,GA,USA,April2016.
filebench/.

5. [17] Tej Chajed,JosephTassarotti,MarkTheng,M. Frans

6. [5] Linux test project. https://linux-test- Kaashoek, and Nickolai Zeldovich. Verifying the
project.github.io/. DaisyNFSconcurrentandcrash-safefilesystemwith
sequentialreasoning. In16thUSENIXSymposiumon

7. [6] LMDB. http://www.lmdb.tech.
OperatingSystemsDesignandImplementation(OSDI

8. [7] Rocksdb. https://rocksdb.org/. 22),pages447–463,Carlsbad,CA,July2022.USENIX
Association.

9. [8] Rustforlinux. https://rust-for-linux.com/.

10. [18] Haogang Chen,Tej Chajed,Alex Konradi,Stephanie

11. [9] Typestate programming. https://docs.rust-
Wang,Atalay˙Ileri,AdamChlipala,M.FransKaashoek,
embedded.org/book/static-guarantees/
andNickolaiZeldovich. Verifyingahigh-performance
typestate-programming.html.
crash-safefilesystemusingatreespecification. InPro-

12. [10] xfstests. https://github.com/kdave/xfstests. ceedingsofthe26thSymposiumonOperatingSystems
Principles,SOSP ’17,page 270–286,New York,NY,

13. [11] JonathanAldrich,JoshuaSunshine,DarpanSaini,and
USA,2017.AssociationforComputingMachinery.
Zachary Sparks. Typestate-oriented programming.
In Proceedings of the 24th ACM SIGPLAN Confer-

14. [19] HaogangChen,DanielZiegler,TejChajed,AdamChli-
enceCompaniononObjectOrientedProgrammingSys-
pala,M.FransKaashoek,andNickolaiZeldovich.Using
temsLanguagesandApplications,OOPSLA’09,page
crashhoarelogicforcertifyingthefscqfilesystem. In
1015–1022,NewYork,NY,USA,2009.Associationfor
Proceedingsofthe25thSymposiumonOperatingSys-
ComputingMachinery.
temsPrinciples,SOSP’15,page18–37,NewYork,NY,
USA,2015.AssociationforComputingMachinery.

15. [12] Sidney Amani, Alex Hixon, Zilin Chen, Christine
Rizkallah,PeterChubb,LiamO’Connor,JoelBeeren,

16. [20] VijayChidambaram. OrderlessandEventuallyDurable
Yutaka Nagashima, Japheth Lim, Thomas Sewell,
FileSystems.PhDthesis,UniversityofWisconsin,Madi-
JosephTuong,GabrieleKeller,TobyMurray,Gerwin
son,Aug2015.
Klein, and Gernot Heiser. Cogent: Verifying high-
assurancefilesystemimplementations. InProceedings

17. [21] VijayChidambaram,TusharSharma,AndreaC.Arpaci-
oftheTwenty-FirstInternationalConferenceonArchi-
Dusseau,andRemziH.Arpaci-Dusseau. Consistency
tecturalSupportforProgrammingLanguagesandOper-
Without Ordering. In Proceedings of the 10th Con-
atingSystems,ASPLOS’16,page175–188,NewYork,
ferenceonFileandStorageTechnologies(FAST’12),
NY,USA,2016.AssociationforComputingMachinery.
pages101–116,SanJose,California,February2012.

18. [13] ValerieAurora. Softupdates,hardproblems. https:

19. [22] BrianF.Cooper,AdamSilberstein,ErwinTam,Raghu
//lwn.net/Articles/339337/,July2009.
Ramakrishnan,andRussellSears. Benchmarkingcloud

20. [14] Piotr Balcer. Exploring the Software Ecosys- serving systems withycsb. In Proceedings ofthe 1st
tem for Compute Express Link (CXL) Memory. ACMSymposiumonCloudComputing,SoCC’10,page
https://pmem.io/blog/2023/05/exploring-the- 143–154,NewYork,NY,USA,2010.Associationfor
software-ecosystem-for-compute-express- ComputingMachinery.
link-cxl-memory/,May2023.

21. [23] MingkaiDongandHaiboChen. Softupdatesmadesim-

22. [15] James Bornholt, Rajeev Joshi, Vytautas Astrauskas, pleandfastonnon-volatilememory. In2017USENIX
BrendanCully,BernhardKragl,SethMarkle,KyleSauri, AnnualTechnicalConference(USENIXATC17),pages
DrewSchleit,GrantSlatton,SerdarTasiran,JacobVan 719–731,SantaClara,CA,July2017.USENIXAssoci-
Geffen,andAndrewWarfield. Usinglightweightformal ation.
methodstovalidateakey-valuestoragenodeinAmazon
S3.InACMSIGOPS28thSymposiumonOperatingSys- [24] SubramanyaR.Dulloor,SanjayKumar,AnilKeshava-
temsPrinciples(SOSP),pages836–850,October2021. murthy,PhilipLantz,DheerajReddy,RajeshSankaran,
USENIX Association 18th USENIX Symposium on Operating Systems Design and Implementation 401

<!-- PAGE 17 -->
andJeffJackson. Systemsoftwareforpersistentmem- [33] DanielJackson. SoftwareAbstractions. TheMITPress,
ory. In Proceedings of the Ninth European Confer- 2016.
ence on Computer Systems, EuroSys ’14, New York,

23. [34] Rohan Kadekodi, Saurabh Kadekodi, Soujanya Pon-
NY,USA,2014.AssociationforComputingMachinery.
napalli, Harshad Shirwadkar, Gregory R. Ganger,

24. [25] ChristopherFrost,MikeMammarella,EddieKohler,An- Aasheesh Kolli, and Vijay Chidambaram. Winefs:
drewdelosReyes,ShantHovsepian,AndrewMatsuoka, A hugepage-aware file system for persistent memory
andLeiZhang. Generalizedfilesystemdependencies. that ages gracefully. In Proceedings of the ACM
InProceedingsofTwenty-FirstACMSIGOPSSympo- SIGOPS28thSymposiumonOperatingSystemsPrin-
siumonOperatingSystemsPrinciples,SOSP’07,page ciples,SOSP’21,page804–818,NewYork,NY,USA,
307–320,NewYork,NY,USA,2007.Associationfor 2021.AssociationforComputingMachinery.
ComputingMachinery.

25. [35] Rohan Kadekodi, Se Kwon Lee, Sanidhya Kashyap,
TaesooKim,AasheeshKolli,andVijayChidambaram.

26. [26] GregoryR.GangerandYaleN.Patt. Metadataupdate
Splitfs:Reducingsoftwareoverheadinfilesystemsfor
performanceinfilesystems. InFirstSymposiumonOp-
persistent memory. In Proceedings of the 27th ACM
eratingSystemsDesignandImplementation(OSDI94),
SymposiumonOperatingSystemsPrinciples,SOSP’19,
Monterey,CA,November1994.USENIXAssociation.
page494–508,NewYork,NY,USA,2019.Association

27. [27] Jon Gjenset. Rust for Rustaceans. No Starch Press, forComputingMachinery.
2022.

28. [36] SamuelKalbfleisch,LukasWerling,andFrankBellosa.
Vinter:AutomaticNon-Volatilememorycrashconsis-

29. [28] Robert B. Hagmann. Reimplementing the cedar file
tencytestingforfullsystems. In2022USENIXAnnual
systemusingloggingandgroupcommit. InLesBelady,
Technical Conference (USENIX ATC 22),pages 933–
editor,Proceedings of the Eleventh ACM Symposium
950,Carlsbad,CA,July2022.USENIXAssociation.
onOperatingSystemPrinciples,SOSP1987,Stouffer
AustinHotel,Austin,Texas,USA,November8-11,1987, [37] SeulbaeKim,MengXu,SanidhyaKashyap,Jungyeon
pages155–162.ACM,1987. Yoon,WenXu,andTaesooKim. Findingsemanticbugs
infilesystemswithanextensiblefuzzingframework. In

30. [29] TravisHance,AndreaLattuada,ChrisHawblitzel,Jon
Proceedingsofthe27thACMSymposiumonOperating
Howell,RobJohnson,andBryanParno. Storagesys-
SystemsPrinciples,SOSP’19,page147–161,NewYork,
temsaredistributedsystems(soverifythemthatway!).
NY,USA,2019.AssociationforComputingMachinery.
InProceedingsofthe14thUSENIXConferenceonOp-
eratingSystemsDesignandImplementation,OSDI’20, [38] SteveKlabnikandCarolNichols. TheRustProgram-
USA,2020.USENIXAssociation. mingLanguage. NoStarchPress,USA,2018.

31. [30] Chris Hawblitzel, Jon Howell, Manos Kapritsos, Jay [39] YoungjinKwon,HenriqueFingler,TylerHunt,Simon
Lorch,BryanParno,JustineStephenson,SrinathSetty, Peter,EmmettWitchel,andThomasAnderson. Strata:
andBrianZill. Ironfleet:Provingpracticaldistributed Acrossmediafilesystem. InProceedingsofthe26th
systems correct. In Proceedings of the ACM Sympo- SymposiumonOperatingSystemsPrinciples,SOSP’17,
siumonOperatingSystemsPrinciples(SOSP).ACM- page460–477,NewYork,NY,USA,2017.Association
AssociationforComputingMachinery,October2015. forComputingMachinery.

32. [40] Ubuntu Bugs LaunchPad. Bug #317781: Ext4

33. [31] DaveHitz,JamesLau,andMichaelA.Malcolm. File
Data Loss. https://bugs.launchpad.net/ubuntu/
system design for an NFS file server appliance. In
+source/linux/+bug/317781?comments=all.
USENIXWinter1994TechnicalConference,SanFran-
cisco,California,USA,January 17-21,1994,Confer- [41] HayleyLeBlanc,ShankaraPailoor,OmSaranKRE,
enceProceedings,pages235–246. USENIXAssocia- Isil Dillig, James Bornholt, and Vijay Chidambaram.
tion,1994. Chipmunk:Investigatingcrash-consistencyinpersistent-
memoryfilesystems. InProceedingsoftheEighteenth

34. [32] MortezaHoseinzadehandStevenSwanson. Corundum:
EuropeanConferenceonComputerSystems,EuroSys
Statically-enforcedpersistentmemorysafety. In Pro-
’23,page718–733,NewYork,NY,USA,2023.Associ-
ceedingsofthe26thACMInternationalConferenceon
ationforComputingMachinery.
ArchitecturalSupportforProgrammingLanguagesand
OperatingSystems,ASPLOS’21,page429–442,New [42] R. Lorie. Physical Integrity in a Large Segmented
York,NY,USA,2021.AssociationforComputingMa- Database. ACMTransactionsonDatabases,2(1):91–
chinery. 104,1977.
402 18th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

<!-- PAGE 18 -->

35. [43] MarshallKirkMcKusickandGregoryR.Ganger. Soft [53] HelgiSigurbjarnarson,JamesBornholt,EminaTorlak,
updates:Atechniqueforeliminatingmostsynchronous and Xi Wang. Push-Button verification of file sys-
writesinthefastfilesystem. In1999USENIXAnnual tems via crash refinement. In 12th USENIX Sympo-
TechnicalConference(USENIXATC99),Monterey,CA, siumonOperatingSystemsDesignandImplementation
June1999.USENIXAssociation. (OSDI16),pages1–16,Savannah,GA,November2016.
USENIXAssociation.

36. [44] Marshall Kirk McKusick, George Neville-Neil, and
Robert N.M. Watson. The Design and Implementa- [54] RobertE.StromandShaulaYemini. Typestate:Apro-
tionoftheFreeBSDOperatingSystem. Addison-Wesley gramminglanguageconceptforenhancingsoftwarere-
Professional,2ndedition,2014. liability. IEEETransactionsonSoftwareEngineering,
SE-12(1):157–171,1986.

37. [45] SamanthaMiller,KaiyuanZhang,MengqiChen,Ryan
Jennings,AngChen,DanyangZhuo,andThomasAn- [55] JacobVanGeffen,XiWang,EminaTorlak,andJames
derson. Highvelocity kernelfile systems with bento. Bornholt. Synthesis-AidedCrashConsistencyforStor-
In19thUSENIXConferenceonFileandStorageTech- age Systems. In Karim Ali and Guido Salvaneschi,
nologies(FAST21),pages65–79.USENIXAssociation, editors,37thEuropeanConferenceonObject-Oriented
February2021. Programming(ECOOP2023),volume263ofLeibnizIn-
ternationalProceedingsinInformatics(LIPIcs),pages

38. [46] Jayashree Mohan, Ashlie Martinez, Soujanya Ponna-
35:1–35:26,Dagstuhl,Germany,2023.SchlossDagstuhl
palli,Pandian Raju,and Vijay Chidambaram. Crash-
–Leibniz-ZentrumfürInformatik.
Monkey and ACE: Systematically testing file-system
crashconsistency. ACMTrans.Storage,15(2),apr2019. [56] Jian Xu, Juno Kim, Amir Saman Memaripour, and
Steven Swanson. Finding and fixing performance

39. [47] Ian Neal, Ben Reeves, Ben Stoler, Andrew Quinn,
pathologiesinpersistentmemorysoftwarestacks.InIris
YoungjinKwon,SimonPeter,andBarisKasikci. AG-
Bahar,MauriceHerlihy,EmmettWitchel,andAlvinR.
AMOTTO:Howpersistentisyourpersistentmemory
Lebeck,editors,ProceedingsoftheTwenty-FourthInter-
application? In14thUSENIXSymposiumonOperating
nationalConferenceonArchitecturalSupportforPro-
SystemsDesignandImplementation(OSDI20),pages
grammingLanguagesandOperatingSystems,ASPLOS
1047–1064.USENIXAssociation,November2020.
2019,Providence,RI,USA,April 13-17,2019,pages

40. [48] Roger M. Needham, David K. Gifford, and Mike 427–439.ACM,2019.
Schroeder. The cedar file system. Communications

41. [57] JianXuandStevenSwanson. NOVA:Alog-structured
oftheACM,March1988.
filesystemforhybridVolatile/Non-volatilemainmemo-

42. [49] Chris Newcombe, Tim Rath, Fan Zhang, Bogdan ries. In14thUSENIXConferenceonFileandStorage
Munteanu,MarcBrooker,andMichaelDeardeuff. How Technologies(FAST16),pages323–338,SantaClara,
amazonwebservicesusesformalmethods. Communi- CA,February2016.USENIXAssociation.
cationsoftheACM,2015.

43. [58] Jian Yang, Juno Kim, Morteza Hoseinzadeh, Joseph

44. [50] Thanumalayan Sankaranarayana Pillai, Vijay Chi- Izraelevitz,andStevenSwanson. Anempiricalguide
dambaram,RamnatthanAlagappan,SamerAl-Kiswany, tothebehavioranduseofscalablepersistentmemory.
Andrea C. Arpaci-Dusseau, and Remzi H. Arpaci- InSamH.NohandBrentWelch,editors,18thUSENIX
Dusseau. All file systems are not created equal: On Conference on File and Storage Technologies, FAST
thecomplexityofcraftingcrash-consistentapplications. 2020, Santa Clara, CA, USA, February 24-27, 2020,
In Jason Flinn andHankLevy,editors,11thUSENIX pages169–182.USENIXAssociation,2020.
Symposium on Operating Systems Design and Imple-

45. [59] JunfengYang,PaulTwohey,DawsonEngler,andMadan-
mentation,OSDI ’14,Broomfield,CO,USA,October
lalMusuvathi. Usingmodelcheckingtofindseriousfile
6-8,2014,pages433–448.USENIXAssociation,2014.
systemerrors. InProceedingsofthe6thSymposiumon

46. [51] Thanumalayan Sankaranarayana Pillai, Vijay Chi- OperatingSystemsDesignandImplementation,OSDI
dambaram,RamnatthanAlagappan,SamerAl-Kiswany, ’04,page273–287,USA,2004.USENIXAssociation.
Andrea C. Arpaci-Dusseau, and Remzi H. Arpaci-

47. [60] Diyu Zhou, Vojtech Aschenbrenner, Tao Lyu, Jian
Dusseau.Crashconsistency.Commun.ACM,58(10):46–
Zhang,SudarsunKannan,andSanidhyaKashyap. En-
51,2015.
ablinghigh-performanceandsecureuserspacenvmfile

48. [52] AndyRudoff. Persistentmemoryprogramming. ;login:, systems with the trio architecture. In Proceedings of
(42):34–40,2017. the29thSymposiumonOperatingSystemsPrinciples,
USENIX Association 18th USENIX Symposium on Operating Systems Design and Implementation 403

<!-- PAGE 19 -->
SOSP’23,page150–165,NewYork,NY,USA,2023.
AssociationforComputingMachinery.
404 18th USENIX Symposium on Operating Systems Design and Implementation USENIX Association

