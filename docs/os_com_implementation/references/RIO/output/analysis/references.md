# References

1. crashes.
Abbott94 M. Abbott, D. Har, L. Herger,
7 Conclusions
M. Kauffmann, K. Mak, J. Murdock,
We have made a case for reliable file caches: main C. Schulz, T.B. Smith, B. Tremaine,
memory that can survive operating system crashes and be as D. Yeh, and L. Wong. Durable Memory
safe and permanent as disk. Our reliability experiments
RS/6000 System Design. In Proceedings of
show that, even without protection, warm reboot enables
the 1994 International Symposium on
memory to achieve reliability close to that of a write-
Fault-Tolerant Computing, pages 414--423,
through file system. Adding protection makes memory even
1994.
safer than a write-through file system while adding essen-
tially no overhead. Eliminating all reliability-induced writes
APC96 The Power Protection Handbook. Technical
to disk enables Rio to run 4-22 times as fast as systems that
report, American Power Conversion, 1996.
give comparable reliability guarantees, 2-14 times as fast as
a standard, delayed-write file system, and 1-3 times as fast Baker91 Mary G. Baker, John H. Hartman,
as an optimized system that risks losing 30 seconds of data Michael D. Kupfer, Ken W. Shirriff, and
and metadata. John K. Ousterhout. Measurements of a
Reliable file caches have striking implications for Distributed File System. In Proceedings of
future system designers: the 13th ACM Symposium on Operating
• Write-backs to disk are no longer needed except when Systems Principles, pages 198-212, Octo-
the file cache fills up. This changes the assumptions ber 1991.
about the dominance of write traffic underlying some file
system research such as LFS Rosenblum92, Baker91. Baker92a Mary Baker, Satoshi Asami, Etienne Deprit,
Delaying writes to disk until the file cache fills up John Ousterhout, and Margo Seltzer. Non-
enables the largest possible number of files to die in Volatile Memory for Fast Reliable File Sys-
memory and enables remaining files to be written out tems. In Fifth International Conference on
more efficiently. Thus Rio improves performance over Architectural Support for Programming
existing delayed-write systems. Languages and Operating Systems (ASP-
• All writes are synchronously and instantly permanent, LOS-V), pages 10-22, October 1992.
improving reliability over current systems. Fast, syn-
chronous writes improve performance by an order of Baker92b Mary Baker and Mark Sullivan. The Recov-
magnitude for applications that require synchronous ery Box: Using Fast Recovery to Provide
semantics. Applications that do not require synchronous High Availability in the UNIX Environ-
semantics for reliability may become simpler because ment. In Proceedings USENIX Summer
synchronous events are easier to deal with than asyn- Conference, June 1992.
chronous events. For example, the order that synchro-
nous writes become permanent matches the order in Baker94 Mary Louise Gray Baker. Fast Crash Re-
which writes are issued. covery in Distributed File Systems. PhD the-
To further test and prove our ideas, we have installed a sis, University of California at Berkeley,
departmental file server using the Rio file cache with protec- January 1994.
81

<!-- PAGE 9 -->
[Banatre91 ] Michel Banatre, Gilles Muller, Bruno Roch- [Hagmann87] Robert B. Hagmann. Reimplementing the
at, and Patrick Sanchez. Design decisions Cedar File System Using Logging and
for the FTM: a general purpose fault tolerant Group Commit. In Proceedings of the 1987
machine. In Proceedings of the 1991 Inter- Symposium on Operating Systems Princi-
national Symposium on Fault-Tolerant ples, pages 155-162, November 1987.
Computing, pages 71-78, June 1991.
[Hartrnan93] John H. Hartman and John K. Ousterhout.
[Barton90] James H. Barton, Edward W. Czeck, Letter to the Editor. Operating Systems Re-
Zary Z. Segall, and Daniel P. Siewiorek. view, 27(1):7-9, January 1993.
Fault injection experiments using FIAT.
[Hennessy90] John. L. Hennessy and David A. Patterson.
IEEE Transactions on Computers,
Computer Architecture: A Quantitative Ap-
39(4):575-582, April 1990.
proach, 2nd Edition. Morgan Kaufmann
[Chapin95] John Chapin, Mendel Rosenblum, Scott De- Publishers, Inc., 1990. page 493.
vine, Tirthankar Lahiri, Dan Teodosiu, and
[Howard88] John H. Howard, Michael L. Kazar,
Anoop Gupta. Hive: Fault Containment for
Sherri G. Menees, David A. Nichols,
Shared-Memory Multiprocessors. In Pro-
M. Satyanarayanan, Robert N. Sidebotham,
ceedings of the 1995 Symposium on Operat-
and Michael J. West. Scale and Perfor-
ing Systems Principles, December 1995.
mance in a Distributed File System. ACM
[Chen96] Peter M. Chen, Wee Teck Ng, Gurushankar Transactions on Computer Systems,
Rajamani, and Christopher M. Aycock. The 6(1):51-81, February 1988.
Rio File Cache: Surviving Operating Sys-
[Johnson82] Mark Scott Johnson. Some Requirements
tem Crashes. Technical Report CSE-TR-
for Architectural Support of Software De-
286-96, University of Michigan, March
bugging. In Proceedings of the 1982 Inter-
1996.
national Conference on Architectural
[Copeland89] George Copeland, Tom Keller, Ravi Krish- Support for Programming Languages and
namurthy, and Marc Smith. The Case for Operating Systems (ASPLOS), pages 140-
Safe RAM. In Proceedings of the Fifteenth 148, April 1982.
International Conference on Very Large
[Kanawati95] Ghani A. Kanawati, Nasser A. Kanawati,
Data Bases, pages 327-335, August 1989.
and Jacob A. Abraham. FERRARI: A Flex-
[DEC94] DEC 3000 300140015001600/70018001900 ible Software-Based Fault and Error Injec-
AXP Models System Programmer's Manu- tion System. IEEE Transactions on
al. Technical report, Digital Equipment Cor- Computers, 44(2):248-260, February 1995.
poration, July 1994.
[Kane92] Gerry Kane and Joe Heinrich. MIPS RISC
[DeWitt84] D.J. DeWitt, R.H. Katz, F. Olken, L.D. Architecture. Prentice Hall, 1992.
Shapiro, M. R. Stonebraker, and D. Wood.
[Kao93] Wei-Lun Kao, Ravishankar K. Iyer, and
Implementation Techniques for Main Mem-
Dong Tang. FINE: A Fault Injection and
ory Database Systems. In Proceedings of
Monitoring Environment for Tracing the
the 1984 ACM SIGMOD International Con-
UNIX System Behavior under Faults. IEEE
ference on Management of Data, pages 1-8,
Transactions on Software Engineering,
June 1984.
19(11): 1105-1118, November 1993.
[Gait90] Jason Gait. Phoenix: A Safe In-Memory
[Kessler90] Peter B. Kessler. Fast breakpoints: Design
File System. Communications of the ACM,
and implementation. In Proceedings of the
33(1):81-86, January 1990.
1990 Conference on Programming Lan-
[Ganger94] Gregory R. Ganger and Yale N. Patt. Meta- guage Design and Implementation (PLDI),
data Update Performance in File Systems. pages 78-84, June 1990.
1994 Operating Systems Design and Imple-
[Lee93] Inhwan Lee and RavishankarK. Iyer.
mentation ( OSDI), November 1994.
Faults, Symptoms, and Software Fault Tol-
[Gray90] Jim Gray. A Census of Tandem System erance in the Tandem GUARDIAN Operat-
Availability between 1985 and 1990. IEEE ing System. In International Symposium on
Transactions on Reliability, 39(4), October Fault-Tolerant Computing (FTCS), pages
1990. 20-29, 1993.
82

<!-- PAGE 10 -->
Leffler89 Samuel J. Leffler, Marshall Kirk McKu- Defects and Their Impact on System Avail-
sick, Michael J. Karels, and John S. Quar- ability-A Study of Field Failures in Operat-
terman. The Design and Implementation of ing Systems. In Proceedings of the 1991
the 4.3BSD Unix Operating System. Addi- International Symposium on Fault-Tolerant
son-Wesley Publishing Company, 1989. Computing, June 1991.
Liskov91 Barbara Liskov, Sanjay Ghemawat, Robert Tanenbaum95 Andrew S. Tanenbaum. Distributed Oper-
Gruber, Paul Johnson, Liuba Shrira, and ating Systems. Prentice-Hall, 1995. page
Michael Williams. Replication in the Harp 146.
File System. In Proceedings of the 1991
Wahbe92 Robert Wahbe. Efficient Data Breakpoints.
Symposium on Operating System Princi-
In Proceedings of the 1992 International
ples, pages 226-238, October 1991.
Conference on Architectural Support for
McKusick90 Marshall Kirk McKusick, Michael J. Programming Languages and Operating
Karels, and Keith Bostic. A Pageable Mem- Systems (ASPLOS), October 1992.
ory Based Filesystem. In Proceedings US-
Wahbe93 Robert Wahbe, Steven Lucco, Thomas E.
ENIX Summer Conference, June 1990.
Anderson, and Susan L. Graham. Efficient
Moran90 J. Moran, Russel Sandberg, D. Coleman, Software-Based Fault Isolation. In Proceed-
J. Kepecs, and Bob Lyon. Breaking ings of the 14th ACM Symposium on Oper-
Through the NFS Performance Barrier. In ating Systems Principles, pages 203-216,
Proceedings of EUUG Spring 1990, April December 1993.
1990.
Wu94 Michael Wu and Willy Zwaenepoel. eNVy:
Ohta90 Masataka Ohta and Hiroshi Tezuka. A Fast A Non-Volatile, Main Memory Storage
/tmp File System by Delay Mount Option. System. In Proceedings of the 1994 Interna-
In Proceedings USENIX Summer Confer- tional Conference on Architectural Support
ence, pages 145-150, June 1990. for Programming Languages and Operat-
ing Systems (ASPLOS), October 1994.
Ousterhout85 John K. Ousterhout, Herve Da Costa, et al.
A Trace-Driven Analysis of the UNIX 4.2
BSD File System. In Proceedings of the
1985 Symposium on Operating System Prin-
ciples, pages 15-24, December 1985.
Rosenblum92 Mendel Rosenblum and John K. Ouster-
hout. The Design and Implementation of a
Log-Structured File System. ACM Transac-
tions on Computer Systems, 10(1):26-52,
February 1992.
Silberschatz94 Abraham Silberschatz and Peter B. Galvin.
Operating System Concepts. Addison-Wes-
ley, 1994. page 200.
Sites92 Richard L. Sites, editor. Alpha Architecture
Reference Manual. Digital Press, 1992.
SPE91 SPEC SDM Release 1.0 Technical Fact
Sheet. Technical report, Franson and Hag-
gerty Associates, 1991.
Sullivan91a M. Sullivan and M. Stonebraker. Using
write protected data structures to improve
software fault tolerance in highly available
database management systems. In Proceed-
ings of the 1991 International Conference
on Very Large Data Bases (VLDB), pages
171-180, September 1991.
Sullivan91b Mark Sullivan and R. Chillarege. Software
83

