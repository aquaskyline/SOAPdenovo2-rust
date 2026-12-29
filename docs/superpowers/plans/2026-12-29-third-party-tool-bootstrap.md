# Third-Party Tool Bootstrap Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Recreate excluded third-party benchmark tools automatically without downloading genome reads.

**Architecture:** Extend the existing manifest-driven downloader with a tools-only mode and invoke it from evaluation. Reuse the pinned QUAST archive, checksum validation, virtual environment, and minimap2 build logic.

**Tech Stack:** Python 3 standard library, Bash, Make, Python `unittest`.

**Spec:** `docs/superpowers/specs/2026-12-29-third-party-tool-bootstrap-design.md`

## Global Constraints

- Preserve no-argument full-download behavior.
- Do not require FASTQ or reference entries in tools-only mode.
- Reuse QUAST 5.3.0 and `setuptools==80.9.0` provenance.
- Avoid network and compilation when valid tools are already installed.

## Review Focus

- Missing QUAST installation must be recreated before evaluation: `test_evaluate_bootstraps_missing_tools`.
- Tools-only mode must ignore FASTQ entries: `test_tools_only_does_not_require_reads`.
- Existing tools must not be downloaded again: `test_tools_only_uses_cached_components`.
- No-argument downloads must still process all manifest entries: `test_default_mode_preserves_full_download`.
- Invalid cached archives must retain checksum enforcement: existing `download()` MD5 path and real tools-only verification.

---

### Task 1: Tools-only bootstrap and evaluation integration

**Files:**
- Modify: `benchmarks/scripts/download_data.py`
- Modify: `benchmarks/scripts/evaluate.sh`
- Modify: `benchmarks/tests/test_evaluate.py`
- Create: `benchmarks/tests/test_download_data.py`
- Modify: `benchmarks/README.md`
- Modify: `docs/RUST.md`

**Interfaces:**
- Consumes: existing `download(entry)`, `extract_quast(archive)`, and `setup_python_tools()` functions.
- Produces: CLI `python3 benchmarks/scripts/download_data.py --tools-only`; evaluation calls it before `verify_inputs.py` or QUAST.

- [x] **Step 1: Write failing tests**

`test_tools_only_does_not_require_reads` runs a copied downloader with a manifest containing one fake QUAST entry and no reads. It stubs setup functions at module level and asserts only the QUAST entry is processed. `test_default_mode_preserves_full_download` uses a temporary complete minimal manifest and proves no-argument mode attempts full validation. `test_evaluate_bootstraps_missing_tools` makes the copied downloader write marker files and asserts evaluation invokes it with `--tools-only` before the fake QUAST executable runs. `test_incomplete_quast_is_reextracted` requires repair when `quast.py` exists without `quast_libs/minimap2/Makefile`; `test_complete_quast_skips_archive_download` proves a complete installation needs no archive.

- [x] **Step 2: Run tests to verify they fail**

Run: `python3 -m unittest discover -s benchmarks/tests -v`
Expected: tools-only invocation is rejected or full-download validation is attempted, and evaluation does not call the tools-only bootstrap.

- [x] **Step 3: Implement tools-only setup**

Parse only the optional `--tools-only` argument. In that mode, skip the archive when `quast.py` and `quast_libs/minimap2/Makefile` are present; otherwise process only `kind == "quast"` entries and return before paired-read validation. Extract into a staging sibling, validate both required files, and use rename-based replacement with backup recovery for incomplete installations. Make `setup_python_tools()` skip pip installation when `setuptools==80.9.0` is present and skip minimap2 compilation when the expected binary is present; retain QUAST version validation. Add the tools-only call near the start of `evaluate.sh`.

- [x] **Step 4: Run focused and complete tests**

Run: `python3 -m unittest discover -s benchmarks/tests -v && make test`
Expected: all tests pass with zero failures.

- [x] **Step 5: Verify real cached setup and documentation**

Run `python3 benchmarks/scripts/download_data.py --tools-only` and require QUAST v5.3.0 validation without read validation. Document explicit tools-only setup and automatic evaluation bootstrap. Run `git diff --check` and remove generated caches/build products with `make clean`.

- [x] **Step 6: Commit**

```bash
git add benchmarks/scripts/download_data.py benchmarks/scripts/evaluate.sh benchmarks/tests docs/superpowers benchmarks/README.md docs/RUST.md
git commit -m "Bootstrap excluded benchmark tools automatically"
```
