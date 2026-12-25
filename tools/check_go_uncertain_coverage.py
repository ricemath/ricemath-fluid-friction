"""Check that each function with a C uncertainty form has a Go uncertainty form.

Usage: check_go_uncertain_coverage.py [C_HEADER_DIR] [GO_DIR]

The list is made on each run from the C headers (`rm_friction_<name>_u` and
`rm_friction_<name>_propagate`; the `_f32` form counts with its f64 form) and
from the exported `<Name>U` and `<Name>Propagate` names in the Go package.
Each missing name is printed in byte order, one on each line. Exit 1 when a
name is missing or when an entry of EXEMPT has an empty reason; exit 0 otherwise.
Standard library only.
"""
import re
import sys
from pathlib import Path

# Function (C name without the rm_friction_ prefix) -> reason it has no Go form.
# "Not written yet" is not a reason. Empty by design today.
EXEMPT: dict[str, str] = {}

ROOT = Path(__file__).resolve().parent.parent
C_FORM = re.compile(r"\brm_friction_([a-z0-9_]+?)(?:_f32)?_(u|propagate)(?:_f32)?\s*\(")
GO_FORM = re.compile(r"^(?:func\s+|\t|var\s+)([A-Z][A-Za-z0-9]*)(U|Propagate)\b", re.MULTILINE)
NUMBER_WORD = {"1": "One", "2": "Two"}


def c_functions(header_dir: Path) -> set[str]:
    """Return the C names that have a _u or a _propagate form."""
    names: set[str] = set()
    for header in sorted(header_dir.glob("*.h")):
        text = header.read_text(encoding="utf-8")
        names.update(m.group(1) for m in C_FORM.finditer(text))
    return names


def go_name(c_name: str) -> str:
    """Map a C name to the Go base name (brkic_2011_1 -> Brkic2011One)."""
    parts = c_name.split("_")
    out = []
    for i, part in enumerate(parts):
        if i > 0 and part in NUMBER_WORD and re.fullmatch(r"\d{4}", parts[i - 1]):
            out.append(NUMBER_WORD[part])
        else:
            out.append(part[:1].upper() + part[1:])
    return "".join(out)


def go_forms(go_dir: Path) -> set[tuple[str, str]]:
    """Return (base name, form) for each exported U or Propagate name in go_dir."""
    found: set[tuple[str, str]] = set()
    for src in sorted(go_dir.glob("*.go")):
        if src.name.endswith("_test.go"):
            continue
        text = src.read_text(encoding="utf-8")
        found.update((m.group(1), m.group(2)) for m in GO_FORM.finditer(text))
    return found


def missing(header_dir: Path, go_dir: Path) -> list[str]:
    """Return the C names without a Go U and Propagate form, in byte order."""
    have = go_forms(go_dir)
    out = []
    for name in c_functions(header_dir):
        if name in EXEMPT and EXEMPT[name].strip():
            continue
        base = go_name(name)
        if (base, "U") not in have or (base, "Propagate") not in have:
            out.append(name)
    return sorted(out, key=lambda s: s.encode("utf-8"))


def main(argv: list[str]) -> int:
    """Run the check; return the exit code."""
    header_dir = Path(argv[1]) if len(argv) > 1 else ROOT / "capi" / "include"
    go_dir = Path(argv[2]) if len(argv) > 2 else ROOT / "go"
    bad = sorted(n for n, reason in EXEMPT.items() if not reason.strip())
    for name in bad:
        print(f"empty reason for exempt entry: {name}")
    names = missing(header_dir, go_dir)
    for name in names:
        print(name)
    return 1 if (bad or names) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
