#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given scalar inputs, verify native dispatch and failures against ctypes."""

import struct

import pytest
from pyrmathfluidfriction import _functions as reference
from pyrmathfluidfriction import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]

NAMES = (
    "laminar blasius prandtl_von_karman_nikuradse von_karman colebrook clamond "
    "friction_factor friction_factor_with"
)
NAMES = NAMES.split()


def check(value: object) -> None:
    """Fail explicitly so checks also run when Python assertions are disabled."""
    if not value:
        pytest.fail("binding parity or package contract mismatch")


def compare(name: str, args: tuple) -> None:
    """When both bindings run, then result bits or structured failures agree."""
    try:
        expected = getattr(reference, name)(
            *(int(x) if isinstance(x, native.Method) else x for x in args),
        )
    except reference.FrictionError as error:
        metadata = (error.status, error.code, error.input)
        builtin = ArithmeticError if error.code == "no_value" else ValueError
        with pytest.raises(getattr(native, type(error).__name__)) as caught:
            getattr(native, name)(*args)
        actual = caught.value
        check((actual.status, actual.code, actual.input) == metadata)
        check(str(actual) == str(error))
        check(isinstance(actual, native.FrictionError))
        check(isinstance(actual, builtin))
    else:
        check(struct.pack("d", getattr(native, name)(*args)) == struct.pack("d", expected))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_dispatch_and_errors(suffix: str) -> None:
    """Given a grid and invalid inputs, then both precisions match ctypes bits and errors."""
    for index in range(60):
        re, ed = 10 ** (2 + 6 * index / 59), 0.05 * (index % 10) / 9
        for name in NAMES:
            if name == "friction_factor_with":
                for method in reference.Method:
                    member = getattr(native.Method, method.name)
                    check(member == int(method))
                    for choice in (method, int(method), member):
                        compare(name + suffix, (choice, re, ed))
            else:
                args = (ed,) if name == "von_karman" else (re,) if name in NAMES[:3] else (re, ed)
                compare(name + suffix, args)
    for name in NAMES:
        for re, ed in [(x, 0.001) for x in (0, -1, float("nan"), float("inf"))] + [
            (1e5, x) for x in (-1e-3, float("nan"), float("inf"))
        ]:
            args = (ed,) if name == "von_karman" else (re,) if name in NAMES[:3] else (re, ed)
            compare(name + suffix, (0, *args) if name == "friction_factor_with" else args)
        if name == "friction_factor_with":
            for method in (-1, 34, 99, 2**100):
                compare(name + suffix, (method, 1e5, 0.001))
            compare(name + suffix, (1, 1e5, -0.001))
    compare("colebrook" + suffix, (1e5, 4.0))
