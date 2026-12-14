import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


SCRIPT_DIR = Path(__file__).resolve().parent


def load_parser():
    spec = importlib.util.spec_from_file_location("filebench_parser", SCRIPT_DIR / "parse.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class FilebenchHarnessTests(unittest.TestCase):
    def test_matrix_parser_preserves_nvm_capacity_metadata(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            point = root / "nvme-nvlog-fileserver-r1"
            point.mkdir()
            (point / "case.json").write_text(json.dumps({
                "case": point.name,
                "device": "nvme",
                "mode": "nvlog",
                "workload": "fileserver",
                "repeat": 1,
                "threads": 16,
                "nfiles": 2048,
                "filesize_kib": 1024,
                "filesize_distribution": "fixed",
                "dataset_mib": 2048,
                "dram_cache_mib": 64,
                "nvm_total_mib": 256,
                "nv_data_cache_mib": 256,
                "nv_metadata_reserve_mib": 0,
                "virtqueues": 8,
                "iothreads": 8,
                "rtio_workers": 0,
            }))
            (point / "qemu.log").write_text(
                "1.000: IO Summary: 100 ops 10.0 ops/s 1/2 rd/wr 3.0mb/s 0.4ms/op\n"
                "FILEBENCH_COMPLETE case=test status=0\n"
                "FILEBENCH_CLEANUP case=test sync_status=0 close_status=0 umount_status=0\n"
            )
            subprocess.run(
                [sys.executable, str(SCRIPT_DIR / "parse.py"), str(root)],
                check=True,
            )
            header = (root / "raw-results.csv").read_text().splitlines()[0]
            self.assertIn("nvm_total_mib", header)
            self.assertIn("nv_metadata_reserve_mib", header)

    def test_parser_accepts_asterinas_and_nvlog_cleanup_contracts(self):
        parser = load_parser()
        for cleanup in (
            "sync_status=0 umount_status=0",
            "sync_status=0 close_status=0 umount_status=0",
        ):
            with tempfile.TemporaryDirectory() as directory:
                log = Path(directory) / "qemu.log"
                log.write_text(
                    "1.000: IO Summary: 100 ops 10.0 ops/s 1/2 rd/wr 3.0mb/s 0.4ms/op\n"
                    "FILEBENCH_COMPLETE case=test status=0\n"
                    f"FILEBENCH_CLEANUP case=test {cleanup}\n"
                )
                self.assertEqual(parser.parse_log(log)["ops_s"], 10.0)

    def test_device_aligned_worker_and_queue_contract(self):
        runner = (SCRIPT_DIR / "run-matrix.sh").read_text()
        self.assertIn('[[ $1 == nvme ]] && echo 8 || echo 1', runner)
        self.assertIn('rtio_workers=(8 if device == "nvme" else 1)', runner)
        nvlog = (SCRIPT_DIR / "run-nvlog.sh").read_text()
        self.assertIn('[[ $1 == nvme ]] && echo 8 || echo 1', nvlog)

    def test_nvlog_runner_honors_explicit_case_selection(self):
        runner = (SCRIPT_DIR / "run-nvlog.sh").read_text()
        self.assertIn('if [[ -n ${CASES:-} ]]; then', runner)
        self.assertIn('run_selected_point "$device" "$workload" "$repeat"', runner)

    def test_nvlog_uses_one_256_mib_pool_for_data_and_control_records(self):
        init = (SCRIPT_DIR / "nvlog-guest-init.sh").read_text()
        self.assertIn("nvpc_sz=65536", init)
        runner = (SCRIPT_DIR / "run-nvlog.sh").read_text()
        self.assertIn('NVLOG_NVDIMM_SIZE=${NVLOG_NVDIMM_SIZE:-258M}', runner)
        self.assertIn('truncate -s "$NVLOG_NVDIMM_SIZE" "$point/nvdimm.img"', runner)
        self.assertIn('size=$NVLOG_NVDIMM_SIZE', runner)
        self.assertIn('cp --reflink=auto "$BUILD_ROOT/rootfs-v5.ext4" "$ROOTFS"', runner)

    def test_all_runners_use_two_gib_file_sets(self):
        expected = (
            "fileserver) echo 2048",
            "varmail) echo 4096",
            "webserver-10r1w|webserver-1r1w) echo 4096",
            "fileserver) echo 1024",
            "varmail) echo 512",
            "webserver-10r1w|webserver-1r1w) echo 512",
        )
        for name in ("run-matrix.sh", "run-nvlog.sh"):
            runner = (SCRIPT_DIR / name).read_text()
            for contract in expected:
                self.assertIn(contract, runner, f"{name} missing {contract}")

    def test_case_metadata_records_256_mib_nvm_budget(self):
        matrix = (SCRIPT_DIR / "run-matrix.sh").read_text()
        nvlog = (SCRIPT_DIR / "run-nvlog.sh").read_text()
        self.assertIn('nvm_total_mib=0 if mode == "ext4" else 256', matrix)
        self.assertIn('nv_data_cache_mib=0 if mode == "ext4" else 192', matrix)
        self.assertIn('nv_metadata_reserve_mib=0 if mode == "ext4" else 32', matrix)
        self.assertIn('nvm_total_mib=256, nv_data_cache_mib=256', nvlog)

    def test_guest_logs_record_the_actual_data_cache_capacity(self):
        guest = (SCRIPT_DIR / "guest.sh").read_text()
        nvlog_guest = (SCRIPT_DIR / "nvlog-filebench.sh").read_text()
        self.assertIn('TOTAL_DATA_CACHE_MIB=128', guest)
        self.assertIn('TOTAL_DATA_CACHE_MIB=256', guest)
        self.assertIn('total_data_cache_mib=320', nvlog_guest)


if __name__ == "__main__":
    unittest.main()
