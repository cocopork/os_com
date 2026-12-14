#!/usr/bin/env python3
"""Extract append allocation-intent stages from the frozen profiling runs."""

from __future__ import annotations

import csv
import json
import re
from pathlib import Path


RUNS = {
    "stable-intent-full-read": Path(
        "/home/zn/asterinas-build-env/write-scalability-goal-20261126/profile-results"
    ),
    "stable-intent-word-read": Path(
        "/home/zn/asterinas-build-env/write-scalability-goal-20261126/profile-v2-results"
    ),
    "no-global-sim-counters": Path(
        "/home/zn/asterinas-build-env/write-scalability-goal-20261126/profile-v3-results"
    ),
}
OUT = Path(__file__).resolve().parents[1] / "results" / "append-intent-stages.csv"
JOBS = (4, 16, 32)
STAGES = (
    "nv_foreground_total",
    "nv_foreground_ssd_allocate",
    "nv_foreground_allocation_record_publish",
    "nv_foreground_allocation_record_reclaim",
    "nv_foreground_plan",
    "nv_foreground_span_prepare",
    "nv_foreground_persist",
    "nv_foreground_post_commit",
    "nv_capacity_wait",
)
METRIC_RE = re.compile(
    r"\[PIPELINE\] name=(?P<name>[a-z0-9_]+) count=(?P<count>\d+) "
    r"total_ns=(?P<total_ns>\d+) max_ns=(?P<max_ns>\d+) units=(?P<units>\d+)"
)
ANSI_RE = re.compile(r"\x1b\[[0-9;]*m")


def case_dir(root: Path, jobs: int) -> Path:
    return root / f"e2e-nvme-rnvpce-append-write-threads-reconfigured-{jobs}-r1"


def parse_metrics(path: Path) -> dict[str, dict[str, int]]:
    metrics = {}
    for line in path.read_text(errors="replace").splitlines():
        match = METRIC_RE.search(ANSI_RE.sub("", line))
        if match:
            values = match.groupdict()
            name = values.pop("name")
            metrics[name] = {key: int(value) for key, value in values.items()}
    return metrics


def main() -> None:
    rows = []
    for revision, root in RUNS.items():
        for jobs in JOBS:
            directory = case_dir(root, jobs)
            metrics = parse_metrics(directory / "qemu.log")
            pages = metrics["nv_foreground_total"]["count"]
            result = json.loads((directory / "result.json").read_text())
            row = {
                "revision": revision,
                "jobs": jobs,
                "fio_mib_s": f'{result["fio_mib_s"]:.3f}',
                "fio_mean_latency_us": f'{result["mean_latency_us"]:.3f}',
                "written_pages": pages,
            }
            for stage in STAGES:
                row[f"{stage.removeprefix('nv_')}_us_per_page"] = (
                    f'{metrics.get(stage, {}).get("total_ns", 0) / pages / 1000:.6f}'
                )
            rows.append(row)

    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open("w", newline="") as output:
        writer = csv.DictWriter(output, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


if __name__ == "__main__":
    main()
