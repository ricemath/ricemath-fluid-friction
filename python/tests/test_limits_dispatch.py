#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Prove exact core bits, C example agreement, methods, and typed failures."""

import inspect
import re
import struct

import pytest
import ricemath_fluid_friction as friction
from test_package import ROOT, require

# Captured from one direct Rust core run; three inputs per function and precision.
CORE_BITS = """laminar f64 3f95d867c3ece2a5 3f44f8b588e368f1 3edad7f29abcaf48
blasius f64 3fa5e3962adfa388 3f92383116c481e4 3f770bc9aa41374f
prandtl_von_karman_nikuradse f64 3fa64825a904db55 3f926be93c3cd7dd 3f809821e1ba2d49
von_karman f64 3f8888dd257b7d63 3f941b51d023a507 3fa8e7036ca50c59
colebrook f64 3fa653ee2a057b02 3f96b4ebeabe1ff2 3fa8e7870f65b91e
clamond f64 3fa653ee2a057afe 3f96b4ebeabe1ff4 3fa8e7870f65b91f
friction_factor f64 3fa653ee2a057afe 3f96b4ebeabe1ff4 3fa8e7870f65b91f
friction_factor_with f64 3fa653ee2a057afe 3f96b4ebeabe1ff4 3fa8e7870f65b91f
laminar f32 3caec33e 3a27c5ac 36d6bf95
blasius f32 3d2f1cb1 3c91c189 3bb85e4d
prandtl_von_karman_nikuradse f32 3d32412e 3c935f4a 3c04c111
von_karman f32 3c4446ea 3ca0da8e 3d47381a
colebrook f32 3d329f71 3cb5a75e 3d473c3d
clamond f32 3d329f72 3cb5a75d 3d473c3d
friction_factor f32 3d329f72 3cb5a75d 3d473c3d
friction_factor_with f32 3d329f72 3cb5a75d 3d473c3d
"""


@pytest.mark.parametrize("row", CORE_BITS.splitlines())
def test_core_bits_and_invalid_inputs(row: str) -> None:
    """Given core bits and invalid inputs, when called, then values and errors match."""
    name, precision, *expected = row.split()
    function = getattr(friction, name + ("_f32" if precision == "f32" else ""))
    parameters = inspect.signature(function).parameters
    for (reynolds, roughness), bits in zip(
        ((3000.0, 1e-4), (1e5, 1e-3), (1e7, 0.02)),
        expected,
        strict=True,
    ):
        values = {"method": friction.Method.CLAMOND, "re": reynolds, "ed": roughness}
        result = function(**{p: values[p] for p in parameters})
        packed = struct.pack("<f" if precision == "f32" else "<d", result)
        require(int.from_bytes(packed, "little") == int(bits, 16))
        require(precision != "f32" or result == struct.unpack("<f", packed)[0])
    for parameter in parameters.keys() & {"re", "ed"}:
        for bad in (
            (0.0, -1.0, float("nan"), float("inf"))
            if parameter == "re"
            else (-1e-3, float("nan"), float("inf"))
        ):
            values = {"method": friction.Method.CLAMOND, "re": 1e5, "ed": 1e-4, parameter: bad}
            with pytest.raises(friction.InvalidInputError) as error:
                function(**{p: values[p] for p in parameters})
            require(error.value.input == parameter and error.value.code == "invalid_input")
            require(isinstance(error.value, ValueError) and error.value.status > 0)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_dispatch_errors(suffix: str) -> None:
    """Given impossible roughness or method, when called, then typed errors result."""
    for function, args, error_type, code in (
        ("colebrook", (1e5, 4.0), friction.NoValueError, "no_value"),
        ("friction_factor_with", (99, 1e5, 1e-4), friction.UnknownMethodError, "unknown_method"),
        ("friction_factor_with", (2**64, 1e5, 1e-4), friction.UnknownMethodError, "unknown_method"),
    ):
        with pytest.raises(error_type) as error:
            getattr(friction, function + suffix)(*args)
        require(isinstance(error.value, friction.FrictionError))
        require(error.value.code == code and error.value.status > 0)
    require(
        getattr(friction, "friction_factor_with" + suffix)(friction.Method.MOODY, 1000.0, 0.0)
        == getattr(friction, "laminar" + suffix)(1000.0),
    )


def test_methods_and_documented_output() -> None:
    """Given the C header and example, when dispatched, then identifiers and output match."""
    header = (ROOT / "capi/include/ricemath_fluid_friction.h").read_text()
    methods = re.findall(r"#define RM_FRICTION_METHOD_(\w+) (\d+)", header)
    require(
        [(m.name, m.value) for m in friction.Method]
        == [(n, int(v)) for n, v in methods if n != "COUNT"],
    )
    document = (ROOT / "docs/c-api.md").read_text()
    output = document.split("<!-- expected output")[1].split("```text\n")[1].splitlines()
    require(format(friction.colebrook(1e5, 1e-4), ".15g") == output[0])
    for method in friction.Method:
        require(
            f"{method.name.lower()} {friction.friction_factor_with(method, 1e5, 1e-4):.12g}"
            == output[method.value + 2],
        )
