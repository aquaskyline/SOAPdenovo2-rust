#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"

RUN_ID_PREFIX=${RUN_ID_PREFIX:-run}

bash benchmarks/scripts/run_assembly.sh ecoli "${RUN_ID_PREFIX}1"
bash benchmarks/scripts/run_assembly.sh ecoli "${RUN_ID_PREFIX}2"
bash benchmarks/scripts/run_assembly.sh yeast "${RUN_ID_PREFIX}1"
bash benchmarks/scripts/run_assembly.sh yeast "${RUN_ID_PREFIX}2"
bash benchmarks/scripts/run_assembly.sh arabidopsis "${RUN_ID_PREFIX}1"
bash benchmarks/scripts/run_assembly.sh arabidopsis "${RUN_ID_PREFIX}2"
bash benchmarks/scripts/run_assembly.sh drosophila "${RUN_ID_PREFIX}1"
bash benchmarks/scripts/run_assembly.sh drosophila "${RUN_ID_PREFIX}2"
python3 benchmarks/scripts/check_reproducibility.py all --run-prefix "$RUN_ID_PREFIX"
