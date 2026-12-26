"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]      (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test   (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails and the file is named. Standard library only.
"""
import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def read_expected(snap: Path) -> dict[str, str]:
    """Map path to digest from the `file <sha256> <path>` lines."""
    expected = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            expected[parts[2]] = parts[1]
    return expected


def scan(root: Path) -> tuple[set[str], list[str]]:
    """Return (regular file names, linked names) below root."""
    found, linked = set(), []
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root).as_posix()
        if path.is_symlink():
            linked.append(f"{rel}: linked file")
        elif path.is_file() and rel != "SNAPSHOT":
            found.add(rel)
    return found, linked


def check(folder: str | Path) -> list[str]:
    """Return a list of problem texts for the folder."""
    root = Path(folder)
    snap = root / "SNAPSHOT"
    if snap.is_symlink() or not snap.is_file():
        return [f"{snap}: missing or linked"]
    expected = read_expected(snap)
    found, problems = scan(root)
    for rel, digest in sorted(expected.items()):
        if rel not in found:
            problems.append(f"{rel}: missing")
        elif hashlib.sha256((root / rel).read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed")
    problems.extend(f"{rel}: extra" for rel in sorted(found - set(expected)))
    return problems


def _link(d: Path) -> None:
    """Replace NOTICE with a link."""
    (d / "NOTICE").unlink()
    (d / "NOTICE").symlink_to("README.md")


def _append(d: Path) -> None:
    """Change one byte of measured.rs."""
    with (d / "src/measured.rs").open("ab") as fh:
        fh.write(b"x")


CASES = {
    "changed": (_append, "src/measured.rs"),
    "missing": (lambda d: (d / "src/lib.rs").unlink(), "src/lib.rs"),
    "extra": (lambda d: (d / "extra.txt").write_text("x"), "extra.txt"),
    "linked": (_link, "NOTICE"),
}


def self_test() -> int:
    """Mutate copies of the folder; each change must be named."""
    base = Path("target") / "core-snapshot-selftest"
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    for case, (mutate, name) in CASES.items():
        copy = base / case
        shutil.copytree(DEFAULT, copy, symlinks=True)
        mutate(copy)
        out = check(copy)
        if not any(name in p for p in out):
            print(f"self-test {case}: not detected: {out}")
            return 1
    shutil.rmtree(base, ignore_errors=True)
    if check(DEFAULT):
        print("self-test: the real folder fails")
        return 1
    print("check_core_snapshot self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the check or the self test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    problems = check(argv[1] if len(argv) > 1 else DEFAULT)
    for p in problems:
        print(f"check_core_snapshot: {p}")
    if problems:
        return 1
    print("check_core_snapshot ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
