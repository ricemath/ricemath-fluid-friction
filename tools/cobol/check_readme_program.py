"""Compile and run the complete COBOL program on cobol/README.md and compare its output with the page.

The page must hold one fenced ```cobol block that is a complete program (it has an
IDENTIFICATION DIVISION) and, directly after it, one fenced ```text block with the output.
Lines are compared after trailing spaces are removed. Run from the repository root after
the C library is built in target/release (the COBOL step of tools/gate.sh does this).
"""

import os
import re
import subprocess
import sys
import tempfile

README = "cobol/README.md"
COPY_DIR = "cobol/copy"
LIB_DIR = os.path.join("target", "release")
FENCE = re.compile(r"^```([A-Za-z]*)[ \t]*$")


def fenced_blocks(lines):
    """Yield (language, first_line_index, body_lines) for each fenced block."""
    i = 0
    while i < len(lines):
        m = FENCE.match(lines[i])
        if m and m.group(1):
            lang = m.group(1).lower()
            start = i + 1
            j = start
            while j < len(lines) and not lines[j].startswith("```"):
                j += 1
            yield lang, i, lines[start:j]
            i = j + 1
        else:
            i += 1


def find_program_and_output(lines):
    blocks = list(fenced_blocks(lines))
    for k, (lang, _, body) in enumerate(blocks):
        text = "\n".join(body).lower()
        if lang == "cobol" and "identification division" in text:
            for lang2, _, out in blocks[k + 1 :]:
                if lang2 == "text":
                    return body, out
            raise SystemExit(
                "FAIL: the complete COBOL program on the page has no output block after it"
            )
    raise SystemExit(
        "FAIL: cobol/README.md has no complete COBOL program (IDENTIFICATION DIVISION block)"
    )


def normalise(lines):
    return [line.rstrip(" \t\r") for line in lines]


def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, check=False, **kw)


def main():
    with open(README, encoding="utf-8") as fh:
        lines = fh.read().split("\n")
    program, expected = find_program_and_output(lines)
    with tempfile.TemporaryDirectory(prefix="cobol-page-") as tmp:
        src = os.path.join(tmp, "page.cob")
        exe = os.path.join(tmp, "page")
        with open(src, "w", encoding="utf-8") as fh:
            fh.write("\n".join(program) + "\n")
        build = run(
            [
                "cobc",
                "-x",
                "-fstatic-call",
                "-I",
                COPY_DIR,
                "-o",
                exe,
                src,
                "-L" + os.path.abspath(LIB_DIR),
                "-lricemath_fluid_friction_capi",
            ]
        )
        if build.returncode != 0:
            sys.stderr.write(build.stdout + build.stderr)
            raise SystemExit(
                "FAIL: cobc could not compile the program on cobol/README.md"
            )
        env = os.environ.copy()
        env["LD_LIBRARY_PATH"] = os.path.abspath(LIB_DIR) + (
            os.pathsep + env["LD_LIBRARY_PATH"] if env.get("LD_LIBRARY_PATH") else ""
        )
        ran = run([exe], env=env, cwd=tmp)
    if ran.returncode != 0:
        sys.stderr.write(ran.stdout + ran.stderr)
        raise SystemExit("FAIL: the program on cobol/README.md did not run")
    got = normalise(ran.stdout.split("\n"))
    want = normalise(expected)
    while got and got[-1] == "":
        got.pop()
    while want and want[-1] == "":
        want.pop()
    if got != want:
        sys.stderr.write(
            "expected:\n" + "\n".join(want) + "\ngot:\n" + "\n".join(got) + "\n"
        )
        raise SystemExit(
            "FAIL: the output of the program differs from the output block on cobol/README.md"
        )
    print(
        f"cobol/README.md: complete program output matches the page ({len(want)} lines)"
    )


if __name__ == "__main__":
    main()
