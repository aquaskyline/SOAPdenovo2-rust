#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"

python3 benchmarks/scripts/download_data.py --tools-only

RUN_ID=${RUN_ID:-run1}
QUAST_OUTPUT=${QUAST_OUTPUT:-}

if [[ -n "$QUAST_OUTPUT" ]]; then
  mkdir -p "$QUAST_OUTPUT"
fi

for dataset in ${DATASETS:-ecoli yeast arabidopsis drosophila}; do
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
    arabidopsis)
      reference=benchmarks/data/arabidopsis/GCF_000001735.4_TAIR10.1_genomic.fna.gz
      organism_option=
      ;;
    drosophila)
      reference=benchmarks/data/drosophila/GCF_000001215.4_Release_6_plus_ISO1_MT_genomic.fna.gz
      organism_option=
      ;;
  esac
  if [[ -n "$QUAST_OUTPUT" ]]; then
    output="${QUAST_OUTPUT}/${dataset}"
    log_prefix="${QUAST_OUTPUT}/${dataset}"
  else
    output="benchmarks/results/${dataset}/quast"
    log_prefix="benchmarks/results/${dataset}/quast"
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
    > "${log_prefix}.stdout" 2> "${log_prefix}.stderr"
  test -s "$output/report.tsv"
done
