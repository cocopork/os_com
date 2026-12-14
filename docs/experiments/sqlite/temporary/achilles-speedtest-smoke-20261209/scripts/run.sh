#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
EXPERIMENT_DIR=$(realpath "$SCRIPT_DIR/..")
REPO_ROOT=$(realpath "$EXPERIMENT_DIR/../../../../..")
HARNESS="$REPO_ROOT/docs/os_com_implementation/test/sqlite-test/run-sqlite.sh"
TARGET=/dev/nvme1n1p2
TIMESTAMP=${TIMESTAMP:-$(date +%Y%m%d_%H%M%S)}
SMOKE_SIZE=1000

[[ -b $TARGET ]] || { echo "missing block device: $TARGET" >&2; exit 2; }
[[ $(lsblk -dnbo SIZE "$TARGET") == 274877906944 ]] || {
    echo "unexpected target size: $TARGET" >&2
    exit 2
}
! findmnt -rn -S "$TARGET" >/dev/null || {
    echo "target is mounted: $TARGET" >&2
    exit 2
}
if command -v fuser >/dev/null 2>&1 && fuser -s "$TARGET"; then
    echo "target is in use: $TARGET" >&2
    exit 2
fi

# The historical guest-side static mke2fs asset is no longer present. Format
# the dedicated test partition here so the smoke still starts from a clean FS.
docker run --rm --network none \
    --device "$TARGET:/dev/benchmark-target:rwm" \
    os-com-recovery-tools:workspace-20261018 \
    mkfs.ext4 -F -q -b 4096 -I 256 -E nodiscard \
    -O 'extent,filetype,^metadata_csum,^dir_index,^64bit,^flex_bg,^inline_data,^has_journal' \
    /dev/benchmark-target

bash "$HARNESS" \
    --devices nvme \
    --nvme-device "$TARGET" \
    --fs rnvpc_extend \
    --sizes "$SMOKE_SIZE" \
    --runs 1 \
    --timeout 600 \
    --mem 16G \
    --smp 64 \
    --wr-capacity-mb 256 \
    --rnvpc-kcmd "rnvpc_size=256M rnvpc_meta_reserve=64M rnvpc_data_limit=192M rnvpc_sim_mode=fast" \
    --timestamp "$TIMESTAMP" \
    --confirm-destroy

SOURCE_RESULT="$REPO_ROOT/docs/os_com_implementation/test/sqlite-test/results/${TIMESTAMP}_sqlite-macro"
mkdir -p "$EXPERIMENT_DIR/raw" "$EXPERIMENT_DIR/logs"
cp "$SOURCE_RESULT/summary.csv" "$EXPERIMENT_DIR/raw/summary.csv"
cp "$SOURCE_RESULT/run-config.txt" "$EXPERIMENT_DIR/raw/run-config.txt"
cp "$SOURCE_RESULT/logs/baseline_run.log" "$EXPERIMENT_DIR/logs/baseline_run.log"
cp "$SOURCE_RESULT/logs/qemu-serial-nvme-rnvpc_extend-size${SMOKE_SIZE}.log" \
    "$EXPERIMENT_DIR/logs/qemu-serial.log"
