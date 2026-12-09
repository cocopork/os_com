#!/usr/bin/env python3

import csv
import contextlib
import io
import json
import sys
import tempfile
import unittest
from dataclasses import asdict
from pathlib import Path

import strata_matrix


class StrataSmokeConfigTest(unittest.TestCase):
    def test_prepare_applies_ring_generation_fix(self):
        script_dir = Path(__file__).resolve().parent
        prepare = script_dir.joinpath("prepare-smoke.sh").read_text()
        patch = script_dir.joinpath("strata-overwrite-ring-generation.patch")
        wrap_patch = script_dir.joinpath("strata-log-wrap-drain.patch")
        extent_patch = script_dir.joinpath(
            "strata-forget-freed-extent-buffer.patch"
        )
        lru_patch = script_dir.joinpath("strata-logical-lru-owner.patch")
        stale_buffer_patch = script_dir.joinpath(
            "strata-stale-writeback-buffer.patch"
        )
        migration_durability_patch = script_dir.joinpath(
            "strata-migration-durability.patch"
        )

        self.assertTrue(patch.is_file())
        self.assertTrue(wrap_patch.is_file())
        self.assertTrue(extent_patch.is_file())
        self.assertTrue(lru_patch.is_file())
        self.assertTrue(stale_buffer_patch.is_file())
        self.assertTrue(migration_durability_patch.is_file())
        self.assertIn("strata-overwrite-ring-generation.patch", prepare)
        self.assertIn("strata-log-wrap-drain.patch", prepare)
        self.assertIn("strata-forget-freed-extent-buffer.patch", prepare)
        self.assertIn("strata-logical-lru-owner.patch", prepare)
        self.assertIn("strata-stale-writeback-buffer.patch", prepare)
        self.assertIn("strata-migration-durability.patch", prepare)
        self.assertIn("log_mapping_is_stale", patch.read_text())
        self.assertIn("drain_log_before_wrap", wrap_patch.read_text())
        self.assertIn("remove_buffer_from_writeback", extent_patch.read_text())
        self.assertIn("g_lru_logical_hash", lru_patch.read_text())
        self.assertIn("remove_block_from_writeback", stale_buffer_patch.read_text())
        durability_text = migration_durability_patch.read_text()
        self.assertIn("storage_engine->commit(to_dev)", durability_text)
        self.assertIn("return fdatasync(fd)", durability_text)

    def test_overwrite_smoke_verifies_data_before_and_after_kernfs_restart(self):
        script_dir = Path(__file__).resolve().parent
        prepare = script_dir.joinpath("prepare-smoke.sh").read_text()
        runner = script_dir.joinpath("run-smoke.sh").read_text()

        self.assertIn("cur_offset = it + j", prepare)
        self.assertIn("dist(mt) * io_size", prepare)
        self.assertIn("verify-before-restart.log", runner)
        self.assertIn("verify-after-restart.log", runner)

    def test_full_matrix_keeps_every_point_above_nvm_capacity(self):
        points = strata_matrix.matrix()

        self.assertEqual(len(points), 54)
        self.assertEqual({point.workload for point in points}, {"append-write"})
        self.assertEqual(
            {point.bs_kib for point in points if point.axis == "bs"},
            {4, 8, 16, 32, 64, 128, 256, 512, 1024},
        )
        self.assertEqual(
            {point.jobs for point in points if point.axis == "threads"},
            {1, 4, 8, 12, 16, 20, 24, 28, 32},
        )
        self.assertEqual({point.repeat for point in points}, {1, 2, 3})
        self.assertTrue(all(point.actual_mib > 128 for point in points))
        self.assertTrue(all(point.actual_mib <= 768 for point in points))

    def test_smoke_uses_small_nvm_and_exceeds_its_capacity(self):
        point = strata_matrix.smoke_point()

        self.assertEqual(point.device, "nvme")
        self.assertEqual(point.workload, "append-write")
        self.assertEqual(point.bs_kib, 128)
        self.assertEqual(point.jobs, 1)
        self.assertEqual(point.actual_mib, 768)
        self.assertEqual(point.shared_nvm_mib + point.log_nvm_mib, 128)
        self.assertGreater(point.actual_mib, point.shared_nvm_mib + point.log_nvm_mib)
        self.assertEqual(point.migration_threshold_percent, 60)
        self.assertEqual(point.fsync_blocks, 1)
        self.assertEqual(point.tool, "iotest")
        self.assertEqual(point.iotest_mode, "sw")

    def test_overwrite_smoke_preallocates_then_randomly_overwrites(self):
        point = strata_matrix.point_by_case(
            "strata-nvme-overwrite-randwrite-bs-4k-smoke"
        )

        self.assertEqual(point.workload, "overwrite-randwrite")
        self.assertEqual(point.iotest_mode, "rw")
        self.assertEqual(point.bs_kib, 4)
        self.assertEqual(point.jobs, 1)
        self.assertEqual(point.actual_mib, 192)
        self.assertGreater(point.actual_mib, point.shared_nvm_mib)

    def test_sata_overwrite_smoke_uses_sata_device(self):
        point = strata_matrix.point_by_case(
            "strata-sata-overwrite-randwrite-bs-4k-smoke"
        )

        self.assertEqual(point.device, "sata")
        self.assertEqual(point.workload, "overwrite-randwrite")
        self.assertEqual(point.iotest_mode, "rw")
        self.assertGreater(point.actual_mib, point.shared_nvm_mib)

        script_dir = Path(__file__).resolve().parent
        runner = script_dir.joinpath("run-smoke.sh").read_text()
        prepare = script_dir.joinpath("prepare-smoke.sh").read_text()
        self.assertIn("STRATA_SATA_DEVICE", runner)
        self.assertIn("STRATA_BACKEND_DEVICE", prepare)

    def test_concurrent_overwrite_smokes_keep_total_bytes_fixed(self):
        points = [strata_matrix.overwrite_smoke_point(jobs) for jobs in (1, 4, 16)]

        self.assertEqual([point.jobs for point in points], [1, 4, 16])
        self.assertEqual([point.per_job_mib for point in points], [192, 48, 12])
        self.assertTrue(all(point.actual_mib == 192 for point in points))

    def test_overwrite_matrix_covers_bs_and_thread_sweeps(self):
        points = strata_matrix.overwrite_matrix()

        self.assertEqual(len(points), 54)
        self.assertEqual(
            {point.workload for point in points}, {"overwrite-randwrite"}
        )
        self.assertEqual(
            {point.bs_kib for point in points if point.axis == "bs"},
            {4, 8, 16, 32, 64, 128, 256, 512, 1024},
        )
        self.assertEqual(
            {point.jobs for point in points if point.axis == "threads"},
            {1, 4, 8, 12, 16, 20, 24, 28, 32},
        )
        self.assertEqual({point.repeat for point in points}, {1, 2, 3})
        self.assertTrue(all(128 < point.actual_mib <= 192 for point in points))
        self.assertTrue(all(point.iotest_mode == "rw" for point in points))
        self.assertTrue(
            all(
                point.per_job_mib * point.jobs == point.actual_mib
                for point in points
            )
        )

        runner = Path(__file__).resolve().parent.joinpath("run-sweep.sh").read_text()
        self.assertIn('-e "STRATA_MATRIX=${STRATA_MATRIX:-append}"', runner)

    def test_sata_matrices_cover_all_write_sweeps(self):
        append = strata_matrix.matrix(device="sata")
        overwrite = strata_matrix.overwrite_matrix(device="sata")

        self.assertEqual(len(append), 54)
        self.assertEqual(len(overwrite), 54)
        self.assertTrue(all(point.device == "sata" for point in append + overwrite))
        self.assertTrue(all(point.case.startswith("strata-sata-") for point in append + overwrite))
        self.assertEqual({point.axis for point in append}, {"bs", "threads"})
        self.assertEqual({point.axis for point in overwrite}, {"bs", "threads"})
        self.assertEqual(
            strata_matrix.point_by_case("strata-sata-append-write-bs-4k-r1"),
            append[0],
        )

    def test_list_cli_filters_sata_matrix_by_axis(self):
        saved_argv = sys.argv
        output = io.StringIO()
        try:
            sys.argv = ["strata_matrix.py", "list", "--device", "sata", "--axis", "bs"]
            with contextlib.redirect_stdout(output):
                strata_matrix.main()
        finally:
            sys.argv = saved_argv

        cases = [line.split("\t", 1)[0] for line in output.getvalue().splitlines()]
        self.assertEqual(len(cases), 27)
        self.assertTrue(all(case.startswith("strata-sata-append-write-bs-") for case in cases))

    def test_sweep_forwards_isolated_work_root_into_privileged_container(self):
        runner = Path(__file__).resolve().parent.joinpath("run-sweep.sh").read_text()

        self.assertIn('-e "STRATA_SMOKE_ROOT=${STRATA_SMOKE_ROOT:-}"', runner)
        self.assertIn('-e "STRATA_SATA_DEVICE=${STRATA_SATA_DEVICE:-}"', runner)

    def test_parser_accepts_native_iotest_smoke_output(self):
        point = strata_matrix.smoke_point()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            root.joinpath("iotest.log").write_text(
                "Total file size: 805306368B\n"
                "Aggregated throughput: 770.954 MB\n"
            )
            root.joinpath("serial.log").write_text(
                "STRATA_CONFIG shared_nvm_mib=64 log_nvm_mib=64 "
                "migration_threshold_percent=60\n"
                "STRATA_MIGRATIONS=41\n"
                "STRATA_KERNFS_ALIVE_AFTER=1\n"
                "STRATA_GUEST_COMPLETE status=0\n"
            )

            result = strata_matrix.parse_result(root, point)
            self.assertEqual(result["tool"], "iotest")
            self.assertEqual(result["fio_io_bytes"], 768 * 1024 * 1024)
            self.assertEqual(result["fio_mib_s"], 770.954)

    def test_multithread_parser_treats_reported_size_as_per_job(self):
        point = strata_matrix.point_by_case("strata-nvme-append-write-threads-32-r1")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            root.joinpath("iotest.log").write_text(
                "Total file size: 25165824B\n"
                "Aggregated throughput: 600.000 MB\n"
            )
            root.joinpath("serial.log").write_text(
                "STRATA_CONFIG shared_nvm_mib=64 log_nvm_mib=64 "
                "migration_threshold_percent=60\n"
                "STRATA_MIGRATIONS=30\n"
                "STRATA_KERNFS_ALIVE_AFTER=1\n"
                "STRATA_GUEST_COMPLETE status=0\n"
            )

            result = strata_matrix.parse_result(root, point)
            self.assertEqual(result["fio_io_bytes"], 768 * 1024 * 1024)
            self.assertEqual(result["jobs"], 32)

    def test_parser_requires_completed_migration_and_live_kernfs(self):
        point = strata_matrix.smoke_point()
        fio = {
            "jobs": [{
                "error": 0,
                "write": {
                    "io_bytes": 768 * 1024 * 1024,
                    "bw_bytes": 128 * 1024 * 1024,
                    "iops": 1024.0,
                    "lat_ns": {"mean": 1000.0},
                    "clat_ns": {"percentile": {"99.000000": 2000.0}},
                },
            }],
        }
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            root.joinpath("fio.json").write_text(json.dumps(fio))
            root.joinpath("serial.log").write_text(
                "STRATA_CONFIG shared_nvm_mib=64 log_nvm_mib=64 "
                "migration_threshold_percent=60\n"
                "STRATA_MIGRATIONS=3\n"
                "STRATA_KERNFS_ALIVE_AFTER=1\n"
                "STRATA_GUEST_COMPLETE status=0\n"
            )

            result = strata_matrix.parse_result(root, point)
            self.assertEqual(result["strata_migrations"], 3)
            self.assertEqual(result["fio_mib_s"], 128.0)

            root.joinpath("serial.log").write_text(
                "STRATA_CONFIG shared_nvm_mib=64 log_nvm_mib=64 "
                "migration_threshold_percent=60\n"
                "STRATA_MIGRATIONS=0\n"
                "STRATA_KERNFS_ALIVE_AFTER=1\n"
                "STRATA_GUEST_COMPLETE status=0\n"
            )
            with self.assertRaisesRegex(ValueError, "no migration"):
                strata_matrix.parse_result(root, point)

    def test_summarize_requires_complete_migrating_matrix(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            output = root / "output"
            for point in strata_matrix.matrix():
                result = {
                    **asdict(point),
                    "mode": "strata",
                    "configured_nvm_mib": 128,
                    "strata_migrations": 2,
                    "fio_io_bytes": point.actual_mib * strata_matrix.MIB,
                    "fio_mib_s": 100.0,
                }
                result_dir = root / point.case
                result_dir.mkdir()
                result_dir.joinpath("result.json").write_text(json.dumps(result))
            runs, points = strata_matrix.summarize_results(root, output)
            self.assertEqual(runs, 54)
            self.assertEqual(points, 18)
            self.assertEqual(
                len(output.joinpath("strata-results.csv").read_text().splitlines()),
                55,
            )

    def test_summarize_available_merges_roots_and_prefers_later_result(self):
        append = strata_matrix.matrix()[0]
        overwrite = strata_matrix.overwrite_matrix()[0]
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            old = root / "old"
            new = root / "new"
            output = root / "output"
            for result_root, point, bandwidth in (
                (old, append, 100.0),
                (old, overwrite, 200.0),
                (new, overwrite, 300.0),
            ):
                result_dir = result_root / point.case
                result_dir.mkdir(parents=True)
                result_dir.joinpath("result.json").write_text(json.dumps({
                    **asdict(point),
                    "mode": "strata",
                    "configured_nvm_mib": 128,
                    "strata_migrations": 2,
                    "fio_io_bytes": point.actual_mib * strata_matrix.MIB,
                    "fio_mib_s": bandwidth,
                }))

            runs, groups = strata_matrix.summarize_available_results(
                [old, new], output
            )
            self.assertEqual((runs, groups), (2, 2))
            with output.joinpath("strata-results.csv").open() as source:
                rows = list(csv.DictReader(source))
            overwrite_row = next(
                row for row in rows if row["workload"] == "overwrite-randwrite"
            )
            self.assertEqual(float(overwrite_row["fio_mib_s"]), 300.0)

    def test_summarize_available_keeps_nvme_and_sata_groups_separate(self):
        nvme = strata_matrix.matrix("nvme")[0]
        sata = strata_matrix.matrix("sata")[0]
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            results = root / "results"
            output = root / "output"
            for point, bandwidth in ((nvme, 800.0), (sata, 500.0)):
                result_dir = results / point.case
                result_dir.mkdir(parents=True)
                result_dir.joinpath("result.json").write_text(json.dumps({
                    **asdict(point),
                    "mode": "strata",
                    "configured_nvm_mib": 128,
                    "strata_migrations": 2,
                    "fio_io_bytes": point.actual_mib * strata_matrix.MIB,
                    "fio_mib_s": bandwidth,
                }))

            runs, groups = strata_matrix.summarize_available_results([results], output)
            self.assertEqual((runs, groups), (2, 2))
            with output.joinpath("strata-aggregate.csv").open() as source:
                rows = list(csv.DictReader(source))
            self.assertEqual({row["device"] for row in rows}, {"nvme", "sata"})


if __name__ == "__main__":
    unittest.main()
