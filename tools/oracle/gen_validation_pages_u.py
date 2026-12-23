#!/usr/bin/env python3
"""Write the validation page of each `_u` and `_propagate` function from its spec.

A page copies the page of the plain function and takes title, signature,
summary, sources and routes from the spec of the new function. The report
has no entry for these functions, so the report values are `no report entry`.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def scalar(v):
    v = v.strip()
    if len(v) >= 2 and v[0] == '"' and v[-1] == '"':
        return v[1:-1]
    return v


def field(text, key):
    for line in text.splitlines():
        if line.startswith(key + ": "):
            return scalar(line[len(key) + 2:])
    raise SystemExit(f"missing {key}")


def sources(spec):
    out = []
    block = spec.split("citations:\n", 1)[1].splitlines()
    for line in block:
        if not line.startswith(" "):
            break
        line = line.strip()
        if line.startswith("- "):
            line = line[2:]
        key, value = line.split(": ", 1)
        if key == "source":
            out.append("- source: " + scalar(value))
        else:
            out[-1] += f"; {key}: {scalar(value)}"
    return out


def routes(spec):
    out = []
    block = spec.split("validation:\n", 1)[1].splitlines()
    for line in block:
        if not line.startswith(" "):
            break
        line = line.strip()
        if line.startswith("- route: "):
            out.append("- Route " + scalar(line[9:]) + ":")
        elif line.startswith("what: "):
            out[-1] += " " + scalar(line[6:])
        elif line.startswith("test: "):
            out[-1] += f" (test: {scalar(line[6:])})"
    return out


def replace_section(page, heading, lines):
    pat = re.compile(r"(## %s\n\n).*?(\n\n## )" % re.escape(heading), re.S)
    return pat.sub(lambda m: m.group(1) + "\n".join(lines) + m.group(2), page, count=1)


def main():
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        spec = path.read_text()
        name = field(spec, "name")
        m = re.fullmatch(r"(.+?)(_u|_propagate)", name)
        if not m:
            continue
        base = m.group(1)
        folder = "docs/expansion/validation" if field(spec, "module") == "duct_laminar" else "docs/validation"
        src = ROOT / folder / f"{base}.md"
        lines = src.read_text().split("\n")
        lines[0] = f"# {name}"
        for i, line in enumerate(lines):
            if line.startswith("Signature: "):
                lines[i] = "Signature: " + field(spec, "signature")
                if not lines[i + 2].startswith("##"):
                    lines[i + 2] = field(spec, "summary")
                break
        page = "\n".join(lines)
        page = replace_section(page, "Sources", sources(spec))
        page = replace_section(page, "Validation routes", routes(spec))
        page = re.sub(r"(\n\| f(?:64|32) \| [^|]+\| [^|]+\| [^|]+\| )[^|\n]*\|",
                      lambda mm: mm.group(1) + "no report entry |", page)
        (ROOT / folder / f"{name}.md").write_text(page)
        print("wrote", folder, name)


if __name__ == "__main__":
    sys.exit(main())
