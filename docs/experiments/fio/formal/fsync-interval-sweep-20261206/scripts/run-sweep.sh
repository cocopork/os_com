#!/bin/bash
set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
EXPERIMENT_ROOT=$(realpath "$SCRIPT_DIR/..")
REPO_ROOT=$(realpath "$SCRIPT_DIR/../../../../../..")
FULL_E2E="$REPO_ROOT/docs/experiments/fio/formal/full-e2e-20261126/scripts"
MATRIX="$SCRIPT_DIR/matrix.py"
RAW="$EXPERIMENT_ROOT/raw"
ACHILLES_SOURCE=${ACHILLES_SOURCE:-/home/zn/asterinas-build-env/rnvpce-sata-extent-install-coalesce-20261204/source}

mkdir -p "$RAW/ext4" "$RAW/nvlog" "$RAW/strata" "$RAW/achilles"

run_system() {
    local system=$1
    case "$system" in
        ext4)
            RESULT_ROOT="$RAW/ext4" EXPERIMENT_MATRIX="$MATRIX" \
                CASES="${CASES:-}" BEST_EFFORT="${BEST_EFFORT:-1}" \
                bash "$FULL_E2E/linux-ext4-sync/run.sh"
            ;;
        nvlog)
            RESULT_ROOT="$RAW/nvlog" EXPERIMENT_MATRIX="$MATRIX" \
                CASES="${CASES:-}" BEST_EFFORT="${BEST_EFFORT:-1}" \
                bash "$FULL_E2E/nvlog/run-fio.sh"
            ;;
        strata)
            RESULT_ROOT="$RAW/strata" CASES="${CASES:-}" \
                BEST_EFFORT="${BEST_EFFORT:-1}" bash "$SCRIPT_DIR/run-strata.sh"
            ;;
        achilles)
            ROOT_ART="$RAW/achilles" SOURCE_ART="$ACHILLES_SOURCE" \
                EXPERIMENT_MATRIX="$MATRIX" EXPERIMENT_SYSTEM=achilles \
                CASES="${CASES:-}" BEST_EFFORT="${BEST_EFFORT:-1}" \
                QUEUE_PROFILE=device-aligned ISOLATE_IOTHREAD_CPUS=1 QEMU_SMP=64 \
                bash "$FULL_E2E/run-sweep.sh"
            ;;
        *) echo "unsupported system: $system" >&2; return 2 ;;
    esac
}

for system in ${SYSTEMS:-ext4 nvlog strata achilles}; do
    run_system "$system"
done
