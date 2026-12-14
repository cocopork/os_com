# Achilles write scalability isolation

This experiment separates capacity pressure from the foreground overwrite
path. It uses the current branch with pipeline profiling enabled only in the
frozen experiment ISO.

## Configuration

- NVMe target: `/dev/nvme1n1p2`.
- 64 vCPUs, eight virtqueues and eight IOThreads, pinned with the formal fio
  harness.
- rNVPCe-SU, buffered 4 KiB random overwrite, `psync`, `iodepth=1`, and
  `fsync=1`.
- One preallocated low-fragmentation file per job.
- Fixed aggregate measured data: 256 MiB. The 4/16/32-job cases use 64/16/8
  MiB per file.
- Temporary pool configuration: 768 MiB total, 128 MiB metadata reserve, and
  640 MiB data limit. This is intentionally larger than the measured data.
- Every case reformats the target and finishes with unmount and `e2fsck -fn`.

The reusable case definitions are provided by:

```text
python3 docs/experiments/fio/formal/full-e2e-20261123/scripts/sweep.py \
  capacity-isolated-list
```

The frozen ISO and full serial/QMP/fsck evidence remain under:

```text
/home/zn/asterinas-build-env/write-scalability-goal-20261126/
```

## Result

All three cases completed successfully and returned `e2fsck=0`.

| Jobs | Bandwidth (MiB/s) | fio mean latency (us) | Capacity wait (us/call) |
| ---: | ---: | ---: | ---: |
| 4 | 610.98 | 23.09 | 0.00 |
| 16 | 1000.00 | 52.88 | 0.00 |
| 32 | 1036.44 | 103.42 | 0.00 |

The throughput rises by 70% from 4 to 32 jobs and remains flat from 16 to 32.
The earlier high-thread throughput limit therefore included capacity pressure;
it is not evidence that the capacity-sufficient overwrite path loses aggregate
throughput.

Pipeline wall time still grows broadly across small sections. In particular,
request construction grows from 0.28 to 2.90 us/call even though it does not
access the persistent metadata index. The next diagnostic must distinguish
heap allocation and scheduling delay from actual shared metadata-lock wait
before changing the overwrite authority protocol.

Detailed values are in [results/stages.csv](results/stages.csv).

## Stable allocation-intent experiment

The append change replaces per-range allocation metadata objects with two
stable inode-owned intent frames. Publication persists the used payload prefix
and one aligned commit word; deactivation writes only that word. The final hot
path also removes temporary intent/legacy vectors and production-only global
simulator counters.

Three profiling generations isolate the changes. These builds update shared
pipeline counters on every 4 KiB operation, so their absolute latency is not a
production result.

| Profiling revision | 4 jobs MiB/s | 16 jobs MiB/s | 32 jobs MiB/s | intent publish + close at 32 jobs (us/page) |
| --- | ---: | ---: | ---: | ---: |
| stable frame, full-record read | 173.13 | 400.70 | 496.85 | 39.39 |
| 8-byte commit-word read | 245.01 | 424.43 | 523.96 | 27.32 |
| no production simulator counters | 273.16 | 447.92 | 541.85 | 24.06 |

The legacy per-allocation-frame diagnostic measured 163.17 us/page for
publication and 105.23 us/page for reclaim at 32 jobs. The final profiled
stable-intent path uses 24.06 us/page combined, a 91% reduction. The remaining
thread-dependent timing is broad across plan, span, and data persist and is
partly produced by the profiling counters themselves.

Reproduce the extraction with `scripts/analyze_intent.py`; retained values are
in [results/append-intent-stages.csv](results/append-intent-stages.csv). Frozen
ISOs and full serial logs are under:

```text
/home/zn/asterinas-build-env/write-scalability-goal-20261126/profile-results/
/home/zn/asterinas-build-env/write-scalability-goal-20261126/profile-v2-results/
/home/zn/asterinas-build-env/write-scalability-goal-20261126/profile-v3-results/
```

## Uninstrumented end-to-end result

Two matrices are intentionally reported separately.

The fixed-total matrix exactly repeats the historical 2 GiB aggregate cases
and is the valid before/after comparison:

| Workload | Jobs | Historical mean (MiB/s) | Stable-intent mean (MiB/s) | Change |
| --- | ---: | ---: | ---: | ---: |
| append | 4 | 255.06 | 307.11 | +20.4% |
| append | 16 | 443.07 | 621.98 | +40.4% |
| append | 32 | 276.46 | 513.89 | +85.9% |
| overwrite | 4 | 855.41 | 873.87 | +2.2% |
| overwrite | 16 | 790.82 | 891.44 | +12.7% |
| overwrite | 32 | 809.19 | 818.01 | +1.1% |

The fixed-per-file matrix gives every job a 1 GiB file. It is the preferred
scalability view because increasing jobs does not shrink each worker's data:

| Workload | 4 jobs (MiB/s) | 16 jobs (MiB/s) | 32 jobs (MiB/s) |
| --- | ---: | ---: | ---: |
| append | 260.73 | 479.19 | 566.85 |
| overwrite | 819.53 | 857.77 | 830.96 |

Every point has three repetitions. All 36 final runs unmounted cleanly and
passed `e2fsck -fn`. Raw artifacts remain in:

```text
/home/zn/asterinas-build-env/write-scalability-goal-20261126/final-aligned-results/
/home/zn/asterinas-build-env/write-scalability-goal-20261126/final-v2-results/
```

Run `scripts/analyze_final.py` to regenerate
`results/final-fixed-total-performance.csv` and
`results/final-fixed-per-file-scaling.csv`.
