# SOAPdenovo2 local benchmarks

This harness builds and benchmarks SOAPdenovo2 on the local Apple M3 Ultra (24 performance cores, 8 efficiency cores, 512 GB RAM). It uses real paired-end Illumina whole-genome reads without trimming or simulation.

## Datasets

| Organism | Reads | Observed input | Reference |
|---|---|---|---|
| *Escherichia coli* K-12 MG1655 | [SRR447649](https://www.ebi.ac.uk/ena/browser/view/SRR447649) / SRX131047 | 1,373,828 pairs, 2×101 bp, 277,513,256 bases | [GCF_000005845.2 ASM584v2](https://www.ncbi.nlm.nih.gov/datasets/genome/GCF_000005845.2/) |
| *Saccharomyces cerevisiae* S288C | [ERR1938683](https://www.ebi.ac.uk/ena/browser/view/ERR1938683) | 3,318,467 pairs, 2×150 bp, 995,540,100 bases | [GCF_000146045.2 R64](https://www.ncbi.nlm.nih.gov/datasets/genome/GCF_000146045.2/) |

`manifest.tsv` pins the ENA/NCBI URLs and published MD5 checksums. The downloader resumes partial transfers, retries from byte zero after corruption, checks gzip integrity, validates every FASTQ record and mate name, and records SHA-256 checksums and observed input statistics in `results/data/manifest.tsv`.

## Build and run

From the repository root:

```bash
bash benchmarks/scripts/build_native.sh
python3 benchmarks/scripts/download_data.py
bash benchmarks/scripts/run_benchmarks.sh
bash benchmarks/scripts/evaluate.sh
python3 benchmarks/scripts/summarize.py
```

The native build is sequential because the 63-mer and 127-mer targets share object files. Defaults are:

```text
OPT_FLAGS=-O3 -fomit-frame-pointer -DNDEBUG
ARCH_FLAGS=-mcpu=apple-m3
```

The build also includes the required macOS/ARM64 compatibility work: a synchronous fallback for AIO over gzip pipes, an HTSlib-backed legacy BAM reader, portable CRC selection, and a pre-arc parser buffer large enough for long arc records. Both the FASTQ and BAM input paths receive smoke tests during setup.

The assembly runs use `SOAPdenovo-63mer`, `K=63`, 24 threads, repeat resolution (`-R`), and gap filling (`-F`). Memory allocation remains dynamic. Each dataset runs independently twice with these exact stage commands:

```text
pregraph -s CONFIG -K 63 -R -p 24 -o PREFIX
contig -g PREFIX -R -M 1 -D 1 -s CONFIG -p 24
map -s CONFIG -g PREFIX -K 63 -k 63 -p 24
scaff -g PREFIX -F -p 24 -L 65 -G 50 -c 0.1 -C 2 -B 0.6 -N GENOME_SIZE
```

Genome sizes used for statistics are 4,641,652 bp for *E. coli* and 12,157,105 bp for yeast. The runner refuses non-empty work/result directories and records every command, exit status, stdout/stderr, wall time and maximum resident set size.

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

The checker writes `results/<dataset>/reproducibility.json` and exits nonzero on a mismatch.

## Evaluation and results

QUAST 5.3.0 and its isolated Python environment are kept under `benchmarks/tools/`. `evaluate.sh` compares run 1 contigs and scaffolds with the matching reference using `--min-contig 0 --split-scaffolds --no-html --no-plots --threads 24`; yeast also uses `--fungus`. QUAST 5.3.0 may limit itself to one thread on macOS with Python 3.8 or newer because of its upstream joblib safeguard.

Important outputs:

- `results/baseline.tsv` — machine-readable quality, runtime, memory and checksum baseline;
- `results/baseline.md` — concise human-readable summary;
- `results/build/manifest.txt` — compiler, flags, source and binary provenance;
- `results/data/manifest.tsv` — download and observed input metadata;
- `results/<dataset>/run1/` and `run2/` — final FASTA, statistics, configs, logs, timings and hashes;
- `results/<dataset>/quast/` — full QUAST reports;
- `work/<dataset>/` — bulky graph intermediates, ignored by Git;
- `data/` and `tools/` — cached inputs and evaluation tools, ignored by Git.

Individual runs and evaluation can be repeated with new empty run IDs:

```bash
bash benchmarks/scripts/run_assembly.sh ecoli run3
bash benchmarks/scripts/run_assembly.sh yeast run3
```
