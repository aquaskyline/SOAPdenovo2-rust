#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"

if [[ $# -ne 2 ]]; then
  echo "Usage: $0 <ecoli|yeast|arabidopsis|drosophila> <run_id>" >&2
  exit 2
fi

DATASET=$1
RUN_ID=$2
case "$DATASET" in
  ecoli)
    GENOME_SIZE=4641652
    ;;
  yeast)
    GENOME_SIZE=12157105
    ;;
  arabidopsis)
    GENOME_SIZE=119668634
    ;;
  drosophila)
    GENOME_SIZE=143706478
    ;;
  *)
    echo "Unknown dataset: $DATASET" >&2
    exit 2
    ;;
esac
if [[ ! "$RUN_ID" =~ ^[A-Za-z0-9._-]+$ ]]; then
  echo "Invalid run ID: $RUN_ID" >&2
  exit 2
fi

CONFIG="benchmarks/config/${DATASET}.config"
WORK="benchmarks/work/${DATASET}/${RUN_ID}"
RESULT="benchmarks/results/${DATASET}/${RUN_ID}"
PREFIX="${WORK}/graph"
BINARY="SOAPdenovo-63mer"

for directory in "$WORK" "$RESULT"; do
  if [[ -d "$directory" && -n $(ls -A "$directory") ]]; then
    echo "Refusing non-empty directory: $directory" >&2
    exit 1
  fi
  mkdir -p "$directory"
done

for input in "$BINARY" "$CONFIG" "benchmarks/data/${DATASET}" "benchmarks/results/build/current-manifest.txt"; do
  test -e "$input"
done
cp "$CONFIG" "$RESULT/config"
python3 benchmarks/scripts/verify_inputs.py "$DATASET" --provenance "$RESULT/provenance.sha256"

run_stage() {
  local stage=$1
  shift
  printf '%q ' "$@" > "$RESULT/${stage}.command"
  printf '\n' >> "$RESULT/${stage}.command"
  if /usr/bin/time -l "$@" > "$RESULT/${stage}.stdout" 2> "$RESULT/${stage}.stderr"; then
    echo 0 > "$RESULT/${stage}.status"
  else
    local status=$?
    echo "$status" > "$RESULT/${stage}.status"
    echo "$stage failed with status $status; see $RESULT/${stage}.stderr" >&2
    exit "$status"
  fi
}

run_stage pregraph ./"$BINARY" pregraph -s "$CONFIG" -K 63 -R -p 24 -o "$PREFIX"
run_stage contig ./"$BINARY" contig -g "$PREFIX" -R -M 1 -D 1 -s "$CONFIG" -p 24
run_stage map ./"$BINARY" map -s "$CONFIG" -g "$PREFIX" -K 63 -k 63 -p 24
run_stage scaff ./"$BINARY" scaff -g "$PREFIX" -F -p 24 -L 65 -G 50 -c 0.1 -C 2 -B 0.6 -N "$GENOME_SIZE"

cp "${PREFIX}.contig" "${PREFIX}.scafSeq" "${PREFIX}.scafStatistics" "$RESULT/"
python3 - "$RESULT/graph.contig" "$RESULT/graph.scafSeq" <<'PY'
import sys
from pathlib import Path
sys.path.insert(0, str(Path("benchmarks/scripts").resolve()))
from verify_inputs import valid_fasta
for value in sys.argv[1:]:
    if not valid_fasta(Path(value)):
        raise SystemExit(f"invalid or empty FASTA: {value}")
PY
shasum -a 256 "$RESULT/graph.contig" "$RESULT/graph.scafSeq" "$RESULT/graph.scafStatistics" > "$RESULT/results.sha256"
date -u +%Y-%m-%dT%H:%M:%SZ > "$RESULT/run.complete"
echo "Completed $DATASET $RUN_ID"
