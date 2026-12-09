#!/bin/bash
set -uo pipefail

export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
exec >/dev/console 2>&1

cmdline_value() {
    local key=$1 token
    for token in $(cat /proc/cmdline); do
        case "$token" in "$key"=*) printf '%s\n' "${token#*=}"; return 0 ;; esac
    done
    return 1
}

mkdir -p /proc /sys /dev /run /tmp /mnt/test
mountpoint -q /proc || mount -t proc proc /proc
mountpoint -q /sys || mount -t sysfs sysfs /sys
mountpoint -q /dev || mount -t devtmpfs devtmpfs /dev
mountpoint -q /run || mount -t tmpfs tmpfs /run
mountpoint -q /tmp || mount -t tmpfs tmpfs /tmp
udevadm trigger --action=add || true
udevadm settle --timeout=20 || true

case_name=$(cmdline_value fio_case)
device=$(cmdline_value fio_device)
workload=$(cmdline_value fio_workload)
axis=$(cmdline_value fio_axis)
bs=$(cmdline_value fio_bs)
jobs=$(cmdline_value fio_jobs)
per_file_mib=$(cmdline_value fio_per_file_mib)
expected_bytes=$(cmdline_value fio_expected_bytes)
prepare=$(cmdline_value fio_prepare)
repeat=$(cmdline_value fio_repeat)
fsync_blocks=$(cmdline_value fio_fsync_blocks)
READ_PERCENT=$(cmdline_value read_percent)
SYNC_PERCENT=$(cmdline_value sync_percent)
mode=$(cmdline_value mixed_mode)
target=/dev/vdb
mountpoint=/mnt/test
data_dir=$mountpoint/data
fio_json=/tmp/full-e2e-fio.json
status=0

case "$workload" in
    overwrite-randwrite) fio_rw=randwrite ;;
    append-write) fio_rw=write ;;
    cold-randread) fio_rw=randread ;;
    *) echo "FULL_E2E_ERROR case=$case_name message=invalid-workload"; exit 2 ;;
esac

now_ns() { awk '{printf "%.0f", $1 * 1000000000}' /proc/uptime; }

echo "FULL_E2E_BEGIN case=$case_name"
if [[ $prepare -eq 1 ]]; then
    mount -t ext4 "$target" "$mountpoint" || status=1
    mkdir -p "$data_dir"
    for file_id in $(seq 0 $((jobs - 1))); do
        fio --name="prepare-$file_id" --rw=write --bs=128k --ioengine=psync \
            --direct=1 --numjobs=1 --thread=1 --iodepth=1 \
            --cpus_allowed=0-31 --cpus_allowed_policy=split --group_reporting=1 \
            --filename="$data_dir/f.$file_id" --size="${per_file_mib}M" \
            --fallocate=none --output-format=json \
            >"/tmp/full-e2e-prepare-$file_id.json" || status=1
        [[ $status -eq 0 ]] || break
    done
    sync || status=1
    umount "$mountpoint" || status=1
fi

if [[ $status -eq 0 ]]; then
    mount -t ext4 "$target" "$mountpoint" || status=1
    if [[ $mode == nvlog ]]; then nvpcctl open "$mountpoint" strict || status=1; fi
    mkdir -p /sys/fs/cgroup
    mountpoint -q /sys/fs/cgroup || mount -t cgroup2 none /sys/fs/cgroup || status=1
    echo +memory >/sys/fs/cgroup/cgroup.subtree_control || status=1
    mkdir -p /sys/fs/cgroup/linux-ext4-sync
    echo $((136 * 1024 * 1024)) >/sys/fs/cgroup/linux-ext4-sync/memory.high || status=1
    echo $((512 * 1024 * 1024)) >/sys/fs/cgroup/linux-ext4-sync/memory.max || status=1
    echo 0 >/sys/fs/cgroup/linux-ext4-sync/memory.swap.max || status=1
    sync
    echo 3 >/proc/sys/vm/drop_caches
fi

mkdir -p "$data_dir"
echo "FULL_E2E_CONFIG case=$case_name device=$device mode=$mode workload=$workload axis=$axis bs=$bs jobs=$jobs per_file_mib=$per_file_mib expected_bytes=$expected_bytes repeat=$repeat fsync_blocks=$fsync_blocks configured_dram_cache_mib=128"
rm -f "$fio_json"
start_ns=$(now_ns)
fio_status=0
if [[ $status -eq 0 ]]; then
    bash -c 'echo $$ > /sys/fs/cgroup/linux-ext4-sync/cgroup.procs; exec "$@"' bash \
        /mixed_sync_bench --directory "$data_dir" --threads 8 --file-bytes 1073741824 --read-percent "$READ_PERCENT" --sync-percent "$SYNC_PERCENT" --seed 20261117 --warmup-seconds 0 --runtime-seconds 0 >"$fio_json" &
    pid=$!
    if [[ $mode == nvlog ]]; then
        while kill -0 "$pid" 2>/dev/null; do nvpcctl usage || true; sleep 1; done
    fi
    wait "$pid" || fio_status=$?
else
    fio_status=1
fi
fio_end_ns=$(now_ns)

sync_status=0
if [[ $fio_rw != randread ]]; then sync || sync_status=$?; fi
sync_end_ns=$(now_ns)

echo "FULL_E2E_FIO_START $case_name"
[[ -f $fio_json ]] && cat "$fio_json"
echo "FULL_E2E_FIO_END $case_name"
umount_status=0
if [[ $mode == nvlog ]]; then nvpcctl close "$mountpoint" || umount_status=$?; fi
umount "$mountpoint" || umount_status=$?
echo "FULL_E2E_COMPLETE case=$case_name fio_status=$fio_status sync_status=$sync_status umount_status=$umount_status start_ns=$start_ns fio_end_ns=$fio_end_ns sync_end_ns=$sync_end_ns"

if [[ $mode == nvlog ]]; then exit $((fio_status || sync_status || umount_status)); fi
sync
poweroff -f
sleep 10
echo o >/proc/sysrq-trigger
