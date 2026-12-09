#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Draw one 2-by-2 bandwidth summary for the rTIO flusher-count sweep."""

import csv
from pathlib import Path
import sys

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt


SERIES = (1, 4, 8, 16)
COLORS = {1: "#4C78A8", 4: "#59A14F", 8: "#E15759", 16: "#B279A2"}
MARKERS = {1: "o", 4: "s", 8: "^", 16: "D"}
PANELS = (
    ("append-write", "bs", 0, 0, "Block-size sweep — Append"),
    ("overwrite-randwrite", "bs", 0, 1, "Block-size sweep — Random overwrite"),
    ("append-write", "threads", 1, 0, "Thread sweep — Append"),
    ("overwrite-randwrite", "threads", 1, 1, "Thread sweep — Random overwrite"),
)


def generate(aggregate_csv: Path, output_dir: Path) -> list[Path]:
    with aggregate_csv.open(newline="") as source:
        rows = list(csv.DictReader(source))
    output_dir.mkdir(parents=True, exist_ok=True)
    figure, panel_axes = plt.subplots(2, 2, figsize=(11.2, 7.2), constrained_layout=True)
    for workload, axis, row_index, column_index, title in PANELS:
        axes = panel_axes[row_index][column_index]
        selected = [row for row in rows if row["workload"] == workload and row["axis"] == axis]
        for flushers in SERIES:
            series = [row for row in selected if int(row["flushers"]) == flushers]
            series.sort(key=lambda row: int(row["bs_kib"] if axis == "bs" else row["jobs"]))
            x = [int(row["bs_kib"] if axis == "bs" else row["jobs"]) for row in series]
            y = [float(row["fio_mib_s_mean"]) for row in series]
            axes.plot(
                x, y, marker=MARKERS[flushers], color=COLORS[flushers],
                linewidth=2, markersize=5, label=f"Achilles-{flushers}F",
            )
        if axis == "bs":
            axes.set_xscale("log", base=2)
            axes.set_xlabel("Block size (KiB)")
        else:
            axes.set_xlabel("fio jobs")
        axes.set_ylabel("Bandwidth (MiB/s)")
        axes.set_title(title)
        axes.grid(True, linestyle="--", linewidth=0.6, alpha=0.45)
    handles, labels = panel_axes[0][0].get_legend_handles_labels()
    figure.legend(
        handles,
        labels,
        loc="upper center",
        bbox_to_anchor=(0.5, 1.035),
        frameon=False,
        ncol=4,
    )
    path = output_dir / "rtio-flusher-bandwidth-summary.png"
    figure.savefig(path, dpi=200, bbox_inches="tight")
    plt.close(figure)
    return [path]


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit(f"usage: {sys.argv[0]} AGGREGATE_CSV OUTPUT_DIR")
    for path in generate(Path(sys.argv[1]), Path(sys.argv[2])):
        print(path)


if __name__ == "__main__":
    main()
