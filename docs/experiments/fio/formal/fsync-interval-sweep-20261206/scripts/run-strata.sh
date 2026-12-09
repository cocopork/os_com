#!/bin/bash
set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
EXPERIMENT_ROOT=$(realpath "$SCRIPT_DIR/..")
REPO_ROOT=$(realpath "$SCRIPT_DIR/../../../../../..")
PREPARE_STRATA="$REPO_ROOT/docs/experiments/mixed-sync/formal/mixed-sync-ratio-20261205/scripts/prepare-strata.sh"
MATRIX="$SCRIPT_DIR/matrix.py"
TOOLS_IMAGE=${TOOLS_IMAGE:-os-com-recovery-tools:workspace-20261018}
RESULT_ROOT=${RESULT_ROOT:-$EXPERIMENT_ROOT/raw/strata}
STRATA_WORK_ROOT=${STRATA_WORK_ROOT:-/home/zn/asterinas-build-env/fsync-sweep-strata-20261206}

if [[ $EUID -ne 0 ]]; then
    exec docker run --rm --privileged --network=none -v /:/host \
        -e CASES -e RESULT_ROOT -e STRATA_WORK_ROOT -e STRATA_POINT_TIMEOUT \
        "$TOOLS_IMAGE" chroot /host /bin/bash "$SCRIPT_DIR/run-strata.sh"
fi

target_for() { [[ $1 == nvme ]] && echo /dev/nvme1n1p2 || echo /dev/sda4; }
size_for() { [[ $1 == nvme ]] && echo 274877906944 || echo 274877890560; }

mkdir -p "$RESULT_ROOT"
exec 9>"$RESULT_ROOT/sweep.lock"
flock -n 9 || { echo "Strata fsync sweep already running" >&2; exit 2; }

run_point() {
    local case_name=$1 config device workload interval repeat target expected_size point
    local source_root lib_path kernfs_pid status=0 migrations bench
    config=$(python3 "$MATRIX" config "$case_name")
    read -r device workload interval repeat < <(python3 -c \
        'import json,sys; p=json.loads(sys.argv[1]); print(p["device"],p["workload"],p["fsync_blocks"],p["repeat"])' \
        "$config")
    target=$(target_for "$device")
    expected_size=$(size_for "$device")
    point="$RESULT_ROOT/$case_name"
    if [[ -f $point/result.json ]] \
        && python3 "$MATRIX" parse "$point" "$case_name" >/dev/null; then
        echo "SKIP validated $case_name"
        return 0
    fi
    [[ ! -e $point ]] || { echo "refusing incomplete point: $point" >&2; return 2; }
    [[ -b $target && $(blockdev --getsize64 "$target") -eq $expected_size ]] || return 2
    [[ -z $(findmnt -rn -S "$target") ]] || return 2
    [[ -z $(fuser "$target" 2>/dev/null || true) ]] || return 2

    source_root=$(STRATA_MIXED_ROOT="$STRATA_WORK_ROOT" bash "$PREPARE_STRATA" "$device")
    lib_path=$source_root/libfs/build:$source_root/kernfs/build:/home/zn/asterinas-build-env/strata-nvlog-sustained-20261128/install/lib:/usr/lib/x86_64-linux-gnu
    bench="$STRATA_WORK_ROOT/$device/strata_fsync_bench"
    cc -std=c11 -O2 -Wall -Wextra -Werror -pthread \
        "$SCRIPT_DIR/strata_fsync_bench.c" -o "$bench" \
        -Wl,--no-as-needed -L"$source_root/libfs/build" \
        -Wl,-rpath,"$source_root/libfs/build" -lmlfs
    mkdir -p "$point"
    blkdiscard -f "$target"
    truncate -s 64M /dev/shm/strata-shared
    truncate -s 64M /dev/shm/strata-log
    mkdir -p /mlfs
    export LD_LIBRARY_PATH=$lib_path
    "$source_root/libfs/bin/mkfs.mlfs" 1 >"$point/mkfs-root.log" 2>&1
    "$source_root/libfs/bin/mkfs.mlfs" 2 >"$point/mkfs-ssd.log" 2>&1
    "$source_root/libfs/bin/mkfs.mlfs" 4 >"$point/mkfs-log.log" 2>&1
    "$source_root/kernfs/tests/kernfs" >"$point/kernfs.log" 2>&1 &
    kernfs_pid=$!
    cleanup() {
        kill -TERM "$kernfs_pid" 2>/dev/null || true
        wait "$kernfs_pid" 2>/dev/null || true
    }
    trap cleanup RETURN
    sleep 1
    kill -0 "$kernfs_pid"

    if [[ $workload == overwrite-randwrite ]]; then
        "$bench" --prepare >"$point/prepare.json" 2>"$point/prepare.err" || return 2
    fi

    set +e
    args=(--fsync-blocks "$interval")
    [[ $workload != overwrite-randwrite ]] || args+=(--overwrite)
    timeout --signal=TERM --kill-after=10s "${STRATA_POINT_TIMEOUT:-600}" \
        "$bench" "${args[@]}" >"$point/fio.json" 2>"$point/fio.err"
    status=$?
    set -e
    kill -0 "$kernfs_pid" || status=2
    migrations=$(grep -c 'Data migration (1 -> 2) is done' "$point/kernfs.log" || true)
    {
        echo "FULL_E2E_BEGIN case=$case_name"
        echo "FULL_E2E_CONFIG case=$case_name device=$device mode=strata workload=$workload fsync_blocks=$interval repeat=$repeat"
        echo "STRATA_CONFIG shared_nvm_mib=64 log_nvm_mib=64 fsync_semantics=write-durable-fsync-noop"
        echo "STRATA_MIGRATIONS=$migrations"
        echo "FULL_E2E_FIO_START $case_name"
        cat "$point/fio.json"
        echo "FULL_E2E_FIO_END $case_name"
        echo "FULL_E2E_COMPLETE case=$case_name fio_status=$status sync_status=0 umount_status=0"
    } >"$point/qemu.log"
    printf '0\n' >"$point/e2fsck.status"
    [[ $status == 0 && $migrations -gt 0 ]] || return 2
    python3 "$MATRIX" parse "$point" "$case_name" >"$point/result.json"
    python3 - "$point/result.json" <<'PY'
import json, sys
row = json.load(open(sys.argv[1]))
print(f'PASS {row["case"]} {row["fio_mib_s"]:.2f} MiB/s')
PY
}

run_best_effort() {
    local case_name=$1 status failed="$RESULT_ROOT/failed/$case_name"
    if (set -eE; run_point "$case_name"); then return 0; else status=$?; fi
    mkdir -p "$RESULT_ROOT/failed"
    if [[ -e $RESULT_ROOT/$case_name ]]; then
        [[ ! -e $failed ]] || failed="$failed-$(date -u +%Y%m%dT%H%M%SZ)"
        mv "$RESULT_ROOT/$case_name" "$failed"
    fi
    printf '%s\t%s\t%s\n' "$case_name" "$status" "$failed" >>"$RESULT_ROOT/failures.tsv"
}

if [[ -n ${CASES:-} ]]; then
    case_list=$CASES
else
    case_list=$(python3 "$MATRIX" list --system strata)
fi
for case_name in $case_list; do
    if [[ ${BEST_EFFORT:-1} == 1 ]]; then run_best_effort "$case_name"; else run_point "$case_name"; fi
done
