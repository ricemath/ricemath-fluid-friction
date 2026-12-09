"""Check the npm publish workflow (standard library only, offline).

Fails, with the file and line, when:
  - a step that runs `npm publish` without `--dry-run` can run on workflow_dispatch
    (its condition must require event_name push, ref_type tag and a tag named npm-v*);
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

USES = re.compile(r"^\s*-?\s*uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_LINE = re.compile(r"^\s+tags:\s*(.*)$")
QUOTED = re.compile(r"""['"]([^'"]+)['"]""")
BARE_NPM_MAJOR = re.compile(r"npm@11(?![.\d])")
JOB_HEADER = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
JOB_ENVIRONMENT = re.compile(r"^    environment:\s*npm\s*$")
JOB_IF = re.compile(r"^    if:")
STEP_START = re.compile(r"^\s*-\s")
PUSH_GATE = (
    "github.event_name == 'push'",
    "github.ref_type == 'tag'",
    "startsWith(github.ref_name, 'npm-v')",
)


def indent(line: str) -> int:
    """Return the number of leading spaces of a line."""
    return len(line) - len(line.lstrip(" "))


def job_ranges(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (job name, first line, end line exclusive) for each job under `jobs:`."""
    try:
        jobs_at = lines.index("jobs:")
    except ValueError:
        return []
    starts = [
        (match.group(1), i)
        for i in range(jobs_at + 1, len(lines))
        if (match := JOB_HEADER.match(lines[i]))
    ]
    ends = [start for _, start in starts[1:]] + [len(lines)]
    return [(name, start, end) for (name, start), end in zip(starts, ends, strict=True)]


def step_range(lines: list[str], index: int, job_start: int) -> tuple[int, int]:
    """Return the line range of the step that holds line `index`."""
    start = index
    while start > job_start and not STEP_START.match(lines[start]):
        start -= 1
    step_indent = indent(lines[start])
    end = start + 1
    while end < len(lines) and (not lines[end].strip() or indent(lines[end]) > step_indent):
        end += 1
    return start, end


def check_tags(lines: list[str], name: str) -> list[str]:
    """Return errors for the push trigger's tag pattern."""
    errors = []
    tag_lines = [i for i, line in enumerate(lines) if TAG_LINE.match(line)]
    if not tag_lines:
        errors.append(f"{name}:1: tag pattern missing: the push trigger needs tags: npm-v*")
    for i in tag_lines:
        raw = TAG_LINE.match(lines[i]).group(1)
        patterns = QUOTED.findall(raw) or [raw.strip()]
        errors.extend(
            f"{name}:{i + 1}: tag pattern is {pattern!r}, the rule is npm-v*"
            for pattern in patterns
            if pattern != "npm-v*"
        )
    return errors


def check_version(text: str, name: str) -> list[str]:
    """Return an error when the tag/version check is missing."""
    if "package.json" in text and "npm-v" in text and "exit 1" in text:
        return []
    message = "tag/version check is missing: the tag must be npm-v + the package.json version"
    return [f"{name}:1: {message}"]


def check_pins(lines: list[str], name: str) -> list[str]:
    """Return errors for unpinned actions and floating npm majors."""
    errors = []
    for i, line in enumerate(lines):
        match = USES.match(line)
        if match and not FULL_SHA.fullmatch(match.group(2)):
            errors.append(
                f"{name}:{i + 1}: {match.group(1)} is not pinned by a 40-character commit sha"
            )
        if BARE_NPM_MAJOR.search(line):
            errors.append(
                f"{name}:{i + 1}: npm@11 installs a floating version; "
                "pin an exact 11.x (11.5.1 or later)"
            )
    return errors


def check_publish_line(
    lines: list[str], i: int, jobs: list[tuple[str, int, int]], name: str
) -> list[str]:
    """Return errors for one `npm publish` line that has no --dry-run."""
    job_name, job_start, job_end = next(
        ((n, s, e) for n, s, e in jobs if s <= i < e), ("<none>", i, i + 1)
    )
    step_start, step_end = step_range(lines, i, job_start)
    job_block = lines[job_start:job_end]
    gate = "\n".join(lines[step_start:step_end]) + "\n" + "\n".join(
        line for line in job_block if JOB_IF.match(line)
    )
    errors = []
    if not any(JOB_ENVIRONMENT.match(line) for line in job_block):
        errors.append(f"{name}:{i + 1}: job {job_name} runs npm publish without environment: npm")
    if not all(part in gate for part in PUSH_GATE):
        errors.append(
            f"{name}:{i + 1}: npm publish without --dry-run can run on workflow_dispatch; "
            "its condition must require push, a tag and npm-v*"
        )
    return errors


def check_publish(lines: list[str], name: str) -> list[str]:
    """Return errors for every `npm publish` step that is not a dry run."""
    jobs = job_ranges(lines)
    errors: list[str] = []
    for i, line in enumerate(lines):
        if not PUBLISH.search(line) or "--dry-run" in line or line.lstrip().startswith("#"):
            continue
        errors.extend(check_publish_line(lines, i, jobs, name))
    return errors


def check_text(text: str, name: str = "<text>") -> list[str]:
    """Return 'name:line: message' errors for one workflow text."""
    lines = text.splitlines()
    return (
        check_tags(lines, name)
        + check_version(text, name)
        + check_pins(lines, name)
        + check_publish(lines, name)
    )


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
"""

GOOD = GOOD.replace("__PUBLISH_IF__", " && ".join(PUSH_GATE))
CHECKOUT_PIN = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683"
DRY_RUN_STEP = "      - name: Dry run\n"
UNSAFE_PUBLISH_STEP = (
    "      - run: npm publish --access public\n"
    "        working-directory: wasm/js\n"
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
            GOOD.replace("    environment: npm\n", ""), "environment: npm"),
        "tag pattern not npm-v*": (
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "npm-v*"),
        "tag/version check missing": (
            GOOD.replace("exit 1", "true"), "tag/version check"),
        "action not pinned by sha": (
            GOOD.replace(CHECKOUT_PIN, "actions/checkout@v4"), "40-character"),
        "floating npm major": (
            GOOD.replace("npm@11.5.1", "npm@11"), "npm@11"),
    }
    for label, (text, rule) in cases.items():
        errors = check_text(text, "bad.yml")
        if not any(rule in error and re.search(r":\d+: ", error) for error in errors):
            failures.append(f"case '{label}' not caught (wanted {rule!r}); got {errors}")
    if failures:
        for failure in failures:
            print("SELF-TEST FAIL: " + failure, file=sys.stderr)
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
