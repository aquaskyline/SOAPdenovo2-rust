import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "check_compatibility_cases", ROOT / "benchmarks/scripts/check_compatibility_cases.py"
)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class CompatibilityCasesTest(unittest.TestCase):
    def test_run_returns_positive_wall_time(self):
        with tempfile.TemporaryDirectory() as temporary:
            elapsed = MODULE.run(["/bin/sleep", "0.02"], Path(temporary), "sleep")
            self.assertIsNotNone(elapsed)
            self.assertGreaterEqual(elapsed, 0.015)
            self.assertTrue((Path(temporary) / "sleep.stdout").is_file())
            self.assertTrue((Path(temporary) / "sleep.stderr").is_file())


if __name__ == "__main__":
    unittest.main()
