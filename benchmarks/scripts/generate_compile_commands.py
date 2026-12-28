#!/usr/bin/env python3
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CLANG = "/opt/homebrew/opt/llvm@20/bin/clang"


def command(source, include, define=None):
    flags = [CLANG, "-c", str(source), f"-I{include}", "-Wno-deprecated-declarations"]
    if define:
        flags.append(define)
    return {"directory": str(ROOT), "file": str(source), "command": " ".join(flags), "output": str(source.with_suffix(".o"))}


def main():
    target = ROOT / "rust"
    target.mkdir(exist_ok=True)
    for define, name in (("MER63", "63"), ("MER127", "127")):
        sources = sorted((ROOT / "standardPregraph").glob("*.c"))
        if name == "127":
            sources = [path for path in sources if path.name != "kmer.c"]
            sources.append(ROOT / "rust/mer127/kmer.c")
        entries = [
            command(path, ROOT / "standardPregraph/inc", f"-D{define}")
            for path in sources
        ]
        database = target / f"db{name}"
        database.mkdir(exist_ok=True)
        (database / "compile_commands.json").write_text(json.dumps(entries, indent=2) + "\n")
    entries = [
        command(path, ROOT / "fusion/inc")
        for path in sorted((ROOT / "fusion").glob("*.c"))
    ]
    database = target / "dbfusion"
    database.mkdir(exist_ok=True)
    (database / "compile_commands.json").write_text(json.dumps(entries, indent=2) + "\n")


if __name__ == "__main__":
    main()
