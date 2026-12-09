"""Check the npm publish workflow (standard library only, offline).

Fails, with the file and line, when:
  - an `npm publish` without --dry-run is not gated to a tag push of npm-v*;
  - the job that publishes has no `environment: npm`;
  - the tag pattern of the push trigger is not npm-v*;
  - the tag/version check is missing;
  - an action is not pinned by a 40-character commit sha;
  - npm is installed as a bare major (npm@11) instead of a fixed version.

Usage: check_npm_workflow.py [--self-test] [workflow-file]
"""

import re
import sys
from pathlib import Path

USES = re.compile(r"^\s*-?\s*uses:\s*[A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+@(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
TAG_LINE = re.compile(r"^\s+tags:\s*(.*)$")
QUOTED = re.compile(r"""['"]([^'"]+)['"]""")
BARE_NPM_MAJOR = re.compile(r"npm@11(?![.\d])")
JOB_HEADER = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
PUSH_GATE = (
    "github.event_name == 'push'",
    "github.ref_type == 'tag'",
    "startsWith(github.ref_name, 'npm-v')",
)


def check_text(text: str, name: str = "<text>") -> list[str]:
    """Return 'name:line: message' errors for one workflow text."""
    lines = text.splitlines()
    errors: list[str] = []
    tag_lines = [i for i, line in enumerate(lines) if TAG_LINE.match(line)]
    if not tag_lines:
        errors.append(f"{name}:1: tag pattern missing: the push trigger needs tags: npm-v*")
    for i in tag_lines:
        raw = TAG_LINE.match(lines[i]).group(1)
        for pattern in QUOTED.findall(raw) or [raw.strip()]:
            if pattern != "npm-v*":
                errors.append(f"{name}:{i + 1}: tag pattern is {pattern!r}, the rule is npm-v*")
    if "package.json" not in text or "npm-v" not in text or "exit 1" not in text:
        errors.append(
            f"{name}:1: tag/version check is missing: the tag must be npm-v + the "
            "package.json version"
        )
    for i, line in enumerate(lines):
        match = USES.match(line)
        if match and not FULL_SHA.fullmatch(match.group(1)):
            errors.append(f"{name}:{i + 1}: action is not pinned by a 40-character commit sha")
        if BARE_NPM_MAJOR.search(line):
            errors.append(
                f"{name}:{i + 1}: npm@11 installs a floating version; "
                "pin an exact 11.x (11.5.1 or later)"
            )
    headers = [i for i, line in enumerate(lines) if JOB_HEADER.match(line)] + [len(lines)]
    for i, line in enumerate(lines):
        if "npm publish" not in line or "--dry-run" in line or line.lstrip().startswith("#"):
            continue
        start = max([0] + [h for h in headers[:-1] if h <= i])
        end = min(h for h in headers if h > start)
        job = "\n".join(lines[start:end])
        if "    environment: npm" not in job:
            errors.append(f"{name}:{i + 1}: npm publish runs without environment: npm")
        if not all(part in job for part in PUSH_GATE):
            errors.append(
                f"{name}:{i + 1}: npm publish without --dry-run can run on workflow_dispatch; "
                "its job condition must require push, a tag and npm-v*"
            )
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm install -g npm@11.5.1
      - name: Check the tag matches the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$TAG" != "npm-v$version" ]; then
            exit 1
          fi
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: __PUBLISH_IF__
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0
      - run: npm install -g npm@11.5.1
      - name: Check the tag matches the package version
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$TAG" != "npm-v$version" ]; then
            exit 1
          fi
      - run: npm publish --provenance --access public
        working-directory: wasm/js
""".replace("__PUBLISH_IF__", " && ".join(PUSH_GATE))
CHECKOUT_PIN = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683"
DRY_RUN_STEP = "      - name: Dry run\n"
UNSAFE_PUBLISH_STEP = (
    "      - run: npm publish --access public\n        working-directory: wasm/js\n"
)


def self_test() -> int:
    """Run the good file and each failure case; return 0 when all pass."""
    failures = []
    good_errors = check_text(GOOD, "good.yml")
    if good_errors:
        failures.append("the good file was rejected: " + "; ".join(good_errors))
    cases = {
        "publish on workflow_dispatch": (
            GOOD.replace(DRY_RUN_STEP, UNSAFE_PUBLISH_STEP + DRY_RUN_STEP),
            "workflow_dispatch",
        ),
        "publish without environment npm": (
            GOOD.replace("    environment: npm\n", ""),
            "environment: npm",
        ),
        "tag pattern not npm-v*": (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "npm-v*"),
        "tag/version check missing": (GOOD.replace("exit 1", "true"), "tag/version check"),
        "action not pinned by sha": (
            GOOD.replace(CHECKOUT_PIN, "actions/checkout@v4"),
            "40-character",
        ),
        "floating npm major": (GOOD.replace("npm@11.5.1", "npm@11"), "npm@11"),
    }
    for label, (text, rule) in cases.items():
        errors = check_text(text, "bad.yml")
        if not any(rule in error and re.search(r":\d+: ", error) for error in errors):
            failures.append(f"case '{label}' not caught (wanted {rule!r}); got {errors}")
    for failure in failures:
        print("SELF-TEST FAIL: " + failure, file=sys.stderr)
    if failures:
        return 1
    print(f"check_npm_workflow self-test: ok ({len(cases)} failure cases, 1 good file)")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file named in argv, or run the self-test."""
    if argv[1:2] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py [--self-test] workflow-file", file=sys.stderr)
        return 2
    path = Path(argv[1])
    errors = check_text(path.read_text(encoding="utf-8"), str(path))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f"npm workflow check: ok ({path})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
