#!/usr/bin/env python3
"""Structural checks for detailed native inode-slot publication probes."""

from pathlib import Path


ROOT = Path(__file__).resolve().parents[6]
PROFILE = ROOT / "kernel/src/fs/fs_impls/ext4/pipeline_profile.rs"
NATIVE_METADATA = ROOT / "kernel/src/fs/rnvpc/native_metadata.rs"

METRICS = (
    "NV_COMMIT_NATIVE_TOTAL",
    "NV_COMMIT_NATIVE_SETUP",
    "NV_COMMIT_NATIVE_RESIDENCY_READ",
    "NV_COMMIT_NATIVE_SLOT_INDEX_LOOKUP",
    "NV_COMMIT_NATIVE_SLOT_RECORD_READ",
    "NV_COMMIT_NATIVE_RECORD_BUILD",
    "NV_COMMIT_NATIVE_RECORD_PERSIST",
    "NV_COMMIT_NATIVE_INDEX_INSTALL",
    "NV_COMMIT_NATIVE_GENERATION_ADVANCE",
    "NV_COMMIT_NATIVE_SLOT_RELEASE",
    "NV_COMMIT_NATIVE_SHARED_RELEASE",
)


def main() -> None:
    profile = "".join(PROFILE.read_text().split())
    implementation = "".join(NATIVE_METADATA.read_text().split())

    for metric in METRICS:
        metric_name = metric.lower()
        assert f"pub(crate)static{metric}:Metric=Metric::new();" in profile, metric
        assert f'"{metric_name}",&{metric}' in profile, metric_name
        assert f"{metric}.record_since" in implementation, metric

    assert "drop(slot_admission);" in implementation
    assert "drop(shared_admission);" in implementation


if __name__ == "__main__":
    main()
