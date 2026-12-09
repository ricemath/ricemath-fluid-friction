"""Check the action pins of the GitHub workflows (standard library only, offline).

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not exist,
and when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.
Usage: check_action_pins.py [--self-test] [workflow-dir]
"""

import re
import sys
from pathlib import Path

# The commit that does not exist in pypa/gh-action-pypi-publish (the first release failed on it).
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@" + "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*-?\s*uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def check_text(text: str, name: str = "<text>") -> list[str]:
    """Return a list of 'name:line: message' errors for one workflow text."""
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            errors.append(f"{name}:{number}: pins the missing commit of {BAD_PYPI_PIN}")
            continue
        match = USES.match(line)
        if match and not FULL_SHA.fullmatch(match.group(2)):
            errors.append(
                f"{name}:{number}: {match.group(1)} is pinned to {match.group(2)}, "
                "not a 40-character lowercase sha"
            )
    return errors


def self_test() -> None:
    """Fail the process when the bad pin, a short sha or a correct file is judged wrongly."""
    good = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    bad_pin = good.replace("7245906fb61fa33a13554f9d5fb856fe61758086", "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b")
    short_sha = good.replace("7245906fb61fa33a13554f9d5fb856fe61758086", "7245906fb61f")
    cases = {"bad pin": (bad_pin, True), "short sha": (short_sha, True), "correct file": (good, False)}
    for label, (text, should_fail) in cases.items():
        if bool(check_text(text, label)) != should_fail:
            sys.exit("check_action_pins: self-test failed: " + label)


def main(argv: list[str]) -> None:
    """Run the self-test when asked, then check every workflow file in the folder."""
    if "--self-test" in argv:
        self_test()
        argv = [arg for arg in argv if arg != "--self-test"]
    root = Path(argv[0] if argv else ".github/workflows")
    errors = []
    for path in sorted(root.glob("*.yml")) + sorted(root.glob("*.yaml")):
        errors += check_text(path.read_text(encoding="utf-8"), str(path))
    if errors:
        sys.exit("gate: ERROR: action pins: " + "; ".join(errors))
    print("action pins: all workflow pins are full commit shas; self-test OK")


if __name__ == "__main__":
    main(sys.argv[1:])
