#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
set -euo pipefail
base=$(cd "$(dirname "$0")/../../ramfs-achilles-20261213/scripts" && pwd)
export SOURCE_ART=${SOURCE_ART:-/home/zn/asterinas-build-env/op-log-batch-bw-ESIp4R/r1} VARIANT=achilles
for mode in normal hot; do
 export ART="$D/d12/$1/$mode/r$2"
 mkdir -p "$ART"
 cp "$D/d12/$1/selected.iso" "$ART"
 sed 's/os-com-ramfs-ab/os-com-drain-d12/;s/1800 /120 /' "$base/run.sh" >"$ART/run.sh"
 cp "$base/guest.sh" "$ART/guest.sh"
 if [[ "$mode" = hot ]]; then
   sed -i 's/--rw=randwrite/--norandommap=1 --rw=randwrite/;s/--size="$((TOTAL_MIB \/ JOBS))M" --filesize/--size=1M --filesize/' "$ART/guest.sh"
 fi
 bash "$ART/run.sh"
done
