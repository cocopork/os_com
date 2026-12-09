#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
set -euo pipefail

REPO=${REPO:-/mnt/data/zn/Rust_EXT4/os_com_rnvpc_rebuild}
SOURCE_ROOT=${SOURCE_ROOT:?set SOURCE_ROOT to a caller-owned output directory}
AUX_SOURCE=${AUX_SOURCE:?set AUX_SOURCE to a directory containing ext2.img and exfat.img}
CONTAINER=${CONTAINER:-os-com-rnvpc-rebuild}

[[ -d $SOURCE_ROOT && -O $SOURCE_ROOT && -w $SOURCE_ROOT ]] || {
    echo "SOURCE_ROOT must be an existing caller-owned writable directory" >&2
    exit 2
}
for image in ext2.img exfat.img; do
    [[ -f $AUX_SOURCE/$image ]] || { echo "missing $AUX_SOURCE/$image" >&2; exit 2; }
done

for flushers in 1 4 8 16; do
    output="$SOURCE_ROOT/f$flushers"
    mkdir -p "$output"
    docker exec \
        -e CARGO_NET_OFFLINE=true \
        -e GIT_CONFIG_COUNT=1 \
        -e GIT_CONFIG_KEY_0=safe.directory \
        -e GIT_CONFIG_VALUE_0=/root/asterinas \
        -e CARGO_BUILD_JOBS=16 \
        -e SMP=64 -e MEM=8G -e CONSOLE=ttyS0 \
        -w /root/asterinas/kernel "$CONTAINER" \
        cargo osdk build --release --init-args="/ext2/rebuild-fio.sh" \
        --kcmd-args="console=ttyS0 ostd.log_level=error rnvpc=off rnvpc_extend=off rtio=off rnvpc_size=128M rnvpc_meta_reserve=64M rnvpc_data_limit=64M rnvpc_sim_mode=fast rtio_workers=$flushers rtio_cpu_isolation=on rtio_cpu_trace=off"
    cp -- "$REPO/target/osdk/aster-kernel/aster-kernel-osdk-bin.iso" "$output/selected.iso"
    cp --reflink=auto "$AUX_SOURCE/ext2.img" "$output/ext2.img"
    cp --reflink=auto "$AUX_SOURCE/exfat.img" "$output/exfat.img"
    sha256sum "$output/selected.iso" "$output/ext2.img" "$output/exfat.img" >"$output/SHA256SUMS"
done
