"""Coverage check: a function with a _u or _propagate form in the C header needs a _U form in XLL.

Usage: check_xll_uncertain.py [--header PATH] [--xll DIR] [--exception NAME=REASON ...]
Prints each missing name, one per line in alphabetical order. Exit 1 when a name is missing or an
exception has no real reason. The list is calculated each run; no file stores it.
"""
import argparse
import re
import sys
from pathlib import Path

# Functions that cannot have an uncertainty form: name -> reason. "Not written yet" is not a reason.
EXCEPTIONS = {}
BAD_REASONS = {"", "not written yet"}


def header_names(text: str) -> set[str]:
    """Names of the functions with a _u or _propagate form; the f32 form counts with its f64 form."""
    names = set()
    for m in re.finditer(r"\brm_friction_([a-z0-9_]+?)(_f32)?_(?:u|propagate)\s*\(", text):
        names.add(m.group(1))
    return names


def xll_names(xll_dir: str) -> set[str]:
    """Names that excel-xll/ has as a _u worksheet function."""
    names = set()
    text = ""
    for p in sorted(Path(xll_dir).rglob("*")):
        if p.suffix in (".c", ".h") and p.is_file():
            text += p.read_text(errors="replace") + "\n"
    for m in re.finditer(r"\bff_([a-z0-9_]+?)_u\s*\(", text):
        names.add(m.group(1))
    # Method rows: one X(name, ...) row per method; the DECLU_ macros make a _u form for each.
    if "ff_##n##_u" in text:
        for m in re.finditer(r"^\s*X\(([a-z0-9_]+),\s*(?:RE|ED|BOTH)\b", text, re.MULTILINE):
            names.add(m.group(1))
    return names


def main(argv: list[str] | None = None) -> int:
    """Run the check; return the exit status."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--header", default="capi/include/ricemath_fluid_friction_uncertain.h")
    ap.add_argument("--xll", default="excel-xll")
    ap.add_argument("--exception", action="append", default=[], help="NAME=REASON")
    a = ap.parse_args(argv)
    exc = dict(EXCEPTIONS)
    for item in a.exception:
        name, _, reason = item.partition("=")
        exc[name] = reason
    bad = sorted(n for n, r in exc.items() if r.strip().lower().rstrip(".") in BAD_REASONS)
    for n in bad:
        print(n)
        print(f"exception {n} has no real reason", file=sys.stderr)
    want = header_names(Path(a.header).read_text())
    have = xll_names(a.xll)
    missing = sorted(want - have - set(exc))
    for n in missing:
        print(n)
    return 1 if (missing or bad) else 0


if __name__ == "__main__":
    sys.exit(main())
