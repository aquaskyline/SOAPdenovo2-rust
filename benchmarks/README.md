# SOAPdenovo2 local benchmarks

This harness builds and benchmarks SOAPdenovo2 on the local Apple M3 Ultra (24 performance cores, 8 efficiency cores, 512 GB RAM). It uses real paired-end Illumina whole-genome reads without trimming or simulation.

## Datasets

| Organism | Reads | Observed input | Reference |
|---|---|---|---|
| *Escherichia coli* K-12 MG1655 | [SRR447649](https://www.ebi.ac.uk/ena/browser/view/SRR447649) / SRX131047 | 1,373,828 pairs, 2×101 bp, 277,513,256 bases | [GCF_000005845.2 ASM584v2](https://www.ncbi.nlm.nih.gov/datasets/genome/GCF_000005845.2/) |
| *Saccharomyces cerevisiae* S288C | [ERR1938683](https://www.ebi.ac.uk/ena/browser/view/ERR1938683) | 3,318,467 pairs, 2×150 bp, 995,540,100 bases | [GCF_000146045.2 R64](https://www.ncbi.nlm.nih.gov/datasets/genome/GCF_000146045.2/) |
| *Arabidopsis thaliana* 18J1 | [DRR001194](https://www.ebi.ac.uk/ena/browser/view/DRR001194) | 83,949,135 pairs, 16,957,725,270 bases, 12.57 GB compressed | [GCF_000001735.4 TAIR10.1](https://www.ncbi.nlm.nih.gov/datasets/genome/GCF_000001735.4/) |
| *Drosophila melanogaster* mixed_ND2_22 | [DRR046857](https://www.ebi.ac.uk/ena/browser/view/DRR046857) | 132,781,903 pairs, 26,556,380,600 bases, 20.51 GB compressed | [GCF_000001215.4 Release 6 plus ISO1 MT](https://www.ncbi.nlm.nih.gov/datasets/genome/GCF_000001215.4/) |

`manifest.tsv` pins the ENA/NCBI URLs and published MD5 checksums. The downloader resumes partial transfers, retries from byte zero after corruption, checks gzip integrity, validates every FASTQ record and mate name, and records SHA-256 checksums and observed input statistics in `results/data/manifest.tsv`.

The large reads can also be reconstructed from NCBI's immutable S3 SRA objects. The SRA object for DRR001194 is 9,021,753,977 bytes with MD5 `7b940d98c2d02c618a45463e2a6d0d65`; DRR046857 is 15,752,241,859 bytes with MD5 `5b34d345337e28a9447aac083cce7f4b`. Their URLs are `https://sra-pub-run-odp.s3.amazonaws.com/sra/DRR001194/DRR001194` and `https://sra-pub-run-odp.s3.amazonaws.com/sra/DRR046857/DRR046857`. Convert each downloaded `.sra` file with SRA Toolkit 3.4.1:

```bash
fastq-dump --split-files --gzip \
  --defline-seq '@$ac.$si $sn/$ri' --defline-qual '+' \
  --outdir OUTPUT_DIRECTORY RUN.sra
```

The toolkit writes gzip OS byte 19 on macOS, while ENA uses 3. Set byte 9 to 3 without changing the compressed data, then validate the complete FASTQ against the ENA MD5 in `manifest.tsv`:

```bash
python3 - OUTPUT_DIRECTORY/RUN_1.fastq.gz <<'PY'
import sys
from pathlib import Path
path = Path(sys.argv[1])
with path.open("r+b") as handle:
    handle.seek(9)
    handle.write(b"\x03")
PY
```

The same normalization applies to mate 2. This changes only gzip metadata; the read records and compressed payload remain unchanged.

## Build and run

Run from the repository root. Benchmark downloads require `curl`; the QUAST environment requires Python 3 with `venv`/`pip`, `make`, and a C compiler for minimap2. SRA Toolkit 3.4.1 is needed only for the optional SRA reconstruction route above.

```bash
make
python3 benchmarks/scripts/download_data.py
RUN_ID_PREFIX=current bash benchmarks/scripts/run_benchmarks.sh
RUN_ID=current1 QUAST_OUTPUT=benchmarks/results/current-quast bash benchmarks/scripts/evaluate.sh
python3 benchmarks/scripts/summarize.py --all-datasets --run-prefix current \
  --quast-root current-quast --build-manifest current-manifest.txt \
  --output-stem current-baseline
```

The default build uses `target-cpu=native` and link-time optimization. It includes macOS/ARM64 compatibility work—a synchronous fallback for AIO over gzip pipes, an HTSlib-backed legacy BAM reader, portable CRC selection, and a pre-arc parser buffer large enough for long arc records—as well as Linux glibc symbols and native SSE4.2 hashing on AMD64. FASTQ and BAM compatibility is checked by the dedicated differential cases below, not by the build itself.

To restore only the excluded third-party tools without downloading or validating genome reads, run `python3 benchmarks/scripts/download_data.py --tools-only`. `evaluate.sh` invokes this automatically before evaluation. A complete QUAST installation skips archive download; completeness requires `quast.py` and `quast_libs/minimap2/Makefile`. Incomplete installations are replaced from the verified archive using staged extraction. Existing Python and minimap2 installations are reused, while missing components are installed or rebuilt.

The assembly runs use `SOAPdenovo-63mer`, `K=63`, 24 threads, repeat resolution (`-R`), and gap filling (`-F`). Memory allocation remains dynamic. Each dataset runs independently twice with these exact stage commands:

```text
pregraph -s CONFIG -K 63 -R -p 24 -o PREFIX
contig -g PREFIX -R -M 1 -D 1 -s CONFIG -p 24
map -s CONFIG -g PREFIX -K 63 -k 63 -p 24
scaff -g PREFIX -F -p 24 -L 65 -G 50 -c 0.1 -C 2 -B 0.6 -N GENOME_SIZE
```

Genome sizes used for statistics are 4,641,652 bp for *E. coli*, 12,157,105 bp for yeast, 119,668,634 bp for Arabidopsis, and 143,706,478 bp for Drosophila. The runner refuses non-empty work/result directories and records every command, exit status, stdout/stderr, wall time and maximum resident set size.

## Reproducibility contract

For each organism, run 1 and run 2 must have:

- identical binary, read, reference and config provenance;
- successful status for all four stages;
- byte-identical `graph.contig` and `graph.scafSeq` files;
- identical `graph.scafStatistics` after replacing only the run-specific graph prefix with `GRAPH_PREFIX`.

Timestamps, logs and timing measurements are not identity criteria. Run the checks independently with:

```bash
python3 benchmarks/scripts/check_reproducibility.py all
```

The checker writes `results/<dataset>/reproducibility.json` and exits nonzero on a mismatch. All four current run pairs passed. Run 1 totals were 24.54 seconds for E. coli, 53.39 seconds for yeast, 1,524.63 seconds for Arabidopsis, and 1,665.35 seconds for Drosophila. Full quality metrics and stage-level resources are in `current-baseline.md` and `current-baseline.tsv`.

## Evaluation and results

QUAST 5.3.0 and its isolated Python environment are kept under `benchmarks/tools/`. `evaluate.sh` compares run 1 contigs and scaffolds with the matching reference using `--min-contig 0 --split-scaffolds --no-html --no-plots --threads 24`; yeast also uses `--fungus`. QUAST 5.3.0 may limit itself to one thread on macOS with Python 3.8 or newer because of its upstream joblib safeguard.

Important outputs:

- `results/baseline.tsv` — historical machine-readable quality, runtime, memory and checksum baseline;
- `results/baseline.md` — historical human-readable summary;
- `results/current-baseline.tsv` and `current-baseline.md` — fresh four-dataset summaries generated by `summarize.py`;
- `results/linux_comparison.json` — Linux ARM64/AMD64 native/Rust compatibility evidence;
- `results/build/rust-manifest.txt` — compiler, flags, source and binary provenance;
- `results/data/manifest.tsv` — download and observed input metadata;
- `results/<dataset>/run1/` and `run2/` — final FASTA, statistics, configs, logs, timings and hashes;
- `results/<dataset>/quast/` — full QUAST reports;
- `work/<dataset>/` — bulky graph intermediates, ignored by Git;
- `data/` and `tools/` — cached inputs and evaluation tools, ignored by Git.

The default run prefix is `run`, matching the historical baseline. Use `RUN_ID_PREFIX=current` to write fresh `current1` and `current2` results without replacing historical evidence. The checker accepts `--run-prefix current`, while `--historical` validates the preserved native baseline without substituting the current Rust binary hash.

Individual runs and evaluation can also be repeated with new empty run IDs:

```bash
bash benchmarks/scripts/run_assembly.sh ecoli run3
bash benchmarks/scripts/run_assembly.sh yeast run3
```

## Additional original/Rust compatibility cases

A detached historical C/C++ worktree can be used for differential testing without restoring legacy sources to the Rust-only branch:

```bash
git worktree add .worktrees/oracle 99e28f4
git -C .worktrees/oracle apply benchmarks/patches/oracle-gap-stack.patch
make -C .worktrees/oracle -j1 ARCH_FLAGS=-mcpu=apple-m3
make
python3 benchmarks/scripts/check_compatibility_cases.py
```

The small cases use tracked fixtures: a 100-read full assembly using the 127-mer executable and a sparse BAM build with cache reload. The 127-mer case compares 23 artifacts; the sparse case compares 8 meaningful artifacts. All are byte-identical. Results and per-file SHA-256 values are recorded in `results/compatibility_cases.json` with `status=PASS`.

Full Arabidopsis and Drosophila differential assemblies use `python3 benchmarks/scripts/check_compatibility_cases.py --datasets arabidopsis drosophila`. Both completed with 23 byte-identical artifacts each. Drosophila took 2,157.55 seconds with the native oracle and 1,850.99 seconds with Rust; Arabidopsis required resuming its gap stage after the stack-capacity diagnosis recorded in `compatibility_cases.json`. Both implementations use 64 MiB gap-worker stacks to prevent deep local graph recursion from overflowing the default pthread stack; the oracle patch applies the same capacity change without altering traversal or output order.

## Linux Docker evidence

`make test` passed in Debian Bookworm Docker on Linux ARM64 and AMD64. Native C/C++ and Rust assemblies matched 23 artifacts for E. coli and 23 for yeast on each architecture. AMD64 also matched 23 artifacts in the 127-mer case, and Rust sparse BAM/cache reload matched the eight established sparse artifacts. The gzip header OS byte is normalized only for the cross-platform sparse gzip comparison. See `results/linux_comparison.json` for per-platform hashes and environment details.

To check the preserved native baseline without comparing it with the current Rust binary's hash:

```bash
python3 benchmarks/scripts/check_reproducibility.py all --historical
```
