#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check explicit correlation wrappers against C examples and dispatcher bits."""

import struct

import pytest
import ricemath_fluid_friction as friction
from test_package import ROOT, require

NAMES = (
    "moody",
    "alshul_1952",
    "wood_1966",
    "churchill_1973",
    "eck_1973",
    "jain_1976",
    "swamee_jain_1976",
    "churchill_1977",
    "chen_1979",
    "round_1980",
    "shacham_1980",
    "barr_1981",
    "zigrang_sylvester_1",
    "zigrang_sylvester_2",
    "haaland",
    "serghides_1",
    "serghides_2",
    "tsal_1989",
    "manadilli_1997",
    "romeo_2002",
    "sonnad_goudar_2006",
    "rao_kumar_2007",
    "buzzelli_2008",
    "avci_karagoz_2009",
    "papaevangelo_2010",
    "brkic_2011_1",
    "brkic_2011_2",
    "fang_2011",
)
OUTPUT = (ROOT / "docs/c-api.md").read_text().split("<!-- expected output")[1]
OUTPUT = OUTPUT.split("```text\n")[1].splitlines()


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_correlation(name: str, suffix: str) -> None:
    """Given a method, when called directly, then example and dispatcher bits match."""
    method = friction.Method[name.upper()]
    function = getattr(friction, name + suffix)
    if not suffix:
        require(f"{name} {function(1e5, 1e-4):.12g}" == OUTPUT[method.value + 2])
    dispatch = getattr(friction, "friction_factor_with" + suffix)
    for re, ed in ((3000.0, 1e-5), (4000.0, 0.001), (1e5, 1e-4), (1e6, 0.01), (1e7, 0.02)):
        result = function(re, ed)
        require(struct.pack("d", result) == struct.pack("d", dispatch(method, re, ed)))
        if suffix:
            require(result == struct.unpack("f", struct.pack("f", result))[0])
    for parameter, bad_values in (
        ("re", (0.0, -1.0, float("nan"), float("inf"), -float("inf"))),
        ("ed", (-1.0, float("nan"), float("inf"), -float("inf"))),
    ):
        for bad in bad_values:
            with pytest.raises(friction.InvalidInputError) as error:
                function(**{"re": 1e5, "ed": 1e-4, parameter: bad})
            require(error.value.input == parameter)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_zero_roughness(suffix: str) -> None:
    """Given Wood at zero roughness, when evaluated, then no value is reported."""
    with pytest.raises(friction.NoValueError):
        getattr(friction, "wood_1966" + suffix)(1e5, 0.0)


def test_haaland_f32_example() -> None:
    """Given the C example input, when Haaland f32 runs, then its text matches."""
    require(format(friction.haaland_f32(1e5, 1e-4), ".6g") == OUTPUT[1])
