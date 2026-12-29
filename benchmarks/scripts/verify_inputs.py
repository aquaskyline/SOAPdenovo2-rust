#!/usr/bin/env python3
import csv
import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def file_hash(path, algorithm):
    digest = hashlib.new(algorithm)
    with path.open("rb") as handle:
        while block := handle.read(1024 * 1024):
            digest.update(block)
    return digest.hexdigest()


def selected_entries(dataset):
    with (ROOT / "benchmarks/manifest.tsv").open() as handle:
        rows = list(csv.DictReader(handle, delimiter="\t"))
    return [row for row in rows if row["dataset"] == dataset and row["kind"] in ("fastq", "reference")]


def verify_dataset(dataset):
    with (ROOT / "benchmarks/results/data/manifest.tsv").open() as handle:
        observed = list(csv.DictReader(handle, delimiter="\t"))
    observed_by_path = {row["path"]: row for row in observed}
    for entry in selected_entries(dataset):
        path = ROOT / entry["path"]
        if not path.is_file():
            raise RuntimeError(f"missing input: {entry['path']}")
        if entry["md5"]:
            actual_md5 = file_hash(path, "md5")
            if actual_md5 != entry["md5"]:
                raise RuntimeError(f"pinned MD5 mismatch for {entry['path']}: {actual_md5}")
        actual_sha256 = file_hash(path, "sha256")
        recorded = observed_by_path.get(entry["path"])
        if recorded is None or recorded["sha256"] != actual_sha256:
            raise RuntimeError(f"input manifest SHA-256 mismatch for {entry['path']}")
    return True


def expected_provenance(dataset):
    verify_dataset(dataset)
    values = {
        "SOAPdenovo-63mer": file_hash(ROOT / "SOAPdenovo-63mer", "sha256"),
        f"benchmarks/config/{dataset}.config": file_hash(ROOT / f"benchmarks/config/{dataset}.config", "sha256"),
    }
    for entry in selected_entries(dataset):
        values[entry["path"]] = file_hash(ROOT / entry["path"], "sha256")
    return values


def write_provenance(dataset, output):
    values = expected_provenance(dataset)
    with output.open("w") as handle:
        for path, digest in values.items():
            handle.write(f"{digest}  {path}\n")


def valid_fasta(path):
    text = path.read_text()
    for record in text.split(">"):
        if not record.strip():
            continue
        lines = record.splitlines()
        if not lines or not lines[0].strip():
            return False
        sequence = "".join(line.strip() for line in lines[1:])
        if sequence and all(base.upper() in "ACGTN" for base in sequence):
            return True
    return False


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in ("ecoli", "yeast", "arabidopsis", "drosophila", "all"):
        raise SystemExit("Usage: verify_inputs.py <ecoli|yeast|arabidopsis|drosophila|all> [--provenance OUTPUT]")
    dataset = sys.argv[1]
    if len(sys.argv) == 4 and sys.argv[2] == "--provenance" and dataset != "all":
        write_provenance(dataset, Path(sys.argv[3]))
    elif len(sys.argv) != 2:
        raise SystemExit("Usage: verify_inputs.py <ecoli|yeast|arabidopsis|drosophila|all> [--provenance OUTPUT]")
    else:
        for item in (("ecoli", "yeast", "arabidopsis", "drosophila") if dataset == "all" else (dataset,)):
            verify_dataset(item)
            print(f"{item}: inputs PASS")


if __name__ == "__main__":
    main()
