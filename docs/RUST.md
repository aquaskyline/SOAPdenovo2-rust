# SOAPdenovo2 Rust: installation, usage, implementation, and benchmarks

## Overview

The `soapdenovo2-rust` branch provides Rust implementations of:

- `SOAPdenovo-rust-63mer`: the standard pipeline for k-mers up to 63 bases.
- `SOAPdenovo-rust-127mer`: the standard pipeline for k-mers up to 127 bases.
- `SOAPdenovo-rust-fusion`: contig preparation, mapping, scaffolding, and related fusion operations.

The command-line interface, graph formats, assembly stages, and assembly output are compatible with the original C/C++ implementation. The original programs remain available as the compatibility oracle.

**The Rust and native implementations produce byte-identical assembly output on the pinned benchmarks.** This includes the contig and scaffold FASTA files, graph artifacts, repeat information, and QUAST reports. Two independent runs of each implementation also produce identical output. Only run-specific path text in `graph.scafStatistics` is normalized during comparisons.

## Requirements

The validated local configuration is:

- macOS on Apple Silicon, specifically an Apple M3 Ultra with 24 performance-core workers.
- Rust/Cargo 1.100.1.
- `pkg-config`.
- HTSlib 1.25 and zlib, discovered through `pkg-config`.
- Python 3 for benchmark and manifest scripts.
- `gzip` for compressed input.
- A C/C++ toolchain only if the native oracle must also be rebuilt.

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
make rust
```

This creates:

```text
SOAPdenovo-rust-63mer
SOAPdenovo-rust-127mer
SOAPdenovo-rust-fusion
```

Run the test suite:

```sh
make rust-test
```

The tests cover:

- Sparse k-mer extraction and canonicalization in both word sizes.
- Sparse graph compaction in both word sizes.
- Seven-bit coverage and overlong-path boundary behavior.
- ARM64 CRC output against the legacy table implementation.

The `rust`, `rust-test`, and `rust-clean` targets are phony, so the existing `rust/` source directory does not suppress execution. To remove Rust build products and copied executables:

```sh
make rust-clean
```

To build the native oracle as well:

```sh
bash benchmarks/scripts/build_native.sh
```

The native script selects `apple-m3` on this machine and retains the native manifest in `benchmarks/results/build/manifest.txt`. The Rust manifest is written to `benchmarks/results/build/rust-manifest.txt` and records:

- Source revision and source dirty state.
- Rust and Cargo versions.
- Full build flags.
- HTSlib version and resolved library directory.
- Binary SHA-256 hashes.
- Linked system libraries.

The Rust executables do not link legacy SOAPdenovo C/C++ object files. They link permitted system libraries such as HTSlib, zlib, and the platform C runtime.

## Basic usage

The commands and options match native SOAPdenovo2. Replace the native executable name with the Rust executable appropriate for the chosen k-mer range.

### Complete assembly

```sh
./SOAPdenovo-rust-63mer all \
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
./SOAPdenovo-rust-63mer pregraph \
  -s reads.config -K 63 -R -p 24 -o results/graph

./SOAPdenovo-rust-63mer contig \
  -g results/graph -R -M 1 -D 1 -s reads.config -p 24

./SOAPdenovo-rust-63mer map \
  -s reads.config -g results/graph -K 63 -k 63 -p 24

./SOAPdenovo-rust-63mer scaff \
  -g results/graph -F -p 24 -L 65 -G 50 \
  -c 0.1 -C 2 -B 0.6 -N 4641652
```

Remove a generated `results/graph.links` before deliberately rerunning scaffolding from the same prefix. A fresh prefix is preferred for reproducibility checks.

### 127-mer assembly

Use the 127-mer executable for k-mers larger than 63:

```sh
./SOAPdenovo-rust-127mer all \
  -s reads.config -K 127 -R -F -p 24 -o results/graph127
```

### Sparse pregraph

```sh
./SOAPdenovo-rust-63mer sparse_pregraph \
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
./SOAPdenovo-rust-fusion \
  -D -K 63 -s reads.config -c assembly.contig \
  -g results/fusion-graph -p 24
```

Map reads and scaffold:

```sh
./SOAPdenovo-rust-fusion -M -s reads.config -g results/fusion-graph -p 24
./SOAPdenovo-rust-fusion -S -s reads.config -g results/fusion-graph -p 24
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

Compilation databases are generated by `benchmarks/scripts/generate_compile_commands.py`. Absolute source paths are used so C2Rust receives the intended feature definitions. `MER63`, `MER127`, and fusion inputs are handled separately.

The translated sources are checked in. C2Rust is a development tool, not an installation dependency.

### 127-mer implementation

C2Rust could not process the GNU `case x ... y` switch ranges in `standardPregraph/kmer.c`; it terminated with `Rust cannot catch foreign exceptions`. `rust/prepare_mer127.py` expands those ranges into ordinary conditional blocks before translation. The 127-mer k-mer module was then completed directly in Rust, including:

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

Both use `K=63`, `-R`, `-F`, and 24 workers. The standard pipeline is `pregraph`, `contig`, `map`, and `scaff`, followed by two independent replicates per implementation.

For each organism, 23 graph artifacts are compared between native and Rust. Replicates are compared within each implementation. `graph.scafStatistics` differs only in the embedded graph prefix, which is normalized exactly as described in `benchmarks/scripts/compare_rust.py`.

### FASTA hashes

Native and Rust produce these identical SHA-256 values:

| Dataset | `graph.contig` | `graph.scafSeq` |
|---|---|---|
| *E. coli* | `e09c1b4c878bb7db1f272377fe401385a83b1740681968a9daebd823e126a9c4` | `e2da9a191b925fc116df62757cd98612ba8114a46d278867ad7142f64cd184cf` |
| Yeast | `afca94b89d7e915dd017e5e47135e1dd67f7bf70847df29406124dbb59780243` | `73f04a3e195a73a64066f37822333037b4d463948d03d864cf117fb0a11338e3` |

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

### Runtime results

The accepted runtimes are measured sequentially with `/usr/bin/time -l` and 24 workers. Run 1 is the acceptance run used by the benchmark gate.

| Dataset | Run | Native C/C++ | Rust |
|---|---|---:|---:|
| *E. coli* | Run 1 | 25.71 s | **24.31 s** |
| *E. coli* | Run 2 | 25.36 s | **24.30 s** |
| Yeast | Run 1 | 54.20 s | **50.90 s** |
| Yeast | Run 2 | 53.51 s | **50.01 s** |

Rust is faster than native in every accepted run. Run 1 also meets the absolute limits of 25.49 seconds for *E. coli* and 57.55 seconds for yeast.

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

Use a clean source tree and the pinned input files. Build native and Rust binaries, then run:

```sh
bash benchmarks/scripts/build_native.sh
make rust
make rust-test
python3 benchmarks/scripts/compare_rust.py
python3 benchmarks/scripts/compare_quast.py
python3 benchmarks/scripts/refresh_baseline.py
```

The comparison runner:

1. Verifies source revision and binary hashes against both manifests.
2. Rejects dirty source files and missing timing or memory fields.
3. Runs two fresh replicates per implementation and organism.
4. Compares every graph artifact.
5. Compares replicates within each implementation.
6. Records runtimes and peak resident memory.
7. Evaluates native-relative and absolute performance gates.

Outputs include:

- `benchmarks/results/rust_comparison.json`: artifact, replicate, runtime, and provenance results.
- `benchmarks/results/quast_comparison.json`: QUAST identity results.
- `benchmarks/results/baseline.md` and `baseline.tsv`: corrected native baseline and metrics.
- `benchmarks/results/build/rust-manifest.txt`: Rust build provenance.

To check a FASTA pair manually:

```sh
cmp benchmarks/work/compare/native/ecoli/run1/graph.contig \
     benchmarks/work/compare/rust/ecoli/run1/graph.contig

cmp benchmarks/work/compare/native/ecoli/run1/graph.scafSeq \
     benchmarks/work/compare/rust/ecoli/run1/graph.scafSeq
```

`cmp` produces no output and exits successfully for identical files.

## Troubleshooting

### `pkg-config` cannot find HTSlib

Install HTSlib and ensure its `.pc` file is visible to `pkg-config`. Adjust `PKG_CONFIG_PATH` or `PKG_CONFIG_LIBDIR` for a nonstandard installation. The build scripts rerun when these variables change.

### Feature attributes are rejected

Use the provided targets or set:

```sh
export RUSTC_BOOTSTRAP=1
```

### Manifest revision or binary-hash mismatch

Rebuild both implementations at the intended revision:

```sh
bash benchmarks/scripts/build_native.sh
make rust
```

The comparison intentionally refuses binaries produced from another revision or a dirty source tree.

### Unexpected graph differences

Use a fresh result prefix and remove stale `.links` before rerunning scaffolding. Compare the first differing artifact, not only the final FASTA. The comparison report lists each artifact and its hash.

### Build products need removal

```sh
make rust-clean
```

This removes Cargo build outputs and copied Rust executables while preserving sources and benchmark evidence.

## License

SOAPdenovo2 is distributed under the GNU General Public License version 3. See `LICENSE` and the original source headers. C2Rust is a translation tool; the generated implementation and compatibility changes remain within the SOAPdenovo2 project.
