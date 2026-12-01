# Figures & Tables

> Captions below were checked against the PDF. Page numbers are PDF pages, including the USENIX cover page. Each image is a 200-DPI render of the containing page, so it may include surrounding text.

## Figures

### Figure 1 (PDF p.2)

![Figure 1](figures/fig-01.png)

**Caption:** Ordered write vs. orderless write across HDD and Flash storage configurations. The number beside each point is the IOPS of write() followed by fdatasync().

### Figure 2 (PDF p.4)

![Figure 2](figures/fig-02.png)

**Caption:** IO stack organization, showing issue order (I), dispatch order (D), transfer order (X), and persist order (P).

### Figure 3 (PDF p.5)

![Figure 3](figures/fig-03.png)

**Caption:** DMA transfers, flushes, and context switches in fsync(); D, JD, and JC denote data, journal descriptor/log blocks, and journal commit block.

### Figure 4 (PDF p.5)

![Figure 4](figures/fig-04.png)

**Caption:** Organization of the barrier-enabled IO stack.

### Figure 5 (PDF p.7)

![Figure 5](figures/fig-05.png)

**Caption:** Wait-on-Dispatch versus Wait-on-Transfer for consecutive write requests.

### Figure 6 (PDF p.8)

![Figure 6](figures/fig-06.png)

**Caption:** Epoch-based barrier reassignment.

### Figure 7 (PDF p.8)

![Figure 7](figures/fig-07.png)

**Caption:** Details of fsync() and fbarrier() in EXT4 and BarrierFS.

### Figure 8 (PDF p.10)

![Figure 8](figures/fig-08.png)

**Caption:** Concurrency in filesystem journaling under different storage-order guarantee mechanisms.

### Figure 9 (PDF p.11)

![Figure 9](figures/fig-09.png)

**Caption:** 4-KB random write performance for Transfer-and-Flush, Wait-on-Transfer, barrier write, and orderless write.

### Figure 10 (PDF p.11)

![Figure 10](figures/fig-10.png)

**Caption:** Command queue depth during 4-KB random writes under Wait-on-Transfer and barrier write.

### Figure 11 (PDF p.12)

![Figure 11](figures/fig-11.png)

**Caption:** Average number of context switches for EXT4 and BarrierFS under durability and ordering guarantees.

### Figure 12 (PDF p.12)

![Figure 12](figures/fig-12.png)

**Caption:** Queue depth in BarrierFS for fsync() and fbarrier().

### Figure 13 (PDF p.13)

![Figure 13](figures/fig-13.png)

**Caption:** Scalability of filesystem journaling under the fxmark workload.

### Figure 14 (PDF p.13)

![Figure 14](figures/fig-14.png)

**Caption:** Varmail operations per second and MySQL OLTP-insert transactions per second.

### Figure 15 (PDF p.14)

![Figure 15](figures/fig-15.png)

**Caption:** SQLite insert performance for PERSIST and WAL journaling modes on UFS and plain SSD.

## Tables

### Table 1 (PDF p.12)

**Caption:** fsync() latency statistics in milliseconds for UFS, plain SSD, and supercapacitor-backed SSD.

### Table 2 (PDF p.14)

**Caption:** Crash-consistency results for EXT4 and BarrierFS under rename root to sub and create delete scenarios.
