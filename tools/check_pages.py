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
_LANGS = [
    ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
    ("R", "r/README.md"), ("Perl", "docs/perl.md"),
    ("Java", "java/README.md"), ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"), ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"), ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"), ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"), ("COBOL", "cobol/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n"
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
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
         "cobol/README.md",
         "fortran/README.md", "java/README.md", "csharp/README.md",
         "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
         "docs/guide/numbers-with-an-uncertainty.md"]
NO_NOTES = ("functions.md", "under-construction.md")
KEYS = ["ada"]
PREP = "<!-- package: in preparation -->"
LANG_PAGES = ("kotlin/", "php/", "swift/", "vb/")


def norm(name: str) -> str:
    """Return a name without case, underscores and a New prefix."""
    return name.replace("_", "").lower().removeprefix("new")


def crate_functions(root: Path) -> list:
    """Return the lower case names that the crate root exports."""
    text = (root / "src/lib.rs").read_text()
    names = set()
    pat = r"^pub use [^;]*?(?:\{([^}]*)\}|::(\w+));"
    for m in re.finditer(pat, text, re.MULTILINE | re.DOTALL):
        names.update(re.findall(r"\w+", m.group(1) or m.group(2)))
    names.update(re.findall(r"^pub fn (\w+)", text, re.MULTILINE))
    return sorted(n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n) and n != "self")


def sections(text: str) -> dict:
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


def cobol_forms(text: str, mine: dict) -> set:
    """Return the `_u` and `_propagate` names that a COBOL page covers.

    COBOL has the `X-U` entry of RMFFU.cpy and the C call `rm_friction_X_propagate`. The page
    covers `X_u` when it has a section for X and the text `X-U`; it covers `X_propagate` when it
    has a section for X and the text `rm_friction_X_propagate`.
    """
    done = set()
    for base in mine:
        for m in re.finditer(r"`(\w+)-U`", text):
            if norm(m.group(1)) == base:
                done.add(base + "u")
        for m in re.finditer(r"`rm_friction_(\w+)_propagate`", text):
            if norm(m.group(1)) == base:
                done.add(base + "propagate")
    return done


def not_in_language(text: str) -> set:
    """Return the names that a page says are not in its language."""
    names = set()
    for m in re.finditer(r"^Not in this language: (.+)$", text, re.MULTILINE):
        names.update(norm(n) for n in re.findall(r"[A-Za-z0-9_]+", m.group(1)))
    return names


def check_functions(root: Path, funcs: list, ref: dict) -> list:
    """Check functions.md and under-construction.md."""
    fpath = root / "docs/pages/functions.md"
    if not fpath.exists():
        return ["docs/pages/functions.md: file is missing"]
    errs = [f"docs/pages/functions.md: no ### section for {f}"
            for f in funcs if norm(f) not in ref]
    errs.extend(f"docs/pages/functions.md: no 'In plain words' paragraph for {f}"
                for f in funcs if norm(f) in ref and not ref[norm(f)])
    uc = root / "docs/pages/under-construction.md"
    if uc.exists():
        ut = uc.read_text()
        errs.extend(f"docs/pages/under-construction.md: anchor {k} is missing"
                    for k in KEYS if f'<a id="{k}"></a>' not in ut)
    return errs


def check_page(rel: str, text: str, funcs: list, ref: dict) -> list:
    """Check one user page."""
    errs = []
    if LANGUAGES not in text:
        errs.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{rel}: the footer text is missing or changed")
    if not rel.endswith(NO_NOTES) and not re.search(r"^## Release notes\s*$", text, re.MULTILINE):
        errs.append(f"{rel}: '## Release notes' is missing")
    body = text
    m = re.search(r"^## Technical notes\s*$", text, re.MULTILINE)
    if m:
        # Skip only the technical notes; a later "## " section is still checked.
        later = re.search(r"^## ", text[m.end():], re.MULTILINE)
        body = text[:m.start()] + (text[m.end() + later.start():] if later else "")
    errs.extend(f"{rel}: banned text '{w}'" for w in BANNED if w in body)
    mine = sections(text)
    errs.extend(f"{rel}: the plain words of {n} differ from functions.md"
                for n, para in mine.items()
                if n in ref and para is not None and para != ref[n])
    prep = rel.startswith(LANG_PAGES) and PREP in text
    if not rel.endswith(NO_NOTES) and not rel.startswith("docs/guide/") and not prep:
        left = not_in_language(text)
        if rel.startswith("cobol/"):
            left |= cobol_forms(text, mine)
        errs.extend(f"{rel}: no section for {f} and no 'Not in this language' line"
                    for f in funcs if norm(f) not in mine and norm(f) not in left)
    return errs


def check(root: Path) -> list:
    """Return the faults of all pages under root."""
    root = Path(root)
    funcs = crate_functions(root)
    fpath = root / "docs/pages/functions.md"
    ref = sections(fpath.read_text()) if fpath.exists() else {}
    errs = check_functions(root, funcs, ref)
    found = [*(root / "docs").glob("*.md"), *(root / "docs/pages").glob("*.md")]
    pages = PAGES + sorted(str(p.relative_to(root)) for p in found)
    for rel in dict.fromkeys(pages):
        p = root / rel
        if p.exists() and MARK in (text := p.read_text()):
            errs.extend(check_page(rel, text, funcs, ref))
    return errs


def self_test() -> int:
    """Run the tests of this tool."""
    lib = "pub use a::{alpha_one, Beta, beta};\npub use b::gamma;\n"

    def run(files: dict) -> list:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for rel, txt in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(txt)
            return check(root)

    def sec(name: str, words: str) -> str:
        return f"### {name}\n\n**In plain words:** Tells {words}.\n\n"

    secs = sec("alpha_one", "A") + sec("beta", "B") + sec("gamma", "G")
    fx = f"# f\n\n{LANGUAGES}\n\n{secs}{FOOTER}\n"

    def page(body: str) -> str:
        return f"# r\n\n{LANGUAGES}\n\n{body}\n## Release notes\n\n{FOOTER}\n"

    base = {"src/lib.rs": lib, "docs/pages/functions.md": fx}
    full = sec("AlphaOne", "A") + sec("Beta", "B") + sec("gamma", "G")
    no_gamma = sec("AlphaOne", "A") + sec("Beta", "B")
    go = "go/README.md"
    FN = FN0 = "docs/pages/functions.md"
    RN = "## Release notes"
    tech = "## Release notes\n\nx\n\n## Technical notes\n\nPLAN.md"
    cob = sec("alpha_one", "A") + sec("beta", "B") + sec("gamma", "G")
    forms = "".join(
        f"`{n}-U` `rm_friction_{n}_propagate`\n" for n in ("alpha_one", "beta", "gamma")
    )
    lib2 = lib + "pub use c::{alpha_one_u, beta_u, gamma_u, alpha_one_propagate};\n"
    names2 = [
        "alpha_one", "beta", "gamma", "alpha_one_u", "beta_u", "gamma_u", "alpha_one_propagate",
    ]
    extra = "".join(sec(n, "Z") for n in names2[3:])
    fx2 = f"# f\n\n{LANGUAGES}\n\n" + cob + extra + f"{FOOTER}\n"
    b2 = {"src/lib.rs": lib2, FN0: fx2}
    cases = [
        ("cobol forms ok", b2 | {"cobol/README.md": page(cob + forms)}, None),
        ("cobol no propagate text",
         b2 | {"cobol/README.md": page(cob + forms.replace("rm_friction_alpha_one_p", "x"))},
         "no section for alpha_one_propagate"),
        ("cobol no -U text", b2 | {"cobol/README.md": page(cob + forms.replace("`beta-U`", "x"))},
         "no section for beta_u"),
        ("cobol missing function",
         base | {"cobol/README.md": page(sec("beta", "B") + sec("gamma", "G"))},
         "no section for alpha_one"),
        ("prep page ok", base | {"kotlin/README.md": page(PREP + "\n")}, None),
        ("page without prep line and functions", base | {"php/README.md": page("x\n")},
         "no section for"),
        ("good", base | {go: page(full)}, None),
        ("not-in-language", base | {go: page("Not in this language: gamma\n" + no_gamma)}, None),
        ("no user-page line is skipped", base | {"README.md": "# x\nfixture\n"}, None),
        ("missing section", base | {FN: fx.replace("gamma", "other")}, "no ### section"),
        ("missing function on page", base | {go: page(no_gamma)}, "no section for gamma"),
        ("changed words", base | {go: page(full.replace("Tells B.", "Tells X."))}, "differ"),
        ("missing footer", base | {go: page(full).replace(FOOTER, MARK)}, "footer"),
        ("missing languages", base | {go: page(full).replace(LANGUAGES, "")}, "Languages"),
        ("missing release notes", base | {go: page(full).replace("## Rel", "## X")}, "Release"),
        ("banned text", base | {go: page(full + "See PLAN.md.\n")}, "banned text 'PLAN.md'"),
        ("banned in technical notes", base | {go: page(full).replace(RN, tech)}, None),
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


def main() -> int:
    """Run the check."""
    if "--self-test" in sys.argv:
        return self_test()
    errs = check(Path(__file__).resolve().parent.parent)
    for e in errs:
        print(f"check_pages: {e}")
    print("check_pages: " + (f"{len(errs)} fault(s)" if errs else "ok"))
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
