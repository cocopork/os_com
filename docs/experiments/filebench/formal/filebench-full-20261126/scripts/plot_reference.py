#!/usr/bin/env python3
"""Plot the current EXT4, NVLog, and Achilles Filebench results."""

import csv
from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np
from matplotlib.patches import Patch


ROOT = Path(__file__).resolve().parent.parent
CURRENT_NVME_ROOT = ROOT / "raw" / "retest-256m-2g-nvme-20261209"
HISTORICAL_SATA_ROOT = ROOT / "raw" / "retest-low-metadata-20261208"
OUTPUT = ROOT / "plots" / "filebench-ops-reference.png"

WORKLOADS = ("fileserver", "varmail", "webserver-10r1w", "webserver-1r1w")
WORKLOAD_LABELS = ("File server", "Varmail", "Web server\n(10R:1W)", "Web server\n(1R:1W)")
SYSTEMS = ("EXT4", "NVLog", "Achilles")
COLORS = {"EXT4": "#377eb8", "NVLog": "#4daf4a", "Achilles": "#e41a1c"}
MODE_TO_SYSTEM = {"ext4": "EXT4", "nvlog": "NVLog", "rnvpce": "Achilles"}


def load_results() -> dict[tuple[str, str, str], float]:
    values = {}

    # The current NVMe run stores Asterinas EXT4 and Achilles together, while
    # NVLog retains its Linux-specific runner and result directory.
    for summary in (
        CURRENT_NVME_ROOT / "asterinas" / "summary.csv",
        CURRENT_NVME_ROOT / "nvlog" / "summary.csv",
    ):
        with summary.open(newline="", encoding="utf-8") as stream:
            for row in csv.DictReader(stream):
                if row["device"] != "nvme":
                    continue
                key = (row["device"], MODE_TO_SYSTEM[row["mode"]], row["workload"])
                values[key] = float(row["ops_s_median"])

    # SATA is intentionally not rerun in the 256 MiB experiment. Keep the
    # previously published SATA bars until a matching SATA matrix is run.
    for directory in ("ext4", "nvlog", "achilles"):
        summary = HISTORICAL_SATA_ROOT / directory / "summary.csv"
        with summary.open(newline="", encoding="utf-8") as stream:
            for row in csv.DictReader(stream):
                if row["device"] != "sata":
                    continue
                key = (row["device"], MODE_TO_SYSTEM[row["mode"]], row["workload"])
                values[key] = float(row["ops_s_median"])
    return values


def plot() -> None:
    values = load_results()
    plt.rcParams.update(
        {
            "font.family": "serif",
            "font.serif": ["Times New Roman", "Nimbus Roman", "Liberation Serif", "DejaVu Serif"],
            "font.size": 10,
            "axes.labelsize": 11,
            "axes.titlesize": 12,
            "legend.fontsize": 10,
        }
    )

    x = np.arange(len(WORKLOADS))
    width = 0.24
    offsets = {"EXT4": -width, "NVLog": 0.0, "Achilles": width}
    figure, axes = plt.subplots(1, 2, figsize=(13.2, 4.2))

    for axis, device, title in zip(axes, ("nvme", "sata"), ("NVMe", "SATA"), strict=True):
        for system in SYSTEMS:
            heights = [values[(device, system, workload)] for workload in WORKLOADS]
            bars = axis.bar(
                x + offsets[system],
                heights,
                width,
                color=COLORS[system],
                edgecolor="black",
                linewidth=0.55,
                label=system,
                zorder=3,
            )
            axis.bar_label(
                bars,
                labels=[f"{height:,.0f}" for height in heights],
                padding=2,
                fontsize=6.5,
            )

        axis.set_xlim(-0.65, len(WORKLOADS) - 0.35)
        axis.set_xticks(x, WORKLOAD_LABELS)
        axis.set_title(title, fontweight="bold")
        axis.grid(axis="y", color="#d9d9d9", linewidth=0.65, zorder=0)
        axis.spines[["top", "right"]].set_visible(False)
        axis.tick_params(axis="x", length=0)
        axis.margins(y=0.15)

    axes[0].set_ylabel("Throughput (ops/s)")
    legend_handles = [
        Patch(facecolor=COLORS["EXT4"], edgecolor="black", linewidth=0.55, label="EXT4"),
        Patch(facecolor=COLORS["NVLog"], edgecolor="black", linewidth=0.55, label="NVLog"),
        Patch(facecolor=COLORS["Achilles"], edgecolor="black", linewidth=0.55, label="Achilles"),
    ]
    figure.legend(
        handles=legend_handles,
        loc="upper center",
        bbox_to_anchor=(0.5, 1.02),
        ncol=len(SYSTEMS),
        frameon=False,
    )
    figure.tight_layout(rect=(0, 0, 1, 0.91), w_pad=2.4)
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    figure.savefig(OUTPUT, dpi=300, bbox_inches="tight", facecolor="white")
    plt.close(figure)


if __name__ == "__main__":
    plot()
