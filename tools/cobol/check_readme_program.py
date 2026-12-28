"""Compile and run the complete COBOL program on cobol/README.md and compare its output.

The page must hold one fenced cobol block that is a complete program (it has an
IDENTIFICATION DIVISION) and, directly after it, one fenced text block with the output.
Lines are compared after trailing spaces are removed. Run from the repository root after
the C library is built in target/release (the COBOL step of tools/gate.sh does this).
"""

import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

README = Path("cobol/README.md")
COPY_DIR = Path("cobol/copy")
LIB_DIR = Path("target/release").resolve()
FENCE = re.compile(r"^```([A-Za-z]*)[ \t]*$")


def fenced_blocks(lines: list[str]) -> list[tuple[str, int, list[str]]]:
    """Return (language, first_line_index, body_lines) for each fenced block."""
    blocks: list[tuple[str, int, list[str]]] = []
    i = 0
    while i < len(lines):
        m = FENCE.match(lines[i])
        if m and m.group(1):
            lang = m.group(1).lower()
            start = i + 1
            j = start
            while j < len(lines) and not lines[j].startswith("```"):
                j += 1
            blocks.append((lang, i, lines[start:j]))
            i = j + 1
        else:
            i += 1
    return blocks


def find_program_and_output(lines: list[str]) -> tuple[list[str], list[str]]:
    """Return the complete program block and the output block that follows it."""
    blocks = fenced_blocks(lines)
    for k, (lang, _, body) in enumerate(blocks):
        text = "\n".join(body).lower()
        if lang == "cobol" and "identification division" in text:
            for lang2, _, out in blocks[k + 1 :]:
                if lang2 == "text":
                    return body, out
            msg = "FAIL: the complete COBOL program on the page has no output block after it"
            raise SystemExit(msg)
    msg = "FAIL: cobol/README.md has no complete COBOL program (IDENTIFICATION DIVISION block)"
    raise SystemExit(msg)


def normalise(lines: list[str]) -> list[str]:
    """Remove trailing spaces, tabs and carriage returns from each line."""
    return [line.rstrip(" \t\r") for line in lines]


def run_env() -> dict[str, str]:
    """Return the environment with the library folder first on LD_LIBRARY_PATH."""
    env = os.environ.copy()
    previous = env.get("LD_LIBRARY_PATH")
    env["LD_LIBRARY_PATH"] = str(LIB_DIR) + (os.pathsep + previous if previous else "")
    return env


def main() -> None:
    """Build, run and compare the program on the page."""
    lines = README.read_text(encoding="utf-8").split("\n")
    program, expected = find_program_and_output(lines)
    with tempfile.TemporaryDirectory(prefix="cobol-page-") as tmp:
        # The commands use literal names; the folders are linked into the temporary folder.
        work = Path(tmp)
        (work / "page.cob").write_text("\n".join(program) + "\n", encoding="utf-8")
        (work / "copy").symlink_to(COPY_DIR.resolve(), target_is_directory=True)
        (work / "lib").symlink_to(LIB_DIR, target_is_directory=True)
        build = subprocess.run(
            [
                "cobc",
                "-x",
                "-fstatic-call",
                "-I",
                "copy",
                "-o",
                "page",
                "page.cob",
                "-Llib",
                "-lricemath_fluid_friction_capi",
            ],
            cwd=work,
            capture_output=True,
            text=True,
            check=False,
        )
        if build.returncode != 0:
            sys.stderr.write(build.stdout + build.stderr)
            msg = "FAIL: cobc could not compile the program on cobol/README.md"
            raise SystemExit(msg)
        ran = subprocess.run(
            ["./page"], env=run_env(), cwd=work, capture_output=True, text=True, check=False
        )
    if ran.returncode != 0:
        sys.stderr.write(ran.stdout + ran.stderr)
        msg = "FAIL: the program on cobol/README.md did not run"
        raise SystemExit(msg)
    got = normalise(ran.stdout.split("\n"))
    want = normalise(expected)
    while got and got[-1] == "":
        got.pop()
    while want and want[-1] == "":
        want.pop()
    if got != want:
        sys.stderr.write("expected:\n" + "\n".join(want) + "\ngot:\n" + "\n".join(got) + "\n")
        msg = "FAIL: the output of the program differs from the output block on cobol/README.md"
        raise SystemExit(msg)
    print(f"cobol/README.md: complete program output matches the page ({len(want)} lines)")


if __name__ == "__main__":
    main()
