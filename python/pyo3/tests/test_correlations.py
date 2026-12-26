#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given scalar inputs, verify the complete API against ctypes."""

import inspect

import pyrmathfluidfriction as reference
import pytest
from pyrmathfluidfriction import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]
from test_dispatch import check, compare

VALID_COUNT = 16
CORRELATIONS = [method.name.lower() for method in list(reference.Method)[6:]]
CORRELATIONS += ["darcy_weisbach", "one_phase_dp"]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_correlations(suffix: str) -> None:
    """Given 40 inputs per function, then bits and typed failures match ctypes."""
    for name in CORRELATIONS:
        base = {
            "darcy_weisbach": (0.02, 10.0, 0.1, 1000.0, 2.0),
            "one_phase_dp": (1.0, 1000.0, 0.001, 0.1, 0.0001, 10.0),
        }.get(name, (1e5, 0.001))
        for index in range(40):
            args = list(base)
            if index < VALID_COUNT:
                args[0] *= 10 ** (index / 5 - 1)
            else:
                args[(index - VALID_COUNT) % len(args)] = (0, -1, float("nan"), float("inf"))[
                    (index - VALID_COUNT) // len(args) % 4
                ]
            compare(name + suffix, tuple(args))
    # The two record functions are joined in Python from the single functions: no native twin.
    records = {"pipe_pressure_drop", "pipe_pressure_drop_f32"}
    expected = sum(
        inspect.isroutine(getattr(reference, name))
        for name in reference.__all__
        if name not in records
    )
    actual = sum(
        inspect.isbuiltin(getattr(native, name)) and "batch" not in name for name in dir(native)
    )
    check(actual == expected)
