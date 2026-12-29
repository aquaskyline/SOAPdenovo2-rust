# SOAPdenovo2 Rust: installation, usage, implementation, and benchmarks

## Overview

The `soapdenovo2-rust` branch provides Rust implementations of:

- `SOAPdenovo-63mer`: the standard pipeline for k-mers up to 63 bases.
- `SOAPdenovo-127mer`: the standard pipeline for k-mers up to 127 bases.
- `SOAPdenovo-fusion`: contig preparation, mapping, scaffolding, and related fusion operations.

The command-line interface, graph formats, assembly stages, and assembly output are compatible with the original C/C++ implementation. Historical native comparisons serve as the compatibility oracle.

**The Rust and native implementations produce byte-identical assembly output on the pinned benchmarks.** This includes the contig and scaffold FASTA files, graph artifacts, repeat information, and QUAST reports. Two independent runs of each implementation also produce identical output. Only run-specific path text in `graph.scafStatistics` is normalized during comparisons.

## Requirements

The validated local configuration is:

- macOS on Apple Silicon, specifically an Apple M3 Ultra with 24 performance-core workers.
- Rust/Cargo 1.100.1.
- `pkg-config`.
- HTSlib 1.25 and zlib, discovered through `pkg-config`.
- Python 3 for benchmark and manifest scripts.
- `gzip` for compressed input.
- No C/C++ toolchain is required to build the current implementation.
- `curl` for benchmark downloads, plus `make` and a C compiler when rebuilding QUAST's bundled minimap2.
- SRA Toolkit 3.4.1 is optional and used only for SRA-based reconstruction of the large reads.

Debian Bookworm Linux is also validated on ARM64 and AMD64 with Rust/Cargo 1.100.1 and HTSlib 1.16. Linux uses the platform `stderr`, `stdout`, and `errno` symbols and matches native SSE4.2 CRC32C behavior on AMD64.

The build uses `RUSTC_BOOTSTRAP=1` because the compatibility-first generated sources contain feature attributes. Normal use does not require C2Rust: the generated Rust sources are committed.

The ARM64 implementation uses the `crc32x` instruction when available. Other targets use the legacy table implementation. Direct-word hashing is enabled only for little-endian AArch64 targets with CRC support.

## Install

Clone the repository and select the Rust branch:

```sh
git clone <repository-url> SOAPdenovo2
cd SOAPdenovo2
git checkout soapdenovo2-rust
```

Build all three executables:

```sh
make
```

This creates:

```text
SOAPdenovo-63mer
SOAPdenovo-127mer
SOAPdenovo-fusion
```

Run the test suite:

```sh
make test
```

The tests cover:

- Sparse k-mer extraction and canonicalization in both word sizes.
- Sparse graph compaction in both word sizes.
- Seven-bit coverage and overlong-path boundary behavior.
- ARM64 CRC output against the legacy table implementation.
- Twelve Python regression tests covering dataset selection, reference verification, QUAST modes and bootstrap, partial-installation repair, evaluation ordering, fixture completeness, and four-dataset report generation.

The `all`, `test`, and `clean` targets are phony, so the existing `rust/` source directory does not suppress execution. To remove build products and copied executables:

```sh
make clean
```

The current build manifest is written to `benchmarks/results/build/current-manifest.txt` and records:

- Source revision and source dirty state.
- Rust and Cargo versions.
- Full build flags.
- HTSlib version and resolved library directory.
- Binary SHA-256 hashes.
- Linked system libraries.

The Rust executables do not link legacy SOAPdenovo C/C++ object files. They link permitted system libraries such as HTSlib, zlib, and the platform C runtime.

## Basic usage

The commands and options match native SOAPdenovo2. Use `SOAPdenovo-127mer` when the selected k-mer is larger than 63; otherwise, use `SOAPdenovo-63mer` or `SOAPdenovo-fusion` as appropriate.

### Complete assembly

```sh
./SOAPdenovo-63mer all \
  -s reads.config \
  -K 63 \
  -R \
  -F \
  -p 24 \
  -o results/graph \
  > results/ass.log 2> results/ass.err
```

Important outputs include:

- `results/graph.contig`: assembled contigs.
- `results/graph.scafSeq`: assembled scaffolds.
- `results/graph.scafStatistics`: assembly statistics.
- `results/graph.edge.gz`, `graph.vertex`, `graph.preArc`, `graph.Arc`, `graph.links`, and other graph intermediates used by later stages.

Create the output directory before running. Use a fresh graph prefix for independent comparisons.

### Individual stages

```sh
./SOAPdenovo-63mer pregraph \
  -s reads.config -K 63 -R -p 24 -o results/graph

./SOAPdenovo-63mer contig \
  -g results/graph -R -M 1 -D 1 -s reads.config -p 24

./SOAPdenovo-63mer map \
  -s reads.config -g results/graph -K 63 -k 63 -p 24

./SOAPdenovo-63mer scaff \
  -g results/graph -F -p 24 -L 65 -G 50 \
  -c 0.1 -C 2 -B 0.6 -N 4641652
```

Remove a generated `results/graph.links` before deliberately rerunning scaffolding from the same prefix. A fresh prefix is preferred for reproducibility checks.

### 127-mer assembly

Use the 127-mer executable for k-mers larger than 63:

```sh
./SOAPdenovo-127mer all \
  -s reads.config -K 127 -R -F -p 24 -o results/graph127
```

### Sparse pregraph

```sh
./SOAPdenovo-63mer sparse_pregraph \
  -s reads.config \
  -K 63 \
  -z 4641652 \
  -g 15 \
  -d 1 \
  -e 1 \
  -R \
  -r 0 \
  -p 24 \
  -o results/sparse-graph
```

Sparse options include:

- `-z`: estimated genome size, required.
- `-g`: sparse k-mer edge spacing, up to 25.
- `-d`: k-mer coverage threshold.
- `-e`: k-mer-edge coverage threshold.
- `-R`: write repeat-resolution information.
- `-r`: run mode 0 through 4.
- `-p`: worker count for deterministic parallel read/k-mer preparation and pre-arc analysis.

The ordered merge preserves artifact contents across worker counts. Sparse run modes support building the graph, reloading it, constructing edges, and constructing pre-arcs independently.

Sparse FASTA, FASTQ, gzip, and BAM inputs are supported. Pointer-bearing sparse cache files are tested through native/Rust cache reload behavior because process addresses cannot be reproducible bytes. The meaningful graph and assembly outputs are compared byte-for-byte.

### Fusion

Prepare an existing contig FASTA:

```sh
./SOAPdenovo-fusion \
  -D -K 63 -s reads.config -c assembly.contig \
  -g results/fusion-graph -p 24
```

Map reads and scaffold:

```sh
./SOAPdenovo-fusion -M -s reads.config -g results/fusion-graph -p 24
./SOAPdenovo-fusion -S -s reads.config -g results/fusion-graph -p 24
```

Fusion prepare/map/scaffolding output has also been checked for byte identity. The zero-initialized contig buffers make terminal FASTA output deterministic across native reruns.

## Read configuration

The assembler accepts FASTA, FASTQ, and BAM. A minimal paired-end configuration is:

```text
max_rd_len=101

[LIB]
avg_ins=320
reverse_seq=0
asm_flags=3
rank=1
pair_num_cutoff=3
map_len=32
q1=data/sample_R1.fastq.gz
q2=data/sample_R2.fastq.gz
```

Use `f`, `f1`, and `f2` for FASTA, `q`, `q1`, and `q2` for FASTQ, and `b` for BAM. Use `p` for paired reads within one FASTA file.

`asm_flags` values are:

- `1`: contig assembly only.
- `2`: scaffold assembly only.
- `3`: contig and scaffold assembly.
- `4`: gap closure only.

The original `README.md` and `example.config` document additional library fields and command options.

## How the Rust implementation was generated

### Compatibility-first translation

The original C modules were translated with C2Rust 0.22.1 into unsafe Rust that preserves:

- Structure layouts and bitfields.
- Packed k-mer representations.
- Integer widths, wrapping arithmetic, and floating-point calculations.
- Hash-table traversal and insertion order.
- Graph serialization order.
- Existing command-line behavior.

Compilation databases with absolute source paths were generated during translation so C2Rust received the intended feature definitions. `MER63`, `MER127`, and fusion inputs were handled separately. Those translation inputs are not build dependencies.

The translated sources are checked in. C2Rust is a development tool, not an installation dependency.

### 127-mer implementation

C2Rust could not process the GNU `case x ... y` switch ranges in `standardPregraph/kmer.c`; it terminated with `Rust cannot catch foreign exceptions`. A development-time preprocessing script expanded those ranges into ordinary conditional blocks before translation. The 127-mer k-mer module was then completed directly in Rust, including:

- Four-limb packed k-mers.
- Forward and reverse traversal.
- Canonical reverse complements.
- Masks and shifts, including a zero-distance shift guard.
- Native gzip formatting.

The reverse operation was validated against native packed-word probes and then against full *E. coli* pregraph output.

### Sparse pregraph

The sparse implementation is C++, so it required a separate Rust port rather than direct C2Rust translation. It includes:

- Native packed-read extraction.
- Murmur hashing and canonical k-mers.
- Graph construction and cleanup.
- Tip removal and edge compaction.
- Pre-arc generation and repeat paths.
- Native graph-cache reloads.
- FASTA, FASTQ, gzip, and modern HTSlib BAM input.
- Deterministic worker-count support.

Seven-bit edge coverage and overlong repeat-path behavior match the native implementation.

### Platform and correctness compatibility

The implementation also addresses behavior needed for a correct native/Rust comparison:

- macOS AIO fallback reads accumulate complete pipe buffers.
- HTSlib BAM headers, record ownership, formatting, and EOF handling match the installed library ABI.
- Long pre-arc records use an enlarged buffer.
- Zero-distance k-mer shifts return before evaluating an invalid 64-bit shift.
- Gap workers use 64 MiB stacks to prevent deep local graph recursion from overflowing the default pthread stack.
- Gap filling is serialized to preserve deterministic output.
- Worker signals use acquire/release atomic operations.
- Negative contig indexes are rejected before array access.
- Path marker updates modify the actual bitfield rather than a temporary value.
- Fusion packed-contig buffers are zero-initialized to prevent nondeterministic terminal bases.

The corrected native implementation is the comparison oracle. The old native zero-distance shift behavior was optimization-dependent and could not serve as a reliable oracle.

## Optimization work

Release builds use `target-cpu=native` and link-time optimization: full LTO for standard 63-mer and thin LTO for standard 127-mer and fusion.

Measured optimizations include:

- Two ARM64 `crc32x` operations per 63-mer k-mer instead of sixteen byte-table iterations. The legacy table uses the IEEE CRC32 polynomial despite its historical CRC32C naming.
- Visualization-only scaffold allocations restricted to the `visual` path.
- Lazy fallback read buffers, avoiding unnecessary heap allocation on active input paths.
- Local hash-table pointers and direct packed-word comparisons.
- Direct whitespace-delimited read-name copying instead of `sscanf` for every record.
- Architecture-specific fallbacks for unsupported CRC targets and non-little-endian targets.

All optimizations are gated by graph-artifact parity. Proposed changes that were slower or changed ordering were reverted.

## Byte-identity evidence

### Datasets and parameters

The pinned datasets are:

| Organism | Reads | Reference |
|---|---|---|
| *E. coli* | SRR447649 | GCF_000005845.2, ASM584v2 |
| Yeast | ERR1938683 | GCF_000146045.2, R64 |
| Arabidopsis | DRR001194 | GCF_000001735.4, TAIR10.1 |
| Drosophila | DRR046857 | GCF_000001215.4, Release 6 plus ISO1 MT |

All four use `K=63`, `-R`, `-F`, and 24 workers. The standard pipeline is `pregraph`, `contig`, `map`, and `scaff`. The current benchmark runs two independent replicates per organism.

For all four organisms, 23 graph artifacts are compared between native and Rust, and replicates are compared within each implementation. `graph.scafStatistics` differs only in the embedded graph prefix, which is normalized using the methodology recorded in `benchmarks/results/rust_comparison.json`.

### FASTA hashes

Native and Rust produce these identical SHA-256 values:

| Dataset | `graph.contig` | `graph.scafSeq` |
|---|---|---|
| *E. coli* | `e09c1b4c878bb7db1f272377fe401385a83b1740681968a9daebd823e126a9c4` | `e2da9a191b925fc116df62757cd98612ba8114a46d278867ad7142f64cd184cf` |
| Yeast | `afca94b89d7e915dd017e5e47135e1dd67f7bf70847df29406124dbb59780243` | `73f04a3e195a73a64066f37822333037b4d463948d03d864cf117fb0a11338e3` |
| Arabidopsis | `9d67d30febafccfc7c08fe2564a20645f87051666c5b7e865df05c85f1d18a2d` | `974373b509ccd8297ed0c3bf3daf54c84ba99960ae920d08dbfa31938e8a3a54` |
| Drosophila | `340eea3a0e6fde230c2e04ba56407969bcb26ed6150de7de0d9e0b65a7e28020` | `2a5b999ad254c5378b995ed8d7a37c7001f46fe83100e3c59ca5007aa81f3763` |

These hashes are the same for native and Rust, and the corresponding replicates are byte-identical.

### QUAST identity

The QUAST `report.tsv` files are also byte-identical between native and Rust:

| Dataset | Shared QUAST report SHA-256 |
|---|---|
| *E. coli* | `05666872b4cac1d2d9c8cd737ec065c0620aa47cb5eeb1f64b4d73c8153a2c96` |
| Yeast | `db144b384c65955aa6524f815060c29f35b06a74f9dd905cd40011bf2c1d7601` |

### Assembly metrics

| Dataset | Assembly | Count | Total length (bp) | N50 (bp) | NG50 (bp) | Genome fraction (%) | Misassemblies | Mismatches /100 kb | Indels /100 kb |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| *E. coli* | Contigs | 931 | 4,615,200 | 18,655 | 18,655 | 98.560 | 1 | 4.16 | 0.09 |
| *E. coli* | Scaffolds | 349 | 4,636,464 | 73,225 | 73,225 | 98.469 | 2 | 6.56 | 8.92 |
| Yeast | Contigs | 22,543 | 13,500,796 | 9,220 | 10,702 | 97.033 | 1 | 47.16 | 14.19 |
| Yeast | Scaffolds | 9,538 | 12,730,752 | 161,798 | 176,863 | 96.398 | 2 | 44.33 | 15.71 |
| Arabidopsis | Contigs | 621,523 | 162,726,914 | 6,110 | 10,744 | 98.417 | 35 | 85.97 | 9.56 |
| Arabidopsis | Scaffolds | 136,575 | 133,525,599 | 36,827 | 43,579 | 97.237 | 183 | 70.64 | 27.06 |
| Drosophila | Contigs | 960,793 | 220,002,268 | 415 | 1,318 | 92.258 | 801 | 487.39 | 94.63 |
| Drosophila | Scaffolds | 376,606 | 188,169,992 | 1,741 | 4,678 | 90.152 | 1,274 | 514.10 | 128.03 |

### Runtime results

The accepted runtimes are measured sequentially with `/usr/bin/time -l` and 24 workers. Run 1 is the acceptance run used by the benchmark gate.

| Dataset | Run | Native C/C++ | Rust |
|---|---|---:|---:|
| *E. coli* | Run 1 | 25.71 s | **24.31 s** |
| *E. coli* | Run 2 | 25.36 s | **24.30 s** |
| Yeast | Run 1 | 54.20 s | **50.90 s** |
| Yeast | Run 2 | 53.51 s | **50.01 s** |
| Drosophila | Differential | 2,157.55 s | **1,850.99 s** |

Rust is faster than native in every accepted run. Run 1 also meets the absolute limits of 25.49 seconds for *E. coli* and 57.55 seconds for yeast.

Current Rust run 1 totals are 24.54 seconds for *E. coli*, 53.39 seconds for yeast, 1,524.63 seconds for Arabidopsis, and 1,665.35 seconds for Drosophila. All four run pairs passed byte-identity checks.

Stage times for run 1:

| Dataset | Stage | Native C/C++ | Rust |
|---|---|---:|---:|
| *E. coli* | Pregraph | 16.77 s | 16.19 s |
|  | Contig | 0.27 s | 0.19 s |
|  | Map | 6.36 s | 6.46 s |
|  | Scaffold | 2.31 s | 1.47 s |
|  | **Total** | **25.71 s** | **24.31 s** |
| Yeast | Pregraph | 32.18 s | 29.02 s |
|  | Contig | 2.04 s | 1.91 s |
|  | Map | 14.56 s | 15.18 s |
|  | Scaffold | 5.42 s | 4.79 s |
|  | **Total** | **54.20 s** | **50.90 s** |

The final report records `parity_status=PASS`, `performance_status=PASS`, and overall `status=PASS`.

## Reproduce the benchmarks

Use a clean source tree and the pinned input files. Build the current executables, then run:

```sh
make
make test
python3 benchmarks/scripts/download_data.py
RUN_ID_PREFIX=current bash benchmarks/scripts/run_benchmarks.sh
RUN_ID=current1 QUAST_OUTPUT=benchmarks/results/current-quast bash benchmarks/scripts/evaluate.sh
python3 benchmarks/scripts/summarize.py --all-datasets --run-prefix current \
  --quast-root current-quast --build-manifest current-manifest.txt \
  --output-stem current-baseline
```

`evaluate.sh` automatically runs `python3 benchmarks/scripts/download_data.py --tools-only` to restore excluded third-party tools without processing genome reads. A complete QUAST installation skips archive download; completeness requires `quast.py` and `quast_libs/minimap2/Makefile`. Incomplete installations are replaced from the verified archive using staged extraction. Existing Python and minimap2 installations are reused, while missing components are installed or rebuilt.

See `benchmarks/README.md` for immutable S3 SRA object URLs and MD5 checksums, exact `fastq-dump` definition lines, and the gzip OS-byte normalization required to reproduce ENA's large FASTQ files byte-for-byte.

The benchmark runner:

1. Verifies binary/config/input hashes and requires a current build manifest.
2. Runs two fresh replicates per organism.
3. Compares artifacts between replicates.
4. Records runtimes and peak resident memory.
5. Checks reproducibility and evaluates the assemblies with QUAST.

Historical native/Rust comparison reports and the methodology that produced them are preserved in `benchmarks/results/rust_comparison.json` and `benchmarks/results/quast_comparison.json`.

Outputs include:

- `benchmarks/results/rust_comparison.json`: artifact, replicate, runtime, and provenance results.
- `benchmarks/results/quast_comparison.json`: QUAST identity results.
- `benchmarks/results/baseline.md` and `baseline.tsv`: corrected historical baseline and metrics.
- `benchmarks/results/current-baseline.md` and `current-baseline.tsv`: fresh four-dataset summaries generated by `summarize.py`.
- `benchmarks/results/linux_comparison.json`: Linux ARM64/AMD64 compatibility evidence.
- `benchmarks/results/build/current-manifest.txt`: current Rust build provenance.
- `benchmarks/results/compatibility_cases.json`: additional original/Rust compatibility evidence.

## Additional original/Rust compatibility cases

Two additional cases were run against the detached historical C/C++ build at revision `99e28f4` and the current Rust build:

1. A 100-read paired-end full assembly using `SOAPdenovo-127mer`, with 23 byte-identical graph artifacts.
2. Sparse pregraph using BAM input followed by native cache reload, with 8 byte-identical meaningful artifacts.

Reproduce them with:

```sh
git worktree add .worktrees/oracle 99e28f4
git -C .worktrees/oracle apply benchmarks/patches/oracle-gap-stack.patch
make -C .worktrees/oracle -j1 ARCH_FLAGS=-mcpu=apple-m3
make
python3 benchmarks/scripts/check_compatibility_cases.py
```

Set `ORACLE_ROOT` to point to an existing historical build at a different location. The result is `benchmarks/results/compatibility_cases.json`, with a SHA-256 value for every compared file.

Full Arabidopsis and Drosophila differential assemblies use:

```sh
python3 benchmarks/scripts/check_compatibility_cases.py --datasets arabidopsis drosophila
```

Both completed with 23 byte-identical artifacts each. Drosophila took 2,157.55 seconds with the native oracle and 1,850.99 seconds with Rust; Arabidopsis required resuming its gap stage after the stack-capacity diagnosis recorded in `benchmarks/results/compatibility_cases.json`.

The preserved native baseline can be checked independently without substituting the current Rust binary's hash:

```sh
python3 benchmarks/scripts/check_reproducibility.py all --historical
```

To check a FASTA pair manually:

```sh
cmp benchmarks/work/compatibility/all_127mer/oracle/graph.contig \
     benchmarks/work/compatibility/all_127mer/rust/graph.contig

cmp benchmarks/work/compatibility/all_127mer/oracle/graph.scafSeq \
     benchmarks/work/compatibility/all_127mer/rust/graph.scafSeq
```

`cmp` produces no output and exits successfully for identical files.

## Linux Docker validation

The `rust:1.100-bookworm` environment with Debian HTSlib 1.16 passed `make test` on Linux ARM64 and AMD64. Within each platform, original C/C++ and Rust assemblies matched all 23 graph artifacts for both E. coli and yeast. AMD64 also matched all 23 artifacts in the 127-mer case. Rust sparse BAM build and reload matched the eight established sparse artifacts; only the gzip header OS byte was normalized for the cross-platform gzip comparison.

Evidence is stored in `benchmarks/results/linux_comparison.json`. To run the build and unit tests in Docker:

```sh
docker build --platform linux/arm64 -t soapdenovo-linux-test - <<'EOF'
FROM rust:1.100-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
    libhts-dev pkg-config zlib1g-dev python3 make git \
    && rm -rf /var/lib/apt/lists/*
EOF

docker run --rm --platform linux/arm64 \
  -v "$PWD:/workspace" -w /workspace \
  soapdenovo-linux-test bash -c 'make clean && make test'
```

Use `--platform linux/amd64` for the AMD64 build. Run `make clean && make test` on macOS afterward to restore native executables when using a shared source-tree mount.

## Troubleshooting

### `pkg-config` cannot find HTSlib

Install HTSlib and ensure its `.pc` file is visible to `pkg-config`. Adjust `PKG_CONFIG_PATH` or `PKG_CONFIG_LIBDIR` for a nonstandard installation. The build scripts rerun when these variables change.

### Feature attributes are rejected

Use the provided targets or set:

```sh
export RUSTC_BOOTSTRAP=1
```

### Manifest revision or binary-hash mismatch

Rebuild the executables at the intended revision:

```sh
make
```

The build manifest records the source revision, source dirty state, and binary hashes needed to compare the resulting artifacts with historical evidence.

### Unexpected graph differences

Use a fresh result prefix and remove stale `.links` before rerunning scaffolding. Compare the first differing artifact, not only the final FASTA. The comparison report lists each artifact and its hash.

### Build products need removal

```sh
make clean
```

This removes Cargo build outputs and copied Rust executables while preserving sources and benchmark evidence.

## License

SOAPdenovo2 is distributed under the GNU General Public License version 3. See `LICENSE` and the original source headers. C2Rust is a translation tool; the generated implementation and compatibility changes remain within the SOAPdenovo2 project.
