import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import run as runner
import summarize_cpu


class CpuBenchmarkTests(unittest.TestCase):
    def test_cpu_scored_trace_boundaries(self):
        summarize_cpu.test()

    def test_process_metrics_read_current_process(self):
        cpu, working_set, private = runner.process_metrics(os.getpid())
        self.assertGreaterEqual(cpu, 0)
        self.assertGreater(working_set, 0)
        self.assertGreater(private, 0)

    def test_failed_retry_returns_failure(self):
        for retry_succeeds in [False, True]:
            with self.subTest(retry_succeeds=retry_succeeds), tempfile.TemporaryDirectory() as tmp:
                args = ["run.py", __file__, __file__, str(Path(tmp) / "trials"),
                        "--rounds", "1", "--fps", "24", "--backends", "CpuVulkan"]
                with patch("sys.argv", args), patch.object(
                    runner, "run_trial", side_effect=[False, retry_succeeds]
                ) as trial:
                    if retry_succeeds:
                        runner.main()
                    else:
                        with self.assertRaises(SystemExit) as error:
                            runner.main()
                        self.assertEqual(error.exception.code, 1)
                    self.assertEqual(trial.call_count, 2)


if __name__ == "__main__":
    unittest.main()
