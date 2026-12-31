"""Check install pages for registry-availability claims and exercise the failure message."""
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "perl/README.md", "csharp/README.md", "java/README.md", "kotlin/README.md",
         "vb/README.md", "docs"]
REGISTRY = re.compile(r"\b(?:nuget|maven\s+central|npm|cpan|pypi|crates\.io)\b", re.IGNORECASE)
ABSENCE = re.compile(
    r"\b(?:not\s+(?:yet\s+)?(?:on|in)|isn't\s+(?:on|in)|"
    r"hasn't\s+been\s+published|not\s+published|no\s+release\s+yet|"
    r"in\s+no\s+package\s+registry|no\s+package\s+registry)\b",
    re.IGNORECASE,
)


def find_problems(paths: list[Path]) -> list[str]:
    """Return page lines that claim a package is absent from a registry."""
    problems = []
    for path in paths:
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if REGISTRY.search(line) and ABSENCE.search(line):
                problems.append(
                    f"{path}:{number}: user page says package is absent from a registry"
                )
    return problems


def page_files(root: Path) -> list[Path]:
    """Collect Markdown files from the user-facing page locations."""
    files = []
    for entry in PAGES:
        target = root / entry
        if target.is_dir():
            files.extend(sorted(target.rglob("*.md")))
        elif target.is_file():
            files.append(target)
    return files


def self_test() -> None:
    """Prove the checker rejects registry absence and accepts neutral install text."""
    with tempfile.TemporaryDirectory() as tmp:
        bad = Path(tmp) / "bad.md"
        bad.write_text("The package is not on NuGet yet.\n", encoding="utf-8")
        errors = find_problems([bad])
        assert errors, "absence text must fail"
        assert str(bad) in errors[0], "failure must name the page"
        good = Path(tmp) / "good.md"
        good.write_text(
            "dotnet add package RiceMath.FluidFriction\n"
            "If the registry does not have this version, build it from the source.\n",
            encoding="utf-8",
        )
        assert find_problems([good]) == [], "registry-neutral install instructions must pass"
    print("check_install_lines self-test: ok (absence names the page)")


def main(argv: list[str]) -> int:
    """Run the self-test or report user pages with registry-absence claims."""
    if argv[1:2] == ["--self-test"]:
        self_test()
        return 0
    problems = find_problems(page_files(ROOT))
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print("check_install_lines: user pages have no registry-absence claim")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
