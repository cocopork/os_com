#!/usr/bin/env python3
"""Behavior tests for the rTIO flusher-count sensitivity matrix."""

import unittest

import matrix


class MatrixTest(unittest.TestCase):
    def test_formal_matrix_covers_four_flusher_counts_and_four_figures(self):
        points = matrix.formal_matrix()

        self.assertEqual(len(points), 432)
        self.assertEqual({point.flushers for point in points}, {1, 4, 8, 16})
        self.assertEqual(
            {(point.axis, point.workload) for point in points},
            {
                ("bs", "append-write"),
                ("bs", "overwrite-randwrite"),
                ("threads", "append-write"),
                ("threads", "overwrite-randwrite"),
            },
        )
        self.assertTrue(all(point.device == "nvme" for point in points))
        self.assertTrue(all(point.mode == "rnvpce" for point in points))

    def test_points_reuse_full_e2e_write_sizes_and_sync_semantics(self):
        bs = matrix.Point(1, "append-write", "bs", 1, 128, 1)
        threads = matrix.Point(16, "overwrite-randwrite", "threads", 32, 4, 3)

        self.assertEqual(bs.per_job_mib, 2048)
        self.assertEqual(bs.expected_bytes, 2 * 1024 * 1024 * 1024)
        self.assertEqual(threads.per_job_mib, 1024)
        self.assertEqual(threads.expected_bytes, 32 * 1024 * 1024 * 1024)
        self.assertEqual(bs.fsync_blocks, 1)
        self.assertEqual(threads.fsync_blocks, 1)
        self.assertFalse(bs.prepare)
        self.assertTrue(threads.prepare)

    def test_case_name_carries_flusher_count(self):
        point = matrix.Point(16, "overwrite-randwrite", "threads", 32, 4, 3)

        self.assertEqual(
            point.case,
            "rtio-f16-overwrite-randwrite-threads-32-r3",
        )
        self.assertEqual(matrix.point_by_case(point.case), point)


if __name__ == "__main__":
    unittest.main()
