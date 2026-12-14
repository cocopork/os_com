#!/usr/bin/env python3
"""Structural acceptance test for the seven write_rnvpce_at step metrics."""

import re
from pathlib import Path


ROOT = Path(__file__).resolve().parents[6]
PROFILE = ROOT / "kernel/src/fs/fs_impls/ext4/pipeline_profile.rs"
INODE = ROOT / "kernel/src/fs/fs_impls/ext4/inode/mod.rs"


def main() -> None:
    profile = PROFILE.read_text()
    inode = INODE.read_text()
    start = inode.index("    fn write_rnvpce_at(")
    end = inode.index("\n    fn write_rnvpce_all_at(", start)
    function = inode[start:end]

    for step in range(1, 8):
        symbol = f"NV_FOREGROUND_WRITE_STEP_{step}"
        metric_name = f"nv_foreground_write_step_{step}"
        assert f"pub(crate) static {symbol}: Metric" in profile, symbol
        assert f'("{metric_name}", &{symbol})' in profile, metric_name
        assert re.search(rf"{symbol}\s*\.record_since", function), symbol


if __name__ == "__main__":
    main()
