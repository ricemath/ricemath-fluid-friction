#!/usr/bin/env python3
"""Check lint standard v1 (rules R1 to R6). Run with `python3 -I`; standard library only."""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKIP_DIRS = {"target", ".git", "node_modules"}
MARKER_SUFFIXES = {".rs", ".c", ".h", ".cpp", ".hpp", ".js", ".mjs", ".ts", ".go", ".sh"}

_RUST_DENY = (
    "missing_docs missing_debug_implementations unreachable_pub trivial_casts "
    "trivial_numeric_casts unused_qualifications unsafe_op_in_unsafe_fn"
)
_CLIPPY_DENY = (
    "allow_attributes allow_attributes_without_reason cognitive_complexity dbg_macro "
    "expect_used float_cmp_const indexing_slicing lossy_float_literal "
    "multiple_unsafe_ops_per_block panic print_stderr print_stdout std_instead_of_core todo "
    "undocumented_unsafe_blocks unimplemented unreachable unwrap_used"
)
_GROUP = {"level": "deny", "priority": -1}
LINT_TABLES = {
    "rust": {"rust_2018_idioms": _GROUP, **dict.fromkeys(_RUST_DENY.split(), "deny")},
    "clippy": {
        "all": _GROUP,
        "pedantic": _GROUP,
        "many_single_char_names": "allow",
        **dict.fromkeys(_CLIPPY_DENY.split(), "deny"),
    },
}

TEXTS = {
    "tools/lint/clippy.toml": """
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """
line-length = 100
[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """
Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
    ".cargo/config.toml": """
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
}

TSCONFIG_OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}

# Comments and literals of Rust source. Attributes are searched in the text without comments.
RUST_TOKEN = re.compile(
    r'(?P<comment>//[^\n]*|/\*.*?\*/)|r(?P<hash>#*)".*?"(?P=hash)|"(?:\\.|[^"\\])*"'
    r"|'(?:\\.|[^'\\\n])'",
    re.DOTALL,
)
MARKER = re.compile(r"\bNOLINT(?:NEXTLINE)?\b|cppcheck-suppress|//nolint:")


def files(root):
    """Yield every file under root, outside the skipped folders."""
    for folder, dirs, names in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
        for name in sorted(names):
            yield Path(folder, name)


def attributes(source):
    """Yield (code, blanked) for each attribute; blanked has the literals emptied."""

    def keep_literal(match):
        return " " if match.group("comment") else match.group(0)

    def blank(match):
        return '"' + "_" * (len(match.group(0)) - 2) + '"'

    code = RUST_TOKEN.sub(keep_literal, source)
    blanked = RUST_TOKEN.sub(blank, code)
    for start in re.finditer(r"#!?\[", blanked):
        depth = 1
        end = start.end()
        while end < len(blanked) and depth:
            depth += {"[": 1, "]": -1}.get(blanked[end], 0)
            end += 1
        yield code[start.end() : end - 1], blanked[start.end() : end - 1]


def scan_rust(source):
    """Return (allow found, expect without reason, number of expected lint names)."""
    allow = bare = False
    count = 0
    for code, blanked in attributes(source):
        head = blanked.lstrip()
        conditional = head.startswith("cfg_attr")
        if re.match(r"allow\s*\(", head) or (conditional and re.search(r"\ballow\s*\(", head)):
            allow = True
        pattern = r"\bexpect\s*\(" if conditional else r"^\s*expect\s*\("
        for found in re.finditer(pattern, blanked):
            inner = blanked[found.end() : blanked.find(")", found.end())]
            reason = re.search(r"\breason\b", inner)
            if reason is None or 'reason = "' not in code[found.end() :]:
                bare = True
            names = inner[: reason.start()] if reason else inner
            count += len([n for n in names.split(",") if n.strip()])
    return allow, bare, count


def check_tables(root, fault):
    """R1: the workspace lint tables, the member manifests and src/lib.rs."""
    for path in files(root):
        if path.name != "Cargo.toml":
            continue
        name = path.relative_to(root).as_posix()
        text = path.read_text()
        data = tomllib.loads(text)
        if data.get("lints") != {"workspace": True} or re.search(r"^\[lints\.", text, re.M):
            fault(name, "needs `[lints]` `workspace = true` and no `[lints.*]` table")
    tables = tomllib.loads((root / "Cargo.toml").read_text()).get("workspace", {}).get("lints", {})
    ordered = {k: list(v.items()) for k, v in tables.items()}
    if ordered != {k: list(v.items()) for k, v in LINT_TABLES.items()}:
        fault("Cargo.toml", "[workspace.lints.*] tables differ from lint standard v1")
    if "#![forbid(unsafe_code)]" not in (root / "src/lib.rs").read_text():
        fault("src/lib.rs", "missing #![forbid(unsafe_code)]")


def check_texts(root, fault):
    """R2: the lint configuration files hold the fixed texts."""

    def lines(text):
        return [s.rstrip() for s in text.splitlines() if s.strip() and not s.startswith("#")]

    for name, expected in TEXTS.items():
        path = root / name
        if not path.is_file() or lines(path.read_text()) != lines(expected):
            fault(name, "missing or differs from lint standard v1")
    name = "tools/lint/tsconfig.lint.json"
    path = root / name
    if not path.is_file() or json.loads(path.read_text()).get("compilerOptions") != TSCONFIG_OPTIONS:
        fault(name, "compilerOptions differ from lint standard v1")


def check_sources(root, fault):
    """R3 and R4: no allow, expects carry a reason, markers equal the baseline."""
    counts = {}
    for path in files(root):
        name = path.relative_to(root).as_posix()
        if path.suffix == ".py":
            if re.search(r"#\s*noqa\b", path.read_text(), re.IGNORECASE):
                fault(name, "a noqa comment is not permitted")
            continue
        if path.suffix not in MARKER_SUFFIXES:
            continue
        source = path.read_text()
        total = len(MARKER.findall(source))
        if path.suffix == ".rs":
            allow, bare, expected = scan_rust(source)
            total += expected
            if allow:
                fault(name, "`allow(` lint attribute is not permitted")
            if bare:
                fault(name, '`expect(` attribute without `reason = "`')
        if total:
            counts[name] = total
    baseline = {}
    path = root / "tools/lint/baseline.txt"
    if not path.is_file():
        fault("tools/lint/baseline.txt", "missing")
    else:
        for line in path.read_text().splitlines():
            if line.strip() and not line.startswith("#"):
                name, number = line.rsplit(" ", 1)
                baseline[name] = int(number)
    for name in sorted(counts.keys() | baseline.keys()):
        if counts.get(name, 0) != baseline.get(name, 0):
            fault(name, f"{counts.get(name, 0)} exceptions, baseline {baseline.get(name, 0)}")
    return sum(baseline.values())


def check_ruff(root, fault):
    """R5: the ruff baseline holds exactly the present findings."""
    name = "tools/lint/ruff-baseline.toml"
    path = root / name
    if not path.is_file():
        fault(name, "missing")
        return
    data = tomllib.loads(path.read_text())
    lint = data.get("lint", {})
    if set(data) != {"extend", "lint"} or data["extend"] != "ruff.toml":
        fault(name, 'must hold only `extend = "ruff.toml"` and the per-file ignores')
        return
    if set(lint) != {"extend-per-file-ignores"}:
        fault(name, "[lint] may hold only extend-per-file-ignores")
        return
    ruff = shutil.which("ruff")
    if ruff is None:
        return
    targets = [
        p.relative_to(root).as_posix()
        for top in ("tools", "tests")
        for p in files(root / top)
        if p.suffix == ".py"
    ]
    command = [ruff, "check", "--no-cache", "--config", "tools/lint/ruff.toml"]
    command += ["--output-format", "json", *targets]
    result = subprocess.run(command, cwd=root, capture_output=True, text=True, check=False)
    if result.returncode not in (0, 1):
        fault(name, f"ruff failed: {result.stderr.strip()}")
        return
    found = {
        (Path(item["filename"]).resolve().relative_to(root.resolve()).as_posix(), item["code"])
        for item in json.loads(result.stdout)
    }
    listed = {(f, code) for f, codes in lint["extend-per-file-ignores"].items() for code in codes}
    for file, code in sorted(found ^ listed):
        fault(file, f"{code} {'not in' if (file, code) in found else 'stale in'} {name}")


def check(root):
    """Run R1 to R5 on root; print the faults and return the exit status."""
    faults = []

    def fault(path, text):
        faults.append(f"check_lints: {path}: {text}")

    check_tables(root, fault)
    check_texts(root, fault)
    total = check_sources(root, fault)
    check_ruff(root, fault)
    if faults:
        print("\n".join(faults))
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


def self_test():
    """R6: a copy passes, and each of three weakenings makes it fail."""

    def append(text):
        return lambda old: old + text

    mutations = [
        ("allow attribute", "src/lib.rs", append("\n#[allow(dead_code)]\nfn a() {}\n")),
        (
            "weakened pedantic",
            "Cargo.toml",
            lambda old: re.sub(r"(?m)^pedantic = .*$", 'pedantic = "warn"', old),
        ),
        (
            "unlisted expect",
            "src/lib.rs",
            append('\n#[expect(clippy::unwrap_used, reason = "x")]\nfn b() {}\n'),
        ),
    ]
    with tempfile.TemporaryDirectory() as temp:
        copy = Path(temp, "copy")
        shutil.copytree(ROOT, copy, ignore=shutil.ignore_patterns(*SKIP_DIRS))
        command = [sys.executable, "-I", str(copy / "tools/lint/check_lints.py")]

        def run():
            return subprocess.run(command, capture_output=True, text=True, check=False)

        clean = run()
        if clean.returncode != 0:
            print(clean.stdout + clean.stderr + "check_lints: self-test: the clean copy fails")
            return 1
        for label, name, change in mutations:
            path = copy / name
            old = path.read_text()
            path.write_text(change(old))
            status = run().returncode
            path.write_text(old)
            if status != 1:
                print(f"check_lints: self-test: not detected: {label}")
                return 1
    print("check_lints: self-test: ok")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if sys.argv[1:] == ["--self-test"] else check(ROOT))
