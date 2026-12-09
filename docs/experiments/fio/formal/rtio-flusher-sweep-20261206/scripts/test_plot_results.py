#!/usr/bin/env python3
"""Behavior tests for the rTIO flusher-count plots."""

import csv
from pathlib import Path
import tempfile
import unittest

import plot_results


class PlotResultsTest(unittest.TestCase):
    def test_plotter_emits_one_summary_png(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            aggregate = root / "aggregate.csv"
            fieldnames = (
                "device", "mode", "workload", "axis", "value", "bs_kib",
                "jobs", "flushers", "samples", "fio_mib_s_mean",
            )
            with aggregate.open("w", newline="") as output:
                writer = csv.DictWriter(output, fieldnames=fieldnames)
                writer.writeheader()
                for workload in ("append-write", "overwrite-randwrite"):
                    for axis, value, bs_kib, jobs in (
                        ("bs", "4k", 4, 1),
                        ("threads", "1", 4, 1),
                    ):
                        for flushers in (1, 4, 8, 16):
                            writer.writerow({
                                "device": "nvme",
                                "mode": "rnvpce",
                                "workload": workload,
                                "axis": axis,
                                "value": value,
                                "bs_kib": bs_kib,
                                "jobs": jobs,
                                "flushers": flushers,
                                "samples": 3,
                                "fio_mib_s_mean": 100 + flushers,
                            })

            output_dir = root / "plots"
            created = plot_results.generate(aggregate, output_dir)

            self.assertEqual(
                {path.name for path in created},
                {"rtio-flusher-bandwidth-summary.png"},
            )
            self.assertTrue(all(path.stat().st_size > 0 for path in created))


if __name__ == "__main__":
    unittest.main()
