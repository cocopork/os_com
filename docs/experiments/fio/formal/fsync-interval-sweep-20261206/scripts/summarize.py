#!/usr/bin/env python3
"""Validate and aggregate the fsync-interval sweep results."""

from __future__ import annotations

import csv
import json
from collections import defaultdict
from pathlib import Path
import statistics

from matrix import DEVICES, FSYNC_BLOCKS, REPEATS, SYSTEMS, WORKLOADS, formal_matrix


ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT / "raw"
RESULTS = ROOT / "results.csv"
AGGREGATE = ROOT / "aggregate.csv"


def load_rows() -> list[dict[str, object]]:
    expected = {point.case for point in formal_matrix()}
    rows: list[dict[str, object]] = []
    for system in SYSTEMS:
        for path in sorted((RAW / system).glob("*/result.json")):
            row = json.loads(path.read_text())
            if row.get("case") in expected:
                rows.append(row)
    cases = [str(row["case"]) for row in rows]
    missing = sorted(expected - set(cases))
    duplicates = sorted(case for case in set(cases) if cases.count(case) != 1)
    if missing or duplicates or len(rows) != len(expected):
        raise SystemExit(
            f"invalid matrix: rows={len(rows)} missing={missing} duplicates={duplicates}"
        )
    return sorted(
        rows,
        key=lambda row: (
            SYSTEMS.index(str(row["system"])),
            DEVICES.index(str(row["device"])),
            WORKLOADS.index(str(row["workload"])),
            FSYNC_BLOCKS.index(int(row["fsync_blocks"])),
            REPEATS.index(int(row["repeat"])),
        ),
    )


def write_csv(path: Path, rows: list[dict[str, object]]) -> None:
    fields = list(rows[0])
    with path.open("w", newline="") as output:
        writer = csv.DictWriter(output, fieldnames=fields)
        writer.writeheader()
        writer.writerows(rows)


def aggregate(rows: list[dict[str, object]]) -> list[dict[str, object]]:
    groups: dict[tuple[object, ...], list[dict[str, object]]] = defaultdict(list)
    for row in rows:
        key = (row["system"], row["device"], row["workload"], row["fsync_blocks"])
        groups[key].append(row)
    output = []
    for (system, device, workload, interval), samples in groups.items():
        bandwidth = [float(sample["fio_mib_s"]) for sample in samples]
        latency = [float(sample["mean_latency_us"]) for sample in samples]
        if len(samples) != len(REPEATS):
            raise SystemExit(f"{system}/{device}/{workload}/{interval}: {len(samples)} samples")
        output.append(
            {
                "system": system,
                "device": device,
                "workload": workload,
                "fsync_blocks": interval,
                "samples": len(samples),
                "bandwidth_mean_mib_s": statistics.mean(bandwidth),
                "bandwidth_stdev_mib_s": statistics.stdev(bandwidth),
                "bandwidth_cv_percent": statistics.stdev(bandwidth)
                / statistics.mean(bandwidth)
                * 100,
                "mean_latency_us": statistics.mean(latency),
            }
        )
    return sorted(
        output,
        key=lambda row: (
            DEVICES.index(str(row["device"])),
            WORKLOADS.index(str(row["workload"])),
            SYSTEMS.index(str(row["system"])),
            FSYNC_BLOCKS.index(int(row["fsync_blocks"])),
        ),
    )


def main() -> None:
    rows = load_rows()
    write_csv(RESULTS, rows)
    write_csv(AGGREGATE, aggregate(rows))
    print(f"validated {len(rows)} samples; wrote {RESULTS.name} and {AGGREGATE.name}")


if __name__ == "__main__":
    main()
