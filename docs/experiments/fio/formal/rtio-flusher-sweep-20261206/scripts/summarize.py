#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Aggregate validated rTIO flusher-count sensitivity results."""

import csv
import json
from pathlib import Path
import statistics
import sys


KEYS = ("device", "mode", "workload", "axis", "value", "bs_kib", "jobs", "flushers")
METRICS = ("fio_mib_s", "including_sync_mib_s", "mean_latency_us", "p99_latency_us")


def aggregate(rows: list[dict]) -> list[dict]:
    groups = {}
    for row in rows:
        groups.setdefault(tuple(row[key] for key in KEYS), []).append(row)
    output = []
    for key, samples in sorted(groups.items()):
        result = dict(zip(KEYS, key))
        result["samples"] = len(samples)
        for metric in METRICS:
            values = [float(sample[metric]) for sample in samples]
            result[f"{metric}_mean"] = statistics.mean(values)
            result[f"{metric}_stddev"] = statistics.pstdev(values)
            result[f"{metric}_min"] = min(values)
            result[f"{metric}_max"] = max(values)
        output.append(result)
    return output


def write_csv(path: Path, rows: list[dict]) -> None:
    if not rows:
        return
    with path.open("w", newline="") as output:
        writer = csv.DictWriter(output, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def main() -> None:
    root = Path(sys.argv[1])
    rows = [json.loads(path.read_text()) for path in sorted(root.glob("*/result.json"))]
    aggregated = aggregate(rows)
    write_csv(root / "results.csv", rows)
    write_csv(root / "aggregate.csv", aggregated)
    print(f"validated {len(rows)}/432 runs, aggregated {len(aggregated)}/144 points")


if __name__ == "__main__":
    main()
