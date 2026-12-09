# SPDX-License-Identifier: MPL-2.0

import importlib.util
from pathlib import Path
import unittest


SCRIPT = Path(__file__).with_name("plot_results.py")
SPEC = importlib.util.spec_from_file_location("mixed_sync_plot", SCRIPT)
plot = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(plot)


class PlotResultsTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.experiment = SCRIPT.parent.parent
        cls.rows = plot.load_rows(cls.experiment / "results.csv")

    def test_formal_results_have_three_samples_per_coordinate(self):
        for device in plot.DEVICES:
            for mode in plot.MODE_ORDER:
                for read_percent in plot.READ_PERCENTAGES:
                    for sync_percent in plot.SYNC_PERCENTAGES:
                        self.assertEqual(
                            len(
                                plot.bandwidth_samples(
                                    self.rows,
                                    device,
                                    mode,
                                    read_percent,
                                    sync_percent,
                                )
                            ),
                            3,
                        )

    def test_summary_layout_style_and_legend(self):
        figure, axes = plot.build_bandwidth_summary(self.rows)
        try:
            figure.canvas.draw()
            self.assertEqual(axes.shape, (2, 4))
            self.assertEqual(
                [axis.get_title() for axis in axes[0]],
                ["R:W = 0:10", "R:W = 3:7", "R:W = 5:5", "R:W = 7:3"],
            )
            self.assertEqual(
                [text.get_text() for text in figure.legends[0].get_texts()],
                ["EXT4", "NVLog", "Achilles"],
            )
            self.assertEqual(plot.MODE_COLORS["rnvpce"], "#d62728")
            self.assertTrue(all(len(axis.lines) == 3 for axis in axes.flat))
        finally:
            plot.plt.close(figure)


if __name__ == "__main__":
    unittest.main()
