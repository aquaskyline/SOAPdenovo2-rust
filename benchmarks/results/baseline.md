# SOAPdenovo2 benchmark baseline

Native Apple M3 Ultra build, 24 performance-core threads, `K=63`, `-R`, and `-F`. Both datasets completed two independent assemblies with byte-identical `.contig` and `.scafSeq` outputs.

| Dataset | Assembly | Count | Total length (bp) | N50 (bp) | NG50 (bp) | Genome fraction (%) | Misassemblies | Mismatches /100 kb | Indels /100 kb |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ecoli (SRR447649) | contigs | 894 | 4612188 | 18583 | 18515 | 98.526 | 1 | 4.08 | 0.09 |
| ecoli (SRR447649) | scaffolds | 333 | 4634540 | 76881 | 76881 | 98.443 | 1 | 6.72 | 8.71 |
| yeast (ERR1938683) | contigs | 7533 | 12194095 | 11364 | 11405 | 96.237 | 1 | 11.13 | 11.66 |
| yeast (ERR1938683) | scaffolds | 3890 | 12047347 | 146342 | 146342 | 96.000 | 2 | 11.47 | 13.78 |

## Run 1 resources

| Dataset | Pregraph (s) | Contig (s) | Map (s) | Scaffold (s) | Total (s) | Peak RSS (bytes) | Reproducibility |
|---|---:|---:|---:|---:|---:|---:|---|
| ecoli | 16.58 | 0.28 | 6.11 | 2.52 | 25.49 | 6617710592 | PASS |
| yeast | 35.48 | 2.33 | 13.98 | 5.76 | 57.55 | 7710474240 | PASS |

## Provenance

- SOAPdenovo-63mer SHA-256: `2f7ddf0851ebdf7bb4719fa0e11115c083d24bb28de331fe97fd41ef1afd7c6b`
- *E. coli*: SRR447649, reference GCF_000005845.2 (ASM584v2).
- Yeast: ERR1938683, reference GCF_000146045.2 (R64).
- Full metrics and read checksum pairs: `baseline.tsv`.
- Per-run commands, logs, output hashes and normalized statistics comparisons: dataset directories.
