#!/usr/bin/env python3
import csv
import gzip
import hashlib
import platform
import shutil
import subprocess
import sys
import tarfile
from itertools import zip_longest
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "benchmarks/manifest.tsv"
REPORT = ROOT / "benchmarks/results/data/manifest.tsv"
CHUNK = 1024 * 1024


def hashes(path):
    md5 = hashlib.md5()
    sha256 = hashlib.sha256()
    size = 0
    with path.open("rb") as handle:
        while block := handle.read(CHUNK):
            size += len(block)
            md5.update(block)
            sha256.update(block)
    return size, md5.hexdigest(), sha256.hexdigest()


def check_gzip(path):
    with gzip.open(path, "rb") as handle:
        while handle.read(CHUNK):
            pass


def download(entry):
    path = ROOT / entry["path"]
    expected = entry["md5"]
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        size, actual, sha256 = hashes(path)
        if not expected or actual == expected:
            check_gzip(path)
            print(f"verified cached {path.relative_to(ROOT)}", flush=True)
            return size, actual, sha256
        raise RuntimeError(f"cached checksum mismatch: {path}")
    part = path.with_name(path.name + ".part")
    if part.exists() and expected:
        _, actual, _ = hashes(part)
        if actual == expected:
            part.replace(path)
            size, actual, sha256 = hashes(path)
            check_gzip(path)
            return size, actual, sha256
    for attempt in range(2):
        command = [
            "curl", "--fail", "--location", "--retry", "5", "--retry-delay", "2", "--retry-all-errors",
            "--silent", "--show-error", "--output", str(part), entry["url"]
        ]
        if attempt == 0:
            command[2:2] = ["--continue-at", "-"]
        try:
            subprocess.run(command, check=True)
            size, actual, sha256 = hashes(part)
            if expected and actual != expected:
                raise RuntimeError(f"download checksum mismatch for {entry['url']}: {actual} != {expected}")
            check_gzip(part)
        except (subprocess.CalledProcessError, RuntimeError, EOFError, gzip.BadGzipFile):
            part.unlink(missing_ok=True)
            if attempt == 1:
                raise
            continue
        part.replace(path)
        print(f"downloaded {path.relative_to(ROOT)} ({size} bytes)", flush=True)
        return size, actual, sha256


def read_fastq(handle):
    while True:
        name = handle.readline()
        if not name:
            return None
        seq = handle.readline()
        plus = handle.readline()
        qual = handle.readline()
        if not seq or not plus or not qual:
            raise ValueError("truncated FASTQ record")
        if not name.startswith("@") or not plus.startswith("+"):
            raise ValueError("invalid FASTQ record")
        seq = seq.rstrip("\r\n")
        qual = qual.rstrip("\r\n")
        if len(seq) != len(qual):
            raise ValueError("sequence/quality length mismatch")
        return name.rstrip("\r\n"), seq


def pair_name(name):
    value = name[1:].split()[0]
    if value.endswith(("/1", "/2")):
        value = value[:-2]
    return value


def validate_pair(path1, path2):
    stats = []
    with gzip.open(path1, "rt", encoding="ascii") as left, gzip.open(path2, "rt", encoding="ascii") as right:
        for index, records in enumerate(zip_longest(iter_fastq(left), iter_fastq(right)), 1):
            first, second = records
            if first is None or second is None:
                raise ValueError(f"unequal mate counts near pair {index}")
            if pair_name(first[0]) != pair_name(second[0]):
                raise ValueError(f"mate name mismatch at pair {index}: {first[0]} != {second[0]}")
            for mate, record in zip((1, 2), records):
                length = len(record[1])
                if length == 0:
                    raise ValueError(f"empty sequence at pair {index}, mate {mate}")
                if len(stats) < 2:
                    stats.append({"records": 0, "bases": 0, "min_length": length, "max_length": length})
                item = stats[mate - 1]
                item["records"] += 1
                item["bases"] += length
                item["min_length"] = min(item["min_length"], length)
                item["max_length"] = max(item["max_length"], length)
    if not stats or stats[0]["records"] == 0 or stats[0]["records"] != stats[1]["records"]:
        raise ValueError("empty or unequal FASTQ pair")
    print(f"validated {stats[0]['records']} pairs in {path1.name} / {path2.name}", flush=True)
    return stats


def iter_fastq(handle):
    while record := read_fastq(handle):
        yield record


def reference_stats(path):
    sequences = 0
    bases = 0
    with gzip.open(path, "rt", encoding="ascii") as handle:
        for line in handle:
            if line.startswith(">"):
                sequences += 1
            else:
                bases += len(line.strip())
    if sequences == 0 or bases == 0:
        raise ValueError(f"invalid reference FASTA: {path}")
    return sequences, bases


def quast_installation_complete(target=None):
    if target is None:
        target = ROOT / "benchmarks/tools/quast-5.3.0"
    return (target / "quast.py").is_file() and (target / "quast_libs/minimap2/Makefile").is_file()


def extract_quast(archive):
    target = ROOT / "benchmarks/tools/quast-5.3.0"
    if quast_installation_complete(target):
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    staging = target.with_name(target.name + ".tmp")
    backup = target.with_name(target.name + ".backup")
    for path in (staging, backup):
        if path.exists():
            shutil.rmtree(path)
    staging.mkdir()
    with tarfile.open(archive, "r:gz") as bundle:
        if hasattr(tarfile, "data_filter"):
            bundle.extractall(staging, filter="data")
        else:
            for member in bundle.getmembers():
                path = PurePosixPath(member.name)
                link = PurePosixPath(member.linkname)
                if path.is_absolute() or ".." in path.parts:
                    raise RuntimeError(f"unsafe QUAST archive path: {member.name}")
                if (member.issym() or member.islnk()) and (link.is_absolute() or ".." in link.parts):
                    raise RuntimeError(f"unsafe QUAST archive link: {member.linkname}")
            bundle.extractall(staging)
    extracted = staging / target.name
    if not quast_installation_complete(extracted):
        raise RuntimeError("QUAST archive is missing quast.py or minimap2 sources")
    if target.exists():
        target.replace(backup)
    try:
        extracted.replace(target)
    except Exception:
        if backup.exists() and not target.exists():
            backup.replace(target)
        raise
    if backup.exists():
        shutil.rmtree(backup)
    staging.rmdir()


def setup_python_tools():
    venv = ROOT / "benchmarks/tools/venv"
    python = venv / "bin/python"
    if not python.exists():
        subprocess.run([sys.executable, "-m", "venv", str(venv)], check=True)
    installed = subprocess.run(
        [str(python), "-m", "pip", "show", "setuptools"],
        capture_output=True,
        text=True,
    )
    if installed.returncode != 0 or "Version: 80.9.0" not in installed.stdout:
        subprocess.run([str(venv / "bin/pip"), "install", "setuptools==80.9.0"], check=True)
    minimap = ROOT / "benchmarks/tools/quast-5.3.0/quast_libs/minimap2"
    if not (minimap / "minimap2").is_file():
        command = ["make", "-C", str(minimap), "-j24"]
        if platform.machine().lower() in ("arm64", "aarch64"):
            command.append("aarch64=1")
        subprocess.run(command, check=True)
    version = subprocess.run([
        str(python), str(ROOT / "benchmarks/tools/quast-5.3.0/quast.py"), "--version"
    ], check=True, capture_output=True, text=True).stdout
    if "QUAST v5.3.0" not in version:
        raise RuntimeError("extracted QUAST version validation failed")


def main():
    tools_only = sys.argv[1:] == ["--tools-only"]
    if len(sys.argv) > 1 and not tools_only:
        raise SystemExit("Usage: download_data.py [--tools-only]")
    with MANIFEST.open() as handle:
        entries = list(csv.DictReader(handle, delimiter="\t"))
    if tools_only:
        entries = [entry for entry in entries if entry["kind"] == "quast"]
        if quast_installation_complete():
            setup_python_tools()
            print("third-party benchmark tools are ready", flush=True)
            return
    downloaded = {}
    rows = []
    for entry in entries:
        path = ROOT / entry["path"]
        size, md5, sha256 = download(entry)
        downloaded[(entry["kind"], entry["dataset"], entry["mate"])] = path
        row = dict(entry)
        row.update(bytes=str(size), observed_md5=md5, sha256=sha256)
        rows.append(row)
        if entry["kind"] == "quast":
            extract_quast(path)
    setup_python_tools()
    if tools_only:
        print("third-party benchmark tools are ready", flush=True)
        return
    for dataset in ("ecoli", "yeast", "arabidopsis", "drosophila"):
        stats = validate_pair(
            downloaded[("fastq", dataset, "1")],
            downloaded[("fastq", dataset, "2")],
        )
        for mate, item in enumerate(stats, 1):
            for row in rows:
                if row["kind"] == "fastq" and row["dataset"] == dataset and int(row["mate"]) == mate:
                    row.update({key: str(value) for key, value in item.items()})
        reference = downloaded[("reference", dataset, "-")]
        sequences, bases = reference_stats(reference)
        for row in rows:
            if row["kind"] == "reference" and row["dataset"] == dataset:
                row.update(reference_sequences=str(sequences), reference_bases=str(bases))
        print(f"reference {dataset}: {sequences} sequences, {bases} bases", flush=True)
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    fields = list(rows[0].keys())
    for key in ("records", "bases", "min_length", "max_length", "reference_sequences", "reference_bases"):
        if key not in fields:
            fields.append(key)
    with REPORT.open("w", newline="") as handle:
        handle.write("\t".join(fields) + "\n")
        for row in rows:
            handle.write("\t".join(row.get(field, "") for field in fields).rstrip("\t") + "\n")
    print(f"wrote {REPORT.relative_to(ROOT)}", flush=True)


if __name__ == "__main__":
    main()
