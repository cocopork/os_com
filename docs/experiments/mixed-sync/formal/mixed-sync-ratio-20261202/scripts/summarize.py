"""Aggregate validated mixed-sync result.json files."""
import csv
import json
from pathlib import Path
import statistics
import sys

from matrix import POINTS


GROUP_FIELDS = ("device", "mode", "read_percent", "sync_percent")
METRICS = ("mib_per_second", "operations_per_second", "mean_latency_us",
           "p50_latency_us", "p95_latency_us", "p99_latency_us",
           "p999_latency_us")


def aggregate(rows):
    groups = {}
    for row in rows:
        key = tuple(row[field] for field in GROUP_FIELDS)
        groups.setdefault(key, []).append(row)
    output = []
    for key, values in sorted(groups.items()):
        result = dict(zip(GROUP_FIELDS, key))
        result["repeats"] = len(values)
        for metric in METRICS:
            samples = [float(row[metric]) for row in values]
            result[f"{metric}_mean"] = statistics.mean(samples)
            result[f"{metric}_stdev"] = statistics.stdev(samples) if len(samples) > 1 else 0.0
        output.append(result)
    return output


def write_csv(path, rows):
    if not rows:
        raise ValueError("no rows")
    with path.open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=rows[0].keys())
        writer.writeheader()
        writer.writerows(rows)


def load_rows(experiment):
    return [
        json.loads(path.read_text())
        for path in sorted((experiment / "raw").glob("*/result.json"))
        if path.parent.name in POINTS
    ]


def main():
    experiment = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent
    rows = load_rows(experiment)
    write_csv(experiment / "results.csv", rows)
    write_csv(experiment / "summary.csv", aggregate(rows))
    print(f"summarized {len(rows)} runs into {len(aggregate(rows))} coordinates")


if __name__ == "__main__":
    main()
