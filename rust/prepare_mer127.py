#!/usr/bin/env python3
"""Expand GNU switch ranges so C2Rust can translate the 127-mer primitives."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
source = (ROOT / "standardPregraph/kmer.c").read_text().split("#else", 1)[0]
position = 0
result = []
pattern = re.compile(r"switch\s*\(\s*(\w+)\s*\)\s*\{")
while match := pattern.search(source, position):
    opening = source.find("{", match.start())
    depth = 1
    closing = opening + 1
    while depth:
        if source[closing] == "{":
            depth += 1
        elif source[closing] == "}":
            depth -= 1
        closing += 1
    body = source[opening + 1:closing - 1]
    if "... " not in body:
        continue
    result.append(source[position:match.start()])
    first = True
    for line in body.splitlines():
        case = re.match(r"(\s*)case\s+(\d+)\s+\.\.\.\s+(\d+):", line)
        if case:
            indent, low, high = case.groups()
            keyword = "if" if first else "else if"
            if not first:
                result.append("    }")
            result.append(f"{indent}{keyword} ( {match.group(1)} >= {low} && {match.group(1)} <= {high} )")
            result.append("    {")
            first = False
        elif not re.match(r"\s*break\s*;", line):
            result.append(line)
    result.append("    }")
    position = closing
result.append(source[position:])
transformed = "#define MER127\n" + "\n".join(result) + "\n#endif\n"
transformed = transformed.replace("  ubyte8 mask;\n", "  ubyte8 mask;\n  if ( dis == 0 )\n    {\n      return word;\n    }\n", 1)
target = ROOT / "rust/mer127/kmer.c"
target.parent.mkdir(exist_ok=True)
target.write_text(transformed)
