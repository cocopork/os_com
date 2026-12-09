#!/usr/bin/env python3

from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import matrix


class MatrixTest(unittest.TestCase):
    def test_formal_matrix_has_192_unique_cases(self):
        points = matrix.formal_matrix()

        self.assertEqual(len(points), 192)
        self.assertEqual(len({point.case for point in points}), 192)

    def test_each_system_has_complete_balanced_matrix(self):
        for system in matrix.SYSTEMS:
            points = [point for point in matrix.formal_matrix() if point.system == system]
            coordinates = {
                (point.device, point.workload, point.fsync_blocks, point.repeat)
                for point in points
            }
            self.assertEqual(len(points), 48)
            self.assertEqual(
                coordinates,
                {
                    (device, workload, fsync_blocks, repeat)
                    for device in matrix.DEVICES
                    for workload in matrix.WORKLOADS
                    for fsync_blocks in matrix.FSYNC_BLOCKS
                    for repeat in matrix.REPEATS
                },
            )

    def test_fixed_workload_contract(self):
        for point in matrix.formal_matrix():
            self.assertEqual(point.bs, "4k")
            self.assertEqual(point.jobs, 8)
            self.assertEqual(point.per_file_mib, 1024)
            self.assertEqual(point.expected_bytes, 8 * 1024**3)
            self.assertEqual(point.prepare, point.workload == "overwrite-randwrite")

    def test_strata_records_write_durable_fsync_noop_semantics(self):
        for point in matrix.formal_matrix("strata"):
            self.assertEqual(point.sync_semantics, "write-durable-fsync-noop")


if __name__ == "__main__":
    unittest.main()
