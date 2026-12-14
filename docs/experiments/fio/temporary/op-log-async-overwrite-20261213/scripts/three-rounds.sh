#!/bin/bash
set -euo pipefail
BASE=/home/zn/asterinas-build-env/op-log-async-overwrite-20261213
SCRIPTS=$(cd "$(dirname "$0")" && pwd)
for round in 1 2 3; do
 for variant in baseline async; do
  dst="$BASE/$variant-r$round"
  mkdir -p "$dst"
  for f in selected.iso ext2.img exfat.img; do cp --reflink=auto "$BASE/$variant/$f" "$dst/$f"; done
  ART="$dst" bash "$SCRIPTS/run.sh"
 done
done
