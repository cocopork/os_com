import json
from pathlib import Path
import tempfile
import unittest

from summarize import aggregate, load_rows


class SummarizeTest(unittest.TestCase):
    def test_three_repeats_are_aggregated(self):
        rows = []
        for value in (10.0, 20.0, 30.0):
            row = {"device": "nvme", "mode": "nvlog", "read_percent": 30,
                   "sync_percent": 40, "mib_per_second": value}
            row.update({metric: value for metric in (
                "operations_per_second", "mean_latency_us", "p50_latency_us",
                "p95_latency_us", "p99_latency_us", "p999_latency_us")})
            rows.append(row)
        result = aggregate(rows)
        self.assertEqual(len(result), 1)
        self.assertEqual(result[0]["repeats"], 3)
        self.assertEqual(result[0]["mib_per_second_mean"], 20.0)
        self.assertEqual(result[0]["mib_per_second_stdev"], 10.0)

    def test_historical_strata_rows_are_excluded(self):
        with tempfile.TemporaryDirectory() as temporary:
            experiment = Path(temporary)
            raw = experiment / "raw"
            formal = raw / "mixed-nvme-rnvpce-read0-sync0-r1"
            historical = raw / "mixed-nvme-strata-read0-sync0-r1"
            formal.mkdir(parents=True)
            historical.mkdir()
            (formal / "result.json").write_text(json.dumps({"mode": "rnvpce"}))
            (historical / "result.json").write_text(json.dumps({"mode": "strata"}))

            self.assertEqual(load_rows(experiment), [{"mode": "rnvpce"}])


if __name__ == "__main__":
    unittest.main()
