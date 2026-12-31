# Exact numbers use integer fractions; cited marks fits, exact-ok marks limits or constant tables.
"""Check selected Rust sources for rounded decimal literals using exact rational arithmetic."""

import sys


def check_text(text: str, path: str = "case.rs") -> list[str]:
    """Return diagnostics for decimal literals and malformed marks in Rust text."""
    return []


def self_test() -> None:
    """Prove rejection before implementing the scanner."""
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n let x = 0.3333333333333333;\n}") == [expected]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
