#!/usr/bin/env python3
"""Checks the user pages of the repository (standard library only).

docs/pages/functions.md must have a `###` section with an "In plain words" paragraph for each
public function of the crate root. Each page with the line `<!-- user-page -->` must have the
Languages line, the footer and `## Release notes`, no banned text outside a last
`## Technical notes` section, and the exact plain words of each function that it documents.
Use `--self-test` to run the tests of this tool.
"""
import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-fluid-friction/blob/main/"
UC = "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
    ("R (under construction)", UC + "r"), ("Perl", "docs/perl.md"),
    ("Java (under construction)", UC + "java"), ("Ada (under construction)", UC + "ada"),
    ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"), ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"), ("Excel", "docs/excel.md"),
    ("PHP (under construction)", UC + "php"), ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n"
    "\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n"
    "\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NO_NOTES = ("functions.md", "under-construction.md")
KEYS = ["r", "java", "ada", "kotlin", "fortran", "csharp", "php", "swift", "vb"]


def norm(name):
    name = name.replace("_", "").lower()
    return name[3:] if name.startswith("new") else name


def crate_functions(root):
    """The lower case names that the crate root exports (`pub use` lists and `pub fn`)."""
    text = (root / "src/lib.rs").read_text()
    names = set()
    for m in re.finditer(r"^pub use [^;]*?(?:\{([^}]*)\}|::(\w+));", text, re.M | re.S):
        names.update(re.findall(r"\w+", m.group(1) or m.group(2)))
    names.update(re.findall(r"^pub fn (\w+)", text, re.M))
    return sorted(n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n) and n != "self")


def sections(text):
    """Map the normalised header name to its "In plain words" paragraph (or None)."""
    found, lines = {}, text.split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"#{3,4} (.+)", line)
        if not m:
            continue
        name = re.sub(r"[`()]", "", m.group(1)).split("::")[-1].split()[0]
        para = None
        for nxt in lines[i + 1:]:
            if re.match(r"#{1,6} ", nxt):
                break
            if nxt.startswith("**In plain words:**"):
                para = nxt.strip()
                break
        found.setdefault(norm(name), para)
    return found


def not_in_language(text):
    names = set()
    for m in re.finditer(r"^Not in this language: (.+)$", text, re.M):
        names.update(norm(n) for n in re.findall(r"[A-Za-z0-9_]+", m.group(1)))
    return names


def check(root):
    root, errs = Path(root), []
    funcs = crate_functions(root)
    fpath = root / "docs/pages/functions.md"
    ref = sections(fpath.read_text()) if fpath.exists() else {}
    if not fpath.exists():
        errs.append("docs/pages/functions.md: file is missing")
    for f in funcs:
        if fpath.exists() and norm(f) not in ref:
            errs.append(f"docs/pages/functions.md: no ### section for {f}")
        elif fpath.exists() and not ref[norm(f)]:
            errs.append(f"docs/pages/functions.md: no 'In plain words' paragraph for {f}")
    uc = root / "docs/pages/under-construction.md"
    if uc.exists():
        for k in KEYS:
            if f'<a id="{k}"></a>' not in uc.read_text():
                errs.append(f"docs/pages/under-construction.md: anchor {k} is missing")
    pages = PAGES + sorted(str(p.relative_to(root)) for p in
                           list((root / "docs").glob("*.md")) + list((root / "docs/pages").glob("*.md")))
    for rel in dict.fromkeys(pages):
        p = root / rel
        if not p.exists() or MARK not in (text := p.read_text()):
            continue
        if LANGUAGES not in text:
            errs.append(f"{rel}: the Languages line is missing or changed")
        if FOOTER not in text:
            errs.append(f"{rel}: the footer text is missing or changed")
        if not rel.endswith(NO_NOTES) and not re.search(r"^## Release notes\s*$", text, re.M):
            errs.append(f"{rel}: '## Release notes' is missing")
        body = text
        m = re.search(r"^## Technical notes\s*$", text, re.M)
        if m and not re.search(r"^## ", text[m.end():], re.M):
            body = text[:m.start()]
        for word in BANNED:
            if word in body:
                errs.append(f"{rel}: banned text '{word}'")
        mine = sections(text)
        for name, para in mine.items():
            if name in ref and para is not None and para != ref[name]:
                errs.append(f"{rel}: the plain words of {name} differ from functions.md")
        if not rel.endswith(NO_NOTES):
            left = not_in_language(text)
            for f in funcs:
                if norm(f) not in mine and norm(f) not in left:
                    errs.append(f"{rel}: no section for {f} and no 'Not in this language' line")
    return errs


def self_test():
    fn = ("### alpha_one\n\n**In plain words:** Tells A.\n\n### beta\n\n**In plain words:** Tells B.\n")
    lib = "pub use a::{alpha_one, Beta, beta};\npub use b::gamma;\n"
    good = f"# t\n\n{LANGUAGES}\n\n{fn}\n## Release notes\n\nNone.\n\n{FOOTER}\n"
    def run(files):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for rel, txt in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(txt)
            return check(root)
    fx = ("# f\n\n" + LANGUAGES + "\n\n" + fn + "### gamma\n\n**In plain words:** Tells G.\n\n" + FOOTER + "\n")
    page = lambda body: f"# r\n\n{LANGUAGES}\n\n{body}\n## Release notes\n\n{FOOTER}\n"
    base = {"src/lib.rs": lib, "docs/pages/functions.md": fx}
    full = "### AlphaOne\n\n**In plain words:** Tells A.\n\n### Beta\n\n**In plain words:** Tells B.\n\n### gamma\n\n**In plain words:** Tells G.\n"
    cases = [
        ("good", {**base, "go/README.md": page(full)}, None),
        ("not-in-language", {**base, "go/README.md": page("Not in this language: gamma\n" + full.split("### gamma")[0])}, None),
        ("no user-page line is skipped", {**base, "README.md": "# x\nfixture\n"}, None),
        ("missing section", {**base, "docs/pages/functions.md": fx.replace("### gamma", "### other")}, "no ### section for gamma"),
        ("missing function on page", {**base, "go/README.md": page(full.split("### Beta")[0])}, "no section for beta"),
        ("changed words", {**base, "go/README.md": page(full.replace("Tells B.", "Tells X."))}, "differ"),
        ("missing footer", {**base, "go/README.md": page(full).replace(FOOTER, MARK)}, "footer"),
        ("missing languages", {**base, "go/README.md": page(full).replace(LANGUAGES, "")}, "Languages"),
        ("missing release notes", {**base, "go/README.md": page(full).replace("## Release notes", "## Other")}, "Release notes"),
        ("banned text", {**base, "go/README.md": page(full + "See PLAN.md.\n")}, "banned text 'PLAN.md'"),
        ("banned in technical notes", {**base, "go/README.md": page(full).replace("## Release notes", "## Release notes\n\nx\n\n## Technical notes\n\nPLAN.md")}, None),
    ]
    bad = 0
    for name, files, want in cases:
        errs = run(files)
        ok = (not errs) if want is None else any(want in e for e in errs)
        if not ok:
            bad += 1
            print(f"self-test FAIL: {name}: {errs}")
    print("check_pages self-test", "failed" if bad else "ok")
    return 1 if bad else 0


def main():
    if "--self-test" in sys.argv:
        return self_test()
    errs = check(Path(__file__).resolve().parent.parent)
    for e in errs:
        print(f"check_pages: {e}")
    print("check_pages: " + (f"{len(errs)} fault(s)" if errs else "ok"))
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
