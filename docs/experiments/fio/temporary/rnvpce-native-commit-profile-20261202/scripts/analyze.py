#!/usr/bin/env python3
"""Summarize the rNVPCe native foreground commit latency probes."""

from __future__ import annotations

import argparse
import csv
import json
import re
import statistics
from pathlib import Path


EXPERIMENT = Path(__file__).resolve().parents[1]
METRIC_RE = re.compile(
    r"\[PIPELINE\] name=(?P<name>\S+) count=(?P<count>\d+) "
    r"total_ns=(?P<total_ns>\d+) max_ns=(?P<max_ns>\d+) units=(?P<units>\d+)"
)
METRICS = (
    "nv_foreground_total",
    "nv_foreground_write_commit",
    "nv_commit_prepare",
    "nv_commit_admission",
    "nv_commit_redirect",
    "nv_commit_redirect_transaction",
    "nv_commit_redirect_activate",
    "nv_commit_admission_transfer",
    "nv_commit_inode_slot",
    "nv_commit_native_residency_init",
    "nv_commit_native_shared_gate",
    "nv_commit_native_slot_lock",
    "nv_commit_native_slot_load",
    "nv_commit_native_slot_patch",
    "nv_commit_native_slot_persist",
    "nv_commit_native_slot_reclaim",
    "nv_commit_post_state",
    "nv_commit_volatile_inode",
    "nv_commit_cache_invalidate",
    "nv_commit_migration_notify",
)


def read_metrics(path: Path) -> dict[str, dict[str, int]]:
    result: dict[str, dict[str, int]] = {}
    for match in METRIC_RE.finditer(path.read_text(errors="replace")):
        fields = match.groupdict()
        name = fields.pop("name")
        result[name] = {key: int(value) for key, value in fields.items()}
    return result


def write_csv(path: Path, rows: list[dict[str, object]]) -> None:
    with path.open("w", newline="") as target:
        writer = csv.DictWriter(target, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--run-root", type=Path, required=True)
    args = parser.parse_args()

    rows: list[dict[str, object]] = []
    for jobs in (1, 32):
        points = sorted(args.run_root.glob(f"*append-write-write-step-profile-{jobs}-r*"))
        if len(points) != 3:
            raise SystemExit(f"jobs={jobs}: expected 3 runs, found {len(points)}")
        for point in points:
            metrics = read_metrics(point / "qemu.log")
            missing = [name for name in METRICS if name not in metrics]
            if missing:
                raise SystemExit(f"{point}: missing metrics: {missing}")
            result = json.loads((point / "result.json").read_text())
            writes = metrics["nv_foreground_total"]["count"]
            row: dict[str, object] = {
                "jobs": jobs,
                "repeat": point.name.rsplit("-r", 1)[1],
                "writes": writes,
                "fio_mib_s": f'{result["fio_mib_s"]:.6f}',
                "fio_mean_latency_us": f'{result["mean_latency_us"]:.6f}',
            }
            for name in METRICS:
                metric = metrics[name]
                row[f"{name}_count_per_write"] = f'{metric["count"] / writes:.6f}'
                row[f"{name}_us_per_write"] = f'{metric["total_ns"] / writes / 1_000:.6f}'
            rows.append(row)

    summaries: list[dict[str, object]] = []
    numeric = [field for field in rows[0] if field not in {"jobs", "repeat", "writes"}]
    for jobs in (1, 32):
        selected = [row for row in rows if row["jobs"] == jobs]
        summary: dict[str, object] = {"jobs": jobs, "samples": len(selected)}
        for field in numeric:
            summary[field] = f"{statistics.mean(float(row[field]) for row in selected):.6f}"
        summaries.append(summary)

    write_csv(EXPERIMENT / "per-run.csv", rows)
    write_csv(EXPERIMENT / "summary.csv", summaries)


if __name__ == "__main__":
    main()
