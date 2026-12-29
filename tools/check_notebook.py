# Copyright (c) 2026 Kevin J. Rice
"""Replay notebook cells without Jupyter and compare stored text at 1e-12 relative.

Run with the gate's PYTHONPATH and RICEMATH_FLUID_FRICTION_LIB. Independent
reference values are read from generated fixtures and the uncertainty guide.
"""

import argparse
import csv
import json
import math
import re
from pathlib import Path
from typing import Any

from gen_notebook import OUTPUT, ROOT, execute

NUMBER = re.compile(r"(?<![\w.])[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?(?![\w.])")


def same_text(actual: str, stored: str) -> bool:
    """Compare nonnumeric text exactly and finite numbers relatively, without an absolute floor."""
    if NUMBER.split(actual) != NUMBER.split(stored):
        return False
    left, right = NUMBER.findall(actual), NUMBER.findall(stored)
    return len(left) == len(right) and all(
        math.isfinite(float(a))
        and math.isfinite(float(b))
        and math.isclose(float(a), float(b), rel_tol=1e-12, abs_tol=0.0)
        for a, b in zip(left, right, strict=True)
    )


def compare(actual: list[dict[str, Any]], stored: list[dict[str, Any]]) -> bool:
    """Compare output structure, allowing numeric tolerance only inside text fields."""
    if len(actual) != len(stored):
        return False
    for fresh_output, saved_output in zip(actual, stored, strict=True):
        fresh, saved = fresh_output.copy(), saved_output.copy()
        if fresh.get("output_type") == "stream":
            if not same_text("".join(fresh.pop("text")), "".join(saved.pop("text", []))):
                return False
        elif fresh.get("output_type") == "execute_result":
            fresh_data, saved_data = fresh.pop("data"), saved.pop("data", {})
            if set(saved_data) != {"text/plain"} or not same_text(
                "".join(fresh_data["text/plain"]), "".join(saved_data["text/plain"])
            ):
                return False
        if fresh != saved:
            return False
    return True


def fixture_rows(name: str) -> list[dict[str, str]]:
    """Read existing generated data without copying fixture numbers into this tool."""
    with (ROOT / "tests/fixtures" / name).open(encoding="utf-8") as stream:
        return list(
            csv.DictReader((line for line in stream if not line.startswith("#")), delimiter="\t")
        )


def check_references(namespace: dict[str, Any]) -> int:
    """Check ten executed results against independent stored sources."""
    friction = {
        (
            row["function"],
            float(row["re"]) if row["re"] != "-" else None,
            float(row["ed"]) if row["ed"] != "-" else None,
        ): float(row["o"])
        for row in fixture_rows("friction.tsv")
        if row["o"] != "-"
    }
    checks = [
        (variable, namespace[variable], friction[function, 1e5, 1e-4])
        for variable, function in (("default_fd", "friction_factor"), ("exact_fd", "colebrook"))
    ]
    for re_value, value in namespace["rows"]:
        checks.append((f"table Re={re_value}", value, friction["friction_factor", re_value, 0.01]))
    pressure = next(
        row
        for row in fixture_rows("pressure.tsv")
        if tuple(float(row[key]) for key in ("m", "rho", "mu", "d", "roughness", "l"))
        == (10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0)
    )
    checks.extend(
        (variable, namespace[variable], float(pressure["dp"])) for variable in ("dp", "supplied_dp")
    )
    # The exercise uses the laminar fixture at Re=1000, independent of roughness.
    laminar = next(
        value
        for (function, re_value, _), value in friction.items()
        if function == "laminar" and re_value == 1000.0
    )
    checks.append(("exercise", namespace["answer"], laminar))
    guide = (ROOT / "docs/guide/numbers-with-an-uncertainty.md").read_text(encoding="utf-8")
    match = re.search(r"^uncertain: ([\d.eE+-]+) \+/- ([\d.eE+-]+)$", guide, re.MULTILINE)
    if match is None:
        message = "uncertainty guide: expected example output is missing"
        raise ValueError(message)
    measured = namespace["measured_fd"]
    checks.extend(
        (
            ("uncertain nominal", measured.nominal, float(match[1])),
            ("uncertain standard deviation", measured.std_dev, float(match[2])),
        )
    )
    for name, actual, expected in checks:
        if not math.isfinite(actual) or not math.isclose(actual, expected, rel_tol=1e-12):
            message = f"reference {name}: {actual!r} differs from {expected!r}"
            raise ValueError(message)
    return len(checks)


def check(path: Path) -> None:
    """Run code in one namespace and identify any cell whose stored output differs."""
    notebook = json.loads(path.read_text(encoding="utf-8"))
    if (notebook.get("nbformat"), notebook.get("nbformat_minor")) != (4, 5):
        message = "expected nbformat 4.5"
        raise ValueError(message)
    namespace: dict[str, Any] = {"__name__": "__main__"}
    count = 0
    for index, cell in enumerate(notebook["cells"], 1):
        if cell["cell_type"] != "code":
            continue
        count += 1
        label = f"cell {index} ({cell['id']})"
        try:
            actual = execute("".join(cell["source"]), namespace, count)
        except Exception as error:
            message = f"{label}: {error}"
            raise ValueError(message) from error
        if cell["execution_count"] != count or not compare(actual, cell["outputs"]):
            message = f"{label}: stored output differs from execution"
            raise ValueError(message)
    references = check_references(namespace)
    print(f"first_steps.ipynb: {count} code cells match; {references} reference results match")


def main() -> None:
    """Check an optional notebook path, including temporary corrupted copies in tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("notebook", nargs="?", type=Path, default=OUTPUT)
    args = parser.parse_args()
    try:
        check(args.notebook)
    except (ValueError, KeyError, OSError, TypeError) as error:
        parser.exit(1, f"{args.notebook}: {error}\n")


if __name__ == "__main__":
    main()
