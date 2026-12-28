#!/usr/bin/env python3
import argparse
import hashlib
import json
import os
import re
import shutil
import shlex
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "benchmarks/work/compare"
REPORT = ROOT / "benchmarks/results/rust_comparison.json"
IMPLEMENTATIONS = {
    "native": ROOT / "SOAPdenovo-63mer",
    "rust": ROOT / "rust/standard63/target/release/main",
}
SIZES = {"ecoli": 4641652, "yeast": 12157105}


def run_stage(binary, dataset, config, prefix, stage, output, threads):
    command = {
        "pregraph": [str(binary), "pregraph", "-s", str(config), "-K", "63", "-R", "-p", str(threads), "-o", str(prefix)],
        "contig": [str(binary), "contig", "-g", str(prefix), "-R", "-M", "1", "-D", "1", "-s", str(config), "-p", str(threads)],
        "map": [str(binary), "map", "-s", str(config), "-g", str(prefix), "-K", "63", "-k", "63", "-p", str(threads)],
        "scaff": [str(binary), "scaff", "-g", str(prefix), "-F", "-p", str(threads), "-L", "65", "-G", "50", "-c", "0.1", "-C", "2", "-B", "0.6", "-N", str(SIZES[dataset])],
    }[stage]
    (output / f"{stage}.command").write_text(shlex.join(command) + "\n")
    with (output / f"{stage}.stdout").open("wb") as stdout, (output / f"{stage}.stderr").open("wb") as stderr:
        started = time.monotonic()
        subprocess.run(["/usr/bin/time", "-l", *command], cwd=ROOT, stdout=stdout, stderr=stderr, check=True)
        elapsed = time.monotonic() - started
    (output / f"{stage}.status").write_text("0\n")
    text = (output / f"{stage}.stderr").read_text(errors="replace")
    match = re.search(r"^\s*([0-9.]+) real\s+([0-9.]+) user\s+([0-9.]+) sys", text, re.M)
    rss = re.search(r"^\s*(\d+)\s+maximum resident set size", text, re.M)
    measured = match.groups() if match else (str(elapsed), "", "")
    return {"real": float(measured[0]), "user": float(measured[1]) if measured[1] else None, "sys": float(measured[2]) if measured[2] else None, "max_rss": int(rss.group(1)) if rss else None}


def normalized(path):
    data = path.read_bytes()
    if path.suffix == ".scafStatistics":
        data = re.sub(rb"(?<=assembly Scaffold ')[^']+", b"GRAPH", data)
        data = re.sub(rb"(?<=assembly Contig ')[^']+", b"GRAPH", data)
    return data


def digest(path):
    return hashlib.sha256(normalized(path)).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--datasets", nargs="+", choices=SIZES, default=list(SIZES))
    parser.add_argument("--replicates", type=int, default=2)
    parser.add_argument("--threads", type=int, default=24)
    args = parser.parse_args()
    report = {"threads": args.threads, "datasets": {}, "status": "PASS"}
    for dataset in args.datasets:
        report["datasets"][dataset] = {"implementations": {}, "native_vs_rust": {}, "replicates": {}}
        artifacts = None
        for implementation, binary in IMPLEMENTATIONS.items():
            runs = []
            for replicate in range(1, args.replicates + 1):
                output = WORK / implementation / dataset / f"run{replicate}"
                if output.exists():
                    shutil.rmtree(output)
                output.mkdir(parents=True)
                prefix = output / "graph"
                config = ROOT / f"benchmarks/config/{dataset}.config"
                stages = {}
                for stage in ("pregraph", "contig", "map", "scaff"):
                    stages[stage] = run_stage(binary, dataset, config, prefix, stage, output, args.threads)
                runs.append({"stages": stages, "total_real": sum(x["real"] for x in stages.values())})
            report["datasets"][dataset]["implementations"][implementation] = runs
            current = sorted(output.parent.glob("run*/graph*"))
            artifacts = [x.name for x in current] if artifacts is None else sorted(set(artifacts) | {x.name for x in current})
            reference = output.parent / "run1"
            comparisons = {}
            for replicate in range(2, args.replicates + 1):
                other = output.parent / f"run{replicate}"
                for name in artifacts:
                    if (reference / name).exists() != (other / name).exists() or (reference / name).exists() and normalized(reference / name) != normalized(other / name):
                        report["status"] = "FAIL"
                        comparisons[name] = False
                    else:
                        comparisons[name] = True
            report["datasets"][dataset]["replicates"][implementation] = comparisons
        for name in artifacts:
            native = WORK / "native" / dataset / "run1" / name
            rust = WORK / "rust" / dataset / "run1" / name
            same = native.exists() and rust.exists() and normalized(native) == normalized(rust)
            report["datasets"][dataset]["native_vs_rust"][name] = {"identical": same}
            if same:
                report["datasets"][dataset]["native_vs_rust"][name]["sha256"] = digest(native)
            else:
                report["status"] = "FAIL"
        REPORT.parent.mkdir(parents=True, exist_ok=True)
        REPORT.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
        print(f"{dataset}: {report['status']}", flush=True)
    print(REPORT)
    raise SystemExit(report["status"] != "PASS")


if __name__ == "__main__":
    main()
