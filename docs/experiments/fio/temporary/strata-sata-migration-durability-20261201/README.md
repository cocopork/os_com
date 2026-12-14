# Strata SATA migration durability validation (2026-12-01)

## Purpose

Validate that Strata does not reclaim the source NVM mapping until buffered migration writes have reached the SATA backend. The migration path now issues one `fdatasync()` per migration batch after all target writes finish and before source mappings are removed.

## Configuration

- Backend: `/dev/sda4`
- Shared NVM data area: 64 MiB
- NVM log area: 64 MiB
- Total configured NVM: 128 MiB
- Migration threshold: 60%
- Append data set: 768 MiB
- Overwrite measured data: 192 MiB after preallocation
- Work root: `/home/zn/asterinas-build-env/strata-sata-fdatasync-20261201`

## Results

| Workload | Block size | Jobs | Bandwidth (MiB/s) | Migration batches | Historical bandwidth (MiB/s) |
|---|---:|---:|---:|---:|---:|
| append | 128 KiB | 1 | 271.443 | 44 | 700.106 (3-run mean) |
| append | 4 KiB | 16 | 193.412 | 94 | 470.723 (3-run mean) |
| overwrite | 4 KiB | 16 | 160.782 | 43 | 483.842 (3-run mean) |

All tested points remained below the approximately 400 MiB/s SATA ceiling while continuously migrating. The old above-device results were caused by `mlfs_write()` returning after buffered `pwrite()` reached the host page cache, without forcing the migration batch to the device.

The overwrite point also passed data verification both before and after restarting Strata.

## Reproduction

The source preparation script applies `strata-migration-durability.patch`. Run these cases with `run-smoke.sh`:

```text
strata-sata-append-write-bs-128k-r1
strata-sata-append-write-threads-16-r1
strata-sata-overwrite-randwrite-threads-16-r1
```
