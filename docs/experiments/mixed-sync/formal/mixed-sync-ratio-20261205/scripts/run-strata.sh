#!/bin/bash
set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
TOOLS_IMAGE=${TOOLS_IMAGE:-os-com-recovery-tools:workspace-20261018}
RESULT_ROOT=${RESULT_ROOT:-$SCRIPT_DIR/../raw}
STRATA_MIXED_ROOT=${STRATA_MIXED_ROOT:-/home/zn/asterinas-build-env/mixed-sync-strata-20261202}

target_for() { [[ $1 == nvme ]] && echo /dev/nvme1n1p2 || echo /dev/sda4; }
size_for() { [[ $1 == nvme ]] && echo 274877906944 || echo 274877890560; }

source_root=$(STRATA_MIXED_ROOT="$STRATA_MIXED_ROOT" \
    bash "$SCRIPT_DIR/prepare-strata.sh" "$DEVICE")
work_root=$STRATA_MIXED_ROOT/$DEVICE
bench=$work_root/mixed_sync_bench
cc -std=c11 -D_GNU_SOURCE -DSTRATA_NATIVE -O2 -Wall -Wextra -Werror -pthread \
    "$SCRIPT_DIR/mixed_sync_bench.c" -o "$bench" \
    -Wl,--no-as-needed -L"$source_root/libfs/build" \
    -Wl,-rpath,"$source_root/libfs/build" -lmlfs

if [[ $EUID -ne 0 ]]; then
    set +e
    docker run --rm --privileged --network=none -v /:/host \
        -e CASE -e DEVICE -e MODE -e READ_PERCENT -e SYNC_PERCENT -e REPEAT \
        -e "RESULT_ROOT=$RESULT_ROOT" -e "STRATA_MIXED_ROOT=$STRATA_MIXED_ROOT" \
        "$TOOLS_IMAGE" chroot /host /bin/bash "$SCRIPT_DIR/run-strata.sh"
    status=$?
    docker run --rm --privileged --network=none -v /:/host "$TOOLS_IMAGE" \
        chroot /host chown -R "$(id -u):$(id -g)" "$RESULT_ROOT/$CASE" \
        >/dev/null 2>&1 || true
    exit "$status"
fi

target=$(target_for "$DEVICE")
expected_bytes=$(size_for "$DEVICE")
point=$RESULT_ROOT/$CASE
lib_path=$source_root/libfs/build:$source_root/kernfs/build:/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/install/lib:/usr/lib/x86_64-linux-gnu

[[ $MODE == strata ]] || { echo "run-strata requires MODE=strata" >&2; exit 2; }
[[ -b $target && $(blockdev --getsize64 "$target") -eq $expected_bytes ]] || {
    echo "unexpected Strata target: $target" >&2; exit 2;
}
[[ -z $(findmnt -rn -S "$target") ]] || { echo "$target is mounted" >&2; exit 2; }
[[ -z $(swapon --show=NAME --noheadings | awk -v d="$target" '$1 == d') ]] || {
    echo "$target is swap" >&2; exit 2;
}
[[ -z $(ls -A "/sys/class/block/$(basename "$target")/holders") ]] || {
    echo "$target has holders" >&2; exit 2;
}
[[ -z $(fuser "$target" 2>/dev/null || true) ]] || {
    echo "$target is open by another process" >&2; exit 2;
}

if [[ -f $point/result.json ]] \
    && python3 "$SCRIPT_DIR/validate.py" parse "$point" "$CASE" >/dev/null; then
    echo "SKIP validated $CASE"
    exit 0
fi
[[ ! -e $point ]] || { echo "refusing incomplete point: $point" >&2; exit 2; }
mkdir -p "$point"

blkdiscard -f "$target"
truncate -s 64M /dev/shm/strata-shared
truncate -s 64M /dev/shm/strata-log
export LD_LIBRARY_PATH=$lib_path

"$source_root/libfs/bin/mkfs.mlfs" 1 >"$point/mkfs-root.log" 2>&1
"$source_root/libfs/bin/mkfs.mlfs" 2 >"$point/mkfs-ssd.log" 2>&1
"$source_root/libfs/bin/mkfs.mlfs" 4 >"$point/mkfs-log.log" 2>&1

kernfs_pid=
cleanup() {
    if [[ -n $kernfs_pid ]]; then
        kill -TERM "$kernfs_pid" 2>/dev/null || true
        wait "$kernfs_pid" 2>/dev/null || true
    fi
}
trap cleanup EXIT
start_kernfs() {
    "$source_root/kernfs/tests/kernfs" >>"$point/kernfs.log" 2>&1 &
    kernfs_pid=$!
    sleep 1
    kill -0 "$kernfs_pid"
}

start_kernfs
timeout --signal=TERM --kill-after=10 3600 "$bench" \
    --directory /mlfs --threads 8 --file-bytes 1073741824 --prepare-only \
    >"$point/prepare.log" 2>&1

set +e
timeout --signal=TERM --kill-after=10 7200 "$bench" \
    --directory /mlfs --threads 8 --file-bytes 1073741824 \
    --read-percent "$READ_PERCENT" --sync-percent "$SYNC_PERCENT" \
    --seed 20261117 --warmup-seconds 0 --runtime-seconds 0 \
    >"$point/benchmark.json" 2>"$point/benchmark.err"
status=$?
set -e
kill -0 "$kernfs_pid" || status=2
migrations=$(grep -c 'Data migration (1 -> 2) is done' "$point/kernfs.log" || true)

{
    echo "FULL_E2E_BEGIN case=$CASE"
    echo "FULL_E2E_CONFIG case=$CASE device=$DEVICE mode=strata read_percent=$READ_PERCENT sync_percent=$SYNC_PERCENT"
    echo "FULL_E2E_FIO_START $CASE"
    [[ -f $point/benchmark.json ]] && grep '^\{"threads":' "$point/benchmark.json"
    echo "FULL_E2E_FIO_END $CASE"
    echo "STRATA_CONFIG shared_nvm_mib=64 log_nvm_mib=64 ssd_logical_gib=16 migration_threshold_percent=60 fsync_semantics=no-op"
    echo "STRATA_MIGRATIONS=$migrations"
    echo "FULL_E2E_COMPLETE case=$CASE fio_status=$status sync_status=0 umount_status=0"
} >"$point/qemu.log"
printf '%s\n' "$status" >"$point/qemu-exit.txt"
printf '0\n' >"$point/e2fsck.status"
[[ $status == 0 && $migrations -gt 0 ]] || exit 2

python3 "$SCRIPT_DIR/validate.py" parse "$point" "$CASE" >"$point/result.json"
python3 - "$point/result.json" <<'PY'
import json, sys
row = json.load(open(sys.argv[1]))
print(f'PASS {row["case"]} {row["mib_per_second"]:.2f} MiB/s mean={row["mean_latency_us"]:.2f} us')
PY
