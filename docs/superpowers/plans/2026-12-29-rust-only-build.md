# Rust-Only Build Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make plain `make` build only the Rust implementation with the standard SOAPdenovo executable names, and remove legacy sources and oracle-only build paths.

**Architecture:** Generate `SOAPdenovo-63mer`, `SOAPdenovo-127mer`, and `SOAPdenovo-fusion` from the existing Rust crates. Preserve historical native-versus-Rust benchmark evidence while making current builds and tests independent of the deleted C/C++ sources.

**Tech Stack:** Rust 1.100.1, Cargo, GNU Make, Python 3, HTSlib, zlib.

**Spec:** User request: remove all original code; require plain `make` rather than `make rust`; apply the rule across the project.

## Global Constraints

- Plain `make` builds all three Rust executables with their standard names.
- `make test` runs all Rust tests; `make clean` removes executables and Cargo artifacts.
- Delete legacy C/C++ source directories and oracle-only build scripts.
- Preserve generated Rust sources, inputs, and historical byte-identity evidence.
- Update all active scripts and documentation so no removed target or executable name is required.
- Finish with a clean working tree and successful build/test/clean cycle.

## Review Focus

- `make` must produce all three expected executables and show their CLI usage.
- `make clean` must remove all three executables and Cargo artifacts.
- Active scripts must not reference `make rust`, `make rust-test`, `make rust-clean`, `build_native.sh`, or `SOAPdenovo-rust-*`.
- Historical benchmark claims must remain consistent with committed reports.
- The build must not require deleted C/C++ sources or translation-input C files.

---

### Task 1: Make the default build Rust-only

**Files:**
- Rewrite: `Makefile`
- Modify: `benchmarks/scripts/rust_build_manifest.py`
- Modify: `benchmarks/scripts/run_assembly.sh`
- Modify: `.travis.yml`

**Interfaces:**
- Produces: `make`, `make test`, `make clean`; binaries `SOAPdenovo-63mer`, `SOAPdenovo-127mer`, and `SOAPdenovo-fusion`.

- [ ] **Step 1: Confirm the old behavior is not the required behavior**

Run `make -n | head -20` and inspect the current native C/C++ targets. The required outcome is a Rust-only default build with standard names.

- [ ] **Step 2: Replace the default build and test targets**

Implement `all`, `test`, and `clean` so plain `make` builds the three Rust executables, `make test` runs all current Rust test suites, and `make clean` performs all Cargo and executable cleanup. Update manifest and assembly-script paths to standard names.

- [ ] **Step 3: Verify the default build**

Run `make` and `./SOAPdenovo-63mer`, `./SOAPdenovo-127mer`, and `./SOAPdenovo-fusion`. Expected: all three binaries exist and display CLI usage.

- [ ] **Step 4: Commit**

Commit the Rust-only default build changes.

### Task 2: Remove legacy sources and oracle-only tooling

**Files:**
- Delete: `standardPregraph/`, `sparsePregraph/`, `fusion/`
- Delete: `rust/mer127/`, `rust/db*/`, `rust/compile_commands.*.json`
- Delete: `benchmarks/scripts/build_native.sh`, `compare_rust.py`, `compare_quast.py`, `refresh_baseline.py`, and `generate_compile_commands.py`
- Delete: `rust/prepare_mer127.py`
- Modify: `.gitignore`

**Interfaces:**
- Consumes: the Rust-only Makefile from Task 1.
- Produces: no active dependency on legacy sources or native-oracle scripts.

- [ ] **Step 1: Inventory references**

Search for `SOAPdenovo-rust-`, `make rust`, `build_native.sh`, `compare_rust.py`, `compare_quast.py`, and `refresh_baseline.py` before deleting anything. Historical result text may remain when clearly labeled as historical evidence.

- [ ] **Step 2: Remove legacy sources and oracle-only scripts**

Delete the listed source directories and tools. Keep generated Rust crates, benchmark data, fixtures, manifests, and accepted reports.

- [ ] **Step 3: Verify build independence**

Run `make clean && make && make test`. Expected: successful build and all test suites pass without legacy sources.

- [ ] **Step 4: Commit**

Commit the source and tooling removal.

### Task 3: Update documentation and perform final verification

**Files:**
- Modify: `README.md`
- Modify: `docs/RUST.md`
- Modify: `INSTALL`
- Modify: `.gitignore` if additional generated artifacts need exclusion

**Interfaces:**
- Produces: user-facing instructions that require only `make`, `make test`, and `make clean` with standard executable names.

- [ ] **Step 1: Update all active documentation**

Replace `make rust`, `make rust-test`, `make rust-clean`, and `SOAPdenovo-rust-*` with the new commands and names. Replace oracle-build reproduction commands with `run_benchmarks.sh` and `evaluate.sh`. Describe removed native scripts only as historical implementation/benchmark context, not installation options.

- [ ] **Step 2: Check active references**

Search active scripts and documentation for removed commands and paths. Expected: no active dependency on them; historical benchmark report references remain valid.

- [ ] **Step 3: Verify clean behavior and assembly smoke test**

Run `make clean && make && make test`, run a small assembly from `benchmarks/fixtures/sparse.config`, and verify nonempty `.contig` and `.scafSeq`. Run `make clean` and confirm all three standard executables are absent. Remove temporary smoke output and Finder metadata.

- [ ] **Step 4: Final status and commit**

Run `git diff --check`, `git status --short`, and `git log --oneline -5`. Expected: only intended committed changes and no leftovers. Commit the documentation and final cleanup.

- [ ] **Step 5: Review**

Perform a focused read-only review of the build/scripts/docs changes and correct any remaining removed-name references or build regressions before the final commit.
