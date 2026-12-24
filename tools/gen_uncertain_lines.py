"""Adds the line "**Uncertain form:**" to each plain function section of docs/pages/functions.md.

The text comes from the table in docs/uncertainty-scope.md. Run it from the repository root:
`python3 -I tools/gen_uncertain_lines.py`. It is safe to run again: it replaces its own lines.
Standard library only.
"""
import re
from pathlib import Path

MARK = "**Uncertain form:**"
DUCT = ("rectangular_laminar_product", "annular_laminar_product", "rectangular_hydraulic_diameter",
        "annular_hydraulic_diameter")


def scope_rows(text: str) -> dict:
    """Return name -> (decision, limits, seams) for the Rust rows of the scope table."""
    rows = {}
    for line in text.splitlines():
        if line.startswith("| `rust:"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            key = cells[0].strip("`").removeprefix("rust:").split("::")[-1]
            rows[key] = (cells[1], cells[2], cells[3])
    return rows


def first_limits(limits: str) -> str:
    """Return the input limits without the internal checks that follow the first semicolon."""
    return limits.partition(";")[0].strip()


def line_for(name: str, row: tuple, *, has_u: bool) -> str:
    """Return the one-line text for a function."""
    decision, limits, seams = row
    if not decision.startswith("in scope"):
        return f"{MARK} none. `{name}` takes plain numbers only."
    form = f"`{name}_u`" if has_u else "The uncertain form"
    if seams.startswith("none"):
        corner = "No corner or jump lies inside the valid range, so no output is unavailable."
    else:
        corner = (f"Corners and jumps ({seams}): near one the larger +/- is given with the "
                  "near_limit warning, and at a jump that output is unavailable, with the reason.")
    return (f"{MARK} {form} takes a value and a std_dev for each input, in the order of the plain "
            f"call. The near_limit warning shows when an input is within 2 std_dev of its limit "
            f"({first_limits(limits)}). {corner}")


def main() -> None:
    """Rewrite docs/pages/functions.md."""
    rows = scope_rows(Path("docs/uncertainty-scope.md").read_text())
    path = Path("docs/pages/functions.md")
    lines = [ln for ln in path.read_text().split("\n") if not ln.startswith(MARK)]
    heads = [ln[4:].strip() for ln in lines if ln.startswith("### ")]
    out = []
    i = 0
    while i < len(lines):
        out.append(lines[i])
        m = re.match(r"### (\w+)$", lines[i])
        if m and m.group(1) in rows and not m.group(1).endswith(("_u", "_propagate")):
            name = m.group(1)
            j = i + 1
            while j < len(lines) and not lines[j].startswith(("### ", "## ")):
                j += 1
            body = lines[i + 1:j]
            while body and body[-1] == "":
                body.pop()
            out.extend(body)
            out.extend((
                "",
                line_for(name, rows[name], has_u=name + "_u" in heads or name in DUCT),
                "",
            ))
            i = j
            continue
        i += 1
    path.write_text("\n".join(out))


if __name__ == "__main__":
    main()
