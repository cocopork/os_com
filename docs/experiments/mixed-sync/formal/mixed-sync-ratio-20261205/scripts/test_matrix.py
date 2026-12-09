import unittest

import matrix


class MatrixTest(unittest.TestCase):
    def test_formal_systems_only(self):
        self.assertEqual(matrix.MODES, ("linux-ext4", "nvlog", "rnvpce"))
        self.assertEqual(len(matrix.POINTS), 432)
        self.assertFalse(any("strata" in case for case in matrix.POINTS))

    def test_runner_selection(self):
        self.assertEqual(matrix.runner_for_mode("linux-ext4"), "run-linux.sh")
        self.assertEqual(matrix.runner_for_mode("nvlog"), "run-linux.sh")
        self.assertEqual(matrix.runner_for_mode("rnvpce"), "run-asterinas.sh")

    def test_unknown_mode_is_rejected(self):
        with self.assertRaises(ValueError):
            matrix.runner_for_mode("strata")


if __name__ == "__main__":
    unittest.main()
