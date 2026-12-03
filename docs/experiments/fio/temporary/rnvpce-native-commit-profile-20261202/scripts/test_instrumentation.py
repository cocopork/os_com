#!/usr/bin/env python3
"""Structural checks for the rNVPCe native-commit latency probes."""

from pathlib import Path


ROOT = Path(__file__).resolve().parents[6]
PROFILE = ROOT / "kernel/src/fs/fs_impls/ext4/pipeline_profile.rs"
INODE = ROOT / "kernel/src/fs/fs_impls/ext4/inode/mod.rs"
NATIVE_WRITE = ROOT / "kernel/src/fs/rnvpc/native_write_transaction.rs"
NATIVE_METADATA = ROOT / "kernel/src/fs/rnvpc/native_metadata.rs"

METRICS = (
    "NV_COMMIT_PREPARE",
    "NV_COMMIT_ADMISSION",
    "NV_COMMIT_REDIRECT",
    "NV_COMMIT_REDIRECT_TRANSACTION",
    "NV_COMMIT_REDIRECT_ACTIVATE",
    "NV_COMMIT_ADMISSION_TRANSFER",
    "NV_COMMIT_INODE_SLOT",
    "NV_COMMIT_NATIVE_RESIDENCY_INIT",
    "NV_COMMIT_NATIVE_SHARED_GATE",
    "NV_COMMIT_NATIVE_SLOT_LOCK",
    "NV_COMMIT_NATIVE_SLOT_LOAD",
    "NV_COMMIT_NATIVE_SLOT_PATCH",
    "NV_COMMIT_NATIVE_SLOT_PERSIST",
    "NV_COMMIT_NATIVE_SLOT_RECLAIM",
    "NV_COMMIT_POST_STATE",
    "NV_COMMIT_VOLATILE_INODE",
    "NV_COMMIT_CACHE_INVALIDATE",
    "NV_COMMIT_MIGRATION_NOTIFY",
)


def main() -> None:
    profile = PROFILE.read_text()
    sources = "\n".join(
        path.read_text() for path in (INODE, NATIVE_WRITE, NATIVE_METADATA)
    )
    compact_profile = "".join(profile.split())
    compact_sources = "".join(sources.split())

    for metric in METRICS:
        metric_name = metric.lower()
        assert (
            f"pub(crate)static{metric}:Metric=Metric::new();" in compact_profile
        ), metric
        assert f'"{metric_name}",&{metric}' in compact_profile, metric_name
        assert f"{metric}.record_since" in compact_sources, metric

    commit_start = sources.index("    fn commit_rnvpce_native_write(")
    commit_end = sources.index("\n    fn load_inode_table_baseline(", commit_start)
    commit = sources[commit_start:commit_end]
    for step in range(1, 6):
        assert f"// Step {step}:" in commit, step


if __name__ == "__main__":
    main()
