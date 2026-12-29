import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class EvaluateTest(unittest.TestCase):
    def test_only_yeast_enables_fungus_mode(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            scripts = root / "benchmarks/scripts"
            scripts.mkdir(parents=True)
            shutil.copy(ROOT / "benchmarks/scripts/evaluate.sh", scripts / "evaluate.sh")
            (scripts / "download_data.py").write_text("")
            (scripts / "verify_inputs.py").write_text("")

            python = root / "benchmarks/tools/venv/bin/python"
            python.parent.mkdir(parents=True)
            python.write_text("""#!/usr/bin/env python3
import json
import os
import sys
from pathlib import Path
args = sys.argv[1:]
output = Path(args[args.index('--output-dir') + 1])
output.mkdir(parents=True)
(output / 'report.tsv').write_text('report\\n')
capture = Path(os.environ['CAPTURE_DIR']) / (output.name + '.json')
capture.write_text(json.dumps(args))
""")
            python.chmod(0o755)

            capture = root / "captured"
            capture.mkdir()
            for dataset in ("ecoli", "yeast", "arabidopsis", "drosophila"):
                result = root / f"benchmarks/results/{dataset}/current1"
                result.mkdir(parents=True)
                (result / "graph.contig").write_text(">contig\nA\n")
                (result / "graph.scafSeq").write_text(">scaffold\nA\n")

            environment = dict(
                os.environ,
                CAPTURE_DIR=str(capture),
                RUN_ID="current1",
                QUAST_OUTPUT="quast-output",
            )
            subprocess.run(
                ["bash", str(scripts / "evaluate.sh")],
                cwd=root,
                env=environment,
                check=True,
                stdout=subprocess.DEVNULL,
            )
            observed = {
                dataset: "--fungus" in json.loads((capture / f"{dataset}.json").read_text())
                for dataset in ("ecoli", "yeast", "arabidopsis", "drosophila")
            }
            self.assertEqual(
                observed,
                {"ecoli": False, "yeast": True, "arabidopsis": False, "drosophila": False},
            )
            self.assertFalse((root / "benchmarks/results/ecoli/quast.stdout").exists())
            self.assertTrue((root / "quast-output/ecoli.stdout").is_file())
            self.assertTrue((root / "quast-output/ecoli.stderr").is_file())

    def test_evaluate_bootstraps_missing_tools(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            scripts = root / "benchmarks/scripts"
            scripts.mkdir(parents=True)
            shutil.copy(ROOT / "benchmarks/scripts/evaluate.sh", scripts / "evaluate.sh")
            (scripts / "download_data.py").write_text("""import os
import sys
from pathlib import Path
with Path(os.environ['CALL_LOG']).open('a') as handle:
    handle.write('bootstrap:' + ' '.join(sys.argv[1:]) + '\\n')
""")
            (scripts / "verify_inputs.py").write_text("""import os
from pathlib import Path
with Path(os.environ['CALL_LOG']).open('a') as handle:
    handle.write('verify\\n')
""")
            python = root / "benchmarks/tools/venv/bin/python"
            python.parent.mkdir(parents=True)
            python.write_text("""#!/usr/bin/env python3
import os
import sys
from pathlib import Path
with Path(os.environ['CALL_LOG']).open('a') as handle:
    handle.write('quast\\n')
args = sys.argv[1:]
output = Path(args[args.index('--output-dir') + 1])
output.mkdir(parents=True)
(output / 'report.tsv').write_text('report\\n')
""")
            python.chmod(0o755)
            result = root / "benchmarks/results/ecoli/current1"
            result.mkdir(parents=True)
            (result / "graph.contig").write_text(">contig\nA\n")
            (result / "graph.scafSeq").write_text(">scaffold\nA\n")
            log = root / "calls.log"
            environment = dict(
                os.environ,
                CALL_LOG=str(log),
                DATASETS="ecoli",
                RUN_ID="current1",
                QUAST_OUTPUT="quast-output",
            )
            subprocess.run(
                ["bash", str(scripts / "evaluate.sh")],
                cwd=root,
                env=environment,
                check=True,
                stdout=subprocess.DEVNULL,
            )
            self.assertEqual(log.read_text().splitlines(), ["bootstrap:--tools-only", "verify", "quast"])


if __name__ == "__main__":
    unittest.main()
