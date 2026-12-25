"""Write python/pyo3/src/keep.rs from the C headers, or check that it is current (--check).

keep.rs holds one static array with a pointer to each exported C function, so the linker keeps
the exports in the module file. The names come from the headers, never from a hand list.
Usage: python3 -I tools/gen_keep.py [--check]
Standard library only.
"""

import importlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(Path(__file__).resolve().parent))
read_declarations = importlib.import_module("check_c_exports").read_declarations

HEADERS = [
    "capi/include/ricemath_fluid_friction.h",
    "capi/include/ricemath_fluid_friction_uncertain.h",
]
TARGET = ROOT / "python/pyo3/src/keep.rs"
CRATE = "ricemath_fluid_friction_capi"


def module(name: str) -> str:
    """Return the module prefix of a function: measured calls end in _u and live in `measured`."""
    return "measured::" if name.endswith("_u") else ""


def render(names: list[str]) -> str:
    """Return the text of keep.rs for the sorted function names."""
    lines = [
        "//! Pointers to every exported C function, so the linker keeps them in the module file.",
        "//! Made by `tools/gen_keep.py` from the C headers. Do not edit by hand.",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer for each exported C function.",
        "#[used]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(names)}] = [",
    ]
    for name in names:
        one = f"    AtomicPtr::new({CRATE}::{module(name)}{name} as *mut ()),"
        if len(one) <= 100:
            lines.append(one)
        else:
            inner = f"        {CRATE}::{module(name)}{name} as *mut (),"
            if len(inner) <= 100:
                lines += ["    AtomicPtr::new(", inner, "    ),"]
            else:
                lines += [
                    "    AtomicPtr::new(",
                    f"        {CRATE}::{module(name)}{name}",
                    "            as *mut (),",
                    "    ),",
                ]
    lines += ["];", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write or check keep.rs; return the exit code."""
    names = sorted(read_declarations([str(ROOT / h) for h in HEADERS]))
    if not names:
        print("gen_keep: no declarations found in the headers", file=sys.stderr)
        return 1
    text = render(names)
    if "--check" in argv:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            message = "gen_keep: python/pyo3/src/keep.rs is not current; run tools/gen_keep.py"
            print(message, file=sys.stderr)
            return 1
        print(f"gen_keep: keep.rs lists {len(names)} functions OK")
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
