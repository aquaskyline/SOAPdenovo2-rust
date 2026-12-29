# Third-party tool bootstrap design

## Intent

A fresh clone must be able to recreate excluded third-party benchmark tools automatically, without also downloading large genome datasets.

## Goals and constraints

- Reuse `benchmarks/manifest.tsv` and the existing QUAST checksum, extraction, and minimap2 build logic.
- Add `python3 benchmarks/scripts/download_data.py --tools-only` for explicit setup.
- Make `benchmarks/scripts/evaluate.sh` invoke that mode before evaluating assemblies.
- Keep setup idempotent: valid cached archives and existing Python/minimap2 installations must not be redownloaded or rebuilt unnecessarily.
- Preserve the existing full-download behavior with no arguments.

## Approaches

1. Tools-only mode in the existing downloader, invoked by evaluation. This centralizes provenance and avoids read downloads; use this approach.
2. Run the full downloader from evaluation. This reuses code but hashes or downloads all reads, including 43 GB of large-genome inputs.
3. Add a separate tool bootstrap script. This avoids changing the existing CLI but duplicates download and setup behavior.

## Verification

- A fixture proves tools-only mode processes QUAST without requiring FASTQ entries.
- An evaluation fixture proves missing tool files are recreated before QUAST starts.
- Existing benchmark tests and `make test` must pass.
