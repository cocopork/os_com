#!/bin/sh
set -eu

: "${TEST_DIR:?set TEST_DIR to the mounted dedicated test filesystem}"
output=${OUTPUT_DIR:-/tmp/rnvpce-native-delalloc}
mkdir -p "$output"

for mode in append overwrite; do
    for bs in 4k 128k; do
        for jobs in 1 16 32; do
            for repetition in 1 2 3 4 5; do
                target="$TEST_DIR/${mode}-${bs}-${jobs}-${repetition}.dat"
                if [ "$mode" = overwrite ]; then
                    fio --name=prepare --filename="$target" --rw=write --bs=1m \
                        --size=2g --direct=0 --ioengine=psync --numjobs=1 \
                        --fallocate=none --output=/dev/null
                fi
                fio --name=test --filename="$target" --rw="$(
                    if [ "$bs" = 4k ]; then printf randwrite; else printf write; fi
                )" --bs="$bs" --size=2g --direct=0 --ioengine=psync \
                    --numjobs="$jobs" --group_reporting=1 --time_based=0 \
                    --output-format=json \
                    --output="$output/${mode}-${bs}-${jobs}-r${repetition}.json"
                sync
            done
        done
    done
done
