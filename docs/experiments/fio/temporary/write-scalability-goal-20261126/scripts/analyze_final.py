#!/usr/bin/env python3
"""Compare the final uninstrumented matrix with the retained historical run."""

from __future__ import annotations

import csv
import statistics
from pathlib import Path


SOURCES = {
    "historical": Path("/home/zn/asterinas-build-env/full-e2e-20261123/results/results.csv"),
    "stable-intent": Path(
        "/home/zn/asterinas-build-env/write-scalability-goal-20261126/final-aligned-results/results.csv"
    ),
}
SCALING_SOURCE = Path(
    "/home/zn/asterinas-build-env/write-scalability-goal-20261126/final-v2-results/results.csv"
)
RESULTS = Path(__file__).resolve().parents[1] / "results"


def selected(path: Path, axis: str) -> dict[tuple[str, int], list[float]]:
    grouped: dict[tuple[str, int], list[float]] = {}
    with path.open(newline="") as source:
        for row in csv.DictReader(source):
            if (
                row["device"] != "nvme"
                or row["mode"] != "rnvpce"
                or row["axis"] != axis
                or int(row["jobs"]) not in (4, 16, 32)
                or row["workload"] not in ("append-write", "overwrite-randwrite")
            ):
                continue
            grouped.setdefault((row["workload"], int(row["jobs"])), []).append(
                float(row["fio_mib_s"])
            )
    return grouped


def main() -> None:
    values = {name: selected(path, "threads") for name, path in SOURCES.items()}
    rows = []
    for workload in ("append-write", "overwrite-randwrite"):
        for jobs in (4, 16, 32):
            baseline = statistics.mean(values["historical"][(workload, jobs)])
            for revision in SOURCES:
                samples = values[revision][(workload, jobs)]
                mean = statistics.mean(samples)
                rows.append(
                    {
                        "revision": revision,
                        "workload": workload,
                        "jobs": jobs,
                        "samples_mib_s": ";".join(f"{sample:.3f}" for sample in samples),
                        "mean_mib_s": f"{mean:.3f}",
                        "min_mib_s": f"{min(samples):.3f}",
                        "max_mib_s": f"{max(samples):.3f}",
                        "stdev_mib_s": f"{statistics.stdev(samples):.3f}",
                        "change_from_historical_pct": f"{100 * (mean / baseline - 1):.3f}",
                    }
                )
    RESULTS.mkdir(parents=True, exist_ok=True)
    with (RESULTS / "final-fixed-total-performance.csv").open("w", newline="") as output:
        writer = csv.DictWriter(output, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)

    scaling_rows = []
    for (workload, jobs), samples in sorted(selected(SCALING_SOURCE, "threads-reconfigured").items()):
        scaling_rows.append(
            {
                "workload": workload,
                "jobs": jobs,
                "samples_mib_s": ";".join(f"{sample:.3f}" for sample in samples),
                "mean_mib_s": f"{statistics.mean(samples):.3f}",
                "min_mib_s": f"{min(samples):.3f}",
                "max_mib_s": f"{max(samples):.3f}",
                "stdev_mib_s": f"{statistics.stdev(samples):.3f}",
            }
        )
    with (RESULTS / "final-fixed-per-file-scaling.csv").open("w", newline="") as output:
        writer = csv.DictWriter(output, fieldnames=list(scaling_rows[0]))
        writer.writeheader()
        writer.writerows(scaling_rows)


if __name__ == "__main__":
    main()
