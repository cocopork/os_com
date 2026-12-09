import unittest

from validate import extract_guest_result, strip_kernel_console_injection


class ValidateTest(unittest.TestCase):
    def test_kernel_message_interleaved_in_json(self):
        text = '{"warmup_[   39.726610] Libnvpc: close\nseconds":0}\n'
        self.assertEqual(strip_kernel_console_injection(text),
                         '{"warmup_seconds":0}\n')

    def test_cpu_isolation_line_between_result_markers_is_removed(self):
        text = ('FULL_E2E_FIO_START case\n'
                '[CPU-ISOLATION] role=User cpu=12\n'
                '{"operations":1}\n'
                'FULL_E2E_FIO_END case\n')
        self.assertEqual(
            strip_kernel_console_injection(text),
            ('FULL_E2E_FIO_START case\n'
             '{"operations":1}\n'
             'FULL_E2E_FIO_END case\n'))

    def test_result_markers_accept_serial_console_blank_lines(self):
        text = ('FULL_E2E_FIO_START case\n\n'
                '{"operations":1}\n\n'
                'FULL_E2E_FIO_END case\n')
        self.assertEqual(extract_guest_result(text, 'case'), {"operations": 1})


if __name__ == "__main__":
    unittest.main()
