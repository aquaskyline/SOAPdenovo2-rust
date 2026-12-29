import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class CheckReproducibilityTest(unittest.TestCase):
    def test_all_historical_checks_only_preserved_datasets(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            scripts = root / "benchmarks/scripts"
            scripts.mkdir(parents=True)
            for name in ("check_reproducibility.py", "verify_inputs.py"):
                shutil.copy(ROOT / "benchmarks/scripts" / name, scripts / name)

            for dataset in ("ecoli", "yeast"):
                for run_id in ("run1", "run2"):
                    result = root / f"benchmarks/results/{dataset}/{run_id}"
                    result.mkdir(parents=True)
                    for stage in ("pregraph", "contig", "map", "scaff"):
                        (result / f"{stage}.status").write_text("0\n")
                    (result / "run.complete").write_text("complete\n")
                    (result / "provenance.sha256").write_text("abc123  input\n")
                    (result / "graph.contig").write_text(">contig\nACGT\n")
                    (result / "graph.scafSeq").write_text(">scaffold\nACGT\n")
                    prefix = f"benchmarks/work/{dataset}/{run_id}/graph"
                    (result / "graph.scafStatistics").write_text(f"assembly Scaffold '{prefix}'\n")

            completed = subprocess.run(
                ["python3", str(scripts / "check_reproducibility.py"), "all", "--historical"],
                cwd=root,
                capture_output=True,
                text=True,
            )
            self.assertEqual(completed.returncode, 0, completed.stderr)
            self.assertEqual(completed.stdout, "ecoli: PASS\nyeast: PASS\n")


if __name__ == "__main__":
    unittest.main()
