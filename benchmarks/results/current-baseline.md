# SOAPdenovo2 benchmark baseline

Native Apple M3 Ultra build, 24 performance-core threads, `K=63`, `-R`, and `-F`. All 4 datasets completed two independent assemblies with byte-identical `.contig` and `.scafSeq` outputs.

| Dataset | Assembly | Count | Total length (bp) | N50 (bp) | NG50 (bp) | Genome fraction (%) | Misassemblies | Mismatches /100 kb | Indels /100 kb |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ecoli (SRR447649) | contigs | 931 | 4615200 | 18655 | 18655 | 98.560 | 1 | 4.16 | 0.09 |
| ecoli (SRR447649) | scaffolds | 349 | 4636464 | 73225 | 73225 | 98.469 | 2 | 6.56 | 8.92 |
| yeast (ERR1938683) | contigs | 22543 | 13500796 | 9220 | 10702 | 97.033 | 1 | 47.16 | 14.19 |
| yeast (ERR1938683) | scaffolds | 9538 | 12730752 | 161798 | 176863 | 96.398 | 2 | 44.33 | 15.71 |
| arabidopsis (DRR001194) | contigs | 621523 | 162726914 | 6110 | 10744 | 98.417 | 35 | 85.97 | 9.56 |
| arabidopsis (DRR001194) | scaffolds | 136575 | 133525599 | 36827 | 43579 | 97.237 | 183 | 70.64 | 27.06 |
| drosophila (DRR046857) | contigs | 960793 | 220002268 | 415 | 1318 | 92.258 | 801 | 487.39 | 94.63 |
| drosophila (DRR046857) | scaffolds | 376606 | 188169992 | 1741 | 4678 | 90.152 | 1274 | 514.10 | 128.03 |

## Run 1 resources

| Dataset | Pregraph (s) | Contig (s) | Map (s) | Scaffold (s) | Total (s) | Peak RSS (bytes) | Reproducibility |
|---|---:|---:|---:|---:|---:|---:|---|
| ecoli | 16.39 | 0.20 | 6.31 | 1.64 | 24.54 | 6609960960 | PASS |
| yeast | 30.74 | 2.04 | 15.35 | 5.26 | 53.39 | 7711866880 | PASS |
| arabidopsis | 881.10 | 62.46 | 382.10 | 198.97 | 1524.63 | 84485406720 | PASS |
| drosophila | 608.16 | 31.55 | 705.98 | 319.66 | 1665.35 | 25222840320 | PASS |

## Provenance

- SOAPdenovo-63mer SHA-256: `9e84248f27e8d5796c3ac4bc8d738e2c99e193a4cd2505541eb8fcdba99984ed`
- ecoli: SRR447649, reference GCF_000005845.2 (ASM584v2).
- yeast: ERR1938683, reference GCF_000146045.2 (R64).
- arabidopsis: DRR001194, reference GCF_000001735.4 (TAIR10.1).
- drosophila: DRR046857, reference GCF_000001215.4 (Release 6 plus ISO1 MT).
- Full metrics and read checksum pairs: `current-baseline.tsv`.
- Per-run commands, logs, output hashes and normalized statistics comparisons: dataset directories.
