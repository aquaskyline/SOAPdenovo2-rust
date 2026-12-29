import csv
import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATASETS = ("ecoli", "yeast", "arabidopsis", "drosophila")
METRICS = (
    "# contigs",
    "Total length",
    "Largest contig",
    "N50",
    "NG50",
    "L50",
    "Genome fraction (%)",
    "Duplication ratio",
    "# misassemblies",
    "# mismatches per 100 kbp",
    "# indels per 100 kbp",
    "# N's per 100 kbp",
)


class SummarizeTest(unittest.TestCase):
    def test_current_all_dataset_report_uses_separate_evidence_paths(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            scripts = root / "benchmarks/scripts"
            scripts.mkdir(parents=True)
            shutil.copy(ROOT / "benchmarks/scripts/summarize.py", scripts / "summarize.py")
            results = root / "benchmarks/results"

            manifest_rows = []
            for dataset_index, dataset in enumerate(DATASETS, 1):
                run = results / dataset / "current1"
                run.mkdir(parents=True)
                for stage in ("pregraph", "contig", "map", "scaff"):
                    (run / f"{stage}.stderr").write_text(
                        "1.25 real\n1000 maximum resident set size\n"
                    )
                (results / dataset / "reproducibility.json").write_text(
                    json.dumps({"status": "PASS"})
                )
                quast = results / "current-quast" / dataset
                quast.mkdir(parents=True)
                rows = [["Assembly", "contigs", "scaffolds"]]
                rows.extend([[metric, str(dataset_index), str(dataset_index)] for metric in METRICS])
                with (quast / "report.tsv").open("w", newline="") as handle:
                    csv.writer(handle, delimiter="\t").writerows(rows)
                manifest_rows.extend([
                    {"kind": "fastq", "dataset": dataset, "sha256": f"{dataset_index:064x}"},
                    {"kind": "fastq", "dataset": dataset, "sha256": f"{dataset_index + 4:064x}"},
                ])

            data = results / "data"
            data.mkdir(parents=True)
            with (data / "manifest.tsv").open("w", newline="") as handle:
                writer = csv.DictWriter(handle, fieldnames=("kind", "dataset", "sha256"), delimiter="\t")
                writer.writeheader()
                writer.writerows(manifest_rows)
            build = results / "build"
            build.mkdir()
            (build / "current-manifest.txt").write_text(f"binary_63mer_sha256={'a' * 64}\n")

            completed = subprocess.run(
                [
                    "python3", str(scripts / "summarize.py"),
                    "--all-datasets", "--run-prefix", "current",
                    "--quast-root", "current-quast",
                    "--build-manifest", "current-manifest.txt",
                    "--output-stem", "current-baseline",
                ],
                cwd=root,
                capture_output=True,
                text=True,
            )
            self.assertEqual(completed.returncode, 0, completed.stderr)
            with (results / "current-baseline.tsv").open() as handle:
                rows = list(csv.DictReader(handle, delimiter="\t"))
            self.assertEqual(len(rows), 8)
            self.assertEqual([row["dataset"] for row in rows], [d for d in DATASETS for _ in range(2)])
            self.assertEqual(rows[-1]["accession"], "DRR046857")
            self.assertEqual(rows[-1]["total_wall_s"], "5.00")
            report = (results / "current-baseline.md").read_text()
            self.assertIn("arabidopsis (DRR001194)", report)
            self.assertIn("drosophila (DRR046857)", report)
            self.assertIn(f"SOAPdenovo-63mer SHA-256: `{'a' * 64}`", report)


if __name__ == "__main__":
    unittest.main()
