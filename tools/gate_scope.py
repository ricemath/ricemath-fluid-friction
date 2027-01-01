"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import os
import re
import sys
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "wasm": (r"WebAssembly|wasm", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (
        r"XLL|Excel XLL",
        ("excel-xll/", "xll/"),
        ("excel-xll", "excel_xll", "xll"),
    ),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python", ("python/",), ("python",)),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!Script)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (test|clippy|doc)|SIMD|no_std|ARM64|Microcontroller|(crate|crates\.io) package)\b"
)
NEUTRAL = ("CHANGELOG.d/", "PROVENANCE.d/")
# These checks inspect repository text even when their title starts with a language.
REPOSITORY = {
    "Python lint v1",
    "Python: package name prefix is pyrmath",
    "JavaScript lint v1",
}
STEP = re.compile(r'^step "([^"]*)"')
PATH = re.compile(r"^(export )?PATH=", re.MULTILINE)
SETUP = re.compile(r"\s*(#.*|(export\s+)?[A-Za-z_]\w*=.*|export( \w+)+)?$")
END = re.compile(
    r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)"
)


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None for each other file."""
    if name == "docs/c-api.md" or name.startswith("tests/"):
        return "c" if name == "docs/c-api.md" else "rust"
    for lang, (_, folders, stems) in LANGUAGES.items():
        if name.startswith(folders):
            return lang
        for stem in stems:
            own = rf"(docs/{stem}\.md|docs/{stem}/.+|tools/{stem}/.+|tools/gen_{stem}\.\w+)"
            if re.fullmatch(own, name):
                return lang
    if name.startswith(("tools/gate.d/", "tools/language_gaps/", "tools/lint/")):
        # Match complete tokens; longest aliases keep excel-xll separate from excel.
        stems = {
            stem: lang
            for lang, (_, _, aliases) in LANGUAGES.items()
            for stem in aliases
        }
        pattern = "|".join(
            re.escape(stem) for stem in sorted(stems, key=len, reverse=True)
        )
        found = {
            stems[match[0]]
            for match in re.finditer(
                rf"(?<![A-Za-z0-9])(?:{pattern})(?![A-Za-z0-9])",
                name.removeprefix("tools/"),
            )
        }
        return found.pop() if len(found) == 1 else None
    if (
        name in {"AGENTS.md", "README.md", "CHANGELOG.md"}
        or name.startswith(NEUTRAL)
        or (name.startswith("docs/") and Path(name).suffix in {".md", ".txt"})
    ):
        return ""
    return None


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    owners = [owner(name) for name in changed]
    if not changed or None in owners:
        return None
    langs = {str(x) for x in owners if x}
    # First include every consumer affected by the change, then its prerequisites.
    # Do not add consumers of a prerequisite that was included only for setup.
    for _ in NEEDS:
        langs |= {lang for lang, uses in NEEDS.items() if langs & set(uses)}
    for _ in NEEDS:
        langs |= {use for lang in langs for use in NEEDS.get(lang, ())}
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    if title.startswith("Notebook:"):
        return "python"
    found = [
        k
        for k, (words, _, _) in LANGUAGES.items()
        if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


def review_text() -> str:
    """Expose the titles of gate parts to review selection, preserving their subshells."""
    text = GATE.read_text()
    loop = re.compile(
        r"^for part in tools/gate\.d/[^\n]+; do\n.*?^done\n", re.MULTILINE | re.DOTALL
    )
    parts = []
    for path in sorted((ROOT / "tools/gate.d").glob("[0-9][0-9]-*.sh")):
        body = path.read_text()
        titles = [match[1] for line in body.splitlines() if (match := STEP.match(line))]
        title = titles[0] if titles else f"Repository gate part: {path.name}"
        parts.append(f'step "{title}"\n(\n:\n{body}\n)\n')
    return loop.sub(lambda _: "".join(parts), text)


@lru_cache(maxsize=2)
def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Return the step and, as a part with no title, the lines at its end that only set names."""
    lines = body.splitlines(keepends=True)
    at = len(lines)
    while at > 1 and SETUP.match(lines[at - 1]):
        at -= 1
    step, setup = "".join(lines[:at]), "".join(lines[at:])
    if title and setup.strip() and valid(step) and valid(setup):
        return [(title, step), ("", setup)]
    return [(title, body)]


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(
        r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE
    )
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    again = re.search(rf"^\s*(?:export\s+)?{name}(?:=|\s*\(\)).*$", later, re.MULTILINE)
    return bool(use and not (again and again.end() < use.start()))


def produced_paths(body: str) -> set[str]:
    """Return explicit output paths; merely reading the same build folder is not a dependency."""
    outputs = re.findall(r"(?:>\s*|-o\s+)(target/[\w./-]+)", body)
    outputs += re.findall(r"^cp[^\n;]*\s(target/[\w./-]+)\s*$", body, re.MULTILINE)
    return set(outputs)


def scoped_part(body: str, langs: set[str]) -> str:
    """Leave repository checks in mixed parts, and select their binding replays by language."""
    if "\n(\n:\n" not in body:
        return body
    out = []
    for line in body.splitlines(keepends=True):
        replay = None
        if "node " in line and re.search(r"(?:wasm/tests/|tools/wasm-replay/)", line):
            replay = "wasm"
        elif "--check-go" in line or "tests/sverif_go_samples.mjs" in line:
            replay = "go"
        if replay is None or replay in langs:
            out.append(line)
    return "".join(out)


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    parts = [(title, scoped_part(body, langs)) for title, body in sections(text)]
    out = {
        i
        for i, (title, _) in enumerate(parts[:-1])
        if title
        and (
            (language(title) not in {None, *langs} and title not in REPOSITORY)
            or (CORE.match(title) and "rust" not in langs)
            or (
                title.startswith(("C library:", "C lint"))
                and title != "C library: release build"
                and "c" not in langs
            )
        )
    }
    # The setup lines before a step belong to it.
    out |= {i for i, (title, _) in enumerate(parts) if i and not title and i + 1 in out}
    # A program of a later step can need a change of PATH, and no text shows that.
    out -= {i for i in out if PATH.search(parts[i][1])}
    # A step that sets a name or fills a build folder for a later step stays in the gate.
    for i in reversed(range(len(parts))):
        later = "".join(
            body for k, (_, body) in enumerate(parts) if k > i and k not in out
        )
        body = parts[i][1]
        shared = produced_paths(body) & set(re.findall(r"target/[\w./-]+", later))
        defined = set() if "\n(\n" in body else names(body)
        if i in out and (shared or any(uses(later, name) for name in defined)):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program,
        *args,
        cwd=ROOT,
        stdin=pipe,
        stdout=pipe,
        stderr=asyncio.subprocess.DEVNULL,
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def unrelated_steps(short: str, selected: set[str], lang: str) -> list[str]:
    """Reject unrelated binding tests in Rust, documentation and isolated PHP scopes."""
    if lang not in {"rust", "php", ""}:
        return []
    return [
        f"{lang}: unrelated binding test retained: {title}"
        for title, _ in sections(short)
        if language(title) not in {None, *selected} and title not in REPOSITORY
    ]


def path_errors() -> list[str]:
    """Given changed paths, check language ownership and conservative fallback."""
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], set()),
            (["AGENTS.md", "README.md", "docs/design.md"], set()),
            (["tests/laminar.rs"], {"rust"}),
            (["src/laminar.rs"], None),
            (["capi/tests/smoke.c"], None),
            (["unknown.file"], None),
            (["tools/gate.d/50-basics.sh"], None),
            (["tools/gate.d/70-php-check.sh"], {"php"}),
            (["tools/language_gaps/php.txt"], {"php"}),
            (["tools/lint/php.toml"], {"php"}),
            (["tools/lint/php/config.toml"], {"php"}),
            (["tools/gate.d/70-php-go.sh"], None),
            (["tools/lint/baseline.d/php.txt"], {"php"}),
            (["php/a.php", "README.md"], {"php"}),
            (["docs/php.md"], {"php"}),
            (["docs/php/example.md"], {"php"}),
            (["docs/phpish.md"], set()),
            (["tools/lint/unknown.toml"], None),
            (["tools/gate.d/70-phpish.sh"], None),
            (["tests/a.rs", "php/a.php"], {"rust", "php"}),
            (["kotlin/a.kt"], {"kotlin", "java"}),
            (["wasm/a.rs"], {"wasm", "excel", "sheets", "xll"}),
            ([], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
        )
        if kept(files) != want
    ]
    for lang, (_, _, stems) in LANGUAGES.items():
        for stem in stems:
            for path in (
                f"tools/gate.d/70-{stem}-checks.sh",
                f"tools/language_gaps/{stem}.txt",
                f"tools/lint/baseline.d/{stem}.txt",
            ):
                errors.extend(
                    [f"{path}: wrong language owner"] if owner(path) != lang else []
                )
    return errors


def gate_errors(text: str) -> list[str]:
    """Given the real gate, check required checks and shell syntax for each scope."""
    errors = []
    for lang in [*LANGUAGES, "rust", ""]:
        selected = (
            kept([f"{lang}/example"])
            if lang in LANGUAGES
            else ({lang} if lang else set())
        )
        short, left_out = shorten(text, selected or set())
        if not valid(short):
            errors.append(f"{lang}: the shell cannot read the shorter gate")
        if any(language(title) in selected for title in left_out):
            errors.append(f"{lang}: its own step or prerequisite is left out")
        if any(title in REPOSITORY for title in left_out):
            errors.append(f"{lang}: a repository check is left out")
        errors.extend(unrelated_steps(short, selected, lang))
        if lang == "rust" and any(CORE.match(title) for title in left_out):
            errors.append("tests: a Rust step is left out")
        if "GATE GREEN (SCOPED)" not in short:
            errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
    return errors


def isolated_errors() -> list[str]:
    """Given independent steps, check that unrelated language tests are omitted."""
    errors = []
    # Given isolated language steps, when scoped, then only that language, Rust
    # when requested, and repository checks remain (Rust wrapper: gate_scope_self_test_passes).
    sample = "#!/bin/bash\nstep() { :; }\n"
    for title in ["PHP: tests", "Go: tests", "cargo test", "user pages: checks"]:
        sample += f'step "{title}"\ntrue\n'
    sample += "printf 'GATE GREEN\\n'\n"
    for selected, omitted in [
        ({"php"}, {"Go: tests", "cargo test"}),
        ({"rust"}, {"PHP: tests", "Go: tests"}),
        (set(), {"PHP: tests", "Go: tests", "cargo test"}),
    ]:
        short, left_out = shorten(sample, selected)
        if (
            set(left_out) != omitted
            or "user pages: checks" not in short
            or not valid(short)
        ):
            errors.append(f"{selected}: incorrect isolated step selection")
    return errors


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    errors = path_errors() + gate_errors(review_text()) + isolated_errors()
    mixed = (
        'step "checks"\n(\n:\npython3 tools/check_basics.py\n'
        "node --test wasm/tests/number_forms.mjs\n)\n"
    )
    scoped = scoped_part(mixed, {"rust"})
    if "node --test" in scoped or "check_basics.py" not in scoped:
        errors.append("mixed parts: incorrect runtime selection")
    if scoped_part(mixed, {"wasm"}) != mixed:
        errors.append("mixed parts: required runtime replay omitted")
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def main() -> int:
    """Write the shorter gate."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    langs = kept(changed_files(os.environ.get("SKYBUILD_REVIEW_BASE", "")))
    if langs is None or len(sys.argv) != 2:
        return WHOLE
    short, left_out = shorten(review_text(), langs)
    if not left_out or not valid(short):
        return WHOLE
    Path(sys.argv[1]).write_text(short)
    print(
        "\n".join(
            f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', t)[:70]} skipped 0" for t in left_out
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
