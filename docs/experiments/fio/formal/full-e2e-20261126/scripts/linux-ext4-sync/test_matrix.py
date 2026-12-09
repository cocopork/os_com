#!/usr/bin/env python3

import importlib.util
import unittest
from pathlib import Path


MODULE_PATH = Path(__file__).with_name("matrix.py")


def load_matrix():
    spec = importlib.util.spec_from_file_location("linux_ext4_sync_matrix", MODULE_PATH)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


class LinuxExt4SyncMatrixTests(unittest.TestCase):
    def test_formal_matrix_has_all_324_runs(self):
        matrix = load_matrix()
        points = (*matrix.bs_matrix(), *matrix.reconfigured_thread_matrix())
        self.assertEqual(len(points), 324)
        self.assertEqual({point.device for point in points}, {"nvme", "sata"})
        self.assertEqual(
            {point.workload for point in points},
            {"append-write", "overwrite-randwrite", "cold-randread"},
        )

    def test_sync_semantics_match_achilles_and_nvlog(self):
        matrix = load_matrix()
        for point in (*matrix.bs_matrix(), *matrix.reconfigured_thread_matrix()):
            expected = 0 if point.workload == "cold-randread" else 1
            self.assertEqual(point.fsync_blocks, expected)

    def test_reconfigured_thread_working_sets_match_protocol(self):
        matrix = load_matrix()
        points = matrix.reconfigured_thread_matrix()
        writes = [point for point in points if point.workload != "cold-randread"]
        reads = [point for point in points if point.workload == "cold-randread"]
        self.assertTrue(all(point.per_job_mib == 1024 for point in writes))
        self.assertTrue(all(point.total_mib == 2560 for point in reads))

    def test_case_names_do_not_collide_with_writeback_results(self):
        matrix = load_matrix()
        point = matrix.bs_matrix()[0]
        self.assertIn("linux-ext4-sync", point.case)
        self.assertEqual(matrix.point_by_case(point.case), point)


if __name__ == "__main__":
    unittest.main()
