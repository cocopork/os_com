#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
MQ_DIR=$(realpath "$SCRIPT_DIR/../../../../validation/temporary/rtio-virtio-multiqueue-20261102/scripts")
ROOT_ART=${ROOT_ART:?set ROOT_ART to an existing result directory}
SOURCE_ROOT=${SOURCE_ROOT:?set SOURCE_ROOT to directories f1, f4, f8, and f16}
TOOLS_IMAGE=${TOOLS_IMAGE:-os-com-recovery-tools:workspace-20261018}
PAGECACHE_CAPACITY_MB=${PAGECACHE_CAPACITY_MB:-128}
QEMU_SMP=${QEMU_SMP:-64}
VIRTQUEUES=16
TARGET=/dev/nvme1n1p2
PARENT=/dev/nvme1n1
EXPECTED_SIZE=274877906944

[[ -d $ROOT_ART && -O $ROOT_ART && -w $ROOT_ART ]] || {
    echo "ROOT_ART must be an existing caller-owned writable directory" >&2
    exit 2
}
for flushers in 1 4 8 16; do
    for file in selected.iso ext2.img exfat.img; do
        [[ -f $SOURCE_ROOT/f$flushers/$file ]] || {
            echo "missing source artifact: $SOURCE_ROOT/f$flushers/$file" >&2
            exit 2
        }
    done
done
[[ -f $MQ_DIR/summarize.py ]] || { echo "missing QMP helper" >&2; exit 2; }

exec 9>"$ROOT_ART/sweep.lock"
flock -n 9 || { echo "rTIO flusher sweep already running" >&2; exit 2; }

preflight_target() {
    local fuser_status=0
    [[ -b $TARGET && -b $PARENT ]] || return 2
    [[ $(realpath "$TARGET") == "$TARGET" && $(realpath "$PARENT") == "$PARENT" ]] || return 2
    [[ $(lsblk -dnbo SIZE "$TARGET") == "$EXPECTED_SIZE" ]] || return 2
    [[ $(lsblk -dnro PKNAME "$TARGET") == "${PARENT#/dev/}" ]] || return 2
    ! findmnt -rn -S "$TARGET" >/dev/null || return 2
    ! findmnt -rn -S "$PARENT" >/dev/null || return 2
    docker run --rm --privileged --pid=host --userns=host --network none -v /:/host:ro \
        "$TOOLS_IMAGE" chroot /host /usr/bin/fuser -s "$TARGET" "$PARENT" || fuser_status=$?
    [[ $fuser_status == 1 ]]
}

format_target() {
    docker run --rm --network none --device "$TARGET:/dev/benchmark-target:rwm" \
        "$TOOLS_IMAGE" mkfs.ext4 -F -b 4096 -O '^has_journal' /dev/benchmark-target
}

inject_guest() {
    local image=$1 cfg=$2
    for guest_file in rebuild-fio.cfg rebuild-fio.sh; do
        debugfs -w -R "rm /$guest_file" "$image" >/dev/null 2>&1 || true
    done
    debugfs -w -R "write $cfg /rebuild-fio.cfg" "$image" >/dev/null
    debugfs -w -R "write $SCRIPT_DIR/guest.sh /rebuild-fio.sh" "$image" >/dev/null
}

run_guest() {
    local point=$1 case_name=$2
    local qemu_name="rtio-flusher-sweep-$$" status queue
    local -a iothreads=()
    for ((queue=0; queue<VIRTQUEUES; queue++)); do
        iothreads+=( -object "iothread,id=iothread$queue" )
    done
    cp -- "$MQ_DIR/summarize.py" "$point/qmp-helper.py"
    docker run -d --name "$qemu_name" --pid=host --network none \
        --device /dev/kvm --device "$TARGET:/dev/benchmark-target:rwm" \
        -v "$point:/benchmark" -w /benchmark "$TOOLS_IMAGE" \
        timeout --signal=TERM --kill-after=30 7200 qemu-system-x86_64 \
        -enable-kvm -cpu host -machine q35 -smp "$QEMU_SMP" -m 8G -mem-prealloc -S \
        -qmp unix:/benchmark/qmp.sock,server=on,wait=off \
        -bios /root/ovmf/release/OVMF.fd -no-reboot -display none -serial stdio \
        -monitor none -nic none -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
        -cdrom /benchmark/selected.iso \
        -drive if=none,format=raw,id=bootdata,file=/benchmark/ext2.img \
        -device virtio-blk-pci,drive=bootdata,disable-legacy=on \
        -drive if=none,format=raw,id=aux,file=/benchmark/exfat.img \
        -device virtio-blk-pci,drive=aux,disable-legacy=on \
        -drive if=none,format=raw,id=target,file=/dev/benchmark-target,cache=none,aio=threads \
        -device pcie-root-port,id=target-port,chassis=1,slot=1 \
        "${iothreads[@]}" >"$point/qemu-container-id.txt"
    trap 'docker rm -f "$qemu_name" >/dev/null 2>&1 || true' RETURN
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-add-device /benchmark/qmp.sock "$VIRTQUEUES" \
        >"$point/qmp-device-add.json"
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-query /benchmark/qmp.sock \
        >"$point/qmp-iothreads.json"
    python3 - "$point/qmp-iothreads.json" "$TOOLS_IMAGE" <<'PY' >"$point/iothread-affinity.log"
import json, subprocess, sys
threads = {row["id"]: row["thread-id"] for row in json.load(open(sys.argv[1]))}
for queue, cpu in enumerate(range(48, 64)):
    command = ["docker", "run", "--rm", "--privileged", "--pid=host", "--network", "none",
               sys.argv[2], "taskset", "-pc", str(cpu), str(threads[f"iothread{queue}"])]
    print(subprocess.check_output(command, text=True).strip())
PY
    docker exec "$qemu_name" python3 /benchmark/qmp-helper.py qmp-cont /benchmark/qmp.sock \
        >"$point/qmp-cont.json"
    docker wait "$qemu_name" >"$point/qemu-exit.txt"
    docker logs "$qemu_name" >"$point/qemu.log" 2>&1
    docker inspect "$qemu_name" >"$point/qemu.inspect.json"
    status=$(<"$point/qemu-exit.txt")
    [[ $status == 0 || $status == 33 ]] || {
        echo "$case_name: QEMU exited with $status" >&2
        return 2
    }
    docker rm "$qemu_name" >/dev/null
    trap - RETURN
}

run_point() {
    local case_name=$1 flushers=$2 workload=$3 axis=$4 bs=$5 jobs=$6
    local per_file_mib=$7 expected_bytes=$8 fio_rw=$9 prepare=${10} repeat=${11} fsync_blocks=${12}
    local point="$ROOT_ART/$case_name" source="$SOURCE_ROOT/f$flushers" cfg check_status=0
    if [[ -f $point/result.json ]]; then
        python3 "$SCRIPT_DIR/matrix.py" parse "$point" "$case_name" >/dev/null
        echo "SKIP validated $case_name"
        return
    fi
    [[ ! -e $point ]] || { echo "refusing incomplete point: $point" >&2; return 2; }
    mkdir "$point"
    cp --reflink=auto "$source/selected.iso" "$point/selected.iso"
    cp --reflink=auto "$source/ext2.img" "$point/ext2.img"
    cp --reflink=auto "$source/exfat.img" "$point/exfat.img"
    cfg="$point/case.cfg"
    printf 'CASE=%q\nDEVICE=nvme\nMODE=rnvpce\nWORKLOAD=%q\nAXIS=%q\nBS=%q\nJOBS=%q\nPER_FILE_MIB=%q\nEXPECTED_BYTES=%q\nPREPARE=%q\nREPEAT=%q\nRUNTIME_SECONDS=0\nFSYNC_BLOCKS=%q\nPAGECACHE_CAPACITY_MB=%q\nDIRECT_IO=0\nFLUSHERS=%q\n' \
        "$case_name" "$workload" "$axis" "$bs" "$jobs" "$per_file_mib" \
        "$expected_bytes" "$prepare" "$repeat" "$fsync_blocks" "$PAGECACHE_CAPACITY_MB" "$flushers" >"$cfg"
    inject_guest "$point/ext2.img" "$cfg"
    preflight_target
    format_target >"$point/mkfs.log" 2>&1
    echo "RUN $case_name target=$TARGET rw=$fio_rw"
    run_guest "$point" "$case_name"
    docker run --rm --network none --device "$TARGET:/dev/benchmark-target:r" \
        "$TOOLS_IMAGE" e2fsck -fn /dev/benchmark-target >"$point/e2fsck.log" 2>&1 || check_status=$?
    printf '%s\n' "$check_status" >"$point/e2fsck.status"
    [[ $check_status == 0 ]] || return 2
    python3 "$SCRIPT_DIR/matrix.py" parse "$point" "$case_name" >"$point/result.json"
    rm -f -- "$point/selected.iso" "$point/ext2.img" "$point/exfat.img" "$point/qmp-helper.py" "$point/qmp.sock"
}

run_point_best_effort() {
    local case_name=$1 status failed_point
    if (set -eE; run_point "$@"); then return 0; else status=$?; fi
    mkdir -p "$ROOT_ART/failed"
    failed_point="$ROOT_ART/failed/$case_name"
    [[ ! -e $failed_point ]] || failed_point="${failed_point}-$(date -u +%Y%m%dT%H%M%SZ)"
    [[ ! -e $ROOT_ART/$case_name ]] || mv "$ROOT_ART/$case_name" "$failed_point"
    printf '%s\t%s\t%s\n' "$case_name" "$status" "${failed_point#$ROOT_ART/}" >>"$ROOT_ART/failures.tsv"
}

list_points() {
    if [[ -n ${CASES:-} ]]; then
        for case_name in $CASES; do python3 "$SCRIPT_DIR/matrix.py" config "$case_name"; done
    else
        python3 "$SCRIPT_DIR/matrix.py" list
    fi
}

while IFS=$'\t' read -r case_name flushers workload axis bs jobs per_file_mib expected_bytes fio_rw prepare repeat fsync_blocks; do
    if [[ ${BEST_EFFORT:-1} == 1 ]]; then
        run_point_best_effort "$case_name" "$flushers" "$workload" "$axis" "$bs" "$jobs" \
            "$per_file_mib" "$expected_bytes" "$fio_rw" "$prepare" "$repeat" "$fsync_blocks"
    else
        run_point "$case_name" "$flushers" "$workload" "$axis" "$bs" "$jobs" \
            "$per_file_mib" "$expected_bytes" "$fio_rw" "$prepare" "$repeat" "$fsync_blocks"
    fi
done < <(list_points)

python3 "$SCRIPT_DIR/summarize.py" "$ROOT_ART"
python3 "$SCRIPT_DIR/plot_results.py" "$ROOT_ART/aggregate.csv" "$ROOT_ART/plots"
