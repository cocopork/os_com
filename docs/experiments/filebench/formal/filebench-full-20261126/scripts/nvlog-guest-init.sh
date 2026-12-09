#!/bin/bash
set -uo pipefail

export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
export LD_LIBRARY_PATH=/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
exec >/dev/console 2>&1

mkdir -p /proc /sys /dev /run /tmp /mnt/test
mountpoint -q /proc || mount -t proc proc /proc
mountpoint -q /sys || mount -t sysfs sysfs /sys
mountpoint -q /dev || mount -t devtmpfs devtmpfs /dev
mountpoint -q /run || mount -t tmpfs tmpfs /run
mountpoint -q /tmp || mount -t tmpfs tmpfs /tmp

echo "NVLOG_FILEBENCH_GUEST_BEGIN"
echo "CMDLINE=$(cat /proc/cmdline)"
udevadm trigger --action=add || true
udevadm settle --timeout=20 || true

if ! daxctl list -D | grep -q '"chardev"'; then
    ndctl create-namespace --reconfig=namespace0.0 --mode=devdax \
        --map=dev --align=2M --force || true
    udevadm settle --timeout=20 || true
fi

nvpcctl config extend_lru=1 absorb_syn=1 promote_level=4 \
    demote_before_promote=1 nvpc_lru_evict=1 nvpc_sz=131072 \
    rebuild=0 force_start=1
config_status=$?
echo "NVLOG_CONFIG_STATUS=$config_status"
if [[ $config_status -eq 0 ]]; then
    daxctl reconfigure-device --mode=nvpc all --no-online
    reconfigure_status=$?
else
    reconfigure_status=1
fi
echo "NVLOG_RECONFIGURE_STATUS=$reconfigure_status"

workload_status=1
if [[ $config_status -eq 0 && $reconfigure_status -eq 0 ]]; then
    /opt/nvlog-filebench.sh
    workload_status=$?
fi
echo "NVLOG_FILEBENCH_STATUS=$workload_status"
sync
if [[ $config_status -eq 0 && $reconfigure_status -eq 0 && $workload_status -eq 0 ]]; then
    echo "NVLOG_FILEBENCH_GUEST_PASS"
    exit_code=0
else
    echo "NVLOG_FILEBENCH_GUEST_FAIL"
    exit_code=1
fi
echo "NVLOG_FILEBENCH_GUEST_END=$exit_code"
poweroff -f
sleep 10
echo o >/proc/sysrq-trigger
