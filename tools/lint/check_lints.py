"""Check lint standard v1 (rules R1 to R6). Run with `python3 -I`; standard library only."""

import contextlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Iterator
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
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", \
"INP001", "S101", "T201"]
[lint.per-file-ignores]
"python/ricemath_fluid_friction/_functions.py" = ["E741", "PLR0913", "PLR0917"]
"python/ricemath_fluid_friction/__init__.pyi" = ["E741", "PLR0913", "PLR0917"]

""",
    "tools/lint/clang-tidy.yaml": """
Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,\
-bugprone-easily-swappable-parameters,-readability-identifier-length,\
-readability-magic-numbers,-readability-math-missing-parentheses,\
-readability-uppercase-literal-suffix,-cert-err33-c,\
-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
}

TSCONFIG = "tools/lint/tsconfig.lint.json"
_TS_FLAGS = (
    "strict allowJs checkJs noEmit noUnusedLocals noUnusedParameters noImplicitReturns "
    "noFallthroughCasesInSwitch exactOptionalPropertyTypes noImplicitOverride"
)
TSCONFIG_OPTIONS = {
    **dict.fromkeys(_TS_FLAGS.split(), True),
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

Faults = list[tuple[str, str]]


def files(root: Path) -> Iterator[tuple[str, Path]]:
    """Yield (relative name, path) of every file under root, outside the skipped folders."""
    for folder, dirs, names in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
        for name in sorted(names):
            path = Path(folder, name)
            yield path.relative_to(root).as_posix(), path


def scan_rust(source: str) -> tuple[bool, bool, int]:
    """Return (allow found, expect without reason, number of expected lint names)."""
    allow = bare = False
    count = 0
    for token in reversed(list(RUST_TOKEN.finditer(source))):
        if token["comment"]:
            source = source[: token.start()] + " " + source[token.end() :]
    code = source
    # Preserve offsets while hiding brackets and words inside literals.
    blanked = list(code)
    for token in RUST_TOKEN.finditer(code):
        blanked[token.start() + 1 : token.end() - 1] = "_" * (len(token[0]) - 2)
    blanked = "".join(blanked)
    for start in re.finditer(r"#!?\[", blanked):
        depth, end = 1, start.end()
        while end < len(blanked) and depth:
            depth += {"[": 1, "]": -1}.get(blanked[end], 0)
            end += 1
        body = blanked[start.end() : end - 1]
        conditional = body.lstrip().startswith("cfg_attr")
        prefix = r"\b" if conditional else r"^\s*"
        allow = allow or re.search(prefix + r"allow\s*\(", body) is not None
        for found in re.finditer(prefix + r"expect\s*\(", body):
            inner = body[found.end() : body.find(")", found.end())]
            names, keyword, _ = inner.partition("reason")
            tail = code[start.end() + found.end() : end]
            bare = bare or not keyword or 'reason = "' not in tail
            count += len([n for n in names.split(",") if n.strip()])
    return allow, bare, count


def check_core_safety(root: Path, faults: Faults) -> None:
    """Require the frozen core safety prohibition in every feature configuration."""
    library = (root / "src/lib.rs").read_text()
    if "#![forbid(unsafe_code)]" not in library.splitlines():
        faults.append(("src/lib.rs", "requires unconditional forbid(unsafe_code)"))
    for name, path in files(root):
        if not name.startswith("src/") or path.suffix != ".rs":
            continue
        tokens = re.findall(r"\b\w+\b", path.read_text())
        if "unsafe" in tokens:
            faults.append((name, "core source must contain no unsafe code"))
        if tokens.count("unsafe_code") != int(name == "src/lib.rs"):
            faults.append((name, "core source must contain no scoped unsafe exceptions"))


CARGO_CONFIG_LINE_1 = "[env]"
CARGO_CONFIG_LINE_2 = 'CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }'


def check_cargo_config(root: Path, faults: Faults) -> None:
    """Plain `cargo clippy` reads CLIPPY_CONF_DIR from .cargo/config.toml."""
    path = root / ".cargo/config.toml"
    got = [s.strip() for s in path.read_text().splitlines() if s.strip()] if path.is_file() else []
    if got != [CARGO_CONFIG_LINE_1, CARGO_CONFIG_LINE_2]:
        faults.append((".cargo/config.toml", "missing or differs: CLIPPY_CONF_DIR setting"))


def check_tables(root: Path, faults: Faults) -> None:
    """R1 and R2: the lint tables, the manifests, src/lib.rs and the configuration files."""
    for name, path in files(root):
        if path.name != "Cargo.toml":
            continue
        text = path.read_text()
        lints = tomllib.loads(text).get("lints")
        expected = {"rust": {"unsafe_code": "forbid", **LINT_TABLES["rust"]},
                    "clippy": LINT_TABLES["clippy"]} if name == "python/pyo3/Cargo.toml" else {
                        "workspace": True}
        if lints != expected:
            faults.append((name, "lint tables differ from lint standard v1"))
    tables = tomllib.loads((root / "Cargo.toml").read_text()).get("workspace", {}).get("lints", {})
    # Compare as lists of pairs: the order of the lines is part of the standard.
    ordered = {key: list(value.items()) for key, value in tables.items()}
    if ordered != {key: list(value.items()) for key, value in LINT_TABLES.items()}:
        faults.append(("Cargo.toml", "[workspace.lints.*] tables differ from lint standard v1"))
    check_core_safety(root, faults)
    gate = (root / "tools/gate.sh").read_text()
    if 'export CLIPPY_CONF_DIR="$(pwd)/tools/lint"' not in gate:
        faults.append(("tools/gate.sh", "missing CLIPPY_CONF_DIR export to tools/lint"))
    check_cargo_config(root, faults)
    for name, expected in TEXTS.items():
        path = root / name
        actual = path.read_text() if path.is_file() else ""
        wanted, got = (
            [s.rstrip() for s in text.splitlines() if s.strip() and not s.startswith("#")]
            for text in (expected, actual)
        )
        if wanted != got:
            faults.append((name, "missing or differs from lint standard v1"))
    path = root / TSCONFIG
    options = json.loads(path.read_text()).get("compilerOptions") if path.is_file() else None
    if options != TSCONFIG_OPTIONS:
        faults.append((TSCONFIG, "compilerOptions differ from lint standard v1"))


def check_sources(root: Path, faults: Faults) -> dict[str, int]:
    """R3: no allow, no noqa, expects carry a reason. Return the exceptions per file."""
    counts = {}
    for name, path in files(root):
        if path.suffix == ".py" and re.search(r"#\s*noqa\b", path.read_text(), re.IGNORECASE):
            faults.append((name, "a noqa comment is not permitted"))
        if path.suffix not in MARKER_SUFFIXES:
            continue
        source = path.read_text()
        total = len(MARKER.findall(source))
        if path.suffix == ".rs":
            allow, bare, expected = scan_rust(source)
            total += expected
            if allow:
                faults.append((name, "`allow(` lint attribute is not permitted"))
            if bare:
                faults.append((name, '`expect(` attribute without `reason = "`'))
        if total:
            counts[name] = total
    return counts


def check_ruff(root: Path, faults: Faults) -> None:
    """R5: the ruff baseline holds exactly the present findings."""
    name = "tools/lint/ruff-baseline.toml"
    path = root / name
    data = tomllib.loads(path.read_text()) if path.is_file() else {}
    lint = data.get("lint", {})
    shape = (set(data), data.get("extend"), set(lint))
    if shape != ({"extend", "lint"}, "ruff.toml", {"extend-per-file-ignores"}):
        faults.append((name, 'must hold only `extend = "ruff.toml"` and the per-file ignores'))
        return
    if shutil.which("ruff") is None:
        sys.exit("MISSING TOOL: ruff")
    # A fixed command: `env` finds ruff on PATH, and ruff walks the two folders itself.
    result = subprocess.run(
        [
            "/usr/bin/env",
            "ruff",
            "check",
            "--no-cache",
            "--config",
            "tools/lint/ruff.toml",
            "--output-format",
            "json",
            "tools",
            "tests",
        ],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in (0, 1):
        faults.append((name, f"ruff failed: {result.stderr.strip()}"))
        return
    base = root.resolve()
    found = {
        (Path(item["filename"]).resolve().relative_to(base).as_posix(), item["code"])
        for item in json.loads(result.stdout)
    }
    listed = {(f, code) for f, codes in lint["extend-per-file-ignores"].items() for code in codes}
    for file, code in sorted(found ^ listed):
        faults.append((file, f"{code} {'not in' if (file, code) in found else 'stale in'} {name}"))


def check(root: Path) -> int:
    """Run R1 to R5 on root; print the faults and return the exit status."""
    faults: Faults = []
    check_tables(root, faults)
    counts = check_sources(root, faults)
    check_ruff(root, faults)
    # R4: the markers of each file equal the baseline.
    path = root / "tools/lint/baseline.txt"
    baseline = {}
    if path.is_file():
        for line in path.read_text().splitlines():
            if line.strip() and not line.startswith("#"):
                name, number = line.rsplit(" ", 1)
                baseline[name] = int(number)
    else:
        faults.append(("tools/lint/baseline.txt", "missing"))
    for name in sorted(counts.keys() | baseline.keys()):
        have, listed = counts.get(name, 0), baseline.get(name, 0)
        if have != listed:
            faults.append((name, f"{have} exceptions, baseline {listed}"))
    for name, text in faults:
        print(f"check_lints: {name}: {text}")
    if faults:
        return 1
    print(f"lint standard v1: ok, {sum(baseline.values())} baseline exceptions")
    return 0


def self_test() -> int:
    """R6: a copy passes, and each of three weakenings makes it fail."""
    # (label, file, pattern, replacement); the pattern `\Z` appends to the file.
    mutations = [
        ("weakened pyo3 pedantic", "python/pyo3/Cargo.toml",
         r"(?m)^pedantic = .*$", 'pedantic = "warn"'),
        ("scoped unsafe exception", "src/batch.rs", r"\Z",
         '\n#[expect(unsafe_code, reason = "x")]\nfn extra() {}\n'),
        ("allow attribute", "src/lib.rs", r"\Z", "\n#[allow(dead_code)]\nfn a() {}\n"),
        ("weakened pedantic", "Cargo.toml", r"(?m)^pedantic = .*$", 'pedantic = "warn"'),
        (
            "unlisted expect",
            "src/lib.rs",
            r"\Z",
            '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn b() {}\n',
        ),
    ]
    with tempfile.TemporaryDirectory() as temp:
        copy = Path(temp, "copy")
        shutil.copytree(ROOT, copy, ignore=shutil.ignore_patterns(*SKIP_DIRS))
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            clean = check(copy)
        if clean != 0:
            print(output.getvalue() + "check_lints: self-test: the clean copy fails")
            return 1
        for label, name, pattern, replacement in mutations:
            path = copy / name
            old = path.read_text()
            match = re.search(pattern, old)
            assert match is not None
            path.write_text(old[: match.start()] + replacement + old[match.end() :])
            with contextlib.redirect_stdout(io.StringIO()):
                status = check(copy)
            path.write_text(old)
            if status != 1:
                print(f"check_lints: self-test: not detected: {label}")
                return 1
        if not (core_safety_self_test(copy) and cargo_config_self_test(copy)):
            return 1
        # The generator's lint-only mode updates source hashes and rejects fixture edits.
        generator = copy / "tools/oracle/gen_fixtures.py"
        generator.write_text(generator.read_text() + "\n# Non-numerical self-test edit.\n")
        manifest = copy / "tests/fixtures/MANIFEST"
        original = b""
        for tampered in (False, True):
            if tampered:
                fixture = copy / "tests/fixtures/friction.tsv"
                fixture.write_bytes(fixture.read_bytes() + b"\n")
            refreshed = subprocess.run(
                [
                    "/usr/bin/env",
                    "python3",
                    "-I",
                    "tools/oracle/gen_fixtures.py",
                    "--refresh-source-hashes",
                ],
                cwd=copy,
                capture_output=True,
                text=True,
                check=False,
            )
            if not tampered:
                if refreshed.returncode != 0 or check(copy) != 0:
                    print("check_lints: self-test: source hash refresh failed")
                    return 1
                original = manifest.read_bytes()
            elif refreshed.returncode == 0 or manifest.read_bytes() != original:
                print("check_lints: self-test: fixture tampering was not rejected")
                return 1
    print("check_lints: self-test: ok")
    return 0


def cargo_config_self_test(copy: Path) -> bool:
    """Check that a copy without .cargo/config.toml fails and the output names the file."""
    config = copy / ".cargo/config.toml"
    saved = config.read_text()
    config.unlink()
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        status = check(copy)
    config.write_text(saved)
    if status != 1 or ".cargo/config.toml" not in output.getvalue():
        print("check_lints: self-test: missing .cargo/config.toml not detected")
        return False
    return True


def core_safety_self_test(copy: Path) -> bool:
    """R6: reject removal, conditional prohibition and scoped safety exceptions."""
    library = copy / "src/lib.rs"
    original = library.read_text()
    forbid = "#![forbid(unsafe_code)]"
    rejected = (
        original.replace(forbid, ""),
        original.replace(forbid, "#![deny(unsafe_code)]"),
        original.replace(forbid, '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]'),
        original.replace(forbid, '#![cfg_attr(feature = "std", forbid(unsafe_code))]'),
        original + '\n#[expect(unsafe_code, reason = "x")]\nmod extra {}\n',
        original + "\n#[allow(unsafe_code)]\nmod extra {}\n",
        original + "\nunsafe fn extra() {}\n",
    )
    for index, source in enumerate(rejected):
        library.write_text(source)
        faults: Faults = []
        check_tables(copy, faults)
        if not any(name == "src/lib.rs" for name, _ in faults):
            library.write_text(original)
            print(f"check_lints: self-test: unsafe policy weakening accepted: {index}")
            return False
    library.write_text(original)
    nested = copy / "src/simd/mod.rs"
    original = nested.read_text()
    for addition in (
        '\n#[cfg_attr(feature = "simd", expect(unsafe_code, reason = "x"))]\nmod extra {}\n',
        "\nunsafe fn extra() {}\n",
    ):
        nested.write_text(original + addition)
        faults = []
        check_tables(copy, faults)
        nested.write_text(original)
        if not any(name == "src/simd/mod.rs" for name, _ in faults):
            print("check_lints: self-test: nested unsafe policy weakening accepted")
            return False
    return True


if __name__ == "__main__":
    sys.exit(self_test() if sys.argv[1:] == ["--self-test"] else check(ROOT))
