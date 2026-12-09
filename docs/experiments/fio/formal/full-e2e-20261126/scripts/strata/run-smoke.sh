#!/bin/bash
set -euo pipefail

script_path=$(readlink -f "$0")
script_dir=$(dirname "$script_path")
if [[ $EUID -ne 0 ]]; then
    exec docker run --rm --privileged --network=none \
        -e "STRATA_SMOKE_ROOT=${STRATA_SMOKE_ROOT:-}" \
        -e "STRATA_SMOKE_RESULT_ROOT=${STRATA_SMOKE_RESULT_ROOT:-}" \
        -v /:/host os-com-recovery-tools:workspace-20261018 \
        chroot /host /bin/bash "$script_path" "$@"
fi

work_root=${STRATA_SMOKE_ROOT:-/home/zn/asterinas-build-env/strata-full-e2e-smoke-20261129}
source_root=$work_root/src
case_name=${1:-strata-nvme-append-write-bs-128k-smoke}
if [[ $case_name == strata-nvme-append-write-bs-128k-smoke ]]; then
    config=$(python3 "$script_dir/strata_matrix.py" smoke-config)
else
    config=$(python3 "$script_dir/strata_matrix.py" config "$case_name")
fi
read -r device bs_kib jobs per_job_mib iotest_mode < <(python3 -c \
    'import json,sys; p=json.loads(sys.argv[1]); print(p["device"], p["bs_kib"], p["jobs"], p["per_job_mib"], p["iotest_mode"])' \
    "$config")
case $device in
    nvme)
        target=${STRATA_NVME_DEVICE:-/dev/nvme1n1p2}
        expected_bytes=${STRATA_NVME_EXPECTED_BYTES:-274877906944}
        ;;
    sata)
        target=${STRATA_SATA_DEVICE:-/dev/sda4}
        expected_bytes=${STRATA_SATA_EXPECTED_BYTES:-274877890560}
        ;;
    *) echo "unsupported Strata device: $device" >&2; exit 1 ;;
esac
result_root=${STRATA_SMOKE_RESULT_ROOT:-$work_root/results/$case_name}
lib_path=$source_root/libfs/build:$source_root/kernfs/build:/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/install/lib:/usr/lib/x86_64-linux-gnu

actual_bytes=$(blockdev --getsize64 "$target")
[[ $actual_bytes -eq $expected_bytes ]] || {
    echo "unexpected $target size: $actual_bytes" >&2; exit 1;
}
[[ -z $(findmnt -rn -S "$target") ]] || { echo "$target is mounted" >&2; exit 1; }
[[ -z $(swapon --show=NAME --noheadings | awk -v d="$target" '$1 == d') ]] || {
    echo "$target is swap" >&2; exit 1;
}
[[ -z $(ls -A "/sys/class/block/$(basename "$target")/holders") ]] || {
    echo "$target has holders" >&2; exit 1;
}
[[ -z $(fuser "$target" 2>/dev/null || true) ]] || {
    echo "$target is open by another process" >&2; exit 1;
}
[[ -x $source_root/libfs/bin/mkfs.mlfs && -x $source_root/libfs/tests/iotest \
    && -x $source_root/kernfs/tests/kernfs ]] || {
    echo "run prepare-smoke.sh first" >&2; exit 1;
}

if [[ -f $result_root/result.json ]] \
    && python3 "$script_dir/strata_matrix.py" parse "$result_root" "$case_name" >/dev/null; then
    echo "SKIP validated $case_name"
    exit 0
fi
[[ ! -e $result_root ]] || {
    echo "incomplete point retained: $result_root" >&2
    exit 2
}

mkdir -p "$result_root"
rm -f "$result_root/fio.json"
blkdiscard -f "$target"
truncate -s 64M /dev/shm/strata-shared
truncate -s 64M /dev/shm/strata-log
export LD_LIBRARY_PATH=$lib_path

$source_root/libfs/bin/mkfs.mlfs 1 >"$result_root/mkfs-root.log" 2>&1
$source_root/libfs/bin/mkfs.mlfs 2 >"$result_root/mkfs-ssd.log" 2>&1
$source_root/libfs/bin/mkfs.mlfs 4 >"$result_root/mkfs-log.log" 2>&1
$source_root/kernfs/tests/kernfs >"$result_root/kernfs.log" 2>&1 &
kernfs_pid=$!
cleanup() {
    kill -TERM "$kernfs_pid" 2>/dev/null || true
    wait "$kernfs_pid" 2>/dev/null || true
}
trap cleanup EXIT
sleep 1
kill -0 "$kernfs_pid"

set +e
if [[ $iotest_mode == rw ]]; then
    timeout --signal=TERM --kill-after=5 180 \
        "$source_root/libfs/tests/iotest" sw "${per_job_mib}M" "${bs_kib}K" "$jobs" \
        >"$result_root/preallocate.log" 2>&1
    preallocate_status=$?
    if [[ $preallocate_status -ne 0 ]]; then
        status=$preallocate_status
    else
        timeout --signal=TERM --kill-after=5 180 \
            "$source_root/libfs/tests/iotest" "$iotest_mode" "${per_job_mib}M" "${bs_kib}K" "$jobs" \
            >"$result_root/iotest.log" 2>&1
        status=$?
    fi
else
timeout --signal=TERM --kill-after=5 180 \
    "$source_root/libfs/tests/iotest" "$iotest_mode" "${per_job_mib}M" "${bs_kib}K" "$jobs" \
    >"$result_root/iotest.log" 2>&1
status=$?
fi

if [[ $iotest_mode == rw && $status -eq 0 ]]; then
    timeout --signal=TERM --kill-after=5 180 \
        "$source_root/libfs/tests/iotest" sr "${per_job_mib}M" 4K "$jobs" \
        >"$result_root/verify-before-restart.log" 2>&1
    status=$?
fi

if [[ $iotest_mode == rw && $status -eq 0 ]]; then
    kill -TERM "$kernfs_pid"
    wait "$kernfs_pid"
    "$source_root/kernfs/tests/kernfs" >"$result_root/kernfs-restart.log" 2>&1 &
    kernfs_pid=$!
    sleep 1
    kill -0 "$kernfs_pid"
    timeout --signal=TERM --kill-after=5 180 \
        "$source_root/libfs/tests/iotest" sr "${per_job_mib}M" 4K "$jobs" \
        >"$result_root/verify-after-restart.log" 2>&1
    status=$?
fi
set -e
sleep 1
kernfs_alive=0
kill -0 "$kernfs_pid" 2>/dev/null && kernfs_alive=1
migrations=$(grep -c 'Data migration (1 -> 2) is done' "$result_root/kernfs.log" || true)

{
    echo "STRATA_CONFIG shared_nvm_mib=64 log_nvm_mib=64 migration_threshold_percent=60"
    echo "STRATA_MIGRATIONS=$migrations"
    echo "STRATA_KERNFS_ALIVE_AFTER=$kernfs_alive"
    echo "STRATA_GUEST_COMPLETE status=$status"
} >"$result_root/serial.log"

python3 "$script_dir/strata_matrix.py" parse "$result_root" "$case_name" \
    >"$result_root/result.json"
cat "$result_root/result.json"
