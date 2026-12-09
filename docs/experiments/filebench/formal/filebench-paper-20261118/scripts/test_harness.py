import importlib.util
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

    def test_nvlog_uses_sixty_four_mib_data_area(self):
        init = (SCRIPT_DIR / "nvlog-guest-init.sh").read_text()
        self.assertIn("nvpc_sz=16384", init)
        runner = (SCRIPT_DIR / "run-nvlog.sh").read_text()
        self.assertIn('truncate -s 66M "$point/nvdimm.img"', runner)


if __name__ == "__main__":
    unittest.main()
