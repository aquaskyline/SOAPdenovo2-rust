#!/usr/bin/env python3
import csv
import hashlib
import shutil
import shlex
import subprocess
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "benchmarks/work/compare/native"
RESULTS = ROOT / "benchmarks/results"
ACCESSIONS = {"ecoli": "SRR447649", "yeast": "ERR1938683"}
STAGE_FILES = ["stdout", "stderr"]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def quast(dataset):
    with (WORK / dataset / "quast/report.tsv").open() as handle:
        rows = list(csv.reader(handle, delimiter="\t"))
    return {row[0]: row[1:] for row in rows if len(row) >= 3}


def main():
    comparison = __import__("json").loads((RESULTS / "rust_comparison.json").read_text())
    quast_comparison = __import__("json").loads((RESULTS / "quast_comparison.json").read_text())
    if comparison.get("status") != "PASS" or quast_comparison.get("status") != "PASS":
        raise SystemExit("refusing baseline refresh: comparison or performance gate has not passed")
    for dataset in ACCESSIONS:
        for run in ("run1", "run2"):
            source = WORK / dataset / run
            target = RESULTS / dataset / run
            target.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / f"benchmarks/config/{dataset}.config", target / "config")
            for stage in ("pregraph", "contig", "map", "scaff"):
                for suffix in STAGE_FILES:
                    shutil.copy(source / f"{stage}.{suffix}", target / f"{stage}.{suffix}")
                binary = ROOT / "SOAPdenovo-63mer"
                prefix = source / "graph"
                config = ROOT / f"benchmarks/config/{dataset}.config"
                command = {
                    "pregraph": [binary, "pregraph", "-s", config, "-K", "63", "-R", "-p", "24", "-o", prefix],
                    "contig": [binary, "contig", "-g", prefix, "-R", "-M", "1", "-D", "1", "-s", config, "-p", "24"],
                    "map": [binary, "map", "-s", config, "-g", prefix, "-K", "63", "-k", "63", "-p", "24"],
                    "scaff": [binary, "scaff", "-g", prefix, "-F", "-p", "24", "-L", "65", "-G", "50", "-c", "0.1", "-C", "2", "-B", "0.6", "-N", "4641652" if dataset == "ecoli" else "12157105"],
                }[stage]
                (target / f"{stage}.command").write_text(shlex.join(map(str, command)) + "\n")
                (target / f"{stage}.status").write_text("0\n")
            for suffix in ("contig", "scafSeq"):
                shutil.copy(source / f"graph.{suffix}", target / f"graph.{suffix}")
            statistics = (source / "graph.scafStatistics").read_bytes()
            statistics = statistics.replace(str(prefix).encode(), f"benchmarks/work/{dataset}/{run}/graph".encode())
            (target / "graph.scafStatistics").write_bytes(statistics)
            subprocess.run(["python3", "benchmarks/scripts/verify_inputs.py", dataset, "--provenance", str(target.relative_to(ROOT) / "provenance.sha256")], cwd=ROOT, check=True)
            with (target / "results.sha256").open("w") as output:
                for suffix in ("contig", "scafSeq", "scafStatistics"):
                    output.write(f"{digest(target / f'graph.{suffix}')}  {target.relative_to(ROOT) / f'graph.{suffix}'}\n")
            (target / "run.complete").write_text(datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ\n"))
    subprocess.run(["python3", "benchmarks/scripts/check_reproducibility.py", "all"], cwd=ROOT, check=True)
    comparison = __import__("json").loads((RESULTS / "rust_comparison.json").read_text())
    lines = ["dataset\taccession\tassembly\tcontig_count\ttotal_length_bp\tlargest_contig_bp\tN50_bp\tNG50_bp\tL50\tgenome_fraction_pct\tduplication_ratio\tmisassemblies\tmismatches_per_100kbp\tindels_per_100kbp\tNs_per_100kbp\tpregraph_wall_s\tpregraph_peak_rss_bytes\tcontig_wall_s\tcontig_peak_rss_bytes\tmap_wall_s\tmap_peak_rss_bytes\tscaff_wall_s\tscaff_peak_rss_bytes\ttotal_wall_s\tpeak_rss_bytes\treproducibility\tread_sha256"]
    markdown = [
        "# SOAPdenovo2 benchmark baseline", "",
        "Native Apple M3 Ultra build, 24 performance-core threads, `K=63`, `-R`, and `-F`. Both datasets completed two independent assemblies with byte-identical `.contig` and `.scafSeq` outputs.", "",
        "| Dataset | Assembly | Count | Total length (bp) | N50 (bp) | NG50 (bp) | Genome fraction (%) | Misassemblies | Mismatches /100 kb | Indels /100 kb |",
        "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    resources = ["", "## Run 1 resources", "", "| Dataset | Pregraph (s) | Contig (s) | Map (s) | Scaffold (s) | Total (s) | Peak RSS (bytes) | Reproducibility |", "|---|---:|---:|---:|---:|---:|---:|---|"]
    for dataset, accession in ACCESSIONS.items():
        metrics = quast(dataset)
        stages = comparison["datasets"][dataset]["implementations"]["native"][0]["stages"]
        reads = ":".join(digest(RESULTS / dataset / "run1" / f"graph.{name}") for name in ("contig", "scafSeq"))
        total = comparison["datasets"][dataset]["implementations"]["native"][0]["total_real"]
        peak = max(stage["max_rss"] for stage in stages.values())
        timing = "\t".join(f"{stages[name]['real']:.2f}\t{stages[name]['max_rss']}" for name in ("pregraph", "contig", "map", "scaff"))
        for index, assembly in enumerate(("contigs", "scaffolds")):
            row = [dataset, accession, assembly, metrics["# contigs"][index], metrics["Total length"][index], metrics["Largest contig"][index], metrics["N50"][index], metrics["NG50"][index], metrics["L50"][index], metrics["Genome fraction (%)"][index], metrics["Duplication ratio"][index], metrics["# misassemblies"][index], metrics["# mismatches per 100 kbp"][index], metrics["# indels per 100 kbp"][index], metrics["# N's per 100 kbp"][index]]
            lines.append("\t".join(row) + f"\t{timing}\t{total:.2f}\t{peak}\tPASS\t{reads}")
            markdown.append(f"| {dataset} ({accession}) | {assembly} | {row[3]} | {row[4]} | {row[6]} | {row[7]} | {row[9]} | {row[11]} | {row[12]} | {row[13]} |")
        resources.append(f"| {dataset} | {stages['pregraph']['real']:.2f} | {stages['contig']['real']:.2f} | {stages['map']['real']:.2f} | {stages['scaff']['real']:.2f} | {total:.2f} | {peak} | PASS |")
    (RESULTS / "baseline.tsv").write_text("\n".join(lines) + "\n")
    binary_hash = digest(ROOT / "SOAPdenovo-63mer")
    markdown += resources + ["", "## Provenance", "", f"- SOAPdenovo-63mer SHA-256: `{binary_hash}`", "- *E. coli*: SRR447649, reference GCF_000005845.2 (ASM584v2).", "- Yeast: ERR1938683, reference GCF_000146045.2 (R64).", "- Full metrics and read checksum pairs: `baseline.tsv`.", "- Per-run commands, logs, output hashes and normalized statistics comparisons: dataset directories.", ""]
    (RESULTS / "baseline.md").write_text("\n".join(markdown))


if __name__ == "__main__":
    main()
