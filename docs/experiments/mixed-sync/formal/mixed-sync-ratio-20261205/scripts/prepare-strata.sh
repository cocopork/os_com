#!/bin/bash
set -euo pipefail

device=${1:?usage: prepare-strata.sh nvme|sata}
case "$device" in
    nvme) backend=/dev/nvme1n1p2 ;;
    sata) backend=/dev/sda4 ;;
    *) echo "unsupported Strata device: $device" >&2; exit 2 ;;
esac

work_root=${STRATA_MIXED_ROOT:-/home/zn/asterinas-build-env/mixed-sync-strata-20261202}/$device
base_source=${STRATA_BASE_SOURCE:-/home/zn/asterinas-build-env/strata-full-e2e-smoke-20261129/src}
source_root=$work_root/src
stamp=$work_root/prepared.config
expected="device=$backend ssd_bytes=17179869184 shared_nvm_bytes=67108864 log_nvm_bytes=67108864"

if [[ -f $stamp && $(<"$stamp") == "$expected" \
      && -x $source_root/libfs/bin/mkfs.mlfs \
      && -x $source_root/kernfs/tests/kernfs \
      && -f $source_root/libfs/build/libmlfs.so ]]; then
    printf '%s\n' "$source_root"
    exit 0
fi

mkdir -p "$work_root"
if [[ ! -d $source_root ]]; then
    cp -a "$base_source" "$source_root"
fi

python3 - "$source_root" "$backend" <<'PY'
from pathlib import Path
import re
import sys

root = Path(sys.argv[1])
backend = sys.argv[2]
for storage in (root / "libfs/src/storage", root / "kernfs/storage"):
    header = storage / "storage.h"
    text = header.read_text()
    text, count = re.subn(
        r"(67108864UL,\s*\n\s*)4294967296UL,",
        r"\g<1>17179869184UL,",
        text,
        count=1,
    )
    if count == 0 and "17179869184UL" not in text:
        raise SystemExit(f"unexpected Strata capacity layout in {header}")
    header.write_text(text)

    source = storage / "storage.c"
    text = source.read_text()
    for old in ("/dev/nvme1n1p2", "/dev/sda4", "/dev/vdb"):
        text = text.replace(old, backend)
    source.write_text(text)
PY

make -C "$source_root/libfs" clean >&2
make -C "$source_root/libfs" -j"$(nproc)" >&2
make -C "$source_root/libfs/tests" clean >&2
make -C "$source_root/libfs/tests" -j"$(nproc)" >&2
make -C "$source_root/kernfs" clean >&2
make -C "$source_root/kernfs" -j"$(nproc)" >&2
make -C "$source_root/kernfs/tests" clean >&2
make -C "$source_root/kernfs/tests" -j"$(nproc)" >&2

printf '%s\n' "$expected" >"$stamp"
sha256sum "$source_root/libfs/build/libmlfs.so" \
    "$source_root/kernfs/tests/kernfs" >"$work_root/artifacts.sha256"
printf '%s\n' "$source_root"
