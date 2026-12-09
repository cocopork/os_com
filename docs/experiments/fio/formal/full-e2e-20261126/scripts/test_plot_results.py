# SPDX-License-Identifier: MPL-2.0
import csv
import importlib.util
from pathlib import Path
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("plot_results.py")
SPEC = importlib.util.spec_from_file_location("full_e2e_plot", SCRIPT)
plot = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(plot)


class PlotTests(unittest.TestCase):
    def test_plot_mode_selection_includes_nvlog(self):
        selector = getattr(plot, "present_modes", None)
        self.assertIsNotNone(selector)
        rows = [
            {"mode": mode}
            for mode in ("ext4", "linux-ext4-sync", "rnvpce", "nvlog")
        ]
        self.assertEqual(
            selector(rows),
            ("linux-ext4-sync", "ext4", "nvlog", "rnvpce"),
        )

    def test_plot_labels_and_line_styles_distinguish_ext4_modes(self):
        self.assertEqual(plot.LABELS["linux-ext4-sync"], "EXT4")
        self.assertEqual(plot.LABELS["ext4"], "EXT4-writeback")
        self.assertEqual(plot.LABELS["rnvpce"], "Achilles")
        self.assertEqual(plot.LABELS["nvlog"], "NVLog")
        self.assertEqual(plot.COLORS["rnvpce"], "#d62728")
        self.assertEqual(plot.LINESTYLES["ext4"], "--")
        self.assertEqual(plot.LINESTYLES["linux-ext4-sync"], "-")

    def test_axis_ticks_match_every_test_point(self):
        figure, axes = plot.plt.subplots(1, 2)
        try:
            plot.configure_x_axis(axes[0], "threads", [1, 4, 8, 12, 16, 20, 24, 28, 32])
            self.assertEqual(
                list(axes[0].get_xticks()),
                [1, 4, 8, 12, 16, 20, 24, 28, 32],
            )

            plot.configure_x_axis(axes[1], "bs", [4, 8, 16, 32, 64, 128, 256, 512, 1024])
            self.assertEqual(
                list(axes[1].get_xticks()),
                [4, 8, 16, 32, 64, 128, 256, 512, 1024],
            )
            self.assertEqual(
                [label.get_text() for label in axes[1].get_xticklabels()],
                ["4K", "8K", "16K", "32K", "64K", "128K", "256K", "512K", "1024K"],
            )
        finally:
            plot.plt.close(figure)

    def test_plot_all_keeps_only_two_bandwidth_summaries(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            rows = []
            for device in ("nvme", "sata"):
                for workload in ("append-write", "overwrite-randwrite", "cold-randread"):
                    for axis in ("bs", "threads"):
                        for mode in ("ext4", "linux-ext4-sync", "rnvpce", "nvlog"):
                            for repeat in (1, 2, 3):
                                rows.append({
                                    "device": device, "mode": mode, "workload": workload,
                                    "axis": axis, "value": "4k" if axis == "bs" else "4",
                                    "bs_kib": 4, "jobs": 1 if axis == "bs" else 4,
                                    "repeat": repeat, "fio_mib_s": 100 + repeat,
                                    "mean_latency_us": 40 + repeat,
                                    "p99_latency_us": 80 + repeat,
                                })
            with (root / "results.csv").open("w", newline="") as output:
                writer = csv.DictWriter(output, fieldnames=list(rows[0]))
                writer.writeheader()
                writer.writerows(rows)
            (root / "obsolete-subplot.png").touch()
            plot.plot_all(root / "results.csv", root)
            self.assertEqual(
                sorted(path.name for path in root.glob("*.png")),
                ["bandwidth-bs-summary.png", "bandwidth-thread-summary.png"],
            )

    def test_current_reconfigured_thread_axis_is_plotted(self):
        rows = []
        for device in ("nvme", "sata"):
            for workload in ("append-write", "overwrite-randwrite", "cold-randread"):
                for mode in ("ext4", "rnvpce"):
                    rows.append({
                        "device": device, "mode": mode, "workload": workload,
                        "axis": "threads-reconfigured", "value": "4",
                        "bs_kib": 4, "jobs": 4, "repeat": 1,
                        "fio_mib_s": 100.0, "mean_latency_us": 40.0,
                        "p99_latency_us": 80.0,
                    })
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with (root / "results.csv").open("w", newline="") as output:
                writer = csv.DictWriter(output, fieldnames=list(rows[0]))
                writer.writeheader()
                writer.writerows(rows)
            plot.plot_all(root / "results.csv", root)
            self.assertTrue((root / "bandwidth-thread-summary.png").is_file())

    def test_bs_bandwidth_summary_has_device_rows_and_workload_columns(self):
        rows = []
        for device in ("nvme", "sata"):
            for workload in ("append-write", "overwrite-randwrite", "cold-randread"):
                for mode in ("ext4", "linux-ext4-sync", "rnvpce", "nvlog"):
                    for repeat in (1, 2, 3):
                        rows.append({
                            "device": device, "mode": mode, "workload": workload,
                            "axis": "bs", "value": "4k", "bs_kib": 4, "jobs": 1,
                            "repeat": repeat, "fio_mib_s": 100 + repeat,
                            "mean_latency_us": 40 + repeat, "p99_latency_us": 80 + repeat,
                        })

        builder = getattr(plot, "build_bs_bandwidth_summary", None)
        self.assertIsNotNone(builder)
        figure, axes = builder(rows)
        try:
            self.assertEqual(axes.shape, (2, 3))
            self.assertEqual(
                [axis.get_title() for axis in axes[0]],
                ["Append write", "Overwrite", "Random read"],
            )
            self.assertEqual(axes[0, 0].get_ylabel(), "NVMe\nBandwidth (MiB/s)")
            self.assertEqual(axes[1, 0].get_ylabel(), "SATA\nBandwidth (MiB/s)")
            self.assertTrue(all(not axis.collections for axis in axes.flat))
        finally:
            plot.plt.close(figure)

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with (root / "results.csv").open("w", newline="") as output:
                writer = csv.DictWriter(output, fieldnames=list(rows[0]))
                writer.writeheader()
                writer.writerows(rows)
            plot.plot_all(root / "results.csv", root)
            self.assertTrue((root / "bandwidth-bs-summary.png").is_file())

    def test_thread_bandwidth_summary_has_device_rows_and_workload_columns(self):
        rows = []
        for device in ("nvme", "sata"):
            for workload in ("append-write", "overwrite-randwrite", "cold-randread"):
                for mode in ("ext4", "linux-ext4-sync", "rnvpce", "nvlog"):
                    for repeat in (1, 2, 3):
                        rows.append({
                            "device": device, "mode": mode, "workload": workload,
                            "axis": "threads", "value": "4", "bs_kib": 4, "jobs": 4,
                            "repeat": repeat, "fio_mib_s": 100 + repeat,
                            "mean_latency_us": 40 + repeat, "p99_latency_us": 80 + repeat,
                        })

        builder = getattr(plot, "build_thread_bandwidth_summary", None)
        self.assertIsNotNone(builder)
        figure, axes = builder(rows)
        try:
            self.assertEqual(axes.shape, (2, 3))
            self.assertEqual(
                [axis.get_title() for axis in axes[0]],
                ["Append write", "Overwrite", "Random read"],
            )
            self.assertEqual([label.get_text() for label in axes[1, 0].get_xticklabels()], ["4"])
            self.assertEqual(axes[1, 0].get_xlabel(), "Threads")
        finally:
            plot.plt.close(figure)

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with (root / "results.csv").open("w", newline="") as output:
                writer = csv.DictWriter(output, fieldnames=list(rows[0]))
                writer.writeheader()
                writer.writerows(rows)
            plot.plot_all(root / "results.csv", root)
            self.assertTrue((root / "bandwidth-thread-summary.png").is_file())

    def test_strata_summary_marks_missing_points_without_replacing_originals(self):
        rows = []
        for device in ("nvme", "sata"):
            for workload in ("append-write", "overwrite-randwrite", "cold-randread"):
                for mode in ("ext4", "linux-ext4-sync", "rnvpce", "nvlog"):
                    rows.append({
                        "device": device, "mode": mode, "workload": workload,
                        "axis": "bs", "value": "4k", "bs_kib": 4, "jobs": 1,
                        "repeat": 1, "fio_mib_s": 100.0,
                        "mean_latency_us": 1.0, "p99_latency_us": 2.0,
                    })
        rows.append({
            "device": "nvme", "mode": "strata", "workload": "append-write",
            "axis": "bs", "value": "4k", "bs_kib": 4, "jobs": 1,
            "repeat": 1, "fio_mib_s": 80.0,
            "mean_latency_us": 0.0, "p99_latency_us": 0.0,
        })

        builder = getattr(plot, "build_bandwidth_summary_with_strata", None)
        self.assertIsNotNone(builder)
        figure, axes = builder(rows, "bs", [4, 8])
        try:
            missing = [
                collection for collection in axes[0, 0].collections
                if collection.get_label() == "_strata_missing"
            ]
            self.assertEqual(len(missing), 1)
            self.assertEqual(missing[0].get_offsets().tolist(), [[8.0, 0.0]])
            self.assertEqual(
                [text.get_text() for text in figure.legends[0].get_texts()],
                ["EXT4", "EXT4-writeback", "NVLog", "Strata", "Achilles"],
            )
        finally:
            plot.plt.close(figure)

    def test_plot_with_strata_keeps_originals_and_writes_only_temp_summaries(self):
        base_rows = []
        for device in ("nvme", "sata"):
            for workload in ("append-write", "overwrite-randwrite", "cold-randread"):
                for axis in ("bs", "threads"):
                    base_rows.append({
                        "device": device, "mode": "ext4", "workload": workload,
                        "axis": axis, "value": "4k" if axis == "bs" else "1",
                        "bs_kib": 4, "jobs": 1, "repeat": 1,
                        "fio_mib_s": 100.0, "mean_latency_us": 1.0,
                        "p99_latency_us": 2.0,
                    })
        strata_rows = [{
            "device": "sata", "mode": "strata", "workload": "append-write",
            "axis": "bs", "value": "4k", "bs_kib": 4, "jobs": 1,
            "repeat": 1, "fio_mib_s": 80.0,
        }]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with (root / "base.csv").open("w", newline="") as output:
                writer = csv.DictWriter(output, fieldnames=list(base_rows[0]))
                writer.writeheader()
                writer.writerows(base_rows)
            with (root / "strata.csv").open("w", newline="") as output:
                writer = csv.DictWriter(output, fieldnames=list(strata_rows[0]))
                writer.writeheader()
                writer.writerows(strata_rows)
            (root / "bandwidth-bs-summary.png").write_bytes(b"original")

            plot.plot_with_strata(root / "base.csv", root / "strata.csv", root)

            self.assertEqual((root / "bandwidth-bs-summary.png").read_bytes(), b"original")
            self.assertTrue((root / "temp-add-strata-bandwidth-bs-summary.png").is_file())
            self.assertTrue((root / "temp-add-strata-bandwidth-thread-summary.png").is_file())


if __name__ == "__main__":
    unittest.main()
