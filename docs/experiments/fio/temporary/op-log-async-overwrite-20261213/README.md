# Async operation-log overwrite A/B (2026-12-13)

Completed three rounds per point. Baseline is clean sync-soft-update e84dd1689; the async image was built separately from the op-log-async-update working tree.

Artifacts: /home/zn/asterinas-build-env/op-log-async-overwrite-20261213/{baseline,async}.
Both images built offline in op-log-sync-baseline-build with the same saved pre-refactor-initramfs.cpio.gz. Explicit boot parameters: console=ttyS0 rnvpc_size=1G rnvpc_meta_reserve=128M rnvpc_data_limit=768M rnvpc_sim_mode=fast ext4.power_protected=1.

Workload: private 8GiB raw file backend, cache=none/aio=threads; 64 vCPU, 8GiB RAM. Native EXT4 direct sequential prewrite of 2GiB total followed by sync/unmount, rNVPCe remount, 4KiB buffered psync randwrite, fsync=0, iodepth=1, jobs=4/16, seed=20261213, 64MiB total io_size (16MiB/job at jobs=4, 4MiB/job at jobs=16); 180s runtime ceiling. Pool is volatile simulated NVM; file backend is not a raw-device performance claim. Reports record fio JSON, post-fio sync timing, unmount status, and offline e2fsck.

Run sequentially (never concurrently): ART=<artifact variant dir> bash scripts/run.sh.
Original independent checker runs are retained under async/: read/write/sync/reopen comparisons reached final cleanup; unlink returned unsupported and original checker asserted (exit 134). Three-round performance guests omit the checker on both variants; the original check guest is saved as guest-with-check.sh.

## Three-round results

| jobs | baseline MiB/s mean (range) | async MiB/s mean (range) | change |
|---|---|---|---|
|4|6.678 (6.392–6.880)|6.950 (6.878–7.095)|+4.1%|
|16|575.553 (477.612–633.663)|268.663 (245.211–289.593)|-53.3%|

All 12 performance cases completed exactly 67,108,864 measured write bytes, fio error=0, unmount=0, e2fsck=0. Sync drain ranged 0–60ms at 10ms guest timestamp resolution. These short measurements show no overwrite speedup: jobs=4 is essentially flat; jobs=16 regresses. The 4-job latency is unexpectedly much higher than 16-job latency; this file-backed smoke cannot establish device-level scaling or sustained throughput. fio-reported duration excludes startup/teardown and differs from the full command wall interval; both are retained in CSV.
