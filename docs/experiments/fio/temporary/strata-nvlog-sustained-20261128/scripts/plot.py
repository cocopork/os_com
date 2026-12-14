#!/usr/bin/env python3
"""Plot foreground throughput for the sustained-migration experiment."""

import csv
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt


ROOT = Path(__file__).resolve().parent.parent
COLORS = ("#4C78A8", "#F58518", "#4D4D4D")
THREAD_COLORS = {
    "Strata": "#4C78A8",
    "NVLog": "#F58518",
    "Linux writeback": "#4D4D4D",
    "NVMe raw device": "#54A24B",
}
THREAD_MARKERS = {
    "Strata": "o",
    "NVLog": "s",
    "Linux writeback": "^",
    "NVMe raw device": "D",
}


def main() -> None:
    with (ROOT / "results.csv").open(newline="", encoding="ascii") as source:
        rows = list(csv.DictReader(source))

    labels = [row["system"] for row in rows]
    values = [float(row["bandwidth_mib_s"]) for row in rows]

    plt.rcParams.update({
        "font.family": "serif",
        "font.serif": ["Times New Roman", "Nimbus Roman", "Liberation Serif", "DejaVu Serif"],
        "font.size": 9,
        "axes.labelsize": 9,
        "xtick.labelsize": 8.5,
        "ytick.labelsize": 8.5,
        "pdf.fonttype": 42,
        "ps.fonttype": 42,
    })

    figure, axis = plt.subplots(figsize=(3.5, 2.55))
    bars = axis.bar(labels, values, width=0.62, color=COLORS, edgecolor="black", linewidth=0.6)
    axis.set_ylabel("Bandwidth (MiB/s)")
    axis.set_ylim(0, 920)
    axis.set_yticks(range(0, 901, 200))
    axis.grid(axis="y", color="#D0D0D0", linewidth=0.6, alpha=0.8)
    axis.set_axisbelow(True)
    axis.spines["top"].set_visible(False)
    axis.spines["right"].set_visible(False)

    for bar, value in zip(bars, values):
        axis.text(
            bar.get_x() + bar.get_width() / 2,
            value + 18,
            f"{value:.1f}",
            ha="center",
            va="bottom",
            fontsize=8.5,
        )

    figure.tight_layout(pad=0.5)
    output_dir = ROOT / "plots"
    output_dir.mkdir(exist_ok=True)
    figure.savefig(output_dir / "sustained-migration-throughput.png", dpi=300)
    figure.savefig(output_dir / "sustained-migration-throughput.pdf", bbox_inches="tight")
    plt.close(figure)

    with (ROOT / "thread-sweep.csv").open(newline="", encoding="ascii") as source:
        thread_rows = list(csv.DictReader(source))

    figure, axis = plt.subplots(figsize=(7.0, 3.1))
    for label in THREAD_COLORS:
        selected = [row for row in thread_rows if row["label"] == label]
        axis.plot(
            [int(row["jobs"]) for row in selected],
            [float(row["bandwidth_mib_s"]) for row in selected],
            label=label,
            color=THREAD_COLORS[label],
            marker=THREAD_MARKERS[label],
            linewidth=1.8,
            markersize=5.5,
        )
    axis.set_xlabel("Threads")
    axis.set_ylabel("Bandwidth (MiB/s)")
    axis.set_xticks((1, 2, 4, 8, 16, 32))
    axis.set_ylim(0, 6000)
    axis.set_yticks(range(0, 6001, 1000))
    axis.grid(color="#D0D0D0", linewidth=0.6, alpha=0.8)
    axis.set_axisbelow(True)
    axis.spines["top"].set_visible(False)
    axis.spines["right"].set_visible(False)
    axis.legend(
        loc="lower center",
        bbox_to_anchor=(0.5, 1.01),
        ncol=4,
        frameon=False,
        columnspacing=1.4,
        handlelength=2.2,
    )
    figure.tight_layout(pad=0.6)
    figure.savefig(output_dir / "sustained-migration-thread-sweep.png", dpi=300)
    figure.savefig(output_dir / "sustained-migration-thread-sweep.pdf", bbox_inches="tight")
    plt.close(figure)

    one_thread = [row for row in thread_rows if int(row["jobs"]) == 1]
    one_thread_by_label = {row["label"]: row for row in one_thread}
    one_thread_labels = list(THREAD_COLORS)
    one_thread_values = [
        float(one_thread_by_label[label]["bandwidth_mib_s"])
        for label in one_thread_labels
    ]
    display_labels = ("Strata", "NVLog", "Linux\nwriteback", "NVMe raw\ndevice")

    figure, axis = plt.subplots(figsize=(3.5, 2.55))
    bars = axis.bar(
        display_labels,
        one_thread_values,
        width=0.64,
        color=[THREAD_COLORS[label] for label in one_thread_labels],
        edgecolor="black",
        linewidth=0.6,
    )
    axis.set_ylabel("Bandwidth (MiB/s)")
    axis.set_ylim(0, 1100)
    axis.set_yticks(range(0, 1101, 200))
    axis.grid(axis="y", color="#D0D0D0", linewidth=0.6, alpha=0.8)
    axis.set_axisbelow(True)
    axis.spines["top"].set_visible(False)
    axis.spines["right"].set_visible(False)

    for bar, value in zip(bars, one_thread_values):
        axis.text(
            bar.get_x() + bar.get_width() / 2,
            value + 22,
            f"{value:.1f}",
            ha="center",
            va="bottom",
            fontsize=8.5,
        )

    figure.tight_layout(pad=0.5)
    figure.savefig(output_dir / "sustained-migration-one-thread.png", dpi=300)
    figure.savefig(output_dir / "sustained-migration-one-thread.pdf", bbox_inches="tight")
    plt.close(figure)

    with (ROOT / "sata-one-thread.csv").open(newline="", encoding="ascii") as source:
        sata_rows = list(csv.DictReader(source))
    sata_values = [float(row["bandwidth_mib_s"]) for row in sata_rows]
    sata_display_labels = ("Strata", "NVLog", "Linux\nwriteback", "SATA raw\ndevice")

    figure, axis = plt.subplots(figsize=(3.5, 2.55))
    bars = axis.bar(
        sata_display_labels,
        sata_values,
        width=0.64,
        color=[THREAD_COLORS[label] for label in one_thread_labels],
        edgecolor="black",
        linewidth=0.6,
    )
    axis.set_ylabel("Bandwidth (MiB/s)")
    axis.set_ylim(0, 500)
    axis.set_yticks(range(0, 501, 100))
    axis.grid(axis="y", color="#D0D0D0", linewidth=0.6, alpha=0.8)
    axis.set_axisbelow(True)
    axis.spines["top"].set_visible(False)
    axis.spines["right"].set_visible(False)

    for bar, value in zip(bars, sata_values):
        axis.text(
            bar.get_x() + bar.get_width() / 2,
            value + 10,
            f"{value:.1f}",
            ha="center",
            va="bottom",
            fontsize=8.5,
        )

    figure.tight_layout(pad=0.5)
    figure.savefig(output_dir / "sustained-migration-sata-one-thread.png", dpi=300)
    figure.savefig(
        output_dir / "sustained-migration-sata-one-thread.pdf",
        bbox_inches="tight",
    )
    plt.close(figure)


if __name__ == "__main__":
    main()
