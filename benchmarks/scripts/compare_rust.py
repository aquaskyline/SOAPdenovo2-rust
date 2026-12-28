#!/usr/bin/env python3
import argparse
import hashlib
import json
import re
import shutil
import shlex
import subprocess
from pathlib import Path

from verify_inputs import expected_provenance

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
        subprocess.run(["/usr/bin/time", "-l", *command], cwd=ROOT, stdout=stdout, stderr=stderr, check=True)
    (output / f"{stage}.status").write_text("0\n")
    text = (output / f"{stage}.stderr").read_text(errors="replace")
    match = re.search(r"^\s*([0-9.]+) real\s+([0-9.]+) user\s+([0-9.]+) sys", text, re.M)
    rss = re.search(r"^\s*(\d+)\s+maximum resident set size", text, re.M)
    if not match or not rss:
        raise RuntimeError(f"missing timing or RSS fields in {output / f'{stage}.stderr'}")
    measured = match.groups()
    return {"real": float(measured[0]), "user": float(measured[1]), "sys": float(measured[2]), "max_rss": int(rss.group(1))}


def normalized(path):
    data = path.read_bytes()
    if path.suffix == ".scafStatistics":
        data = re.sub(rb"(?<=assembly Scaffold ')[^']+", b"GRAPH", data)
        data = re.sub(rb"(?<=assembly Contig ')[^']+", b"GRAPH", data)
    return data


def digest(path):
    return hashlib.sha256(normalized(path)).hexdigest()


def verify_build_provenance():
    dirty = subprocess.check_output(["git", "status", "--porcelain", "--", ".", ":!benchmarks/results"], cwd=ROOT, text=True).strip()
    if dirty:
        raise RuntimeError(f"comparison requires a clean source tree:\n{dirty}")
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    native_path = ROOT / "benchmarks/results/build/manifest.txt"
    rust_path = ROOT / "benchmarks/results/build/rust-manifest.txt"
    native = dict(line.split("=", 1) for line in native_path.read_text().splitlines() if "=" in line)
    rust = dict(line.split("=", 1) for line in rust_path.read_text().splitlines() if "=" in line)
    if native.get("git_commit") != revision or rust.get("source_revision") != revision:
        raise RuntimeError("native or Rust binary was built from a different source revision")
    if rust.get("source_dirty") != "false":
        raise RuntimeError("Rust binary was built from a dirty source tree")
    expected = {
        "SOAPdenovo-63mer": native.get("binary_63mer_sha256"),
        "rust/standard63/target/release/main": rust.get("binary_63mer_sha256"),
    }
    native_hashes = {line.split("  ", 1)[1]: line.split("  ", 1)[0] for line in native_path.read_text().splitlines() if "  " in line and not line.startswith("source_manifest_sha256")}
    expected["SOAPdenovo-63mer"] = native_hashes.get("SOAPdenovo-63mer")
    for binary, digest in expected.items():
        if not digest or hashlib.sha256((ROOT / binary).read_bytes()).hexdigest() != digest:
            raise RuntimeError(f"binary hash does not match its build manifest: {binary}")
    return {
        "native_manifest_sha256": hashlib.sha256(native_path.read_bytes()).hexdigest(),
        "rust_manifest_sha256": hashlib.sha256(rust_path.read_bytes()).hexdigest(),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--datasets", nargs="+", choices=SIZES, default=list(SIZES))
    parser.add_argument("--replicates", type=int, default=2)
    parser.add_argument("--threads", type=int, default=24)
    args = parser.parse_args()
    report = {"threads": args.threads, "datasets": {}, "status": "PASS", "parity_status": "PASS", "performance_status": "PASS", "provenance": {}, "build_manifests": verify_build_provenance()}
    for dataset in args.datasets:
        report["datasets"][dataset] = {"implementations": {}, "native_vs_rust": {}, "replicates": {}}
        artifacts = None
        for implementation, binary in IMPLEMENTATIONS.items():
            provenance = expected_provenance(dataset)
            provenance["binary_sha256"] = hashlib.sha256(binary.read_bytes()).hexdigest()
            provenance["source_revision"] = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
            provenance["rust_toolchain"] = subprocess.check_output(["rustc", "--version"], cwd=ROOT, text=True).strip()
            provenance["htslib_version"] = subprocess.check_output(["pkg-config", "--modversion", "htslib"], cwd=ROOT, text=True).strip()
            provenance["build_flags"] = "-O3 -fomit-frame-pointer -DNDEBUG -mcpu=apple-m3" if implementation == "native" else "target-cpu=native; full LTO for standard63; thin LTO for standard127/fusion; ARM64 crc32x; RUSTC_BOOTSTRAP=1"
            report["provenance"][f"{implementation}:{dataset}"] = provenance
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
                        report["parity_status"] = "FAIL"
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
                report["parity_status"] = "FAIL"
        native_time = report["datasets"][dataset]["implementations"]["native"][0]["total_real"]
        rust_time = report["datasets"][dataset]["implementations"]["rust"][0]["total_real"]
        limit = 25.49 if dataset == "ecoli" else 57.55
        performance = {"native_run1": native_time, "rust_run1": rust_time, "required_maximum": limit, "rust_not_slower": rust_time <= native_time, "within_absolute_limit": rust_time <= limit}
        report["datasets"][dataset]["performance"] = performance
        if not performance["rust_not_slower"] or not performance["within_absolute_limit"]:
            report["performance_status"] = "FAIL"
        report["status"] = "PASS" if report["parity_status"] == "PASS" and report["performance_status"] == "PASS" else "FAIL"
        REPORT.parent.mkdir(parents=True, exist_ok=True)
        REPORT.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
        print(f"{dataset}: parity {report['parity_status']}, performance {report['performance_status']}", flush=True)
    print(REPORT)
    raise SystemExit(report["status"] != "PASS")


if __name__ == "__main__":
    main()
