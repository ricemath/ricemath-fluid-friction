#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the quick benchmark, check its bounded runtime and observable output."""

import math
import subprocess
import sys
from pathlib import Path

from test_dispatch import check


def test_bench() -> None:
    """When --quick runs, then four positive measurement rows appear within ten seconds."""
    script = Path(__file__).resolve().parents[1] / "bench/overhead.py"
    result = subprocess.run(
        [sys.executable, str(script), "--quick"],
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    lines = result.stdout.splitlines()
    check(lines[0] == "| function | ctypes ns/call | pyo3 ns/call | ratio |")
    rows = [line for line in lines[2:] if line.startswith("|")]
    check(len(rows) == 4)
    expected = [
        "colebrook",
        "haaland",
        "friction_factor_with (Blasius)",
        "Blasius batch (ns/lane; loop vs batch)",
    ]
    for row, name in zip(rows, expected, strict=True):
        fields = [field.strip() for field in row.strip("|").split("|")]
        check(fields[0] == name and len(fields) == 4)
        check(all(math.isfinite(float(value)) and float(value) > 0 for value in fields[1:]))
    check(any(line.startswith("Machine:") and "Python" in line for line in lines))
