"""Refuses a version number on a pip or npm install line of the user pages.

Standard library only. An install line installs the newest release of a package. A version
number written on it, or beside it, is wrong after the next release. This check refuses a
three-part number such as 0.1.1 on any line that has `pip install` or `npm install` in the
pages listed in PAGES. Use `--self-test` to run the tests of this tool.
"""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "perl/README.md",
    "docs",
]
INSTALL = re.compile(r"\b(?:pip|npm) install\b")
VERSION = re.compile(r"(?<![\w.])\d+\.\d+\.\d+(?![\w.])")


def find_problems(paths: list[Path]) -> list[str]:
    """Return one message for each install line that names a version number."""
    problems = []
    for path in paths:
        text = path.read_text(encoding="utf-8")
        for number, line in enumerate(text.splitlines(), 1):
            if INSTALL.search(line) and VERSION.search(line):
                problems.append(f"{path}:{number}: version number on an install line")
    return problems


def page_files(root: Path) -> list[Path]:
    """Return the Markdown pages that the check reads."""
    files = []
    for entry in PAGES:
        target = root / entry
        if target.is_dir():
            files.extend(sorted(target.rglob("*.md")))
        elif target.is_file():
            files.append(target)
    return files


def self_test() -> None:
    """Check that the rule refuses a version and passes a line without one."""
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        bad = base / "bad.md"
        bad.write_text("`pip install pkg` (PyPI, 0.1.1)\n", encoding="utf-8")
        good = base / "good.md"
        good.write_text('`pip install pkg` (PyPI)\n`ricemath-x = "0.1"`\n', encoding="utf-8")
        assert len(find_problems([bad])) == 1, "a version on an install line must be refused"
        assert find_problems([good]) == [], "an install line without a version must pass"
        zero = base / "zero.md"
        zero.write_text("npm install pkg@0.0.0\n", encoding="utf-8")
        assert len(find_problems([zero])) == 1, "0.0.0 on an npm install line must be refused"
    print("check_install_lines self-test: ok")


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, otherwise check the pages of the repository."""
    if argv[1:2] == ["--self-test"]:
        self_test()
        return 0
    problems = find_problems(page_files(ROOT))
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print("check_install_lines: no version number on an install line")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
