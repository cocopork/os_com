#!/usr/bin/env python3
"""Structural acceptance test for the native-write commit metric."""

import re
from pathlib import Path


ROOT = Path(__file__).resolve().parents[6]
PROFILE = ROOT / "kernel/src/fs/fs_impls/ext4/pipeline_profile.rs"
INODE = ROOT / "kernel/src/fs/fs_impls/ext4/inode/mod.rs"


def function_body(source: str, name: str, next_name: str) -> str:
    start = source.index(f"    fn {name}(")
    end = source.index(f"\n    fn {next_name}(", start)
    return source[start:end]


def main() -> None:
    profile = PROFILE.read_text()
    inode = INODE.read_text()
    commit = function_body(
        inode, "commit_rnvpce_native_write", "prepare_rnvpce_write_spans"
    )
    write = function_body(inode, "write_rnvpce_at", "write_rnvpce_all_at")

    assert "elapsed_ns" not in commit
    assert "step_5_elapsed_ns" not in inode
    assert "NV_FOREGROUND_WRITE_STEP_5" not in profile
    assert "NV_FOREGROUND_WRITE_STEP_6" not in profile
    assert "pub(crate) static NV_FOREGROUND_WRITE_COMMIT: Metric" in profile
    assert (
        '("nv_foreground_write_commit", &NV_FOREGROUND_WRITE_COMMIT)' in profile
    )
    assert re.search(
        r"NV_FOREGROUND_WRITE_COMMIT\s*\.record_since\(commit_started", write
    )

    control_start = inode.index("struct RnvpceWriteControl {")
    control_end = inode.index("\n}", control_start)
    control = inode[control_start:control_end]
    for field in ("fs:", "pool:", "fs_id:", "inode_id:", "offset:", "range:"):
        assert field in control, field

    prepared_start = inode.index("struct RnvpcePreparedCommit {")
    prepared_end = inode.index("\n}", prepared_start)
    prepared = inode[prepared_start:prepared_end]
    for field in ("plan:", "span_preparation:", "reservation:"):
        assert field in prepared, field

    constrain = function_body(
        inode, "constrain_rnvpce_write_to_migration", "plan_rnvpce_native_write"
    )
    assert "control: &mut RnvpceWriteControl" in constrain

    assert "control: &RnvpceWriteControl" in commit
    assert "prepared: RnvpcePreparedCommit" in commit
    for old_parameter in (
        "fs: &Arc<Ext4>",
        "pool: &Arc<crate::fs::rnvpc::frame::Rnvpc>",
        "fs_id: u64",
        "inode_id: u64",
        "offset: usize",
        "range: &RnvpceWriteRange",
        "plan: &crate::fs::rnvpc::write_transaction::RangeWritePlan",
        "reservation: &mut crate::fs::rnvpc::frame::CapacityReservation",
    ):
        assert old_parameter not in commit, old_parameter


if __name__ == "__main__":
    main()
