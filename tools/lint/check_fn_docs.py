"""Check that every public function in src/**/*.rs keeps its rustdoc sections.

Each `pub fn` needs `# Usage`, `# Examples` and `# See also` in the `///` block above it,
and `# Errors` when the signature returns a `Result`. Prints `file:line: name: missing ...`
for each fault and exits 1 when there is any. Standard library only.
Run: python3 -I tools/lint/check_fn_docs.py [--self-test]
"""

import re
import sys
from pathlib import Path

PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
SECTION = re.compile(r"^\s*///\s?#\s+(.+?)\s*$")


def doc_sections(lines: list[str], index: int) -> set[str]:
    """Return the set of section titles in the /// block above lines[index]."""
    found: set[str] = set()
    i = index - 1
    while i >= 0:
        text = lines[i].strip()
        if text.startswith("///"):
            match = SECTION.match(lines[i])
            if match:
                found.add(match.group(1))
        elif not text.startswith(("#[", "#![")):
            break
        i -= 1
    return found


def signature(lines: list[str], index: int) -> str:
    """Return the text of the signature from lines[index] to the first `{` or `;`."""
    parts = []
    for line in lines[index : index + 20]:
        parts.append(line)
        if "{" in line or line.rstrip().endswith(";"):
            break
    return " ".join(parts)


def check_text(text: str, label: str) -> list[str]:
    """Return a list of fault lines for one source text."""
    lines = text.splitlines()
    faults = []
    for index, line in enumerate(lines):
        match = PUB_FN.match(line)
        if not match:
            continue
        have = doc_sections(lines, index)
        need = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*(?:\w+::)*Result\s*<", signature(lines, index)):
            need.append("Errors")
        missing = ", ".join("# " + name for name in need if name not in have)
        if missing:
            faults.append(f"{label}:{index + 1}: {match.group(1)}: missing {missing}")
    return faults


def self_test() -> int:
    """Run the checks of this script on small texts; return the exit code."""
    good = (
        "/// A.\n///\n/// # Usage\n/// x\n/// # Errors\n/// x\n/// # Examples\n/// x\n"
        "/// # See also\n/// x\n#[inline]\npub fn f() -> Result<f64, E> {\n}\n"
    )
    assert not check_text(good, "g")
    assert len(check_text("pub fn f() {}\n", "b")) == 1
    no_errors = good.replace("/// # Errors\n/// x\n", "")
    assert "# Errors" in check_text(no_errors, "e")[0]
    plain = "/// # Usage\n/// # Examples\n/// # See also\npub fn g() -> f64 {\n}\n"
    assert not check_text(plain, "p")
    print("check_fn_docs self-test ok")
    return 0


def main() -> int:
    """Check every source file under src/; return the exit code."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    root = Path(__file__).resolve().parent.parent.parent
    faults: list[str] = []
    for path in sorted((root / "src").rglob("*.rs")):
        label = path.relative_to(root).as_posix()
        if label.startswith("src/generated/"):
            continue  # the number-forms tool writes these files and their documentation
        faults.extend(check_text(path.read_text(encoding="utf-8"), label))
    for fault in faults:
        print(fault)
    if faults:
        print(f"check_fn_docs: {len(faults)} public function(s) lack rustdoc sections")
        return 1
    print("check_fn_docs: every public function has its rustdoc sections")
    return 0


if __name__ == "__main__":
    sys.exit(main())
