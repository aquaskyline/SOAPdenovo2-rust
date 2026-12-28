#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"

bash benchmarks/scripts/run_assembly.sh ecoli run1
bash benchmarks/scripts/run_assembly.sh ecoli run2
bash benchmarks/scripts/run_assembly.sh yeast run1
bash benchmarks/scripts/run_assembly.sh yeast run2
python3 benchmarks/scripts/check_reproducibility.py all
