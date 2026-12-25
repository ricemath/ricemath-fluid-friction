"""Check that the C header declarations and the exported rm_ functions are the same set.

Usage: python3 -I tools/check_c_exports.py <static-library> <header> [<header> ...]

Exports come from `nm -g --defined-only`: symbols of type T whose name starts with rm_
(on macOS one leading underscore is removed first). Declarations come from the headers:
comments, preprocessor lines and typedef statements are removed, function bodies and
struct bodies are skipped, and a name is a declaration when it is directly before the
first "(" of a file-level statement. Static inline functions are not declarations.

Exit 0 when both sets are equal and not empty. Exit 1 otherwise, or when nm is missing.
Standard library only.
"""

import re
import subprocess
import sys
from pathlib import Path


def read_exports(library: str) -> set[str]:
    """Return the set of exported rm_ function names in a static or shared library."""
    # The library arrives on standard input, so every argument is a literal.
    with Path(library).open("rb") as handle:
        out = subprocess.run(
            ["/usr/bin/nm", "-g", "--defined-only", "/dev/stdin"],
            check=True,
            stdin=handle,
            capture_output=True,
            text=True,
        ).stdout
    names: set[str] = set()
    for line in out.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if sys.platform == "darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith("rm_"):
            names.add(name)
    return names


def strip_comments(text: str) -> str:
    """Remove /* */ and // comments."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", " ", text)


def strip_preprocessor(text: str) -> str:
    """Remove preprocessor lines, including backslash-continued lines."""
    kept: list[str] = []
    in_directive = False
    for line in text.split("\n"):
        if in_directive or line.lstrip().startswith("#"):
            in_directive = line.rstrip().endswith("\\")
            kept.append("")
        else:
            kept.append(line)
    return "\n".join(kept)


def strip_extern_c(text: str) -> str:
    """Remove the extern "C" block opener; its closing brace is then a stray top-level brace."""
    return re.sub(r'extern\s+"C"\s*\{', " ", text)


def file_level_statements(text: str) -> list[str]:
    """Return the statements at file level (outside any braces) of a stripped header.

    A '{' at file level starts a struct or function body: the statement before it is
    dropped and the body is skipped. A stray '}' (end of extern "C") is ignored.
    Parentheses are kept inside the statement so parameters stay with their declaration.
    """
    statements: list[str] = []
    buf: list[str] = []
    paren = 0
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if ch == "(":
            paren += 1
        elif ch == ")":
            paren = max(0, paren - 1)
        if paren == 0 and ch == "{":
            depth = 1
            i += 1
            while i < n and depth:
                if text[i] == "{":
                    depth += 1
                elif text[i] == "}":
                    depth -= 1
                i += 1
            buf = []
            continue
        if paren == 0 and ch == "}":
            buf = []
        elif paren == 0 and ch == ";":
            statements.append("".join(buf))
            buf = []
        else:
            buf.append(ch)
        i += 1
    return statements


def declared_names(header_text: str) -> set[str]:
    """Return the rm_ names declared at file level in one header's text."""
    text = strip_extern_c(strip_preprocessor(strip_comments(header_text)))
    names: set[str] = set()
    for raw in file_level_statements(text):
        statement = " ".join(raw.split())
        words = re.findall(r"[A-Za-z_]\w*", statement)
        if not words or words[0] == "typedef" or "static" in words:
            continue
        paren = statement.find("(")
        if paren < 0:
            continue
        match = re.search(r"\b(rm_\w+)\s*$", statement[:paren])
        if match:
            names.add(match.group(1))
    return names


def read_declarations(header_paths: list[str]) -> set[str]:
    """Return the union of the rm_ declarations of all headers."""
    names: set[str] = set()
    for path in header_paths:
        names |= declared_names(Path(path).read_text(encoding="utf-8"))
    return names


def main(argv: list[str]) -> int:
    """Compare exports and declarations; return the process exit code."""
    if len(argv) < 3:
        print("usage: check_c_exports.py <static-library> <header> [<header> ...]", file=sys.stderr)
        return 1
    library, headers = argv[1], argv[2:]
    try:
        exported = read_exports(library)
    except (OSError, subprocess.CalledProcessError) as err:
        print(f"cannot read exports of {library}: {err}", file=sys.stderr)
        return 1
    declared = read_declarations(headers)
    if not exported:
        print(f"no rm_ exports found in {library}", file=sys.stderr)
        return 1
    if not declared:
        print("no rm_ declarations found in the headers", file=sys.stderr)
        return 1
    problems = 0
    for name in sorted(exported - declared):
        print(f"exported, not in the header: {name}")
        problems += 1
    for name in sorted(declared - exported):
        print(f"in the header, not exported: {name}")
        problems += 1
    if problems:
        return 1
    print(f"header equals exports: {len(exported)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
