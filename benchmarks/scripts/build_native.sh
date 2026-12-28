#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"

if [[ -z ${ARCH_FLAGS+x} ]]; then
  if [[ $(uname) == Darwin && $(uname -m) == arm64 ]]; then
    export ARCH_FLAGS=-mcpu=apple-m3
  else
    export ARCH_FLAGS=
  fi
fi

mkdir -p benchmarks/results/build
{
  echo "build_started_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "git_commit=$(git rev-parse HEAD)"
  echo "build_command_1=make clean"
  echo "build_command_2=make -j1"
  echo "OPT_FLAGS=${OPT_FLAGS:--O3 -fomit-frame-pointer -DNDEBUG}"
  echo "ARCH_FLAGS=${ARCH_FLAGS:--mcpu=apple-m3}"
} > benchmarks/results/build/manifest.txt

make clean
make -j1

for binary in SOAPdenovo-63mer SOAPdenovo-127mer SOAPdenovo-fusion; do
  test -x "$binary"
  file "$binary"
done

{
  echo "build_finished_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  clang --version
  clang++ --version
  echo "tracked_source_diff_sha256=$(git diff --binary | shasum -a 256 | awk '{print $1}')"
  echo "build_script_sha256=$(shasum -a 256 benchmarks/scripts/build_native.sh | awk '{print $1}')"
  shasum -a 256 SOAPdenovo-63mer SOAPdenovo-127mer SOAPdenovo-fusion
  file SOAPdenovo-63mer SOAPdenovo-127mer SOAPdenovo-fusion
} >> benchmarks/results/build/manifest.txt

source_files=(
  Makefile standardPregraph/Makefile sparsePregraph/Makefile fusion/Makefile
  standardPregraph/hashFunction.c standardPregraph/loadPreGraph.c
  standardPregraph/localAsm.c standardPregraph/prlReadFillGap.c
  standardPregraph/readseq1by1.c standardPregraph/legacy_bam_compat.c
  standardPregraph/inc/extfunc.h standardPregraph/inc/sam.h standardPregraph/inc/stdinc.h
  sparsePregraph/io_func.cpp sparsePregraph/inc/sam.h sparsePregraph/inc/spinLock.h
  fusion/inc/extfunc.h benchmarks/scripts/build_native.sh
)
{
  echo "source_manifest_sha256:"
  shasum -a 256 "${source_files[@]}"
} >> benchmarks/results/build/manifest.txt
