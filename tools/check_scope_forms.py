"""Gate check: each in-scope C function has a _u or _propagate form in the C header.

The scope page is docs/uncertainty-scope.md; the header is the optional C uncertainty header.
Standard library only.

Run from the repository root: `python3 -I tools/check_scope_forms.py`. A name without such a form
fails the check; remove a form from the header and the check fails.
"""
import re
import sys
from pathlib import Path

SCOPE = "docs/uncertainty-scope.md"
HEADER = "capi/include/ricemath_fluid_friction_uncertain.h"
ROW = re.compile(r"^\| `c:(rm_friction_\w+)` \| (in scope)\b")


def scope_names(text: str) -> list[str]:
    """Return the C names that the scope page marks in scope."""
    return [m.group(1) for ln in text.splitlines() if (m := ROW.match(ln))]


def missing(names: list[str], header: str) -> list[str]:
    """Return the names with no `<name>_u` or `<base>_propagate` declaration in the header."""
    out = []
    for name in names:
        base = name.removesuffix("_f32")
        suffix = "_f32" if name.endswith("_f32") else ""
        forms = (f"{base}{suffix}_u", f"{base}_propagate{suffix}")
        if not any(re.search(rf"\b{re.escape(f)}\s*\(", header) for f in forms):
            out.append(name)
    return out


def main() -> int:
    """Compare the scope page with the header."""
    names = scope_names(Path(SCOPE).read_text())
    bad = missing(names, Path(HEADER).read_text())
    if bad:
        print("in scope but no _u or _propagate form in the C header:", ", ".join(bad))
        return 1
    print(f"scope forms ok: {len(names)} in-scope C names")
    return 0


if __name__ == "__main__":
    sys.exit(main())
