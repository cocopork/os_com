#!/bin/bash
set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
MQ_HELPER=$(realpath "$SCRIPT_DIR/../../../../validation/temporary/rtio-virtio-multiqueue-20261102/scripts/summarize.py")
ROOT_ART=${ROOT_ART:?set ROOT_ART to an existing writable result directory}
BUILD_ROOT=${BUILD_ROOT:-/home/zn/asterinas-build-env/nvlog-comparison-20261120/build}
ROOTFS=${ROOTFS:-/home/zn/asterinas-build-env/filebench-formal-20261126/nvlog-rootfs.ext4}
TOOLS_IMAGE=${TOOLS_IMAGE:-os-com-recovery-tools:workspace-20261018}
NVLOG_NVDIMM_SIZE=${NVLOG_NVDIMM_SIZE:-258M}
FILEBENCH=${FILEBENCH:-}

[[ -d $ROOT_ART && -O $ROOT_ART && -w $ROOT_ART ]] || exit 2
[[ -f $BUILD_ROOT/bzImage && -f $BUILD_ROOT/rootfs-v5.ext4 ]] || exit 2
exec 9>"$ROOT_ART/matrix.lock"
flock -n 9 || { echo "NVLog Filebench matrix is already running" >&2; exit 2; }

target_for() { [[ $1 == nvme ]] && echo /dev/nvme1n1p2 || echo /dev/sda4; }
parent_for() { [[ $1 == nvme ]] && echo /dev/nvme1n1 || echo /dev/sda; }
size_for() { [[ $1 == nvme ]] && echo 274877906944 || echo 274877890560; }
queues_for() { [[ $1 == nvme ]] && echo 8 || echo 1; }
workload_nfiles() {
    case "$1" in
        fileserver) echo 2048 ;;
        varmail) echo 4096 ;;
        webserver-10r1w|webserver-1r1w) echo 4096 ;;
        *) return 2 ;;
    esac
}
workload_filesize_kib() {
    case "$1" in
        fileserver) echo 1024 ;;
        varmail) echo 512 ;;
        webserver-10r1w|webserver-1r1w) echo 512 ;;
        *) return 2 ;;
    esac
}

prepare_rootfs() {
    cp --reflink=auto "$BUILD_ROOT/rootfs-v5.ext4" "$ROOTFS"
    for name in guest-init.sh nvlog-filebench.sh; do
        debugfs -w -R "rm /opt/$name" "$ROOTFS" >/dev/null 2>&1 || true
    done
    debugfs -w -R "write $SCRIPT_DIR/nvlog-guest-init.sh /opt/guest-init.sh" "$ROOTFS" >/dev/null
    debugfs -w -R "write $SCRIPT_DIR/nvlog-filebench.sh /opt/nvlog-filebench.sh" "$ROOTFS" >/dev/null
    debugfs -w -R "set_inode_field /opt/guest-init.sh mode 0100755" "$ROOTFS" >/dev/null
    debugfs -w -R "set_inode_field /opt/nvlog-filebench.sh mode 0100755" "$ROOTFS" >/dev/null
    if [[ -n $FILEBENCH ]]; then
        [[ -x $FILEBENCH ]] || { echo "missing Filebench binary: $FILEBENCH" >&2; return 2; }
        debugfs -w -R "rm /usr/local/bin/filebench" "$ROOTFS" >/dev/null 2>&1 || true
        debugfs -w -R "write $FILEBENCH /usr/local/bin/filebench" "$ROOTFS" >/dev/null
        debugfs -w -R "set_inode_field /usr/local/bin/filebench mode 0100755" "$ROOTFS" >/dev/null
    fi
}

preflight() {
    local device=$1 target parent expected fuser_status=0
    target=$(target_for "$device"); parent=$(parent_for "$device"); expected=$(size_for "$device")
    [[ -b $target && -b $parent && $(realpath "$target") == "$target" ]] || return 2
    [[ $(lsblk -dnbo SIZE "$target") == "$expected" ]] || return 2
    [[ $(lsblk -dnro PKNAME "$target") == "${parent#/dev/}" ]] || return 2
    ! findmnt -rn -S "$target" >/dev/null || return 2
    ! findmnt -rn -S "$parent" >/dev/null || return 2
    docker run --rm --privileged --pid=host --userns=host --network none -v /:/host:ro \
        "$TOOLS_IMAGE" chroot /host /usr/bin/fuser -s "$target" "$parent" || fuser_status=$?
    [[ $fuser_status == 1 ]]
}

run_guest() {
    local point=$1 target=$2 device=$3 case_name=$4 nfiles=$5 filesize_kib=$6 workload=$7 repeat=$8
    local queues qemu_name status queue
    queues=$(queues_for "$device")
    qemu_name="nvlog-filebench-${device}-$$"
    cp -- "$MQ_HELPER" "$point/qmp-helper.py"
    local iothreads=()
    for ((queue=0; queue<queues; queue++)); do iothreads+=(-object "iothread,id=iothread$queue"); done
    truncate -s "$NVLOG_NVDIMM_SIZE" "$point/nvdimm.img"
    docker run -d --name "$qemu_name" --pid=host --network none \
        --device /dev/kvm --device "$target:/dev/benchmark-target:rwm" \
        -v "$point:/benchmark" -v "$BUILD_ROOT:/source:ro" -v "$ROOTFS:/rootfs.ext4:ro" \
        -w /benchmark "$TOOLS_IMAGE" timeout --signal=TERM --kill-after=30 14400 \
        qemu-system-x86_64 -enable-kvm -cpu host -machine q35,accel=kvm,nvdimm=on \
        -smp 64 -m 8G,slots=4,maxmem=16G -S \
        -qmp unix:/benchmark/qmp.sock,server=on,wait=off \
        -kernel /source/bzImage \
        -append "root=/dev/vda rw init=/opt/guest-init.sh console=ttyS0 panic=-1 fb_case=$case_name fb_device=$device fb_workload=$workload fb_nfiles=$nfiles fb_filesize_kib=$filesize_kib fb_runtime=${TEST_RUNTIME:-60} fb_repeat=$repeat" \
        -drive file=/rootfs.ext4,if=none,format=raw,id=root,snapshot=on \
        -device virtio-blk-pci,drive=root \
        -drive if=none,format=raw,id=target,file=/dev/benchmark-target,cache=none,aio=threads \
        -device pcie-root-port,id=target-port,chassis=1,slot=1 \
        "${iothreads[@]}" \
        -object memory-backend-file,id=mem1,share=on,mem-path=/benchmark/nvdimm.img,size=$NVLOG_NVDIMM_SIZE \
        -device nvdimm,memdev=mem1,id=nv1,label-size=2M \
        -no-reboot -display none -serial stdio -monitor none -nic none \
        >"$point/qemu-container-id.txt"
    trap 'docker rm -f "$qemu_name" >/dev/null 2>&1 || true' RETURN
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-add-device /benchmark/qmp.sock "$queues" \
        >"$point/qmp-device-add.json"
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-query /benchmark/qmp.sock \
        >"$point/qmp-iothreads.json"
    python3 - "$point/qmp-iothreads.json" "$TOOLS_IMAGE" "$queues" <<'PY' >"$point/iothread-affinity.log"
import json, subprocess, sys
threads = {row["id"]: row["thread-id"] for row in json.load(open(sys.argv[1]))}
queues = int(sys.argv[3])
cpus = tuple(range(56, 64)) if queues == 8 else (63,)
for queue, cpu in enumerate(cpus):
    command = ["docker", "run", "--rm", "--privileged", "--pid=host", "--network", "none",
               sys.argv[2], "taskset", "-pc", str(cpu), str(threads[f"iothread{queue}"])]
    print(subprocess.check_output(command, text=True).strip())
PY
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-cont /benchmark/qmp.sock \
        >"$point/qmp-cont.json"
    docker wait "$qemu_name" >"$point/qemu-exit.txt"
    docker logs "$qemu_name" >"$point/qemu.log" 2>&1
    status=$(<"$point/qemu-exit.txt")
    [[ $status == 0 ]] || { echo "$case_name: QEMU status $status" >&2; return 2; }
    docker rm "$qemu_name" >/dev/null
    trap - RETURN
}

run_point() {
    local device=$1 workload=$2 repeat=$3
    local case_name="${device}-nvlog-${workload}-r${repeat}" point target nfiles filesize_kib dataset_mib check=0
    point="$ROOT_ART/$case_name"; target=$(target_for "$device")
    [[ ! -f $point/result.json ]] || { echo "SKIP $case_name"; return; }
    [[ ! -e $point ]] || { echo "incomplete point exists: $point" >&2; return 2; }
    mkdir "$point"
    nfiles=$(workload_nfiles "$workload"); filesize_kib=$(workload_filesize_kib "$workload")
    dataset_mib=$((nfiles * filesize_kib / 1024))
    python3 - "$point/case.json" "$case_name" "$device" "$workload" "$repeat" "$nfiles" "$filesize_kib" "$dataset_mib" <<'PY'
import json, sys
path, case, device, workload, repeat, nfiles, size, dataset = sys.argv[1:]
row = dict(case=case, device=device, mode="nvlog", workload=workload, repeat=int(repeat),
           threads=16, nfiles=int(nfiles), filesize_kib=int(size), dataset_mib=int(dataset),
           filesize_distribution="fixed", dram_cache_mib=64,
           nvm_total_mib=256, nv_data_cache_mib=256,
           nv_metadata_reserve_mib=0,
           virtqueues=8 if device == "nvme" else 1,
           iothreads=8 if device == "nvme" else 1, rtio_workers=0)
open(path, "w").write(json.dumps(row, indent=2) + "\n")
PY
    preflight "$device"
    docker run --rm --network none --device "$target:/dev/target:rwm" "$TOOLS_IMAGE" \
        mkfs.ext4 -F -q -b 4096 -I 256 -E nodiscard,lazy_itable_init=0,lazy_journal_init=0 \
        /dev/target >"$point/mkfs.log" 2>&1
    echo "RUN $case_name"
    run_guest "$point" "$target" "$device" "$case_name" "$nfiles" "$filesize_kib" "$workload" "$repeat"
    docker run --rm --network none --device "$target:/dev/target:r" "$TOOLS_IMAGE" \
        e2fsck -fn /dev/target >"$point/e2fsck.log" 2>&1 || check=$?
    printf '%s\n' "$check" >"$point/e2fsck.status"
    [[ $check == 0 ]] || return 2
    python3 "$SCRIPT_DIR/parse.py" "$ROOT_ART" --case "$case_name"
    truncate -s 0 "$point/nvdimm.img"
    rm -f "$point/qmp-helper.py" "$point/qmp.sock"
}

run_point_best_effort() {
    local device=$1 workload=$2 repeat=$3
    local case_name="${device}-nvlog-${workload}-r${repeat}" status failed_root failed_point
    if (set -eE; run_point "$@"); then
        return 0
    else
        status=$?
    fi
    failed_root="$ROOT_ART/failed"
    mkdir -p "$failed_root"
    failed_point="$failed_root/$case_name"
    if [[ -e $ROOT_ART/$case_name ]]; then
        [[ ! -e $failed_point ]] || failed_point="${failed_point}-$(date -u +%Y%m%dT%H%M%SZ)"
        mv "$ROOT_ART/$case_name" "$failed_point"
    fi
    printf '%s\t%s\t%s\n' "$case_name" "$status" "${failed_point#$ROOT_ART/}" \
        >>"$ROOT_ART/failures.tsv"
    echo "SKIP failed $case_name status=$status evidence=$failed_point" >&2
}

run_selected_point() {
    if [[ ${BEST_EFFORT:-0} == 1 ]]; then
        run_point_best_effort "$@"
    else
        run_point "$@"
    fi
}

prepare_rootfs
if [[ -n ${CASES:-} ]]; then
    for case_name in $CASES; do
        device=${case_name%%-*}
        rest=${case_name#*-}; mode=${rest%%-*}; rest=${rest#*-}
        [[ $mode == nvlog ]] || { echo "invalid NVLog case: $case_name" >&2; exit 2; }
        repeat=${rest##*-r}; workload=${rest%-r*}
        run_selected_point "$device" "$workload" "$repeat"
    done
else
    for device in nvme sata; do
        for workload in fileserver varmail webserver-10r1w webserver-1r1w; do
            for repeat in 1 2 3; do
                run_selected_point "$device" "$workload" "$repeat"
            done
        done
    done
fi
python3 "$SCRIPT_DIR/parse.py" "$ROOT_ART"
python3 "$SCRIPT_DIR/summarize.py" "$ROOT_ART" | tee "$ROOT_ART/summary.txt"
python3 "$SCRIPT_DIR/plot.py" "$ROOT_ART"
