import hashlib
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class VerifyInputsTest(unittest.TestCase):
    def test_reference_without_published_md5_uses_observed_sha256(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            scripts = root / "benchmarks/scripts"
            scripts.mkdir(parents=True)
            shutil.copy(ROOT / "benchmarks/scripts/verify_inputs.py", scripts / "verify_inputs.py")

            relative = "benchmarks/data/arabidopsis/reference.fna.gz"
            reference = root / relative
            reference.parent.mkdir(parents=True)
            reference.write_bytes(b"reference fixture")
            (root / "benchmarks/manifest.tsv").write_text(
                "kind\tdataset\tmate\tpath\turl\tmd5\n"
                f"reference\tarabidopsis\t-\t{relative}\thttps://example.test/reference\t\n"
            )
            digest = hashlib.sha256(reference.read_bytes()).hexdigest()
            observed = root / "benchmarks/results/data/manifest.tsv"
            observed.parent.mkdir(parents=True)
            observed.write_text(f"path\tsha256\n{relative}\t{digest}\n")

            completed = subprocess.run(
                ["python3", str(scripts / "verify_inputs.py"), "arabidopsis"],
                cwd=root,
                capture_output=True,
                text=True,
            )
            self.assertEqual(completed.returncode, 0, completed.stderr)
            self.assertEqual(completed.stdout, "arabidopsis: inputs PASS\n")


if __name__ == "__main__":
    unittest.main()
