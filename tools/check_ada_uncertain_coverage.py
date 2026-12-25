"""Check that each function with a C uncertainty form has an uncertainty form in ada/.

Usage: check_ada_uncertain_coverage.py [C_HEADER_DIR] [ADA_SRC_DIR]

The list is made on each run from the C headers (`rm_friction_<name>_u` and
`rm_friction_<name>_propagate`; the `_f32` form counts with its f64 form) and
from the functions declared in the Ada uncertainty packages
(`*generic_uncertain*.ads`, names compared without case). Each missing name is
printed in byte order, one on each line. Exit 1 when a name is missing or when
an entry of EXEMPT has an empty reason or a reason that says "not written yet";
exit 0 otherwise. Standard library only.
"""
import re
import sys
from pathlib import Path

# Function (C name without the rm_friction_ prefix) -> reason it has no Ada form.
# "Not written yet" is not a reason. Empty by design today: every function has a form.
EXEMPT: dict[str, str] = {}

ROOT = Path(__file__).resolve().parent.parent
C_FORM = re.compile(r"\brm_friction_([a-z0-9_]+?)(?:_f32)?_(u|propagate)(?:_f32)?\s*\(")
ADA_FUNCTION = re.compile(r"^\s*function\s+([A-Za-z0-9_]+)", re.MULTILINE)
NOT_A_REASON = re.compile(r"not\s+(yet\s+)?(been\s+)?written(\s+yet)?", re.IGNORECASE)


def c_functions(header_dir: Path) -> set[str]:
    """Return the C names that have a _u or a _propagate form."""
    names: set[str] = set()
    for header in sorted(header_dir.glob("*.h")):
        text = header.read_text(encoding="utf-8")
        names.update(m.group(1) for m in C_FORM.finditer(text))
    return names


def ada_forms(ada_dir: Path) -> set[str]:
    """Return the lower-case names of functions in the Ada uncertainty packages."""
    found: set[str] = set()
    for spec in sorted(ada_dir.glob("*generic_uncertain*.ads")):
        text = spec.read_text(encoding="utf-8")
        found.update(m.group(1).lower() for m in ADA_FUNCTION.finditer(text))
    return found


def bad_reasons() -> list[str]:
    """Return the EXEMPT names whose reason is empty or says "not written yet"."""
    return sorted(
        n for n, r in EXEMPT.items() if not r.strip() or NOT_A_REASON.search(r)
    )


def missing(header_dir: Path, ada_dir: Path) -> list[str]:
    """Return the C names without an Ada form, in byte order."""
    have = ada_forms(ada_dir)
    out = [
        name
        for name in c_functions(header_dir)
        if name not in have and not (name in EXEMPT and EXEMPT[name].strip())
    ]
    return sorted(out, key=lambda s: s.encode("utf-8"))


def main(argv: list[str]) -> int:
    """Run the check; return the exit code."""
    header_dir = Path(argv[1]) if len(argv) > 1 else ROOT / "capi" / "include"
    ada_dir = Path(argv[2]) if len(argv) > 2 else ROOT / "ada" / "src"
    bad = bad_reasons()
    for name in bad:
        print(f"bad reason for exempt entry: {name}")
    names = missing(header_dir, ada_dir)
    for name in names:
        print(name)
    return 1 if (bad or names) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
