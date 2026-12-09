#!/bin/bash
set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
source "$SCRIPT_DIR/../../queue-profile.sh"
REPO_ROOT=$(realpath "$SCRIPT_DIR/../../../../../../..")
QMP_HELPER=$(realpath "$REPO_ROOT/docs/experiments/validation/temporary/rtio-virtio-multiqueue-20261102/scripts/summarize.py")
TOOLS_IMAGE=${TOOLS_IMAGE:-os-com-recovery-tools:workspace-20261018}
BUILD_ROOT=${BUILD_ROOT:-/home/zn/asterinas-build-env/full-e2e-nvlog-sync-write-20261125/build}
RESULT_ROOT=${RESULT_ROOT:-/home/zn/asterinas-build-env/linux-ext4-sync-full-e2e-20261201/results}
QUEUE_PROFILE=${QUEUE_PROFILE:-device-aligned}
EXPERIMENT_MATRIX=${EXPERIMENT_MATRIX:-}

target_for() { [[ $1 == nvme ]] && echo /dev/nvme1n1p2 || echo /dev/sda4; }
parent_for() { [[ $1 == nvme ]] && echo /dev/nvme1n1 || echo /dev/sda; }
size_for() { [[ $1 == nvme ]] && echo 274877906944 || echo 274877890560; }

mkdir -p "$RESULT_ROOT"
exec 9>"$RESULT_ROOT/sweep.lock"
flock -n 9 || { echo "Linux EXT4-sync sweep already running" >&2; exit 2; }

preflight() {
    local device=$1 target parent expected actual fuser_status=0
    target=$(target_for "$device"); parent=$(parent_for "$device"); expected=$(size_for "$device")
    [[ -b $target && -b $parent ]] || return 2
    [[ $(realpath "$target") == "$target" && $(realpath "$parent") == "$parent" ]] || return 2
    actual=$(lsblk -dnbo SIZE "$target"); [[ $actual == "$expected" ]] || return 2
    [[ $(lsblk -dnro PKNAME "$target") == "${parent#/dev/}" ]] || return 2
    [[ -z $(lsblk -dnro MOUNTPOINTS "$target") && -z $(lsblk -dnro MOUNTPOINTS "$parent") ]] || return 2
    [[ -d /sys/class/block/${target#/dev/}/holders && -z $(ls -A "/sys/class/block/${target#/dev/}/holders") ]] || return 2
    ! awk -v target="$target" '$1 == target { found=1 } END { exit !found }' /proc/swaps || return 2
    timeout --signal=TERM --kill-after=5 60 docker run --rm --privileged --pid=host \
        --userns=host --network none -v /:/host:ro "$TOOLS_IMAGE" \
        chroot /host /usr/bin/fuser -s "$target" "$parent" || fuser_status=$?
    [[ $fuser_status == 1 ]]
}

prepare_rootfs() {
    local source_root="$RESULT_ROOT/../source"
    mkdir -p "$source_root"
    if [[ ! -f $source_root/rootfs.ext4 ]]; then
        cp --reflink=auto "$BUILD_ROOT/rootfs-v5.ext4" "$source_root/rootfs.ext4"
        debugfs -w -R 'rm /linux-ext4-sync.sh' "$source_root/rootfs.ext4" >/dev/null 2>&1 || true
        debugfs -w -R "write $SCRIPT_DIR/guest.sh /linux-ext4-sync.sh" "$source_root/rootfs.ext4" >/dev/null
        debugfs -w -R 'set_inode_field /linux-ext4-sync.sh mode 0100755' "$source_root/rootfs.ext4" >/dev/null
    fi
    cp --reflink=auto "$BUILD_ROOT/bzImage" "$source_root/bzImage"
    printf '%s\n' "$source_root"
}

list_points() {
    if [[ -n $EXPERIMENT_MATRIX ]]; then
        if [[ -n ${CASES:-} ]]; then
            for case_name in $CASES; do
                python3 "$EXPERIMENT_MATRIX" config "$case_name" --runner linux
            done
        else
            python3 "$EXPERIMENT_MATRIX" list --system ext4 --runner linux
        fi
        return
    fi
    if [[ -n ${CASES:-} ]]; then
        for case_name in $CASES; do python3 "$SCRIPT_DIR/matrix.py" config "$case_name"; done
    else
        case ${MATRIX:-formal} in
            bs) python3 "$SCRIPT_DIR/matrix.py" bs-list ;;
            reconfigured-thread) python3 "$SCRIPT_DIR/matrix.py" reconfigured-thread-list ;;
            formal)
                python3 "$SCRIPT_DIR/matrix.py" bs-list
                python3 "$SCRIPT_DIR/matrix.py" reconfigured-thread-list
                ;;
            *) echo "unknown MATRIX: ${MATRIX}" >&2; return 2 ;;
        esac
    fi
}

run_point() {
    local case_name=$1 device=$2 workload=$3 axis=$4 bs=$5 jobs=$6 per_file_mib=$7
    local expected_bytes=$8 fio_rw=$9 prepare=${10} repeat=${11} fsync_blocks=${12}
    local target point source_root virtqueues qemu_name qemu_status=0 check_status=0
    target=$(target_for "$device")
    virtqueues=$(virtqueues_for_device "$QUEUE_PROFILE" "$device")
    point="$RESULT_ROOT/$case_name"
    local parser="$SCRIPT_DIR/matrix.py"
    [[ -z $EXPERIMENT_MATRIX ]] || parser=$EXPERIMENT_MATRIX
    if [[ -f $point/result.json ]] && python3 "$parser" parse "$point" "$case_name" >/dev/null; then
        echo "SKIP validated $case_name"
        return 0
    fi
    [[ ! -e $point ]] || { echo "refusing incomplete point: $point" >&2; return 2; }
    preflight "$device"
    source_root=$(prepare_rootfs)
    mkdir "$point"
    cp --reflink=auto "$source_root/rootfs.ext4" "$point/rootfs.ext4"
    cp --reflink=auto "$source_root/bzImage" "$point/bzImage"
    cp "$QMP_HELPER" "$point/qmp-helper.py"
    docker run --rm --network none --device "$target:/dev/target:rwm" "$TOOLS_IMAGE" \
        mkfs.ext4 -F -b 4096 /dev/target >"$point/mkfs.log" 2>&1

    qemu_name="linux-ext4-sync-$$"
    docker run -d --name "$qemu_name" --pid=host --network none --device /dev/kvm \
        --device "$target:/dev/benchmark-target:rwm" -v "$point:/benchmark" \
        -w /benchmark "$TOOLS_IMAGE" timeout --signal=TERM --kill-after=30 7200 \
        qemu-system-x86_64 -enable-kvm -cpu host -machine q35 -smp 64 -m 8G -mem-prealloc \
        -S -qmp unix:/benchmark/qmp.sock,server=on,wait=off \
        -kernel /benchmark/bzImage \
        -append "root=/dev/vda rw init=/linux-ext4-sync.sh console=ttyS0 panic=-1 fio_case=$case_name fio_device=$device fio_workload=$workload fio_axis=$axis fio_bs=$bs fio_jobs=$jobs fio_per_file_mib=$per_file_mib fio_expected_bytes=$expected_bytes fio_prepare=$prepare fio_repeat=$repeat fio_fsync_blocks=$fsync_blocks" \
        -drive file=/benchmark/rootfs.ext4,if=none,format=raw,id=root,snapshot=on \
        -device virtio-blk-pci,drive=root \
        -drive file=/dev/benchmark-target,if=none,format=raw,id=target,cache=none,aio=threads \
        -device pcie-root-port,id=target-port,chassis=1,slot=1 \
        -object iothread,id=iothread0 -object iothread,id=iothread1 \
        -object iothread,id=iothread2 -object iothread,id=iothread3 \
        -object iothread,id=iothread4 -object iothread,id=iothread5 \
        -object iothread,id=iothread6 -object iothread,id=iothread7 \
        -nographic -no-reboot >"$point/container-id.txt"
    trap 'docker rm -f "$qemu_name" >/dev/null 2>&1 || true' RETURN
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-add-device /benchmark/qmp.sock "$virtqueues" >"$point/qmp-add.json"
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-query /benchmark/qmp.sock >"$point/qmp-iothreads.json"
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-query-cpus /benchmark/qmp.sock >"$point/qmp-cpus.json"
    python3 - "$point/qmp-iothreads.json" "$TOOLS_IMAGE" "$QUEUE_PROFILE" "$device" "$SCRIPT_DIR/../../queue-profile.sh" <<'PY' >"$point/affinity.log"
import json, subprocess, sys
threads = {row["id"]: row["thread-id"] for row in json.load(open(sys.argv[1]))}
image, profile, device = sys.argv[2:5]
cpus = subprocess.check_output(["bash", "-c", f'source "$1"; iothread_cpus_for_device "$2" "$3"', "bash", sys.argv[5], profile, device], text=True).split()
for queue, cpu in enumerate(cpus):
    print(subprocess.check_output(["docker", "run", "--rm", "--privileged", "--pid=host", "--network", "none", image, "taskset", "-pc", cpu, str(threads[f"iothread{queue}"])], text=True).strip())
PY
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-cont /benchmark/qmp.sock >"$point/qmp-cont.json"
    docker wait "$qemu_name" >"$point/qemu-exit.txt" || qemu_status=$?
    docker logs "$qemu_name" >"$point/qemu.log" 2>&1
    docker rm "$qemu_name" >/dev/null
    trap - RETURN
    [[ $qemu_status == 0 ]] || return 2

    docker run --rm --network none --device "$target:/dev/target:r" "$TOOLS_IMAGE" \
        e2fsck -fn /dev/target >"$point/e2fsck.log" 2>&1 || check_status=$?
    printf '%s\n' "$check_status" >"$point/e2fsck.status"
    [[ $check_status == 0 ]] || return 2
    python3 "$parser" parse "$point" "$case_name" >"$point/result.json"
    rm -f "$point/rootfs.ext4" "$point/bzImage" "$point/qmp-helper.py" "$point/qmp.sock"
    python3 - "$point/result.json" <<'PY'
import json, sys
row = json.load(open(sys.argv[1]))
print(f'PASS {row["case"]} {row["fio_mib_s"]:.2f} MiB/s mean={row["mean_latency_us"]:.2f} us')
PY
}

run_point_best_effort() {
    local case_name=$1 status failed_root="$RESULT_ROOT/failed" failed_point
    if (set -eE; run_point "$@"); then return 0; else status=$?; fi
    mkdir -p "$failed_root"
    failed_point="$failed_root/$case_name"
    if [[ -e $RESULT_ROOT/$case_name ]]; then
        [[ ! -e $failed_point ]] || failed_point="$failed_point-$(date -u +%Y%m%dT%H%M%SZ)"
        mv "$RESULT_ROOT/$case_name" "$failed_point"
    fi
    printf '%s\t%s\t%s\n' "$case_name" "$status" "$failed_point" >>"$RESULT_ROOT/failures.tsv"
    echo "SKIP failed $case_name status=$status evidence=$failed_point" >&2
}

while IFS=$'\t' read -r case_name device workload axis bs jobs per_file_mib expected_bytes fio_rw prepare repeat fsync_blocks; do
    [[ -n $case_name ]] || continue
    args=("$case_name" "$device" "$workload" "$axis" "$bs" "$jobs" "$per_file_mib" "$expected_bytes" "$fio_rw" "$prepare" "$repeat" "$fsync_blocks")
    if [[ ${BEST_EFFORT:-0} == 1 ]]; then
        run_point_best_effort "${args[@]}"
    else
        run_point "${args[@]}"
    fi
done < <(list_points)
