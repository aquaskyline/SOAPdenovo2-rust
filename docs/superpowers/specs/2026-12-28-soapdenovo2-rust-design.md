# SOAPdenovo2 Rust rewrite design

## Intent

Replace the complete SOAPdenovo2 implementation with Rust while preserving its command-line interface, graph formats and final assemblies. The native C/C++ implementation and the reproducible benchmarks committed at `0143a30` are the compatibility oracle. The work covers the standard 63-mer and 127-mer pipelines, sparse pregraph and fusion utility.

## Goals

- Build `SOAPdenovo-63mer`, `SOAPdenovo-127mer` and `SOAPdenovo-fusion` from Rust sources with optimized native ARM64 code.
- Preserve `pregraph`, `sparse_pregraph`, `contig`, `map`, `scaff` and `all` behavior and their documented options.
- Produce byte-identical `.contig` and `.scafSeq` outputs to the committed native baseline for *E. coli* SRR447649 and yeast ERR1938683, using identical inputs and parameters.
- Match or improve native run 1 wall time: at most 25.49 seconds for *E. coli* and 57.55 seconds for yeast on the local M3 Ultra, measured with the same sequential stage runner and 24 worker threads.
- Commit the implementation and verification evidence on `soapdenovo2-rust` with substantive change descriptions.

## Non-goals and anti-goals

- A new assembler with merely similar biological results is not acceptable.
- Calling the legacy C/C++ objects from Rust is not an acceptable final implementation.
- Performance may not be obtained by reducing work, changing k-mer parameters, dropping gap filling or changing thread counts.
- Generated assembly differences may not be explained away as equivalent output.

## Approach

Use C2Rust for the C modules to preserve low-level behavior, data layout and control flow. Port the C++ sparse pregraph with the same compatibility constraints. Generated Rust will initially be unsafe and close to the legacy implementation; safety refactoring and idiom improvements come only after parity is established.

Work in small verification units:

1. Translate and build each module with the original feature definitions and system libraries.
2. Compare primitive k-mer, hash, sequence and graph serialization behavior against native fixtures.
3. Compare every stage's graph artifacts, then final outputs, isolating the first divergence.
4. Run two complete replicates per organism and the committed QUAST evaluations.
5. Measure each stage and optimize only demonstrated regressions, rerunning byte-parity checks after every change.

## Compatibility requirements

- Preserve the macOS AIO and HTSlib behavior established in the native baseline, including full-buffer pipe reads and multi-record BAM ownership.
- Preserve the long pre-arc record fix, deterministic read ordering and thread-local gap-fill alignment state.
- Preserve native integer widths, bitfield layout, packed k-mers, sort order, floating-point calculations and gzip text output.
- Do not include C/C++ objects in the final Rust executables. System C libraries for zlib, HTSlib and platform threading are allowed.
- Reject stale result directories and verify pinned input and binary/config provenance before each comparison.

## Verification gates

1. All Rust executables build without legacy objects and pass CLI smoke tests.
2. Small fixtures cover k-mer canonicalization, FASTQ/BAM input, short pipe reads, pre-arc records, and deterministic ordering.
3. Both organisms produce byte-identical output to the committed native baseline. Statistics may differ only in the graph-prefix field, normalized exactly as in the existing checker.
4. Two runs of each Rust assembly are themselves byte-identical.
5. Run 1 Rust time is no greater than native time for both organisms. Report every stage and peak RSS, with no hidden concurrent workloads.
6. QUAST quality metrics remain identical and all source/result changes are committed on `soapdenovo2-rust`.

## Deferred choices

- The balance between generated unsafe Rust and later safe abstractions will be decided only after complete parity. Initial work favors correctness and performance over idiom.
- If C2Rust cannot handle a construct, the affected function will be ported manually with a fixture before integration.

## Current build and verification status

The project has completed the transition to a Rust-only source tree. Plain `make` builds `SOAPdenovo-63mer`, `SOAPdenovo-127mer`, and `SOAPdenovo-fusion`; `make test` runs all Rust test suites; `make clean` removes executables and Cargo artifacts. Legacy C/C++ sources and oracle-only scripts have been removed. Historical native/Rust reports and manifests remain preserved as evidence, while current build provenance is written to the ignored `benchmarks/results/build/current-manifest.txt` file.

Two additional differential cases were verified against a detached historical C/C++ worktree at revision `99e28f4`: a 100-read full assembly using the 127-mer executable with 21 identical artifacts, and sparse BAM pregraph with cache reload with 8 identical meaningful artifacts. `benchmarks/results/compatibility_cases.json` records `status=PASS` and per-file SHA-256 values. Historical reproducibility is checked with `check_reproducibility.py all --historical`; fresh runs use `RUN_ID_PREFIX=current` and separate QUAST output directories.
