#!/usr/bin/env python3

import unittest
from pathlib import Path


ROOT = Path(__file__).parent


class LinuxExt4SyncRunnerTests(unittest.TestCase):
    def test_guest_uses_sync_writes_only_for_write_workloads(self):
        guest = (ROOT / "guest.sh").read_text()
        self.assertIn('--fsync="$fsync_blocks"', guest)
        self.assertIn('echo 3 >/proc/sys/vm/drop_caches', guest)
        self.assertIn('--ioengine=psync', guest)

    def test_runner_uses_device_aligned_queue_counts_and_is_resumable(self):
        runner = (ROOT / "run.sh").read_text()
        self.assertIn('virtqueues_for_device "$QUEUE_PROFILE" "$device"', runner)
        self.assertIn('SKIP validated', runner)
        self.assertIn('BEST_EFFORT', runner)
        self.assertIn('e2fsck -fn', runner)

    def test_nvme_and_sata_targets_are_exact(self):
        runner = (ROOT / "run.sh").read_text()
        self.assertIn('/dev/nvme1n1p2', runner)
        self.assertIn('/dev/sda4', runner)
        self.assertIn('274877906944', runner)
        self.assertIn('274877890560', runner)


if __name__ == "__main__":
    unittest.main()
