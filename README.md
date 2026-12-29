# SOAPdenovo2-rust

SOAPdenovo2 is a short-read assembler for large plant and animal genomes. It also works with bacterial and fungal genomes. This branch provides Rust implementations of the standard 63-mer and 127-mer pipelines, sparse pregraph, and fusion. Historical native C/C++ comparisons serve as the compatibility oracle.

**Native and Rust builds produce byte-identical assembly output on the pinned benchmarks. The optimized Rust build is faster than the native build in every accepted run.**

For the complete installation, implementation, configuration, and benchmark guide, see [docs/RUST.md](docs/RUST.md).

## Requirements and installation

The validated configurations are macOS on Apple Silicon with HTSlib 1.25 and Debian Bookworm Linux on ARM64 and AMD64 with HTSlib 1.16. All use Rust/Cargo 1.100.1, `pkg-config`, zlib, Python 3, and `gzip`. No C/C++ toolchain is required to build the current implementation. Benchmark downloads also use `curl`; rebuilding QUAST's bundled minimap2 requires `make` and a C compiler. SRA Toolkit 3.4.1 is optional and used only when reconstructing the large reads from NCBI SRA objects.

```sh
git checkout soapdenovo2-rust
make
make test
```

This creates:

- `SOAPdenovo-63mer`
- `SOAPdenovo-127mer`
- `SOAPdenovo-fusion`

The commands and options match the native executables. Release builds use the local CPU target and link-time optimization. `RUSTC_BOOTSTRAP=1` is required by the current compatibility-first generated sources.

Build products can be removed with:

```sh
make clean
```

The Rust build records source revision, compiler and HTSlib versions, build flags, binary hashes, and linked libraries in `benchmarks/results/build/current-manifest.txt`. Historical manifests remain unchanged as benchmark evidence. Rust executables do not link legacy SOAPdenovo C/C++ object files.

## Quick start

### Configuration

The assembler accepts FASTA, FASTQ, and BAM input. A minimal paired-end FASTQ configuration is:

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

Use `f`, `f1`, and `f2` for FASTA, `q`, `q1`, and `q2` for FASTQ, `b` for BAM, and `p` for paired reads within one FASTA file. See [example.config](example.config) for additional library settings.

`asm_flags` selects how reads are used:

- `1`: contig assembly only.
- `2`: scaffold assembly only.
- `3`: contig and scaffold assembly.
- `4`: gap closure only.

### Complete assembly

```sh
./SOAPdenovo-63mer all \
  -s reads.config -K 63 -R -F -p 24 \
  -o results/graph > results/ass.log 2> results/ass.err
```

Use `SOAPdenovo-127mer` for k-mers larger than 63.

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

Use a fresh graph prefix for independent comparisons. Remove a generated `.links` file before deliberately rerunning scaffolding from the same prefix.

### Sparse pregraph

```sh
./SOAPdenovo-63mer sparse_pregraph \
  -s reads.config -K 63 -z 4641652 -g 15 \
  -d 1 -e 1 -R -r 0 -p 24 -o results/sparse-graph
```

Sparse run modes are:

- `0`: build the graph, edges, and pre-arcs.
- `1`: load the graph and build edges and pre-arcs.
- `2`: build the graph only.
- `3`: load the graph and build edges only.
- `4`: build pre-arcs only.

Sparse `-p` controls deterministic parallel read/k-mer preparation and pre-arc analysis. Ordered merging preserves artifact contents across worker counts.

### Fusion

```sh
./SOAPdenovo-fusion \
  -D -K 63 -s reads.config -c assembly.contig \
  -g results/fusion-graph -p 24

./SOAPdenovo-fusion -M -s reads.config -g results/fusion-graph -p 24
./SOAPdenovo-fusion -S -s reads.config -g results/fusion-graph -p 24
```

## Command options

### Options for `all`, `pregraph`, `contig`, `map`, and `scaff`

```text
-s <string>    Configuration file for reads.
-o <string>    Output graph prefix.
-K <int>       K-mer size (minimum 13, maximum 63/127), [23].
-p <int>       Number of CPU workers, [8].
-a <int>       Initial memory allocation in GiB, [0].
-d <int>       Delete k-mers with frequency no greater than this value, [0].
-R             Resolve repeats using reads, [NO].
-D <int>       Delete edges with coverage no greater than this value, [1].
-M <int>       Merge level (0-3) for similar sequences, [1].
-m <int>       Maximum k when using multi-k-mer mode.
-e <int>       Weight used to filter arcs during edge linearization, [0].
-r             Keep available reads (*.read), [NO].
-E             Merge clean bubbles before iteration, [NO].
-f             Output gap-related reads during mapping for SRkgf, [NO].
-k <int>       K-mer size used for mapping reads to contigs, [K].
-F             Fill gaps in scaffolds, [NO].
-u             Unmask contigs with high/low coverage before scaffolding, [mask].
-w             Keep weakly connected contigs in scaffolds, [NO].
-G <int>       Allowed difference between estimated and filled gap lengths, [50].
-L <int>       Minimum contig length for scaffolding, [K+2].
-c <float>     Minimum contig coverage (c*avgCvg), [0.1].
-C <float>     Maximum contig coverage (C*avgCvg), [2].
-b <float>     Insert-size upper bound (b*avg_ins), [1.5].
-B <float>     Bubble coverage threshold, [0.6].
-N <int>       Genome size for statistics, [0].
-V             Output assembly visualization information, [NO].
```

### Options for `sparse_pregraph`

```text
-s <string>    Configuration file for reads.
-K <int>       K-mer size (minimum 13, maximum 63/127), [23].
-g <int>       Number of skipped intermediate k-mers (1-25), [15].
-z <int>       Estimated genome size; required.
-d <int>       Delete k-mers with frequency no greater than this value, [1].
-e <int>       Delete k-mer edges with frequency no greater than this value, [1].
-R             Output extra repeat-resolution information, [NO].
-r <int>       Run mode 0-4, [0].
-p <int>       Number of CPU workers, [8].
-o <string>    Output graph prefix.
```

## Output files

The main assembly outputs are:

- `*.contig`: contig sequences without mate-pair information.
- `*.scafSeq`: scaffold sequences. Final contigs can be extracted by splitting scaffolds at gap regions.
- `*.scafStatistics`: contig and scaffold statistics.

Additional outputs include:

| Stage | Files and contents |
|---|---|
| `pregraph` | `*.kmerFreq` for k-mer frequencies, `*.edge` for edges and sequences, `*.preArc` for read-path connections, `*.vertex` for terminal k-mers, `*.preGraphBasic` for graph metadata, and `*.markOnEdge`/`*.path` for repeat resolution. |
| `contig` | `*.contig` for contigs, `*.Arc` for arcs and read coverage, `*.updated.edge` for updated edges, and `*.ContigIndex` for contig indexes and reverse complements. |
| `map` | `*.peGrads` for library settings, `*.readOnContig` for read locations, and `*.readInGap` for reads used during gap filling. |
| `scaff` | `*.newContigIndex`, `*.links`, `*.scaf`, `*.gapSeq`, `*.scafSeq`, `*.contigPosInscaff`, `*.bubbleInScaff`, and `*.scafStatistics`. |

The detailed guide describes these files and their use in downstream processing.

## Byte-identity evidence

Native/Rust evidence covers all four pinned datasets using `K=63`, `-R`, `-F`, and 24 workers. Current Rust replicates and original/Rust differential testing cover:

- *E. coli*: SRR447649, reference GCF_000005845.2 (ASM584v2).
- Yeast: ERR1938683, reference GCF_000146045.2 (R64).
- Arabidopsis: DRR001194, 16.96 Gb, reference GCF_000001735.4 (TAIR10.1).
- Drosophila: DRR046857, 26.56 Gb, reference GCF_000001215.4 (Release 6 plus ISO1 MT).

For all four organisms, 23 graph artifacts are compared between native and Rust, and replicates are compared within each implementation. Only run-specific graph paths in `graph.scafStatistics` are normalized.

Native and Rust produce these identical FASTA hashes:

| Dataset | `graph.contig` SHA-256 | `graph.scafSeq` SHA-256 |
|---|---|---|
| *E. coli* | `e09c1b4c878bb7db1f272377fe401385a83b1740681968a9daebd823e126a9c4` | `e2da9a191b925fc116df62757cd98612ba8114a46d278867ad7142f64cd184cf` |
| Yeast | `afca94b89d7e915dd017e5e47135e1dd67f7bf70847df29406124dbb59780243` | `73f04a3e195a73a64066f37822333037b4d463948d03d864cf117fb0a11338e3` |
| Arabidopsis | `9d67d30febafccfc7c08fe2564a20645f87051666c5b7e865df05c85f1d18a2d` | `974373b509ccd8297ed0c3bf3daf54c84ba99960ae920d08dbfa31938e8a3a54` |
| Drosophila | `340eea3a0e6fde230c2e04ba56407969bcb26ed6150de7de0d9e0b65a7e28020` | `2a5b999ad254c5378b995ed8d7a37c7001f46fe83100e3c59ca5007aa81f3763` |

The QUAST `report.tsv` files are also byte-identical:

| Dataset | Shared QUAST report SHA-256 |
|---|---|
| *E. coli* | `05666872b4cac1d2d9c8cd737ec065c0620aa47cb5eeb1f64b4d73c8153a2c96` |
| Yeast | `db144b384c65955aa6524f815060c29f35b06a74f9dd905cd40011bf2c1d7601` |

The accepted report records `parity_status=PASS`, `performance_status=PASS`, and overall `status=PASS`.

## Benchmark results

Runtimes were measured sequentially with `/usr/bin/time -l` and 24 workers. Run 1 is the acceptance run used by the performance gate.

| Dataset | Run | Native C/C++ | Rust |
|---|---|---:|---:|
| *E. coli* | Run 1 | 25.71 s | **24.31 s** |
| *E. coli* | Run 2 | 25.36 s | **24.30 s** |
| Yeast | Run 1 | 54.20 s | **50.90 s** |
| Yeast | Run 2 | 53.51 s | **50.01 s** |
| Drosophila | Differential | 2,157.55 s | **1,850.99 s** |

Run 1 also meets the absolute limits of 25.49 seconds for *E. coli* and 57.55 seconds for yeast.

Current Rust run 1 totals are 24.54 seconds for *E. coli*, 53.39 seconds for yeast, 1,524.63 seconds for Arabidopsis, and 1,665.35 seconds for Drosophila. All four run pairs passed byte-identity checks.

Assembly metrics are:

| Dataset | Assembly | Count | Total length (bp) | N50 (bp) | NG50 (bp) | Genome fraction (%) |
|---|---|---:|---:|---:|---:|---:|
| *E. coli* | Contigs | 931 | 4,615,200 | 18,655 | 18,655 | 98.560 |
| *E. coli* | Scaffolds | 349 | 4,636,464 | 73,225 | 73,225 | 98.469 |
| Yeast | Contigs | 22,543 | 13,500,796 | 9,220 | 10,702 | 97.033 |
| Yeast | Scaffolds | 9,538 | 12,730,752 | 161,798 | 176,863 | 96.398 |
| Arabidopsis | Contigs | 621,523 | 162,726,914 | 6,110 | 10,744 | 98.417 |
| Arabidopsis | Scaffolds | 136,575 | 133,525,599 | 36,827 | 43,579 | 97.237 |
| Drosophila | Contigs | 960,793 | 220,002,268 | 415 | 1,318 | 92.258 |
| Drosophila | Scaffolds | 376,606 | 188,169,992 | 1,741 | 4,678 | 90.152 |

### Reproduce the benchmarks

Use a clean source tree and the pinned inputs:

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

The benchmark runner verifies binary/config/input hashes, executes fresh replicates under the `current` prefix, compares final FASTA files and normalized statistics between replicates, and records timing and peak memory. It writes per-dataset `reproducibility.json` files and fresh QUAST reports under `benchmarks/results/current-quast/`. Evaluation automatically restores excluded tools with `download_data.py --tools-only`; that command can also be run independently without processing reads. See [benchmarks/README.md](benchmarks/README.md) for immutable S3 SRA URLs and checksums, exact FASTQ conversion settings, and gzip OS-byte normalization.

Historical native/Rust reports are preserved in `benchmarks/results/rust_comparison.json` and `benchmarks/results/quast_comparison.json`. Additional 127-mer and sparse BAM/cache-reload comparisons are recorded in `benchmarks/results/compatibility_cases.json`.

## Additional original/Rust compatibility cases

Two additional differential cases compare the historical C/C++ implementation with the current Rust build using tracked fixtures:

1. A 100-read paired-end full assembly using the 127-mer executable: 23 graph artifacts are byte-identical.
2. Sparse pregraph using BAM input followed by a native cache reload: 8 meaningful artifacts are byte-identical.

Reproduce them with a detached historical oracle worktree and the current build:

```sh
git worktree add .worktrees/oracle 99e28f4
git -C .worktrees/oracle apply benchmarks/patches/oracle-gap-stack.patch
make -C .worktrees/oracle -j1 ARCH_FLAGS=-mcpu=apple-m3
make
python3 benchmarks/scripts/check_compatibility_cases.py
```

The report is `benchmarks/results/compatibility_cases.json`, with per-file SHA-256 values. Set `ORACLE_ROOT` to use an existing historical build at a different path.

Full-dataset differential testing for Arabidopsis and Drosophila uses:

```sh
python3 benchmarks/scripts/check_compatibility_cases.py --datasets arabidopsis drosophila
```

These cases use the configurations in `benchmarks/config/arabidopsis.config` and `benchmarks/config/drosophila.config` and record `full_arabidopsis` and `full_drosophila` in the same report.

To validate the preserved native baseline independently:

```sh
python3 benchmarks/scripts/check_reproducibility.py all --historical
```

## Linux validation

Debian Bookworm Docker images with Rust 1.100.1 and HTSlib 1.16 passed `make test` on Linux ARM64 and AMD64. On each architecture, native C/C++ and Rust E. coli and yeast assemblies produced 23 byte-identical graph artifacts per organism. AMD64 also passed the 23-artifact 127-mer differential case. Rust BAM input and cache reload produced all eight established sparse artifacts, with only the gzip header OS byte normalized.

The per-platform artifact hashes and environment are recorded in `benchmarks/results/linux_comparison.json`. The Linux build maps Darwin-only stream and `errno` symbols to their glibc equivalents, handles `c_char` signedness correctly, and reproduces native SSE4.2 CRC32C hashing on AMD64.

## Implementation and optimization

The original C modules were translated with C2Rust 0.22.1 into compatibility-first Rust. The sparse C++ pregraph was ported manually. The 127-mer k-mer module required direct Rust implementation because C2Rust could not process GNU switch ranges.

The implementation preserves packed k-mers, data layout, integer widths, bitfields, hash-table traversal, graph serialization order, and command behavior. Correctness work includes 64 MiB gap-worker stacks for deep local graph recursion, deterministic gap filling, atomic worker signals, full-buffer macOS AIO reads, HTSlib BAM compatibility, bounds checks, zero-distance shift guards, and zero-initialized fusion contig buffers.

Optimizations include ARM64 `crc32x` hashing, local CPU and link-time optimization, visualization-only allocation gating, lazy read buffers, direct packed-word comparisons, and direct read-name copying. Changes that were slower or changed graph ordering were reverted.

## FAQ

### How do I choose a k-mer size?

The program accepts odd k-mer sizes. Larger k-mers improve uniqueness and simplify the graph, but they require longer reads and sufficient sequencing depth to maintain overlap throughout the genome. Sparse pregraph typically uses a k-mer 2–10 bp smaller than standard pregraph to achieve similar results.

### How do I choose the sparse genome size (`-z`)?

Set `-z` slightly larger than the estimated genome size. Sparse pregraph uses this value to allocate its hash table.

### How should I set library ranks?

SOAPdenovo uses paired-end libraries from smaller to larger insert sizes. Libraries with the same rank are processed together. Assign ranks so that each rank provides adequate physical coverage of the genome.

## Contact and license

**Contact:** Ruibang Luo

**Email:** rbluo@cs.hku.hk

SOAPdenovo2 is distributed under the GNU General Public License version 3. See [LICENSE](LICENSE).
