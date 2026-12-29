import importlib.util
import subprocess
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
    def test_small_fixture_is_tracked_and_complete(self):
        names = ("small.config", "small_1.fq", "small_2.fq")
        for name in names:
            path = ROOT / "benchmarks/fixtures" / name
            self.assertTrue(path.is_file(), str(path))
            subprocess.run(
                ["git", "ls-files", "--error-unmatch", str(path.relative_to(ROOT))],
                cwd=ROOT,
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
        for name in names[1:]:
            lines = (ROOT / "benchmarks/fixtures" / name).read_text().splitlines()
            self.assertEqual(len(lines), 400)

    def test_run_returns_positive_wall_time(self):
        with tempfile.TemporaryDirectory() as temporary:
            elapsed = MODULE.run(["/bin/sleep", "0.02"], Path(temporary), "sleep")
            self.assertIsNotNone(elapsed)
            self.assertGreaterEqual(elapsed, 0.015)
            self.assertTrue((Path(temporary) / "sleep.stdout").is_file())
            self.assertTrue((Path(temporary) / "sleep.stderr").is_file())


if __name__ == "__main__":
    unittest.main()
