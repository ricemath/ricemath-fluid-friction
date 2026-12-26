"""Gate check of spec/*.yaml (standard library only).

Run it with: python3 -I tools/check_specs.py

Each spec names an existing function module declared in src/lib.rs, has the keys below, a
`read:` value for each citation, the routes O, X and P with a test file, and a fixture name
that has rows in tests/fixtures/friction.tsv (or `pressure` / `all`). Each `pub fn` of a
function module has a spec; a spec has status `implemented` exactly when its function
exists, and then its test files exist.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "laminar",
    "colebrook",
    "limits",
    "explicit_1947_1973",
    "explicit_1976_1980",
    "explicit_1980_1983",
    "explicit_1984_2002",
    "explicit_2006_2009",
    "explicit_2010_2011",
    "dispatch",
    "pressure",
    "duct_laminar",
    "whole_task",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "signature",
    "summary",
    "fluids_function",
    "fixture",
    "formula_tex",
    "range_note",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}


def _find_functions(lib: str, errors: list) -> dict:
    """Map each pub fn of the function modules to its module."""
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        source = path.read_text(encoding="utf-8")
        for name in re.findall(r"^pub fn (\w+)", source, re.MULTILINE):
            fns[name] = mod
        for match in re.finditer(
            r"(?:re_ed_uncertain|one_real_uncertain)!\(\s*\w+\s*,\s*(\w+)\s*,\s*(\w+)",
            source,
        ):
            for name in match.groups():
                fns[name] = mod
    return fns


def _check_header(where: object, top: dict, fixture_names: set, errors: list) -> None:
    """Check the module, signature and fixture keys of a spec."""
    name, mod = top["name"], top["module"]
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
    if f"pub fn {name}<" not in top["signature"]:
        errors.append(f"{where}: signature does not name pub fn {name}")
    if top["fixture"] not in fixture_names | {"pressure", "all"}:
        errors.append(
            f"{where}: fixture {top['fixture']} has no rows in tests/fixtures/friction.tsv"
        )


def _check_citations(where: object, text: str, errors: list) -> None:
    """Check the read: values, via: lines and routes of a spec."""
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    via_reads = re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)
    if len(via_reads) != len(re.findall(r"^\s+via:", text, re.MULTILINE)):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")


def _check_status(where: object, text: str, top: dict, fns: dict, errors: list) -> None:
    """Check that the status matches the existence of the function."""
    name, mod, status = top["name"], top["module"], top["status"]
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    exists = fns.get(name) == mod
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif exists != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but pub fn {name} in src/{mod}.rs exists: {exists}"
        )
    elif status == "implemented":
        errors.extend(f"{where}: test file {t} missing" for t in tests if not (ROOT / t).is_file())


def _check_spec(spec: pathlib.Path, fixture_names: set, fns: dict, errors: list) -> str | None:
    """Check one spec file and return its name, or None when keys are missing."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [k for k in KEYS if k not in top]
    if missing:
        errors.append(f"{where}: missing keys {missing}")
        return None
    if spec.stem != top["name"]:
        errors.append(f"{where}: file name differs from name {top['name']}")
    _check_header(where, top, fixture_names, errors)
    if re.search(r"\[[0-9]+\]_", top.get("summary", "")):
        errors.append(
            f"{where}: summary has a reference mark such as [1]_; name the source in words"
        )
    _check_citations(where, text, errors)
    _check_status(where, text, top, fns, errors)
    return top["name"]


def _plain_name(name: str) -> str | None:
    """Return the plain function of a `_u`, `_u_f32` or `_propagate` name, or None."""
    for suffix in ("_u_f32", "_u", "_propagate"):
        if name.endswith(suffix):
            return name[: -len(suffix)]
    return None


def main() -> None:
    """Check every spec against the function modules and exit 1 on any error."""
    errors: list = []
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fixture = (ROOT / "tests" / "fixtures" / "friction.tsv").read_text(encoding="utf-8")
    fixture_names = {
        line.split("\t", 1)[0] for line in fixture.splitlines() if not line.startswith("#")
    }
    duct_fixture = (ROOT / "tests/data/duct_laminar.tsv").read_text(encoding="utf-8")
    fixture_names.update(
        line.split("\t", 1)[0]
        for line in duct_fixture.splitlines()
        if not line.startswith(("#", "function"))
    )
    fns = _find_functions(lib, errors)
    seen = set()
    for spec in sorted((ROOT / "spec").glob("*.yaml")):
        name = _check_spec(spec, fixture_names, fns, errors)
        if name is not None:
            seen.add(name)
    errors.extend(
        f"src/{mod}.rs: pub fn {n} has no spec/{n}.yaml"
        for n, mod in fns.items()
        if n not in seen and _plain_name(n) not in seen
    )
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(
        f"check_specs: {len(seen)} specs, {len(fns)} public functions implemented, all consistent"
    )


if __name__ == "__main__":
    main()
