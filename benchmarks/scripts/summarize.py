#!/usr/bin/env python3
import csv
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RESULTS = ROOT / "benchmarks/results"
STAGES = ("pregraph", "contig", "map", "scaff")
METRICS = {
    "contig_count": "# contigs",
    "total_length_bp": "Total length",
    "largest_contig_bp": "Largest contig",
    "N50_bp": "N50",
    "NG50_bp": "NG50",
    "L50": "L50",
    "genome_fraction_pct": "Genome fraction (%)",
    "duplication_ratio": "Duplication ratio",
    "misassemblies": "# misassemblies",
    "mismatches_per_100kbp": "# mismatches per 100 kbp",
    "indels_per_100kbp": "# indels per 100 kbp",
    "Ns_per_100kbp": "# N's per 100 kbp",
}
ACCESSIONS = {"ecoli": "SRR447649", "yeast": "ERR1938683"}


def read_quast(dataset, assembly):
    path = RESULTS / dataset / "quast/report.tsv"
    with path.open() as handle:
        rows = list(csv.reader(handle, delimiter="\t"))
    header = rows[0]
    try:
        column = header.index(assembly)
    except ValueError as error:
        raise RuntimeError(f"missing QUAST assembly {assembly} in {path}") from error
    values = {row[0]: row[column] for row in rows[1:] if len(row) > column}
    return {name: values[label] for name, label in METRICS.items()}


def resource_stats(dataset):
    stats = {}
    for stage in STAGES:
        text = (RESULTS / dataset / "run1" / f"{stage}.stderr").read_text()
        wall = re.search(r"([\d.]+)\s+real", text)
        rss = re.search(r"(\d+)\s+maximum resident set size", text)
        if not wall or not rss:
            raise RuntimeError(f"missing time/RSS data for {dataset} {stage}")
        stats[f"{stage}_wall_s"] = wall.group(1)
        stats[f"{stage}_peak_rss_bytes"] = rss.group(1)
    stats["total_wall_s"] = f"{sum(float(stats[f'{stage}_wall_s']) for stage in STAGES):.2f}"
    stats["peak_rss_bytes"] = str(max(int(stats[f"{stage}_peak_rss_bytes"]) for stage in STAGES))
    return stats


def input_hashes(dataset):
    with (RESULTS / "data/manifest.tsv").open() as handle:
        rows = csv.DictReader(handle, delimiter="\t")
        return ":".join(row["sha256"] for row in rows if row["kind"] == "fastq" and row["dataset"] == dataset)


def main():
    rows = []
    for dataset in ("ecoli", "yeast"):
        reproducibility = json.loads((RESULTS / dataset / "reproducibility.json").read_text())
        if reproducibility["status"] != "PASS":
            raise RuntimeError(f"reproducibility has not passed for {dataset}")
        for assembly in ("contigs", "scaffolds"):
            row = {"dataset": dataset, "accession": ACCESSIONS[dataset], "assembly": assembly}
            row.update(read_quast(dataset, assembly))
            row.update(resource_stats(dataset))
            row["reproducibility"] = "PASS"
            row["read_sha256"] = input_hashes(dataset)
            rows.append(row)
    fields = ["dataset", "accession", "assembly", *METRICS, *STAGES]
    fields = [field for field in fields if field not in STAGES]
    resource_fields = []
    for stage in STAGES:
        resource_fields.extend((f"{stage}_wall_s", f"{stage}_peak_rss_bytes"))
    fields = ["dataset", "accession", "assembly", *METRICS, *resource_fields,
              "total_wall_s", "peak_rss_bytes", "reproducibility", "read_sha256"]
    with (RESULTS / "baseline.tsv").open("w", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fields, delimiter="\t")
        writer.writeheader()
        writer.writerows(rows)

    lines = [
        "# SOAPdenovo2 benchmark baseline",
        "",
        "Native Apple M3 Ultra build, 24 performance-core threads, `K=63`, `-R`, and `-F`. "
        "Both datasets completed two independent assemblies with byte-identical `.contig` and `.scafSeq` outputs.",
        "",
        "| Dataset | Assembly | Count | Total length (bp) | N50 (bp) | NG50 (bp) | Genome fraction (%) | Misassemblies | Mismatches /100 kb | Indels /100 kb |",
        "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for row in rows:
        lines.append(
            f"| {row['dataset']} ({row['accession']}) | {row['assembly']} | {row['contig_count']} | "
            f"{row['total_length_bp']} | {row['N50_bp']} | {row['NG50_bp']} | {row['genome_fraction_pct']} | "
            f"{row['misassemblies']} | {row['mismatches_per_100kbp']} | {row['indels_per_100kbp']} |"
        )
    lines.extend([
        "",
        "## Run 1 resources",
        "",
        "| Dataset | Pregraph (s) | Contig (s) | Map (s) | Scaffold (s) | Total (s) | Peak RSS (bytes) | Reproducibility |",
        "|---|---:|---:|---:|---:|---:|---:|---|",
    ])
    for dataset in ("ecoli", "yeast"):
        row = next(item for item in rows if item["dataset"] == dataset)
        lines.append(
            f"| {dataset} | {row['pregraph_wall_s']} | {row['contig_wall_s']} | {row['map_wall_s']} | "
            f"{row['scaff_wall_s']} | {row['total_wall_s']} | {row['peak_rss_bytes']} | {row['reproducibility']} |"
        )
    build = (RESULTS / "build/manifest.txt").read_text()
    binary_sha = re.search(r"^([0-9a-f]{64})  SOAPdenovo-63mer$", build, re.MULTILINE).group(1)
    lines.extend([
        "",
        "## Provenance",
        "",
        f"- SOAPdenovo-63mer SHA-256: `{binary_sha}`",
        "- *E. coli*: SRR447649, reference GCF_000005845.2 (ASM584v2).",
        "- Yeast: ERR1938683, reference GCF_000146045.2 (R64).",
        "- Full metrics and read checksum pairs: `baseline.tsv`.",
        "- Per-run commands, logs, output hashes and normalized statistics comparisons: dataset directories.",
        "",
    ])
    (RESULTS / "baseline.md").write_text("\n".join(lines))
    print(f"wrote {RESULTS / 'baseline.tsv'}")
    print(f"wrote {RESULTS / 'baseline.md'}")


if __name__ == "__main__":
    main()
