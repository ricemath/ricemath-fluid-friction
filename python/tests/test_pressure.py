#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check pressure units, input errors, precision, and complete C value exports."""

import re
import struct

import pytest
import ricemath_fluid_friction as friction
from test_correlations import OUTPUT
from test_package import ROOT, require


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "parameters", "values"),
    [
        ("darcy_weisbach", ("fd", "l", "d", "rho", "v"), (0.02, 1.0, 0.1, 1000.0, 2.0)),
        (
            "one_phase_dp",
            ("m", "rho", "mu", "d", "roughness", "l"),
            (10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0),
        ),
    ],
)
def test_pressure(
    name: str,
    parameters: tuple[str, ...],
    values: tuple[float, ...],
    suffix: str,
) -> None:
    """Given SI inputs, when pressure runs, then units, precision and errors match."""
    function = getattr(friction, name + suffix)
    result = function(*values)
    if suffix:
        require(result == struct.unpack("f", struct.pack("f", result))[0])
    elif name == "one_phase_dp":
        require(f"{result:.12g} Pa" == OUTPUT[-3])
    else:
        fd, length, diameter, density, velocity = values
        require(result == fd * length / diameter * (0.5 * density * velocity * velocity))
    for parameter in parameters:
        for bad in (0.0, -1.0, float("nan"), float("inf"), -float("inf")):
            if bad == 0.0 and parameter in {"roughness", "v"}:
                continue
            with pytest.raises(friction.InvalidInputError) as error:
                function(**{**dict(zip(parameters, values, strict=True)), parameter: bad})
            require(error.value.input == parameter)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_zero_velocity(suffix: str) -> None:
    """Given zero velocity, when Darcy-Weisbach runs, then it reports no value."""
    with pytest.raises(friction.NoValueError):
        getattr(friction, "darcy_weisbach" + suffix)(0.02, 1.0, 0.1, 1000.0, 0.0)


def test_all_c_value_functions_exported() -> None:
    """Given the header, when exports are compared, then all 76 value functions exist."""
    header = (ROOT / "capi/include/ricemath_fluid_friction.h").read_text()
    names = re.findall(r"^int32_t rm_friction_(\w+)\([^;]*\*out\);", header, re.MULTILINE)
    expected_count = 76
    require(len(names) == expected_count)
    exports = {name for name in friction.__all__ if callable(getattr(friction, name))}
    exports -= {
        "Method",
        "LibraryNotFoundError",
        "FrictionError",
        "InvalidInputError",
        "NoValueError",
        "UnknownMethodError",
    }
    require(exports == set(names))
