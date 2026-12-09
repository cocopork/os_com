#!/bin/sh
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/../../../.." && pwd)
rtio_dir="$repo_root/kernel/src/fs/rnvpc/rtio"
ext4_fs="$repo_root/kernel/src/fs/fs_impls/ext4/fs.rs"

if rg -n 'fs_impls::ext4' "$rtio_dir"; then
    echo "rTIO core must not import EXT4 implementation types" >&2
    exit 1
fi

if rg -n '^\s*(pub\(super\) )?(nv_migration_|nv_completion_|nv_reclaim_|rtio_worker_|rtio_durability|nv_capacity_waiters|nv_in_flight)' "$ext4_fs"; then
    echo "Ext4 still directly owns rTIO runtime state" >&2
    exit 1
fi

echo "rTIO/EXT4 boundary check passed"
