#!/bin/bash
set -uo pipefail

cmdline_value() {
    local key=$1 token
    for token in $(cat /proc/cmdline); do
        case "$token" in "$key"=*) printf '%s\n' "${token#*=}"; return 0 ;; esac
    done
    return 1
}

case_name=$(cmdline_value fb_case)
device=$(cmdline_value fb_device)
workload=$(cmdline_value fb_workload)
nfiles=$(cmdline_value fb_nfiles)
filesize_kib=$(cmdline_value fb_filesize_kib)
runtime=$(cmdline_value fb_runtime)
target=/dev/vdb
mountpoint=/mnt/test
data_dir=$mountpoint/data
wl=/tmp/filebench.f
status=0

mount -t ext4 "$target" "$mountpoint" || status=1
if [[ $status -eq 0 ]]; then
    nvpcctl open "$mountpoint" strict || status=1
fi
mkdir -p "$data_dir"

mkdir -p /sys/fs/cgroup
mountpoint -q /sys/fs/cgroup || mount -t cgroup2 none /sys/fs/cgroup || status=1
echo +memory >/sys/fs/cgroup/cgroup.subtree_control 2>/dev/null || true
mkdir -p /sys/fs/cgroup/nvlog-filebench
# Filebench itself allocates about 177 MiB of shared memory. The 256 MiB
# cgroup high watermark leaves roughly 64 MiB for filesystem-resident data.
echo $((256 * 1024 * 1024)) >/sys/fs/cgroup/nvlog-filebench/memory.high || status=1
echo $((512 * 1024 * 1024)) >/sys/fs/cgroup/nvlog-filebench/memory.max || status=1
echo 0 >/sys/fs/cgroup/nvlog-filebench/memory.swap.max || status=1

cat >"$wl" <<EOF
set \$dir=$data_dir
set \$nfiles=$nfiles
set \$filesize=${filesize_kib}k
set \$nthreads=16
set \$runtime=$runtime
set \$readiosize=1m
set \$writeiosize=16k
define fileset name=benchfiles,path=\$dir,size=\$filesize,entries=\$nfiles,dirwidth=100,prealloc=100
EOF

case "$workload" in
fileserver) cat >>"$wl" <<'EOF'
define process name=fileserver,instances=1
{
  thread name=fileserverthread,memsize=10m,instances=$nthreads
  {
    flowop openfile name=open-file,filesetname=benchfiles,fd=1
    flowop readwholefile name=read-file,fd=1,iosize=$readiosize
    flowop appendfilerand name=write-file-1,fd=1,iosize=$writeiosize
    flowop appendfilerand name=write-file-2,fd=1,iosize=$writeiosize
    flowop closefile name=close-file,fd=1
    flowop statfile name=stat-file,filesetname=benchfiles
  }
}
EOF
;;
varmail) cat >>"$wl" <<'EOF'
define process name=varmail,instances=1
{
  thread name=varmailthread,memsize=10m,instances=$nthreads
  {
    flowop openfile name=open-mail,filesetname=benchfiles,fd=1
    flowop readwholefile name=read-mail,fd=1,iosize=$writeiosize
    flowop writewholefile name=rewrite-mail,srcfd=1,fd=1,iosize=$writeiosize
    flowop fsync name=sync-mail,fd=1
    flowop closefile name=close-mail,fd=1
    flowop statfile name=stat-mail,filesetname=benchfiles
  }
}
EOF
;;
webserver-10r1w) cat >>"$wl" <<'EOF'
define process name=webserver,instances=1
{
  thread name=webserverthread,memsize=10m,instances=$nthreads
  {
    flowop openfile name=open-file,filesetname=benchfiles,fd=1
    flowop readwholefile name=read-01,fd=1,iosize=$readiosize
    flowop readwholefile name=read-02,fd=1,iosize=$readiosize
    flowop readwholefile name=read-03,fd=1,iosize=$readiosize
    flowop readwholefile name=read-04,fd=1,iosize=$readiosize
    flowop readwholefile name=read-05,fd=1,iosize=$readiosize
    flowop readwholefile name=read-06,fd=1,iosize=$readiosize
    flowop readwholefile name=read-07,fd=1,iosize=$readiosize
    flowop readwholefile name=read-08,fd=1,iosize=$readiosize
    flowop readwholefile name=read-09,fd=1,iosize=$readiosize
    flowop readwholefile name=read-10,fd=1,iosize=$readiosize
    flowop appendfilerand name=write-01,fd=1,iosize=$writeiosize
    flowop closefile name=close-file,fd=1
  }
}
EOF
;;
webserver-1r1w) cat >>"$wl" <<'EOF'
define process name=webserver,instances=1
{
  thread name=webserverthread,memsize=10m,instances=$nthreads
  {
    flowop openfile name=open-file,filesetname=benchfiles,fd=1
    flowop readwholefile name=read-01,fd=1,iosize=$readiosize
    flowop appendfilerand name=write-01,fd=1,iosize=$writeiosize
    flowop closefile name=close-file,fd=1
  }
}
EOF
;;
*) echo "FILEBENCH_ERROR case=$case_name message=invalid-workload"; status=1 ;;
esac
cat >>"$wl" <<'EOF'
echo "filebench workload loaded"
run $runtime
EOF

echo "FILEBENCH_CONFIG case=$case_name device=$device mode=nvlog workload=$workload threads=16 nfiles=$nfiles filesize_kib=$filesize_kib filesize_distribution=fixed runtime_s=$runtime total_data_cache_mib=128"
sync
echo 3 >/proc/sys/vm/drop_caches
filebench_status=1
if [[ $status -eq 0 ]]; then
    bash -c 'echo $$ > /sys/fs/cgroup/nvlog-filebench/cgroup.procs; exec /usr/local/bin/filebench -f "$1"' bash "$wl"
    filebench_status=$?
fi
echo "FILEBENCH_COMPLETE case=$case_name status=$filebench_status"
awk '{ printf "FILEBENCH_MEMORY_EVENT_%s=%s\n", toupper($1), $2 }' \
    /sys/fs/cgroup/nvlog-filebench/memory.events
nvpcctl usage || true
sync_status=0
sync || sync_status=$?
close_status=0
nvpcctl close "$mountpoint" || close_status=$?
umount_status=0
umount "$mountpoint" || umount_status=$?
echo "FILEBENCH_CLEANUP case=$case_name sync_status=$sync_status close_status=$close_status umount_status=$umount_status"
[[ $filebench_status -eq 0 && $sync_status -eq 0 && $close_status -eq 0 && $umount_status -eq 0 ]]
