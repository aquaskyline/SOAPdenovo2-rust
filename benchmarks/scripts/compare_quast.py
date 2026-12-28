#!/usr/bin/env python3
import hashlib
import json
import subprocess
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "benchmarks/work/compare"
RESULTS = ROOT / "benchmarks/results"
REFERENCES = {
    "ecoli": "benchmarks/data/ecoli/GCF_000005845.2_ASM584v2_genomic.fna.gz",
    "yeast": "benchmarks/data/yeast/GCF_000146045.2_R64_genomic.fna.gz",
}


def main():
    comparison = json.loads((RESULTS / "rust_comparison.json").read_text())
    if comparison.get("parity_status", comparison["status"]) != "PASS":
        raise SystemExit("native/Rust comparison has not passed")
    report = {"status": "PASS", "datasets": {}}
    for dataset, reference in REFERENCES.items():
        report["datasets"][dataset] = {}
        reports = {}
        for implementation in ("native", "rust"):
            output = WORK / implementation / dataset / "quast"
            if output.exists():
                shutil.rmtree(output)
            output.mkdir(parents=True)
            command = [
                str(ROOT / "benchmarks/tools/venv/bin/python"),
                str(ROOT / "benchmarks/tools/quast-5.3.0/quast.py"),
                str(WORK / implementation / dataset / "run1/graph.contig"),
                str(WORK / implementation / dataset / "run1/graph.scafSeq"),
                "--labels", "contigs,scaffolds", "--reference", reference,
                "--min-contig", "0", "--split-scaffolds", "--no-html", "--no-plots",
                "--threads", "24", "--output-dir", str(output),
            ]
            if dataset == "yeast":
                command.append("--fungus")
            with (output.parent / "quast.stdout").open("wb") as stdout, (output.parent / "quast.stderr").open("wb") as stderr:
                subprocess.run(command, cwd=ROOT, stdout=stdout, stderr=stderr, check=True)
            data = (output / "report.tsv").read_bytes()
            reports[implementation] = data
            report["datasets"][dataset][implementation] = {"sha256": hashlib.sha256(data).hexdigest()}
        same = reports["native"] == reports["rust"]
        report["datasets"][dataset]["identical"] = same
        if not same:
            report["status"] = "FAIL"
        print(f"{dataset}: {'identical' if same else 'different'}")
    (RESULTS / "quast_comparison.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    raise SystemExit(report["status"] != "PASS")


if __name__ == "__main__":
    main()
