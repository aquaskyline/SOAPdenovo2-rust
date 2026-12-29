#!/usr/bin/env python3
import hashlib
import platform
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BINARIES = {
    "SOAPdenovo-63mer": "binary_63mer",
    "SOAPdenovo-127mer": "binary_127mer",
    "SOAPdenovo-fusion": "binary_fusion",
}


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    lines = [
        f"source_revision={command('git', 'rev-parse', 'HEAD')}",
        f"source_dirty={'true' if command('git', 'status', '--porcelain', '--', '.', ':!benchmarks/results') else 'false'}",
        f"target_platform={platform.system().lower()}/{platform.machine()}",
        f"rust_toolchain={command('rustc', '--version')}",
        f"cargo_toolchain={command('cargo', '--version')}",
        "build_flags=target-cpu=native; full LTO for standard63; thin LTO for standard127/fusion; "
        + ("ARM64 crc32x" if platform.machine().lower() in ("arm64", "aarch64") else "portable CRC table")
        + "; RUSTC_BOOTSTRAP=1",
        f"htslib_version={command('pkg-config', '--modversion', 'htslib')}",
        f"htslib_libdir={command('pkg-config', '--variable=libdir', 'htslib')}",
    ]
    for binary, key in BINARIES.items():
        path = ROOT / binary
        if not path.is_file():
            raise SystemExit(f"missing Rust binary: {binary}")
        lines.append(f"{key}_sha256={sha256(path)}")
        inspection = ("ldd", binary) if platform.system() == "Linux" else ("otool", "-L", binary)
        lines.append(f"{key}_linked_libraries={command(*inspection).replace(chr(10), ' | ')}")
    output = ROOT / "benchmarks/results/build/current-manifest.txt"
    output.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
