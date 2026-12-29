#!/usr/bin/env python3
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
from verify_inputs import expected_provenance, valid_fasta

STAGES = ("pregraph", "contig", "map", "scaff")


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def check_dataset(dataset, root=ROOT, run_prefix="run", historical=False):
    result_root = root / "benchmarks/results" / dataset
    report = {"dataset": dataset, "status": "PASS", "checks": {}, "files": {}}

    def fail(message):
        report["status"] = "FAIL"
        report.setdefault("errors", []).append(message)

    expected = None
    if root == ROOT and not historical:
        try:
            expected = expected_provenance(dataset)
        except RuntimeError as error:
            fail(str(error))

    for run_id in (f"{run_prefix}1", f"{run_prefix}2"):
        run_dir = result_root / run_id
        for stage in STAGES:
            path = run_dir / f"{stage}.status"
            if not path.is_file() or path.read_text().strip() != "0":
                fail(f"{run_id}: {stage} did not complete successfully")
        if not (run_dir / "run.complete").is_file():
            fail(f"{run_id}: completion marker is missing")

    provenance = []
    for run_id in (f"{run_prefix}1", f"{run_prefix}2"):
        path = result_root / run_id / "provenance.sha256"
        if not path.is_file():
            fail(f"{run_id}: provenance is missing")
            provenance.append(b"")
        else:
            content = path.read_bytes()
            provenance.append(content)
            if expected is not None:
                actual = {path: digest for digest, path in (line.split("  ", 1) for line in content.decode().splitlines())}
                if actual != expected:
                    fail(f"{run_id}: binary/input/config provenance does not match pinned inputs")
    report["checks"]["provenance_identical"] = provenance[0] == provenance[1] and bool(provenance[0])
    if not report["checks"]["provenance_identical"]:
        fail("binary/input/config provenance differs")

    for suffix in ("contig", "scafSeq"):
        values = []
        for run_id in (f"{run_prefix}1", f"{run_prefix}2"):
            path = result_root / run_id / f"graph.{suffix}"
            if not path.is_file():
                fail(f"{run_id}: graph.{suffix} is missing")
                values.append(b"")
            else:
                if not valid_fasta(path):
                    fail(f"{run_id}: graph.{suffix} is not a sequence-bearing FASTA")
                values.append(path.read_bytes())
        identical = values[0] == values[1] and bool(values[0])
        report["files"][f"graph.{suffix}"] = {
            "run1_sha256": sha256_bytes(values[0]),
            "run2_sha256": sha256_bytes(values[1]),
            "identical": identical,
        }
        if not identical:
            fail(f"graph.{suffix} differs")

    normalized = []
    for run_id in (f"{run_prefix}1", f"{run_prefix}2"):
        path = result_root / run_id / "graph.scafStatistics"
        if not path.is_file():
            fail(f"{run_id}: graph.scafStatistics is missing")
            normalized.append(b"")
            continue
        prefix = f"benchmarks/work/{dataset}/{run_id}/graph".encode()
        normalized.append(path.read_bytes().replace(prefix, b"GRAPH_PREFIX"))
    identical = normalized[0] == normalized[1] and bool(normalized[0])
    report["files"]["graph.scafStatistics"] = {
        "normalization": "replace run-specific graph prefix with GRAPH_PREFIX",
        "run1_normalized_sha256": sha256_bytes(normalized[0]),
        "run2_normalized_sha256": sha256_bytes(normalized[1]),
        "identical": identical,
    }
    if not identical:
        fail("normalized graph.scafStatistics differs")

    output = result_root / "reproducibility.json"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(f"{dataset}: {report['status']}")
    for error in report.get("errors", []):
        print(f"  {error}", file=sys.stderr)
    return report


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in ("ecoli", "yeast", "arabidopsis", "drosophila", "all"):
        raise SystemExit("Usage: check_reproducibility.py <ecoli|yeast|arabidopsis|drosophila|all> [--run-prefix PREFIX] [--historical]")
    historical = "--historical" in sys.argv
    run_prefix = "run"
    if "--run-prefix" in sys.argv:
        index = sys.argv.index("--run-prefix")
        if index + 1 >= len(sys.argv):
            raise SystemExit("--run-prefix requires a value")
        run_prefix = sys.argv[index + 1]
    if sys.argv[1] == "all":
        datasets = ("ecoli", "yeast") if historical else ("ecoli", "yeast", "arabidopsis", "drosophila")
    else:
        datasets = (sys.argv[1],)
    reports = [check_dataset(dataset, run_prefix=run_prefix, historical=historical) for dataset in datasets]
    if any(report["status"] != "PASS" for report in reports):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
