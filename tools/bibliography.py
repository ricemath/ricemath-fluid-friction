"""Check or write the bibliography register (standard library only).

  python3 -I tools/bibliography.py --check   fail, with the name and what to write
  python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the
                                             rustdoc `# References`, the Sources lines, the README
Form: docs/bibliography/README.md. Option --root DIR uses another tree (for the tests).
"""

import argparse
import pathlib
import re
import sys
import tomllib

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
STATE = {
    2: "read by the authors of this library",
    1: "not read by us; taken from another work that was read",
    0: "not read by anyone here",
}
MARK = "# References"
BASE = "https://github.com/ricemath/ricemath-fluid-friction/blob/main/"


def slug(text: str) -> str:
    """Return the anchor GitHub makes from a heading."""
    return re.sub(r"[^\w\- ]", "", text.strip().lower()).replace(" ", "-")


def scan_file(path: pathlib.Path, names: set, where: dict) -> None:
    """Add the public functions of one source file to names and where."""
    typ = None
    for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
        m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{", line)
        if m:
            typ = m.group(1)
        elif re.match(r"\S", line) and not line.startswith(("//", "#", "}")):
            typ = None
        m = re.match(r"(pub fn|    pub fn) (\w+)", line)
        if m and (m.group(1) == "pub fn" or typ):
            name = m.group(2) if m.group(1) == "pub fn" else f"{typ}::{m.group(2)}"
            names.add(name)
            where[name] = (path, i)


class Reg:
    """The register files of one tree."""

    def __init__(self, root: pathlib.Path) -> None:
        """Read the register files under root."""
        self.root = root

        def rd(p: str) -> str:
            f = root / p
            return f.read_text(encoding="utf-8") if f.is_file() else ""

        self.works = tomllib.loads(rd("docs/bibliography/works.toml"))
        self.funcs = tomllib.loads(rd("docs/bibliography/functions.toml"))
        self.gaps = {}
        for line in rd("docs/missing-citations.txt").splitlines():
            if line.strip():
                name, _, why = line.partition("\t")
                self.gaps[name] = why
        self.first = {
            x.strip() for x in rd("docs/bibliography/first-gaps.txt").splitlines() if x.strip()
        }
        self.public, self.where = self.scan()

    def scan(self) -> tuple:
        """Public names: pub fn of src/*.rs (and of inherent impls) and the names of spec/*.yaml."""
        names, where = set(), {}
        for path in sorted((self.root / "src").glob("*.rs")):
            if path.name != "lib.rs":
                scan_file(path, names, where)
        lib = self.root / "src/lib.rs"
        if lib.is_file():
            for block in re.findall(
                r"^pub use [^;]*;", lib.read_text(encoding="utf-8"), re.MULTILINE | re.DOTALL
            ):
                names.update(
                    re.findall(r"\b([a-z][a-z0-9_]*)\b(?=\s*[,}]|\s*;)", block.split("::", 1)[-1])
                )
        for spec in sorted((self.root / "spec").glob("*.yaml")):
            m = re.search(r"^name:\s*(\S+)", spec.read_text(encoding="utf-8"), re.MULTILINE)
            if m:
                names.add(m.group(1))
        return names, where

    def entry(self, name: str) -> dict | None:
        """Return the entry of a function, or its type entry."""
        if name in self.funcs:
            return self.funcs[name]
        return self.funcs.get(name.partition("::")[0] + "::*") if "::" in name else None

    def exists(self, name: str) -> bool:
        """Tell if the name is a public function."""
        if name.endswith("::*"):
            return any(n.startswith(name[:-1]) for n in self.public)
        return name in self.public

    def heading_ok(self, method: str | None) -> bool:
        """Tell if the method link names an existing heading."""
        m = re.fullmatch(r"docs/methods/([\w\-]+)\.md#(.+)", method or "")
        if m is None:
            return False
        path = self.root / f"docs/methods/{m.group(1)}.md"
        if not path.is_file():
            return False
        heads = re.findall(r"^#+\s+(.*)$", path.read_text(encoding="utf-8"), re.MULTILINE)
        return m.group(2) in {slug(h) for h in heads}

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Tell if the function has a full source and method."""
        e = self.entry(name)
        if e is None or name in seen:
            return False
        if e.get("kind") == "same-as":
            return self.complete(e.get("of", ""), (*seen, name))
        if e.get("kind") in ("definition", "derived"):
            return self.heading_ok(e.get("method"))
        return any(
            r.get("read") in ("direct", "via")
            and r.get("locator", "missing") not in ("", "missing")
            for r in e.get("refs", [])
        )


def check_ref(name: str, r: dict, works: dict, err: list) -> None:
    """Check one ref of one function."""
    w = r.get("work")
    read = r.get("read")
    if w not in works:
        err.append(f"{name}: ref names no work `{w}`; add [{w}] to works.toml")
    if read not in READS:
        err.append(f"{name}: ref {w} needs read = direct, via or none")
    if r.get("role") not in ROLES:
        err.append(f"{name}: ref {w} needs role = one of {sorted(ROLES)}")
    if read == "via" and r.get("via") not in works:
        err.append(f"{name}: ref {w} has read = via but `via` is not a work key")
    if read in ("direct", "via") and not r.get("locator"):
        err.append(
            f"{name}: ref {w} has no locator; write the page or equation, or the word missing"
        )


def check_func(reg: Reg, name: str, e: dict, err: list) -> None:
    """Check one functions.toml entry."""
    if not reg.exists(name):
        err.append(f"{name}: does not exist in src/ or spec/; remove the entry from functions.toml")
    kind = e.get("kind")
    if kind not in KINDS:
        err.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if e.get("refs") or not reg.exists(e.get("of", "")):
            err.append(f"{name}: a same-as entry has no refs and `of` = an existing function")
        return
    if not reg.heading_ok(e.get("method")):
        err.append(
            f"{name}: method heading missing; write "
            '`method = "docs/methods/<module>.md#<heading>"` and that section'
        )
    for r in e.get("refs", []):
        check_ref(name, r, reg.works, err)


def check_entries(reg: Reg, err: list) -> None:
    """Check each function entry and each work."""
    for name, e in reg.funcs.items():
        check_func(reg, name, e, err)
    for key, w in reg.works.items():
        if w.get("kind") not in WORK_KINDS:
            err.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        needs = ("authors", "title", "checked") + (() if w.get("kind") == "code" else ("year",))
        err.extend(f"work {key}: key `{need}` missing" for need in needs if need not in w)


def check_gaps(reg: Reg, err: list) -> None:
    """Check the gap list against the entries."""
    err.extend(
        f"{name}: public function with no entry; "
        "add it to functions.toml or to missing-citations.txt"
        for name in sorted(reg.public)
        if reg.entry(name) is None and name not in reg.gaps
    )
    for name in reg.gaps:
        if name not in reg.first:
            err.append(
                f"{name}: gap name is not in first-gaps.txt; fix the entry instead of adding a gap"
            )
        if reg.entry(name) is not None and reg.complete(name):
            err.append(
                f"{name}: complete function is in docs/missing-citations.txt; remove the line"
            )
    err.extend(
        f"{name}: incomplete (no derivation and no ref with locator and read); "
        f"add `{name}<TAB>reason` to missing-citations.txt"
        for name in reg.funcs
        if not name.endswith("::*") and not reg.complete(name) and name not in reg.gaps
    )


def check_specs(reg: Reg, err: list) -> None:
    """Check the spec citations against the register."""
    for spec in sorted((reg.root / "spec").glob("*.yaml")):
        text = spec.read_text(encoding="utf-8")
        m = re.search(r"^name:\s*(\S+)", text, re.MULTILINE)
        e = reg.entry(m.group(1)) if m else None
        for block in re.split(r"^\s+- source:", text, flags=re.MULTILINE)[1:]:
            w = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
            r = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
            if not (w and r and m):
                continue
            refs = [x for x in (e or {}).get("refs", []) if x.get("work") == w.group(1)]
            top = max((READS.get(x.get("read"), 0) for x in refs), default=-1)
            if READS.get(r.group(1), 0) > top:
                err.append(
                    f"{spec.name}: citation of {w.group(1)} says read {r.group(1)}; "
                    "the register says less; fix the spec"
                )


def cite(w: dict) -> str:
    """Return one citation line of a work."""
    au = "; ".join(w.get("authors", []))
    where = ", ".join(
        str(w[k]) for k in ("container", "volume", "issue", "pages", "publisher") if k in w
    )
    return (
        f"{au} ({w.get('year', 'no year')}). {w['title']}"
        + (f". {where}" if where else "")
        + (f". DOI {w['doi']}" if "doi" in w else "")
    )


def bib(reg: Reg) -> str:
    """Return the text of works.bib."""
    out = ["% Written by tools/bibliography.py --write. Do not edit."]
    for key in sorted(reg.works):
        w = reg.works[key]
        typ = {"paper": "article", "book": "book"}.get(w["kind"], "misc")
        out.append(f"@{typ}{{{key},")
        fields = [("author", " and ".join(w.get("authors", []))), ("title", w["title"])]
        fields += [
            (k, str(w[k]))
            for k in (
                "year",
                "container",
                "volume",
                "issue",
                "pages",
                "publisher",
                "edition",
                "doi",
                "url",
            )
            if k in w
        ]
        out += [f"  {k} = {{{v}}}," for k, v in fields]
        out.append("}")
    return "\n".join(out) + "\n"


def users(reg: Reg) -> dict:
    """Return the refs of each work."""
    use = {}
    for name, e in reg.funcs.items():
        for r in e.get("refs", []):
            use.setdefault(r.get("work"), []).append((name, r))
    return use


def page(reg: Reg) -> str:
    """Return the text of the bibliography page."""
    use = users(reg)
    out = [
        "# Bibliography",
        "",
        (
            "Each work below is named by one or more functions. "
            "The state tells you if the authors of this library read the work."
        ),
        "A function with a gap is listed in `docs/missing-citations.txt`.",
        "",
    ]
    for key in sorted(reg.works):
        w = reg.works[key]
        refs = use.get(key, [])
        best = max((READS.get(r.get("read"), 0) for _, r in refs), default=None)
        out += [f"## {key}", "", cite(w) + ".", ""]
        state = STATE[best] if best is not None else "no function names it"
        out.extend((f"- Data checked: {w['checked']}.", f"- State: {state}."))
        out.extend(
            (
                "- Functions: " + (", ".join(f"`{n}`" for n, _ in refs) or "none") + ".",
                "",
            )
        )
    return "\n".join(out)


def refs_lines(reg: Reg, name: str) -> list:
    """Return the rustdoc reference lines of a function."""
    e = reg.entry(name)
    if e is None:
        return []
    if e["kind"] == "same-as":
        return [f"Same method as `{e['of']}`; see its references."]
    lines = []
    if e.get("method"):
        lines += [f"Method: `{e['method']}`.", ""]
    for r in e.get("refs", []):
        w = reg.works[r["work"]]
        au = (w.get("authors") or ["?"])[0].split(",")[0]
        if re.search(r"[a-z][A-Z]|[A-Z][a-z]+[A-Z]", au):
            au = f"`{au}`"
        state = {
            "direct": "read",
            "via": f"taken from `{r.get('via')}`, not read",
            "none": "not read",
        }[r["read"]]
        doi = f", DOI `{w['doi']}`" if "doi" in w else ""
        year = "(" + str(w["year"]) + ")" if "year" in w else "(code)"
        lines.append(
            f"- `{r['work']}`: {au} {year}{doi}; "
            f"{r['role']}; locator `{r.get('locator', 'missing')}`; {state}."
        )
    return lines


def rustdoc(reg: Reg) -> dict:
    """Return the new text of each src file whose functions have an entry."""
    texts, per = {}, {}
    for name, (path, i) in reg.where.items():
        if reg.entry(name) is not None:
            per.setdefault(path, []).append((i, name))
    for path, items in per.items():
        lines = path.read_text(encoding="utf-8").splitlines()
        for i, name in sorted(items, reverse=True):
            indent = lines[i][: len(lines[i]) - len(lines[i].lstrip(" "))]
            j = i - 1
            while lines[j].lstrip().startswith("#["):
                j -= 1
            s = j
            while lines[s].lstrip().startswith("///"):
                s -= 1
            if j == s:
                continue
            at = next((k for k in range(s + 1, j + 1) if lines[k].strip() == "/// " + MARK), None)
            if at is not None:
                if lines[at - 1].strip() == "///":
                    at -= 1
                del lines[at : j + 1]
            else:
                at = j + 1
            block = ["", MARK, "", *refs_lines(reg, name)]
            lines[at:at] = [(indent + "///" + (" " + b if b else "")) for b in block]
        texts[path] = "\n".join(lines) + "\n"
    return texts


def sources_lines(reg: Reg, text: str) -> str:
    """Return functions.md with a Sources line for each entry."""
    lines = text.split("\n")
    for name in sorted(reg.funcs):
        e = reg.funcs[name]
        try:
            a = lines.index(f"### {name}")
        except ValueError:
            continue
        b = next((k for k in range(a + 1, len(lines)) if lines[k].startswith("#")), len(lines))
        body = [x for x in lines[a + 1 : b] if not x.startswith("**Sources:**")]
        while body and not body[-1].strip():
            body.pop()
        if e["kind"] == "same-as":
            note = f"same method as `{e['of']}`"
        else:
            parts = [f"{r['work']} ({STATE[READS[r['read']]]})" for r in e.get("refs", [])]
            note = "; ".join(parts) or f"{e['kind']} in this library"
            note += f". How it works: [{e['method']}](../{e['method'].split('docs/')[1]})"
        body += ["", f"**Sources:** {note}", ""]
        lines[a + 1 : b] = body
    return "\n".join(lines)


def readme_line(reg: Reg) -> str:
    """Return the README line with the true counts."""
    total = len(reg.public)
    done = sum(1 for n in reg.public if reg.entry(n) is not None and reg.complete(n))
    return (
        f"Bibliography register: {done} of {total} public functions show a complete source "
        "and method; "
        f"{total - done} are listed in [docs/missing-citations.txt]("
        + BASE
        + "docs/missing-citations.txt). "
        "See [the bibliography](" + BASE + "docs/pages/bibliography.md)."
    )


def outputs(reg: Reg) -> dict:
    """Return each written file and its text."""
    out = {
        reg.root / "docs/bibliography/works.bib": bib(reg),
        reg.root / "docs/pages/bibliography.md": page(reg),
    }
    out.update(rustdoc(reg))
    fp = reg.root / "docs/pages/functions.md"
    if fp.is_file():
        out[fp] = sources_lines(reg, fp.read_text(encoding="utf-8"))
    rp = reg.root / "README.md"
    if rp.is_file():
        lines = rp.read_text(encoding="utf-8").split("\n")
        while any(x.startswith("Bibliography register:") for x in lines):
            k = next(i for i, x in enumerate(lines) if x.startswith("Bibliography register:"))
            del lines[k : k + 2]
        if "## Sources" in lines:
            k = lines.index("## Sources") + 2
            lines[k:k] = [readme_line(reg), ""]
        out[rp] = "\n".join(lines)
    return out


def main() -> int:
    """Run the check or the write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    a = ap.parse_args()
    reg = Reg(pathlib.Path(a.root))
    if a.write:
        for path, text in outputs(reg).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return 0
    err = []
    check_entries(reg, err)
    check_gaps(reg, err)
    check_specs(reg, err)
    if not err:
        for path, text in outputs(reg).items():
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                err.append(
                    f"{path.relative_to(reg.root)}: differs from the `--write` output; "
                    "run python3 -I tools/bibliography.py --write"
                )
    for e in err:
        print(f"bibliography: {e}", file=sys.stderr)
    if err:
        return 1
    print("bibliography: check passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
