# Exact numbers: integer fractions, one rounding; cited: source; exact-ok: limit or constant table.
# Both marks also have -begin: text / -end block forms; every opening mark needs text.
"""Check selected Rust sources for rounded decimal literals using exact rational arithmetic."""

import argparse
import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IGNORED = re.compile(
    r"(?P<block>/\*)|(?P<comment>//[^\n]*)|"
    r'(?P<raw>(?:br|cr|r)(?P<hashes>\#*)"[\s\S]*?"(?P=hashes))|'
    r'(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")|'
    r"(?P<char>(?:b)?'(?:\\(?:x[\da-fA-F]{2}|u\{[\da-fA-F_]+\}|[^\n])|[^'\\\n])')"
)
TOKENS = re.compile(
    r"(?P<base>0(?:x[\da-fA-F_]+|o[0-7_]+|b[01_]+)\w*)|"
    r"(?P<number>\d[\d_]*(?:\.(?![.a-zA-Z_])\d[\d_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?\d[\d_]*)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?)|"
    r"(?P<word>[a-zA-Z_][\w]*)|(?P<dots>\.\.=?)|(?P<dot>\.)"
)
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, allowing nested comments."""
    depth = 1
    cursor = start + 2
    while depth and cursor < len(text):
        if text.startswith("/*", cursor):
            depth += 1
            cursor += 2
        elif text.startswith("*/", cursor):
            depth -= 1
            cursor += 2
        else:
            cursor += 1
    return cursor


def code_and_comments(text: str) -> tuple[str, dict[int, str]]:
    """Mask comments and literals while preserving source positions and line comments."""
    masked = list(text)
    comments: dict[int, str] = {}
    cursor = 0
    while match := IGNORED.search(text, cursor):
        start, end = match.span()
        if match.lastgroup == "block":
            end = block_end(text, start)
        if match.lastgroup == "comment":
            comments[text.count("\n", 0, start) + 1] = match.group()[2:].strip()
        masked[start:end] = ["\n" if char == "\n" else " " for char in text[start:end]]
        cursor = end
    return "".join(masked), comments


def line_mark(comment: str, active: set[str]) -> tuple[bool, str | None]:
    """Update block marks and return a line exemption or a malformed-mark error."""
    match = MARK.fullmatch(comment)
    if match is None:
        return False, None
    kind, action, reason = match.groups()
    if action == "-end":
        active.discard(kind)
        return False, None
    if reason is None or not reason.strip():
        return False, f"{kind}{action or ''}: mark needs text after the colon"
    if action == "-begin":
        active.add(kind)
    return True, None


def is_inexact(literal: str) -> bool:
    """Decide whether a decimal token has a reduced denominator other than a power of two."""
    if re.fullmatch(r"\d[\d_]*[iu](?:8|16|32|64|128|size)", literal):
        return False
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    if not any(char in value for char in ".eE") and not literal.endswith(("f32", "f64")):
        return False
    denominator = Fraction(value).denominator
    return bool(denominator & (denominator - 1))


def decimal_errors(code: str, where: str) -> list[str]:
    """Check number tokens, excluding integer bases, suffixes, fields and ranges."""
    errors = []
    previous = ""
    for match in TOKENS.finditer(code):
        literal = match.group()
        if match.lastgroup == "number" and previous != "dot" and is_inexact(literal):
            errors.append(f"{where}: literal {literal} is not exact; use a fraction or mark")
        previous = match.lastgroup or ""
    return errors


def check_text(text: str, path: str = "case.rs") -> list[str]:
    """Return diagnostics for decimal literals and malformed marks before cfg(test)."""
    code, comments = code_and_comments(text)
    active: set[str] = set()
    errors = []
    for number, line in enumerate(code.splitlines(), 1):
        if line.strip() == "#[cfg(test)]":
            break
        exempt, error = line_mark(comments.get(number, ""), active)
        where = f"{path}:{number}"
        if error:
            errors.append(f"{where}: {error}")
        if not exempt and not active:
            errors.extend(decimal_errors(line, where))
    return errors


def passing_cases() -> tuple[str, ...]:
    """Supply every required passing form and lexical regression cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* outer 0.1 /* inner 0.1 */ 0.1 */ r#"0.3"#',
        '"0.1"',
        "// 0.1",
        "/* 0.1 /* 0.2 */ 0.3 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\''; '\\u{31}'; b'0'; 1usize; 0xff_u32",
        'r###"0.1; \\" // cited:\n#[cfg(test)]"###',
        '"escaped \\" 0.1"; b"0.1"; br##"0.1"##; c"0.1"; cr"0.1"',
        "/* // cited: */ 0.5; 1.; 1..=2; 1e+3; 1e-0",
        (
            "// cited-begin: measured\n// exact-ok-begin: table formula\n0.1\n"
            "// cited-end\n0.2\n// exact-ok-end\n0.5"
        ),
        "// cited-begin: source\n// cited-end\n1.0 / 3.0",
    )


def failing_cases() -> tuple[str, ...]:
    """Supply every required failing form and exemption-boundary regressions."""
    return (
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3", "3.1_41",
        "1_000.1", "1.1e0", "0.1; // cited:", "0.1; // exact-ok:", "// cited-begin:",
        "// cited-begin: Smith 1990\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x", "// exact-ok-begin:", "// exact-ok:", "// cited:",
        "// exact-ok-begin: table formula\n0.3\n// exact-ok-end\n0.1",
        '"// cited: fake"; 0.1', "/* #[cfg(test)] */\n0.1", "1..0.1", "x.0 + 0.1",
        'r#"#[cfg(test)]\n0.2"#;\n0.1', "'x'; 0.1", "fn f<'a>() { 0.1 }",
        "0.1; // cited:   ", "// exact-ok-begin:   ",
        "1.max(0.1)", "1..=0.1", "pair.0 + 1e-7",
    )


def self_test() -> None:
    """Check all passing and failing forms in memory and exact diagnostic positions."""
    for text in passing_cases():
        assert not check_text(text), (text, check_text(text))
    for text in failing_cases():
        assert check_text(text), text
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n let x = 0.3333333333333333;\n}") == [expected]
    assert check_text("fn f() {\n let x = 1.0 / 3.0;\n}") == []
    for literal in ("0.1_f64", "0.1f32", "1e-7", "2.5e-3", "3.1_41", "1_000.1", "1.1e0"):
        assert check_text(literal, "src/example.rs") == [
            f"src/example.rs:1: literal {literal} is not exact; use a fraction or mark"
        ]
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check each existing file named by the scope relative to the repository root."""
    errors = []
    for entry in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = root / entry
        if not path.is_file():
            errors.append(f"{entry}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main() -> int:
    """Run the in-memory self-test or check the selected source paths."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="test Rust forms in memory")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
