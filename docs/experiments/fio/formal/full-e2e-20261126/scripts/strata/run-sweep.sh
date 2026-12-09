#!/bin/bash
set -euo pipefail

script_dir=$(cd "$(dirname "$0")" && pwd)
script_path=$(readlink -f "$0")
if [[ $EUID -ne 0 ]]; then
    exec docker run --rm --privileged --network=none \
        -e "CASES=${CASES:-}" \
        -e "STRATA_MATRIX=${STRATA_MATRIX:-append}" \
        -e "STRATA_SMOKE_ROOT=${STRATA_SMOKE_ROOT:-}" \
        -e "STRATA_SATA_DEVICE=${STRATA_SATA_DEVICE:-}" \
        -v /:/host \
        os-com-recovery-tools:workspace-20261018 \
        chroot /host /bin/bash "$script_path"
fi
work_root=${STRATA_SMOKE_ROOT:-/home/zn/asterinas-build-env/strata-full-e2e-smoke-20261129}
failed_root=$work_root/results/failed
mkdir -p "$failed_root"

if [[ -n ${CASES:-} ]]; then
    cases=$CASES
elif [[ ${STRATA_MATRIX:-append} == overwrite ]]; then
    cases=$(python3 "$script_dir/strata_matrix.py" list-overwrite | cut -f1)
else
    cases=$(python3 "$script_dir/strata_matrix.py" list | cut -f1)
fi

for case_name in $cases; do
    if "$script_dir/run-smoke.sh" "$case_name"; then
        continue
    else
        status=$?
    fi
    point=$work_root/results/$case_name
    failed=$failed_root/$case_name-$(date -u +%Y%m%dT%H%M%SZ)
    if [[ -e $point ]]; then
        mv "$point" "$failed"
    fi
    printf '%s\t%s\t%s\t%s\n' "$(date -u +%FT%TZ)" "$case_name" "$status" "$failed" \
        >>"$work_root/results/failures.tsv"
    echo "SKIP failed $case_name status=$status evidence=$failed" >&2
done
