#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given scalar inputs, verify the complete API against ctypes."""

import inspect

import pytest
import ricemath_fluid_friction as reference
import ricemath_fluid_friction_pyo3 as native
from test_dispatch import NAMES, check, compare

VALID_COUNT = 16
CORRELATION_COUNT = 30
CORRELATIONS = [
    name
    for name in reference.__all__
    if inspect.isfunction(getattr(reference, name))
    and not name.endswith("_f32")
    and name not in NAMES
]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_correlations(suffix: str) -> None:
    """Given 40 inputs per function, then bits and typed failures match ctypes."""
    check(len(CORRELATIONS) == CORRELATION_COUNT)
    for name in CORRELATIONS:
        base = (
            (0.02, 10.0, 0.1, 1000.0, 2.0)
            if name == "darcy_weisbach"
            else (
                (1.0, 1000.0, 0.001, 0.1, 0.0001, 10.0) if name == "one_phase_dp" else (1e5, 0.001)
            )
        )
        for index in range(40):
            args = list(base)
            if index < VALID_COUNT:
                args[0] *= 10 ** (index / 5 - 1)
            else:
                args[(index - VALID_COUNT) % len(args)] = (0, -1, float("nan"), float("inf"))[
                    (index - VALID_COUNT) // len(args) % 4
                ]
            compare(name + suffix, tuple(args))
    expected = {name for name in reference.__all__ if inspect.isfunction(getattr(reference, name))}
    actual = {
        name
        for name in dir(native)
        if inspect.isbuiltin(getattr(native, name)) and "batch" not in name
    }
    check(actual == expected)
