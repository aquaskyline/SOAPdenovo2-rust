#!/usr/bin/env python3
import argparse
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
DATASETS = ("ecoli", "yeast", "arabidopsis", "drosophila")
ACCESSIONS = {
    "ecoli": "SRR447649",
    "yeast": "ERR1938683",
    "arabidopsis": "DRR001194",
    "drosophila": "DRR046857",
}
REFERENCES = {
    "ecoli": "GCF_000005845.2 (ASM584v2)",
    "yeast": "GCF_000146045.2 (R64)",
    "arabidopsis": "GCF_000001735.4 (TAIR10.1)",
    "drosophila": "GCF_000001215.4 (Release 6 plus ISO1 MT)",
}


def read_quast(dataset, assembly, quast_root=None):
    directory = RESULTS / dataset / "quast" if quast_root is None else RESULTS / quast_root / dataset
    path = directory / "report.tsv"
    with path.open() as handle:
        rows = list(csv.reader(handle, delimiter="\t"))
    header = rows[0]
    try:
        column = header.index(assembly)
    except ValueError as error:
        raise RuntimeError(f"missing QUAST assembly {assembly} in {path}") from error
    values = {row[0]: row[column] for row in rows[1:] if len(row) > column}
    return {name: values[label] for name, label in METRICS.items()}


def resource_stats(dataset, run_prefix="run"):
    stats = {}
    for stage in STAGES:
        text = (RESULTS / dataset / f"{run_prefix}1" / f"{stage}.stderr").read_text()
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
    parser = argparse.ArgumentParser()
    parser.add_argument("--all-datasets", action="store_true")
    parser.add_argument("--run-prefix", default="run")
    parser.add_argument("--quast-root")
    parser.add_argument("--build-manifest", default="manifest.txt")
    parser.add_argument("--output-stem", default="baseline")
    args = parser.parse_args()
    datasets = DATASETS if args.all_datasets else DATASETS[:2]

    rows = []
    for dataset in datasets:
        reproducibility = json.loads((RESULTS / dataset / "reproducibility.json").read_text())
        if reproducibility["status"] != "PASS":
            raise RuntimeError(f"reproducibility has not passed for {dataset}")
        for assembly in ("contigs", "scaffolds"):
            row = {"dataset": dataset, "accession": ACCESSIONS[dataset], "assembly": assembly}
            row.update(read_quast(dataset, assembly, args.quast_root))
            row.update(resource_stats(dataset, args.run_prefix))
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
    output_tsv = RESULTS / f"{args.output_stem}.tsv"
    output_md = RESULTS / f"{args.output_stem}.md"
    with output_tsv.open("w", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fields, delimiter="\t")
        writer.writeheader()
        writer.writerows(rows)

    lines = [
        "# SOAPdenovo2 benchmark baseline",
        "",
        "Native Apple M3 Ultra build, 24 performance-core threads, `K=63`, `-R`, and `-F`. "
        f"All {len(datasets)} datasets completed two independent assemblies with byte-identical `.contig` and `.scafSeq` outputs.",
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
    for dataset in datasets:
        row = next(item for item in rows if item["dataset"] == dataset)
        lines.append(
            f"| {dataset} | {row['pregraph_wall_s']} | {row['contig_wall_s']} | {row['map_wall_s']} | "
            f"{row['scaff_wall_s']} | {row['total_wall_s']} | {row['peak_rss_bytes']} | {row['reproducibility']} |"
        )
    build = (RESULTS / "build" / args.build_manifest).read_text()
    binary_match = re.search(r"^([0-9a-f]{64})  SOAPdenovo-63mer$", build, re.MULTILINE)
    if binary_match is None:
        binary_match = re.search(r"^binary_63mer_sha256=([0-9a-f]{64})$", build, re.MULTILINE)
    if binary_match is None:
        raise RuntimeError("missing SOAPdenovo-63mer SHA-256 in build manifest")
    binary_sha = binary_match.group(1)
    lines.extend([
        "",
        "## Provenance",
        "",
        f"- SOAPdenovo-63mer SHA-256: `{binary_sha}`",
    ])
    for dataset in datasets:
        lines.append(f"- {dataset}: {ACCESSIONS[dataset]}, reference {REFERENCES[dataset]}.")
    lines.extend([
        f"- Full metrics and read checksum pairs: `{output_tsv.name}`.",
        "- Per-run commands, logs, output hashes and normalized statistics comparisons: dataset directories.",
        "",
    ])
    output_md.write_text("\n".join(lines))
    print(f"wrote {output_tsv}")
    print(f"wrote {output_md}")


if __name__ == "__main__":
    main()
