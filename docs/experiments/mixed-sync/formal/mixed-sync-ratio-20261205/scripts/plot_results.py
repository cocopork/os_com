#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Plot the mixed-sync bandwidth comparison from validated repetitions."""

import argparse
import csv
from pathlib import Path
import statistics

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt


DEVICES = ("nvme", "sata")
READ_PERCENTAGES = (0, 30, 50, 70)
SYNC_PERCENTAGES = (0, 20, 40, 60, 80, 100)
MODE_ORDER = ("linux-ext4", "nvlog", "rnvpce")
MODE_LABELS = {
    "linux-ext4": "EXT4",
    "nvlog": "NVLog",
    "rnvpce": "Achilles",
}
MODE_COLORS = {
    "linux-ext4": "#222222",
    "nvlog": "#d95f02",
    "rnvpce": "#d62728",
}


def load_rows(path: Path) -> list[dict]:
    with path.open(newline="") as source:
        rows = list(csv.DictReader(source))
    for row in rows:
        for field in ("read_percent", "sync_percent", "repeat"):
            row[field] = int(row[field])
        row["mib_per_second"] = float(row["mib_per_second"])
    return rows


def bandwidth_samples(
    rows: list[dict], device: str, mode: str, read_percent: int, sync_percent: int
) -> list[float]:
    samples = [
        row["mib_per_second"]
        for row in rows
        if row["device"] == device
        and row["mode"] == mode
        and row["read_percent"] == read_percent
        and row["sync_percent"] == sync_percent
    ]
    if len(samples) != 3:
        raise ValueError(
            f"{device}/{mode}/read={read_percent}/sync={sync_percent} "
            f"has {len(samples)} samples"
        )
    return samples


def build_bandwidth_summary(rows: list[dict]):
    figure, axes = plt.subplots(
        len(DEVICES),
        len(READ_PERCENTAGES),
        figsize=(16, 7.6),
        sharex=True,
        sharey="row",
        squeeze=False,
    )
    figure.subplots_adjust(
        left=0.075, right=0.99, bottom=0.10, top=0.86,
        wspace=0.18, hspace=0.25,
    )
    x_values = list(range(len(SYNC_PERCENTAGES)))
    legend_handles = []
    legend_labels = []

    for device_index, device in enumerate(DEVICES):
        for read_index, read_percent in enumerate(READ_PERCENTAGES):
            axis = axes[device_index, read_index]
            for mode in MODE_ORDER:
                means = [
                    statistics.mean(
                        bandwidth_samples(rows, device, mode, read_percent, sync_percent)
                    )
                    for sync_percent in SYNC_PERCENTAGES
                ]
                line, = axis.plot(
                    x_values,
                    means,
                    marker="o",
                    markersize=4.5,
                    linewidth=1.7,
                    color=MODE_COLORS[mode],
                    label=MODE_LABELS[mode],
                )
                if device_index == 0 and read_index == 0:
                    legend_handles.append(line)
                    legend_labels.append(MODE_LABELS[mode])

            if device_index == 0:
                axis.set_title(
                    f"R:W = {read_percent // 10}:{(100 - read_percent) // 10}"
                )
            if read_index == 0:
                device_label = "NVMe" if device == "nvme" else "SATA"
                axis.set_ylabel(f"{device_label}\nBandwidth (MiB/s)")
            if device_index == len(DEVICES) - 1:
                axis.set_xlabel("Synchronous writes")
            axis.set_xticks(
                x_values, [f"{sync_percent}%" for sync_percent in SYNC_PERCENTAGES]
            )
            axis.grid(True, alpha=0.25)

    figure.legend(
        legend_handles,
        legend_labels,
        loc="upper center",
        bbox_to_anchor=(0.5, 0.985),
        ncol=len(legend_labels),
        frameon=True,
    )
    return figure, axes


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results_csv", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()

    rows = load_rows(args.results_csv)
    figure, _ = build_bandwidth_summary(rows)
    args.output.mkdir(parents=True, exist_ok=True)
    figure.savefig(args.output / "mixed-sync-bandwidth-summary.png", dpi=180)
    plt.close(figure)


if __name__ == "__main__":
    main()
