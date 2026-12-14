#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(realpath "$SCRIPT_DIR/../../../../../..")
HARNESS="$REPO_ROOT/docs/experiments/fio/formal/full-e2e-20261126/scripts/run-sweep.sh"
RUN_ROOT=${RUN_ROOT:-/home/zn/asterinas-build-env/rnvpce-write-step-profile-20261201}

cases=()
for jobs in 1 16 32; do
    for repeat in 1 2 3; do
        cases+=("e2e-nvme-rnvpce-append-write-write-step-profile-${jobs}-r${repeat}")
    done
done

mkdir -p "$RUN_ROOT/results"
ROOT_ART="$RUN_ROOT/results" \
SOURCE_ART="$RUN_ROOT/source" \
QUEUE_PROFILE=device-aligned \
PAGECACHE_CAPACITY_MB=128 \
DIRECT_IO=0 \
CASES="${cases[*]}" \
bash "$HARNESS"

python3 "$SCRIPT_DIR/analyze.py" --run-root "$RUN_ROOT/results"
