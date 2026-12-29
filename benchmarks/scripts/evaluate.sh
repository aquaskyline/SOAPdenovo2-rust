#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"

RUN_ID=${RUN_ID:-run1}
QUAST_OUTPUT=${QUAST_OUTPUT:-}

for dataset in ecoli yeast; do
  python3 benchmarks/scripts/verify_inputs.py "$dataset"
  case "$dataset" in
    ecoli)
      reference=benchmarks/data/ecoli/GCF_000005845.2_ASM584v2_genomic.fna.gz
      organism_option=
      ;;
    yeast)
      reference=benchmarks/data/yeast/GCF_000146045.2_R64_genomic.fna.gz
      organism_option=--fungus
      ;;
  esac
  if [[ -n "$QUAST_OUTPUT" ]]; then
    output="${QUAST_OUTPUT}/${dataset}"
  else
    output="benchmarks/results/${dataset}/quast"
  fi
  if [[ -d "$output" && -n $(ls -A "$output") ]]; then
    echo "Refusing non-empty QUAST directory: $output" >&2
    exit 1
  fi
  test -s "benchmarks/results/${dataset}/${RUN_ID}/graph.contig"
  test -s "benchmarks/results/${dataset}/${RUN_ID}/graph.scafSeq"
  benchmarks/tools/venv/bin/python benchmarks/tools/quast-5.3.0/quast.py \
    "benchmarks/results/${dataset}/${RUN_ID}/graph.contig" \
    "benchmarks/results/${dataset}/${RUN_ID}/graph.scafSeq" \
    --labels contigs,scaffolds --reference "$reference" \
    --min-contig 0 --split-scaffolds --no-html --no-plots --threads 24 \
    $organism_option --output-dir "$output" \
    > "benchmarks/results/${dataset}/quast.stdout" 2> "benchmarks/results/${dataset}/quast.stderr"
  test -s "$output/report.tsv"
done
