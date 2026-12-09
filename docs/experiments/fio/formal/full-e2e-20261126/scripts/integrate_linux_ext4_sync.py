#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Validate and merge Linux EXT4-sync results into the full fio matrix."""

import argparse
import csv
import json
from pathlib import Path

import summarize


MODE = "linux-ext4-sync"
EXPECTED_RUNS = 324
EXPECTED_POINTS = 108


def load_csv(path: Path) -> list[dict]:
    with path.open(newline="") as source:
        return list(csv.DictReader(source))


def load_linux_ext4_sync(root: Path) -> list[dict]:
    rows = [
        summarize.normalize_result(json.loads(path.read_text()))
        for path in sorted(root.glob("*/result.json"))
    ]
    cases = [row["case"] for row in rows]
    if len(rows) != EXPECTED_RUNS:
        raise ValueError(
            f"Linux EXT4-sync: expected {EXPECTED_RUNS} runs, found {len(rows)}"
        )
    if len(set(cases)) != len(cases):
        raise ValueError("Linux EXT4-sync: duplicate case names")
    if {row["mode"] for row in rows} != {MODE}:
        raise ValueError("Linux EXT4-sync: unexpected mode")
    aggregates = summarize.aggregate(rows)
    if len(aggregates) != EXPECTED_POINTS:
        raise ValueError(
            f"Linux EXT4-sync: expected {EXPECTED_POINTS} points, "
            f"found {len(aggregates)}"
        )
    incomplete = [row for row in aggregates if row["samples"] != 3]
    if incomplete:
        raise ValueError("Linux EXT4-sync: each point must contain three runs")
    return rows


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base_results", type=Path)
    parser.add_argument("raw_root", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()

    base = [row for row in load_csv(args.base_results) if row["mode"] != MODE]
    linux_ext4_sync = load_linux_ext4_sync(args.raw_root)
    combined = sorted(base + linux_ext4_sync, key=lambda row: row["case"])

    args.output.mkdir(parents=True, exist_ok=True)
    summarize.write_csv(
        args.output / "linux-ext4-sync-results.csv", linux_ext4_sync
    )
    summarize.write_csv(args.output / "results.csv", combined)
    aggregates = summarize.aggregate(combined)
    summarize.write_csv(args.output / "aggregate.csv", aggregates)
    print(
        f"integrated {len(linux_ext4_sync)}/{EXPECTED_RUNS} Linux EXT4-sync runs; "
        f"combined {len(combined)} runs into {len(aggregates)} points"
    )


if __name__ == "__main__":
    main()
