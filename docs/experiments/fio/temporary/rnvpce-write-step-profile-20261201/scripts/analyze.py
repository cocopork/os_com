#!/usr/bin/env python3
"""Summarize the seven disjoint write_rnvpce_at profiling stages."""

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
STEPS = tuple(f"nv_foreground_write_step_{step}" for step in range(1, 8))
DETAIL_METRICS = (
    "nv_foreground_pre_guard",
    "nv_foreground_publication_acquire",
    "nv_foreground_guarded_latest_copy",
    "nv_foreground_plan_redirect",
    "nv_foreground_plan_tree",
    "nv_foreground_plan_tree_read",
    "nv_foreground_plan_build",
    "nv_foreground_data_reserve",
    "nv_foreground_allocation_goal",
    "nv_foreground_ssd_allocate",
    "nv_foreground_group_reserve",
    "nv_foreground_block_allocate",
    "nv_foreground_allocation_metadata",
    "nv_foreground_allocation_record_publish",
    "nv_foreground_allocation_record_reclaim",
    "nv_foreground_request_build",
    "nv_foreground_persist",
    "nv_foreground_post_commit",
)


def read_metrics(path: Path) -> dict[str, dict[str, int]]:
    metrics: dict[str, dict[str, int]] = {}
    for match in METRIC_RE.finditer(path.read_text(errors="replace")):
        values = match.groupdict()
        name = values.pop("name")
        metrics[name] = {key: int(value) for key, value in values.items()}
    return metrics


def write_csv(path: Path, rows: list[dict[str, object]]) -> None:
    with path.open("w", newline="") as target:
        writer = csv.DictWriter(target, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--run-root", type=Path, required=True)
    args = parser.parse_args()

    run_rows: list[dict[str, object]] = []
    for jobs in (1, 16, 32):
        points = sorted(args.run_root.glob(f"*append-write-write-step-profile-{jobs}-r*"))
        if len(points) != 3:
            raise SystemExit(f"jobs={jobs}: expected 3 runs, found {len(points)}")
        for point in points:
            if (point / "e2fsck.status").read_text().strip() != "0":
                raise SystemExit(f"{point}: e2fsck did not pass")
            metrics = read_metrics(point / "qemu.log")
            missing = [name for name in ("nv_foreground_total", *STEPS) if name not in metrics]
            if missing:
                raise SystemExit(f"{point}: missing metrics: {missing}")
            result = json.loads((point / "result.json").read_text())
            writes = metrics["nv_foreground_total"]["count"]
            foreground_total = metrics["nv_foreground_total"]["total_ns"]
            step_total = sum(metrics[name]["total_ns"] for name in STEPS)
            row: dict[str, object] = {
                "jobs": jobs,
                "repeat": point.name.rsplit("-r", 1)[1],
                "fio_mib_s": f'{result["fio_mib_s"]:.6f}',
                "fio_mean_latency_us": f'{result["mean_latency_us"]:.6f}',
                "writes": writes,
                "foreground_us_per_write": f"{foreground_total / writes / 1_000:.6f}",
                "step_coverage_pct": f"{100 * step_total / foreground_total:.6f}",
            }
            for step, name in enumerate(STEPS, 1):
                metric = metrics[name]
                row[f"step_{step}_count_per_write"] = f'{metric["count"] / writes:.6f}'
                row[f"step_{step}_us_per_invocation"] = (
                    f'{metric["total_ns"] / metric["count"] / 1_000:.6f}'
                )
                row[f"step_{step}_us_per_write"] = (
                    f'{metric["total_ns"] / writes / 1_000:.6f}'
                )
                row[f"step_{step}_share_pct"] = f'{100 * metric["total_ns"] / step_total:.6f}'
            run_rows.append(row)

    summary_rows: list[dict[str, object]] = []
    numeric = [key for key in run_rows[0] if key not in {"jobs", "repeat", "writes"}]
    for jobs in (1, 16, 32):
        selected = [row for row in run_rows if row["jobs"] == jobs]
        summary: dict[str, object] = {"jobs": jobs, "samples": len(selected)}
        for field in numeric:
            summary[field] = f"{statistics.mean(float(row[field]) for row in selected):.6f}"
        summary_rows.append(summary)

    detail_rows: list[dict[str, object]] = []
    for jobs in (1, 16, 32):
        points = sorted(args.run_root.glob(f"*append-write-write-step-profile-{jobs}-r*"))
        per_metric: dict[str, list[float]] = {name: [] for name in DETAIL_METRICS}
        for point in points:
            metrics = read_metrics(point / "qemu.log")
            writes = metrics["nv_foreground_total"]["count"]
            for name in DETAIL_METRICS:
                per_metric[name].append(metrics[name]["total_ns"] / writes / 1_000)
        for name in DETAIL_METRICS:
            detail_rows.append(
                {
                    "jobs": jobs,
                    "metric": name,
                    "us_per_write": f"{statistics.mean(per_metric[name]):.6f}",
                }
            )

    write_csv(EXPERIMENT / "per-run.csv", run_rows)
    write_csv(EXPERIMENT / "summary.csv", summary_rows)
    write_csv(EXPERIMENT / "detail-summary.csv", detail_rows)


if __name__ == "__main__":
    main()
