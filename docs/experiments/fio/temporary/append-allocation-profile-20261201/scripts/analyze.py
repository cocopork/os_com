#!/usr/bin/env python3
"""Summarize the Achilles append SSD-allocation profiling experiment."""

from __future__ import annotations

import csv
import re
import statistics
from pathlib import Path


EXPERIMENT = Path(__file__).resolve().parents[1]
RUN_ROOT = Path("/home/zn/asterinas-build-env/append-allocation-profile-20261201")
CONDITIONS = {
    "no_migration": RUN_ROOT / "results-no-migration-rtio-off",
    "background_migration": RUN_ROOT / "results-migration",
    "capacity_pressure": RUN_ROOT / "results-pressure-4m",
}
METRIC_RE = re.compile(
    r"\[PIPELINE\] name=(?P<name>\S+) count=(?P<count>\d+) "
    r"total_ns=(?P<total_ns>\d+) max_ns=(?P<max_ns>\d+) units=(?P<units>\d+)"
)
ALLOCATION_METRICS = (
    "nv_foreground_allocation_goal",
    "nv_foreground_ssd_allocate",
    "nv_foreground_allocation_record_publish",
    "nv_foreground_allocation_record_reclaim",
)
DETAIL_METRICS = (
    "nv_foreground_allocation_goal",
    "nv_foreground_ssd_allocate",
    "nv_foreground_group_reserve",
    "nv_foreground_block_allocate",
    "nv_foreground_allocation_metadata",
    "nv_foreground_allocation_record_publish",
    "nv_foreground_allocation_record_reclaim",
    "nv_capacity_wait",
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
    run_rows: list[dict[str, object]] = []
    for condition, directory in CONDITIONS.items():
        fio = {row["case"]: row for row in csv.DictReader((directory / "results.csv").open())}
        for jobs in (1, 16, 32):
            points = sorted(directory.glob(f"*threads-{jobs}-r*"))
            if len(points) != 3:
                raise SystemExit(f"{condition}/{jobs}: expected 3 runs, found {len(points)}")
            for point in points:
                if (point / "e2fsck.status").read_text().strip() != "0":
                    raise SystemExit(f"{point}: e2fsck did not pass")
                metrics = read_metrics(point / "qemu.log")
                pages = metrics["nv_foreground_total"]["count"]

                def us_per_page(name: str) -> float:
                    return metrics[name]["total_ns"] / pages / 1_000

                foreground = us_per_page("nv_foreground_total")
                allocation = sum(us_per_page(name) for name in ALLOCATION_METRICS)
                capacity_count = metrics["nv_capacity_wait"]["count"]
                capacity_total_us = metrics["nv_capacity_wait"]["total_ns"] / 1_000
                row: dict[str, object] = {
                    "condition": condition,
                    "jobs": jobs,
                    "repeat": point.name.rsplit("-r", 1)[1],
                    "fio_mib_s": fio[point.name]["fio_mib_s"],
                    "fio_mean_latency_us": fio[point.name]["mean_latency_us"],
                    "written_pages": pages,
                    "foreground_us_per_page": f"{foreground:.6f}",
                    "allocation_total_us_per_page": f"{allocation:.6f}",
                    "allocation_pct_foreground": f"{100 * allocation / foreground:.6f}",
                    "capacity_wait_count": capacity_count,
                    "capacity_wait_page_rate_pct": f"{100 * capacity_count / pages:.6f}",
                    "capacity_wait_avg_us": (
                        f"{capacity_total_us / capacity_count:.6f}" if capacity_count else "0"
                    ),
                }
                for name in DETAIL_METRICS:
                    row[f"{name.removeprefix('nv_foreground_')}_us_per_page"] = (
                        f"{us_per_page(name):.6f}"
                    )
                run_rows.append(row)

    summary_rows: list[dict[str, object]] = []
    numeric_fields = [
        "fio_mib_s",
        "fio_mean_latency_us",
        "foreground_us_per_page",
        "allocation_total_us_per_page",
        "allocation_pct_foreground",
        "capacity_wait_count",
        "capacity_wait_page_rate_pct",
        "capacity_wait_avg_us",
        *[f"{name.removeprefix('nv_foreground_')}_us_per_page" for name in DETAIL_METRICS],
    ]
    for condition in CONDITIONS:
        for jobs in (1, 16, 32):
            selected = [
                row for row in run_rows if row["condition"] == condition and row["jobs"] == jobs
            ]
            summary: dict[str, object] = {"condition": condition, "jobs": jobs, "samples": 3}
            for field in numeric_fields:
                summary[field] = f"{statistics.mean(float(row[field]) for row in selected):.6f}"
            summary_rows.append(summary)

    write_csv(EXPERIMENT / "per-run.csv", run_rows)
    write_csv(EXPERIMENT / "summary.csv", summary_rows)


if __name__ == "__main__":
    main()
