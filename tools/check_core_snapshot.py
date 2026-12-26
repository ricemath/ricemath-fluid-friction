#!/usr/bin/env python3
"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]      (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test   (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file. A missing, extra,
changed or linked file fails and the file is named. Standard library only.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    """Return a list of problem texts for the folder."""
    problems = []
    snap = os.path.join(folder, "SNAPSHOT")
    if os.path.islink(snap) or not os.path.isfile(snap):
        return [f"{snap}: missing or linked"]
    expected = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if len(parts) == 3 and parts[0] == "file":
                expected[parts[2]] = parts[1]
    found = set()
    for root, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                problems.append(f"{os.path.relpath(full, folder)}: linked file")
        for name in files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if rel != "SNAPSHOT" and not os.path.islink(full):
                found.add(rel)
    for rel, digest in sorted(expected.items()):
        full = os.path.join(folder, rel)
        if rel not in found:
            problems.append(f"{rel}: missing")
            continue
        with open(full, "rb") as fh:
            actual = hashlib.sha256(fh.read()).hexdigest()
        if actual != digest:
            problems.append(f"{rel}: changed")
    for rel in sorted(found - set(expected)):
        problems.append(f"{rel}: extra")
    return problems


def self_test():
    base = os.path.join("target", "core-snapshot-selftest")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(base)
    cases = {
        "changed": lambda d: open(os.path.join(d, "src/measured.rs"), "ab").write(b"x"),
        "missing": lambda d: os.remove(os.path.join(d, "src/lib.rs")),
        "extra": lambda d: open(os.path.join(d, "extra.txt"), "w").write("x"),
        "linked": lambda d: (os.remove(os.path.join(d, "NOTICE")),
                             os.symlink("README.md", os.path.join(d, "NOTICE"))),
    }
    names = {"changed": "src/measured.rs", "missing": "src/lib.rs",
             "extra": "extra.txt", "linked": "NOTICE"}
    for case, mutate in cases.items():
        copy = os.path.join(base, case)
        shutil.copytree(DEFAULT, copy)
        mutate(copy)
        out = check(copy)
        if not any(names[case] in p for p in out):
            print(f"self-test {case}: not detected: {out}")
            return 1
    shutil.rmtree(base, ignore_errors=True)
    if check(DEFAULT):
        print("self-test: the real folder fails")
        return 1
    print("check_core_snapshot self-test ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}")
    if problems:
        return 1
    print("check_core_snapshot ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
