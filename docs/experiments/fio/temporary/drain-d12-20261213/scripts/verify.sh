#!/bin/sh
set -eu
mkdir -p /rebuild-ext4
file=/rebuild-ext4/mixed
for mode in 0 1 2; do
    opt=delalloc,rnvpc=off,rnvpc_extend=off,rtio=off
    if [ "$mode" = 1 ]; then opt=delalloc,rnvpc=off,rnvpc_extend=on,rtio=on; fi
    mount -t ext4 -o "$opt" /dev/vdc /rebuild-ext4
    /ext2/check_d12 "$mode" "$file"
    sync
    umount /rebuild-ext4
done
echo MIXED_PASS
