"""Write the validation page of each `_u` and `_propagate` function from its spec.

A page copies the page of the plain function and takes title, signature,
summary, sources and routes from the spec of the new function. The report
has no entry for these functions, so the report values are `no report entry`.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAME_RE = re.compile(r"(.+?)(_u|_propagate)")
ROW_RE = re.compile(r"(\n\| f(?:64|32) \| [^|]+\| [^|]+\| [^|]+\| )[^|\n]*\|")
MIN_QUOTED = 2


def scalar(value: str) -> str:
    """Strip blanks and one pair of double quotes."""
    value = value.strip()
    if len(value) >= MIN_QUOTED and value[0] == value[-1] == '"':
        return value[1:-1]
    return value


def field(text: str, key: str) -> str:
    """Return the single-line scalar `key` of a spec."""
    for line in text.splitlines():
        if line.startswith(key + ": "):
            return scalar(line.removeprefix(key + ": "))
    message = f"missing {key}"
    raise SystemExit(message)


def block(spec: str, key: str) -> list[str]:
    """Return the indented lines after `key:` of a spec."""
    out = []
    for line in spec.split(key + ":\n", 1)[1].splitlines():
        if not line.startswith(" "):
            break
        out.append(line.strip())
    return out


def sources(spec: str) -> list[str]:
    """Return the bullet lines of the Sources section."""
    out: list[str] = []
    for raw in block(spec, "citations"):
        line = raw.removeprefix("- ")
        key, value = line.split(": ", 1)
        if key == "source":
            out.append("- source: " + scalar(value))
        else:
            out[-1] += f"; {key}: {scalar(value)}"
    return out


def routes(spec: str) -> list[str]:
    """Return the bullet lines of the Validation routes section."""
    out: list[str] = []
    for line in block(spec, "validation"):
        if line.startswith("- route: "):
            out.append("- Route " + scalar(line.removeprefix("- route: ")) + ":")
        elif line.startswith("what: "):
            out[-1] += " " + scalar(line.removeprefix("what: "))
        elif line.startswith("test: "):
            out[-1] += f" (test: {scalar(line.removeprefix('test: '))})"
    return out


def replace_section(page: str, heading: str, lines: list[str]) -> str:
    """Replace the body of the section `heading`."""
    pat = re.compile(rf"(## {re.escape(heading)}\n\n).*?(\n\n## )", re.DOTALL)
    # chained return keeps the replacement on one line
    return pat.sub(lambda m: m.group(1) + "\n".join(lines) + m.group(2), page, count=1)


def main() -> None:
    """Write one page for each matching spec."""
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        spec = path.read_text()
        name = field(spec, "name")
        match = NAME_RE.fullmatch(name)
        if not match:
            continue
        duct = field(spec, "module") == "duct_laminar"
        folder = "docs/expansion/validation" if duct else "docs/validation"
        src = ROOT / folder / f"{match.group(1)}.md"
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
        page = ROW_RE.sub(lambda m: m.group(1) + "no report entry |", page)
        (ROOT / folder / f"{name}.md").write_text(page)
        sys.stdout.write(f"wrote {folder}/{name}.md\n")


if __name__ == "__main__":
    main()
