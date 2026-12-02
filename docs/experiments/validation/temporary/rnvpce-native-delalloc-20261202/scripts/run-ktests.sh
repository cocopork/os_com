#!/bin/sh
set -eu

repo=${REPO:-/root/asterinas}
cd "$repo/kernel"

cargo osdk check --ktests --package aster-kernel

for test_name in \
    rnvpce_native_metadata_residency \
    rnvpce_native_inode_extent_mutation \
    rnvpce_ssd_admission_credits \
    rnvpce_redirect_mapping_state \
    rnvpce_foreground_delayed_allocation \
    rnvpce_migration_target_reservation \
    rnvpce_orderless_migration_interleavings \
    rnvpce_delayed_allocation_recovery \
    rnvpce_final_format_rejects_legacy_records
do
    cargo osdk test "$test_name" --qemu-args="-enable-kvm -cpu host -display none"
done
