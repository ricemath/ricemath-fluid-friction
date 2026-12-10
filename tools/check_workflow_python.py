"""Check that each workflow job running pip install sets up its own Python (stdlib only, offline).

A job fails, with the file and line, when a run line runs pip install and no earlier step of
the same job uses actions/setup-python. The macOS runners have no python3 that accepts pip install.
Usage: check_workflow_python.py [--self-test] [workflow-dir-or-file ...]
"""

import re
import sys
from pathlib import Path

JOB = re.compile(r"^  [A-Za-z0-9_-]+:\s*$")
SETUP_PYTHON = re.compile(r"^\s*-?\s*uses:\s*actions/setup-python@")
PIP_INSTALL = re.compile(r"\bpip3?\s+install\b|-m\s+pip\s+install\b")


def check_text(text: str, name: str = "<text>") -> list[str]:
    """Return a list of 'name:line: message' errors for one workflow text."""
    errors = []
    in_jobs = False
    has_setup = False
    for number, line in enumerate(text.splitlines(), 1):
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if re.match(r"^\S", line):
            in_jobs = False
        if not in_jobs or line.lstrip().startswith("#"):
            continue
        if JOB.match(line):
            has_setup = False
        elif SETUP_PYTHON.match(line):
            has_setup = True
        elif PIP_INSTALL.search(line) and not has_setup:
            errors.append(
                f"{name}:{number}: runs pip install with no actions/setup-python step "
                "before it in this job"
            )
    return errors


BAD = (
    "jobs:\n  build:\n    steps:\n      - uses: actions/checkout@x\n"
    "      - run: python3 -m pip install maturin\n"
)
GOOD = (
    "jobs:\n  build:\n    steps:\n      - uses: actions/checkout@x\n"
    "      - uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v7.1.0\n"
    '        with:\n          python-version: "3.12"\n'
    "      - run: python3 -m pip install maturin\n"
)
OTHER_JOB = (
    "jobs:\n  a:\n    steps:\n      - run: pip install x\n  b:\n    steps:\n"
    "      - uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0\n"
    "      - run: pip install y\n"
)


def self_test() -> int:
    """Return the number of failed self-test cases (0 when all pass)."""
    failures = 0
    if len(check_text(BAD, "bad")) != 1:
        print("self-test: a job without setup-python must fail", file=sys.stderr)
        failures += 1
    if check_text(GOOD, "good"):
        print("self-test: a job with setup-python before pip install must pass", file=sys.stderr)
        failures += 1
    if len(check_text(OTHER_JOB, "other")) != 1:
        print("self-test: setup-python in another job must not count", file=sys.stderr)
        failures += 1
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test if asked, then check the given workflow files or directories."""
    if argv and argv[0] == "--self-test":
        if self_test():
            return 1
        argv = argv[1:]
    targets = [Path(a) for a in argv] or [Path(".github/workflows")]
    files = []
    for target in targets:
        if target.is_dir():
            files += sorted(target.glob("*.yml")) + sorted(target.glob("*.yaml"))
        else:
            files.append(target)
    errors = []
    for path in files:
        errors += check_text(path.read_text(encoding="utf-8"), str(path))
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
