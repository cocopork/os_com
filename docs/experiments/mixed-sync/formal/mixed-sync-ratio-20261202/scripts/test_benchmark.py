import pathlib
import subprocess
import tempfile
import unittest


HERE = pathlib.Path(__file__).resolve().parent


class BenchmarkPrepareTest(unittest.TestCase):
    def test_prepare_creates_exact_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = pathlib.Path(temporary)
            binary = root / "mixed_sync_bench"
            data = root / "data"
            data.mkdir()
            subprocess.run([
                "cc", "-std=c11", "-D_GNU_SOURCE", "-O2", "-Wall", "-Wextra",
                "-Werror", "-pthread", str(HERE / "mixed_sync_bench.c"), "-o",
                str(binary),
            ], check=True)
            subprocess.run([
                str(binary), "--directory", str(data), "--threads", "2",
                "--file-bytes", str(1024 * 1024), "--prepare-only",
            ], check=True)
            self.assertEqual((data / "f.0").stat().st_size, 1024 * 1024)
            self.assertEqual((data / "f.1").stat().st_size, 1024 * 1024)


if __name__ == "__main__":
    unittest.main()
