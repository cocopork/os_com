#!/usr/bin/env python3
"""Plot the four fsync-sweep workloads in one 2-by-2 summary figure."""

from __future__ import annotations

import csv
from collections import defaultdict
from pathlib import Path

import matplotlib.pyplot as plt


ROOT = Path(__file__).resolve().parent.parent
SYSTEMS = ("EXT4", "NVLog", "Strata", "Achilles")
COLORS = {"EXT4": "#377eb8", "NVLog": "#4daf4a", "Strata": "#984ea3", "Achilles": "#e41a1c"}
MARKERS = {"EXT4": "o", "NVLog": "s", "Strata": "^", "Achilles": "D"}
LABELS = {"append-write": "Append", "overwrite-randwrite": "Random overwrite"}


def main() -> None:
    with (ROOT / "results.csv").open(newline="") as source:
        rows = list(csv.DictReader(source))
    plots = ROOT / "plots"
    plots.mkdir(exist_ok=True)
    fig, axes = plt.subplots(2, 2, figsize=(11.2, 7.2), constrained_layout=True)
    for row_index, device in enumerate(("nvme", "sata")):
        for column_index, workload in enumerate(("append-write", "overwrite-randwrite")):
            ax = axes[row_index][column_index]
            selected = [row for row in rows if row["device"] == device and row["workload"] == workload]
            groups = defaultdict(list)
            for row in selected:
                groups[(row["system"], int(row["fsync_blocks"]))].append(float(row["fio_mib_s"]))
            x = [1, 4, 16, 64]
            for system in SYSTEMS:
                key = system.lower()
                means = [sum(groups[(key, interval)]) / len(groups[(key, interval)]) for interval in x]
                ax.plot(x, means, color=COLORS[system], marker=MARKERS[system], linewidth=2, label=system)
                for interval in x:
                    ax.scatter(
                        [interval] * len(groups[(key, interval)]),
                        groups[(key, interval)],
                        color=COLORS[system], marker="x", alpha=0.45, s=28, zorder=3,
                    )
            ax.set_xscale("log", base=4)
            ax.set_xticks(x, [str(value) for value in x])
            ax.set_xlabel("fsync interval (4 KiB writes per fsync)")
            ax.set_ylabel("Bandwidth (MiB/s)")
            ax.set_title(f"{device.upper()} — {LABELS[workload]}")
            ax.grid(axis="y", alpha=0.25)
    handles, labels = axes[0][0].get_legend_handles_labels()
    fig.legend(
        handles,
        labels,
        loc="upper center",
        bbox_to_anchor=(0.5, 1.035),
        frameon=False,
        ncol=4,
    )
    fig.savefig(plots / "fsync-bandwidth-summary.png", dpi=180, bbox_inches="tight")
    plt.close(fig)


if __name__ == "__main__":
    main()
