#!/usr/bin/env python3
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


def read_exports(library):
    """Return the set of exported rm_ function names in a static or shared library."""
    out = subprocess.run(
        ["nm", "-g", "--defined-only", library],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    names = set()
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


def strip_comments(text):
    """Remove /* */ and // comments."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    text = re.sub(r"//[^\n]*", " ", text)
    return text


def strip_preprocessor(text):
    """Remove preprocessor lines, including backslash-continued lines."""
    lines = text.split("\n")
    kept = []
    in_directive = False
    for line in lines:
        stripped = line.lstrip()
        if in_directive or stripped.startswith("#"):
            in_directive = line.rstrip().endswith("\\")
            kept.append("")
            continue
        kept.append(line)
    return "\n".join(kept)


def strip_extern_c(text):
    """Remove the extern "C" block opener; its closing brace is then a stray top-level brace."""
    return re.sub(r'extern\s+"C"\s*\{', " ", text)


def file_level_statements(text):
    """Yield the statements at file level (outside any braces) of a stripped header.

    A '{' at file level starts a struct or function body: the statement before it is
    dropped and the body is skipped. A stray '}' (end of extern "C") is ignored.
    Parentheses are kept inside the statement so parameters stay with their declaration.
    """
    buf = []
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
            i += 1
            continue
        if paren == 0 and ch == ";":
            yield "".join(buf)
            buf = []
        else:
            buf.append(ch)
        i += 1


def declared_names(header_text):
    """Return the rm_ names declared at file level in one header's text."""
    text = strip_extern_c(strip_preprocessor(strip_comments(header_text)))
    names = set()
    for stmt in file_level_statements(text):
        stmt = " ".join(stmt.split())
        if not stmt:
            continue
        words = re.findall(r"[A-Za-z_]\w*", stmt)
        if not words or words[0] == "typedef":
            continue
        if "static" in words:
            continue
        paren = stmt.find("(")
        if paren < 0:
            continue
        match = re.search(r"\b(rm_\w+)\s*$", stmt[:paren])
        if match:
            names.add(match.group(1))
    return names


def read_declarations(header_paths):
    names = set()
    for path in header_paths:
        with open(path, encoding="utf-8") as handle:
            names |= declared_names(handle.read())
    return names


def main(argv):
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
