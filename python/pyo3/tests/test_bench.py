#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the quick benchmark, check its bounded runtime and observable output."""

import math
import subprocess
import sys
from pathlib import Path

from test_dispatch import check

FIELD_COUNT = 4


def test_bench() -> None:
    """When --quick runs, then four positive measurement rows appear within ten seconds."""
    result = subprocess.run(
        [sys.executable, "python/pyo3/bench/overhead.py", "--quick"],
        cwd=Path(__file__).resolve().parents[3],
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    lines = result.stdout.splitlines()
    check(lines[0] == "| function | ctypes ns/call | pyo3 ns/call | ratio |")
    rows = [line for line in lines[2:] if line.startswith("|")]
    expected = [
        "colebrook",
        "haaland",
        "friction_factor_with (Blasius)",
        "Blasius batch (ns/lane; loop vs batch)",
    ]
    check(len(rows) == len(expected))
    for row, name in zip(rows, expected, strict=True):
        fields = [field.strip() for field in row.strip("|").split("|")]
        check(fields[0] == name and len(fields) == FIELD_COUNT)
        check(all(math.isfinite(float(value)) and float(value) > 0 for value in fields[1:]))
    check(any(line.startswith("Machine:") and "Python" in line for line in lines))
