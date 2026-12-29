#!/usr/bin/env python3
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ORACLE = Path(os.environ.get("ORACLE_ROOT", ROOT / ".worktrees/oracle"))
WORK = ROOT / "benchmarks/work/compatibility"
REPORT = ROOT / "benchmarks/results/compatibility_cases.json"
STATS_NORMALIZATION = (
    (re.compile(rb"(?<=assembly Scaffold ')[^']+"), b"GRAPH"),
    (re.compile(rb"(?<=assembly Contig ')[^']+"), b"GRAPH"),
)


def normalized(path):
    data = path.read_bytes()
    if path.suffix == ".scafStatistics":
        for pattern, replacement in STATS_NORMALIZATION:
            data = pattern.sub(replacement, data)
    return data


def sha256(path):
    return hashlib.sha256(normalized(path)).hexdigest()


def run(command, output, name):
    started = time.monotonic()
    with (output / f"{name}.stdout").open("wb") as stdout, (output / f"{name}.stderr").open("wb") as stderr:
        subprocess.run(list(map(str, command)), cwd=ROOT, stdout=stdout, stderr=stderr, check=True)
    return time.monotonic() - started


def prepare_case(name):
    oracle_out = WORK / name / "oracle"
    rust_out = WORK / name / "rust"
    for output in (oracle_out, rust_out):
        if output.exists():
            shutil.rmtree(output)
        output.mkdir(parents=True)
    return oracle_out, rust_out


def compare(name, suffixes):
    oracle_out = WORK / name / "oracle"
    rust_out = WORK / name / "rust"
    result = {"identical": True, "files": {}}
    for suffix in suffixes:
        oracle_file = oracle_out / f"graph.{suffix}"
        rust_file = rust_out / f"graph.{suffix}"
        if not oracle_file.is_file() or not rust_file.is_file():
            result["identical"] = False
            result["files"][suffix] = {"identical": False, "error": "missing output"}
            continue
        same = normalized(oracle_file) == normalized(rust_file)
        result["files"][suffix] = {"identical": same, "sha256": sha256(oracle_file)}
        result["identical"] &= same
    return result


def all_127mer():
    name = "all_127mer"
    oracle_out, rust_out = prepare_case(name)
    config = ROOT / "benchmarks/work/compat/small.config"
    if not config.is_file():
        raise RuntimeError(f"missing paired-read fixture: {config}")
    for implementation, binary, output in (
        ("oracle", ORACLE / "SOAPdenovo-127mer", oracle_out),
        ("rust", ROOT / "SOAPdenovo-127mer", rust_out),
    ):
        run([binary, "all", "-s", config, "-K", "31", "-R", "-F", "-p", "1", "-o", output / "graph"], output, "all")
    return compare(name, sorted({p.name.removeprefix("graph.") for p in oracle_out.glob("graph*")}))


def sparse_bam_reload():
    name = "sparse_bam_reload"
    oracle_out, rust_out = prepare_case(name)
    config = ROOT / "benchmarks/fixtures/sparse-bam.config"
    common = ["-s", config, "-K", "13", "-g", "3", "-z", "1000", "-d", "0", "-e", "0", "-R", "-p", "1"]
    for binary, output in ((ORACLE / "SOAPdenovo-63mer", oracle_out), (ROOT / "SOAPdenovo-63mer", rust_out)):
        run([binary, "sparse_pregraph", *common, "-r", "0", "-o", output / "graph"], output, "build")
        run([binary, "sparse_pregraph", *common, "-r", "1", "-o", output / "graph"], output, "reload")
    return compare(name, ["sparse.edge", "edge.gz", "vertex", "preGraphBasic", "preArc", "markOnEdge", "path", "kmerFreq"])


def full_dataset(dataset):
    name = f"full_{dataset}"
    oracle_out, rust_out = prepare_case(name)
    config = ROOT / f"benchmarks/config/{dataset}.config"
    genome_size = {"arabidopsis": 119668634, "drosophila": 143706478}[dataset]
    runtimes = {}
    for implementation, binary, output in (
        ("oracle", ORACLE / "SOAPdenovo-63mer", oracle_out),
        ("rust", ROOT / "SOAPdenovo-63mer", rust_out),
    ):
        runtimes[implementation] = run(
            [binary, "all", "-s", config, "-K", "63", "-R", "-F", "-p", "24", "-N", str(genome_size), "-o", output / "graph"],
            output,
            "all",
        )
    result = compare(name, sorted({p.name.removeprefix("graph.") for p in oracle_out.glob("graph*")}))
    result["wall_seconds"] = runtimes
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--datasets", nargs="+", choices=("arabidopsis", "drosophila"), default=[])
    args = parser.parse_args()
    for binary in (ORACLE / "SOAPdenovo-63mer", ORACLE / "SOAPdenovo-127mer", ROOT / "SOAPdenovo-63mer", ROOT / "SOAPdenovo-127mer"):
        if not binary.is_file():
            raise SystemExit(f"missing compatibility binary: {binary}")
    report = {"status": "PASS", "cases": {}}
    if REPORT.exists():
        report = json.loads(REPORT.read_text())
    for name, test in (("all_127mer", all_127mer), ("sparse_bam_reload", sparse_bam_reload)):
        result = test()
        report["cases"][name] = result
        if not result["identical"]:
            report["status"] = "FAIL"
        print(f"{name}: {'IDENTICAL' if result['identical'] else 'DIFFERENT'}")
    for dataset in args.datasets:
        name = f"full_{dataset}"
        result = full_dataset(dataset)
        report["cases"][name] = result
        if not result["identical"]:
            report["status"] = "FAIL"
        print(f"{name}: {'IDENTICAL' if result['identical'] else 'DIFFERENT'}", flush=True)
    report["status"] = "PASS" if all(case["identical"] for case in report["cases"].values()) else "FAIL"
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    REPORT.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(REPORT)
    raise SystemExit(report["status"] != "PASS")


if __name__ == "__main__":
    main()
