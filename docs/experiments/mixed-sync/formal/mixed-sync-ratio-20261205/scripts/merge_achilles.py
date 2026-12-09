#!/usr/bin/env python3
"""Merge a fresh Achilles retest with the 2026-12-02 comparison data."""

import csv
from pathlib import Path

from summarize import aggregate, write_csv


ROOT = Path(__file__).resolve().parent.parent
GROUP_FIELDS = ("device", "read_percent", "sync_percent")


def read_csv(path):
    with path.open(newline="") as stream:
        return list(csv.DictReader(stream))


def grouped_means(rows):
    groups = {}
    for row in rows:
        key = tuple(row[field] for field in GROUP_FIELDS)
        groups.setdefault(key, []).append(float(row["mib_per_second"]))
    return {key: sum(values) / len(values) for key, values in groups.items()}


def main():
    historical = read_csv(ROOT / "results-historical-20261202.csv")
    current = read_csv(ROOT / "achilles-results-20261205.csv")

    current_achilles = [row for row in current if row["mode"] == "rnvpce"]
    historical_baselines = [row for row in historical if row["mode"] != "rnvpce"]
    historical_achilles = [row for row in historical if row["mode"] == "rnvpce"]
    if len(current_achilles) != 144 or len(historical_baselines) != 288:
        raise ValueError("unexpected matrix dimensions")

    combined = historical_baselines + current_achilles
    write_csv(ROOT / "results.csv", combined)
    write_csv(ROOT / "summary.csv", aggregate(combined))

    old_means = grouped_means(historical_achilles)
    new_means = grouped_means(current_achilles)
    comparison = []
    for key in sorted(new_means):
        old = old_means[key]
        new = new_means[key]
        comparison.append({
            **dict(zip(GROUP_FIELDS, key)),
            "historical_mib_per_second": old,
            "current_mib_per_second": new,
            "change_percent": 100.0 * (new - old) / old,
        })
    write_csv(ROOT / "achilles-comparison-20261202-vs-20261205.csv", comparison)

    print(
        f"merged {len(historical_baselines)} historical baseline runs with "
        f"{len(current_achilles)} current Achilles runs"
    )


if __name__ == "__main__":
    main()
