# SOAPdenovo2 benchmark baseline

Native Apple M3 Ultra build, 24 performance-core threads, `K=63`, `-R`, and `-F`. Both datasets completed two independent assemblies with byte-identical `.contig` and `.scafSeq` outputs.

| Dataset | Assembly | Count | Total length (bp) | N50 (bp) | NG50 (bp) | Genome fraction (%) | Misassemblies | Mismatches /100 kb | Indels /100 kb |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ecoli (SRR447649) | contigs | 931 | 4615200 | 18655 | 18655 | 98.560 | 1 | 4.16 | 0.09 |
| ecoli (SRR447649) | scaffolds | 349 | 4636464 | 73225 | 73225 | 98.469 | 2 | 6.56 | 8.92 |
| yeast (ERR1938683) | contigs | 22543 | 13500796 | 9220 | 10702 | 97.033 | 1 | 47.16 | 14.19 |
| yeast (ERR1938683) | scaffolds | 9538 | 12730752 | 161798 | 176863 | 96.398 | 2 | 44.33 | 15.71 |

## Run 1 resources

| Dataset | Pregraph (s) | Contig (s) | Map (s) | Scaffold (s) | Total (s) | Peak RSS (bytes) | Reproducibility |
|---|---:|---:|---:|---:|---:|---:|---|
| ecoli | 16.54 | 0.27 | 5.95 | 2.48 | 25.24 | 6612647936 | PASS |
| yeast | 33.42 | 2.10 | 14.49 | 5.69 | 55.70 | 7707295744 | PASS |

## Provenance

- SOAPdenovo-63mer SHA-256: `f82681d2db7b2acd5eafa59b7b4dd0f27d42ff7677d0157f88002649ebb19a7c`
- *E. coli*: SRR447649, reference GCF_000005845.2 (ASM584v2).
- Yeast: ERR1938683, reference GCF_000146045.2 (R64).
- Full metrics and read checksum pairs: `baseline.tsv`.
- Per-run commands, logs, output hashes and normalized statistics comparisons: dataset directories.
