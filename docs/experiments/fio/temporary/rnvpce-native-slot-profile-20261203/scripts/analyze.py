#!/usr/bin/env python3
"""Aggregate detailed native inode-slot publication latency metrics."""

from __future__ import annotations

import argparse
import csv
import json
import re
import statistics
from pathlib import Path


METRIC_RE = re.compile(
    r"\[PIPELINE\] name=(?P<name>\S+) count=(?P<count>\d+) "
    r"total_ns=(?P<total_ns>\d+) max_ns=(?P<max_ns>\d+) "
    r"units=(?P<units>\d+) bins=\[(?P<bins>[\d,]+)\]"
)

METRICS = (
    "nv_commit_inode_slot",
    "nv_commit_native_total",
    "nv_commit_native_setup",
    "nv_commit_native_residency_init",
    "nv_commit_native_shared_gate",
    "nv_commit_native_slot_lock",
    "nv_commit_native_slot_load",
    "nv_commit_native_residency_read",
    "nv_commit_native_slot_index_lookup",
    "nv_commit_native_slot_record_read",
    "nv_commit_native_slot_patch",
    "nv_commit_native_slot_persist",
    "nv_commit_native_record_build",
    "nv_commit_native_record_persist",
    "nv_commit_native_index_install",
    "nv_commit_native_generation_advance",
    "nv_commit_native_slot_reclaim",
    "nv_commit_native_slot_release",
    "nv_commit_native_shared_release",
)


def read_metrics(path: Path) -> dict[str, dict[str, object]]:
    metrics: dict[str, dict[str, object]] = {}
    for match in METRIC_RE.finditer(path.read_text(errors="replace")):
        fields = match.groupdict()
        name = fields.pop("name")
        bins = [int(value) for value in fields.pop("bins").split(",")]
        metric: dict[str, object] = {
            key: int(value) for key, value in fields.items()
        }
        metric["bins"] = bins
        metrics[name] = metric
    return metrics


def percentile_upper_ns(bins: list[int], percentile: float) -> int:
    total = sum(bins)
    threshold = max(1, int(total * percentile + 0.999999))
    cumulative = 0
    for index, count in enumerate(bins):
        cumulative += count
        if cumulative >= threshold:
            return 1 << index
    raise ValueError("empty or incomplete histogram")


def write_csv(path: Path, rows: list[dict[str, object]]) -> None:
    with path.open("w", newline="") as target:
        writer = csv.DictWriter(target, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--run-root", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    args.output_dir.mkdir(parents=True, exist_ok=True)

    per_run: list[dict[str, object]] = []
    by_jobs: dict[int, list[dict[str, dict[str, object]]]] = {1: [], 32: []}
    for jobs in (1, 32):
        points = sorted(args.run_root.glob(f"*append-write-write-step-profile-{jobs}-r*"))
        if len(points) != 3:
            raise SystemExit(f"jobs={jobs}: expected 3 runs, found {len(points)}")
        for point in points:
            metrics = read_metrics(point / "qemu.log")
            missing = [name for name in METRICS if name not in metrics]
            if missing:
                raise SystemExit(f"{point}: missing metrics: {missing}")
            by_jobs[jobs].append(metrics)
            result = json.loads((point / "result.json").read_text())
            writes = int(metrics["nv_commit_native_total"]["count"])
            row: dict[str, object] = {
                "jobs": jobs,
                "repeat": point.name.rsplit("-r", 1)[1],
                "writes": writes,
                "fio_mib_s": f'{result["fio_mib_s"]:.6f}',
                "fio_mean_latency_us": f'{result["mean_latency_us"]:.6f}',
            }
            for name in METRICS:
                metric = metrics[name]
                row[f"{name}_us_per_write"] = (
                    f'{int(metric["total_ns"]) / writes / 1_000:.6f}'
                )
            per_run.append(row)

    summaries: list[dict[str, object]] = []
    for jobs in (1, 32):
        runs = by_jobs[jobs]
        selected = [row for row in per_run if row["jobs"] == jobs]
        row: dict[str, object] = {
            "jobs": jobs,
            "samples": len(selected),
            "writes": sum(int(run["nv_commit_native_total"]["count"]) for run in runs),
            "fio_mib_s_mean": f'{statistics.mean(float(item["fio_mib_s"]) for item in selected):.6f}',
            "fio_mean_latency_us_mean": f'{statistics.mean(float(item["fio_mean_latency_us"]) for item in selected):.6f}',
        }
        for name in METRICS:
            total_count = sum(int(run[name]["count"]) for run in runs)
            total_ns = sum(int(run[name]["total_ns"]) for run in runs)
            bins = [
                sum(int(run[name]["bins"][index]) for run in runs)
                for index in range(len(runs[0][name]["bins"]))
            ]
            if sum(bins) != total_count:
                raise SystemExit(f"{jobs=} {name}: histogram count mismatch")
            row[f"{name}_mean_us"] = f"{total_ns / total_count / 1_000:.6f}"
            for label, percentile in (("p50", 0.50), ("p95", 0.95), ("p99", 0.99)):
                row[f"{name}_{label}_upper_us"] = (
                    f"{percentile_upper_ns(bins, percentile) / 1_000:.6f}"
                )
        summaries.append(row)

    write_csv(args.output_dir / "per-run.csv", per_run)
    write_csv(args.output_dir / "summary.csv", summaries)


if __name__ == "__main__":
    main()
