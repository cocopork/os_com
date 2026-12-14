#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
set -eu
: "${D:?directory with A, B, C image subdirectories}" "${SOURCE_ART:?boot data image directory}"
export SOURCE_ART VARIANT=achilles
for v in A B C; do
 export ART="$D/interleaved/$v/r1"
 mkdir -p "$ART"
 cp "$D/$v/selected.iso" "$ART"
 bash "$(dirname "$0")/../../ramfs-achilles-20261213/scripts/run.sh"
done
