#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the worked examples, pipe_pressure_drop agrees with the numbers."""

import dataclasses
import math

import pyrmathfluidfriction as friction
import pytest
from test_package import require

TURBULENT = {
    "volume_flow": 0.005,
    "density": 998.2,
    "viscosity": 1.002e-3,
    "diameter": 0.08,
    "roughness": 4.5e-5,
    "length": 100.0,
    "gravity": 9.80665,
}
LAMINAR = {
    "volume_flow": 2e-5,
    "density": 870.0,
    "viscosity": 0.05,
    "diameter": 0.02,
    "roughness": 0.0,
    "length": 10.0,
    "gravity": 9.80665,
}


def test_turbulent_example() -> None:
    """When the turbulent example is called, then the fields agree within 1e-8."""
    r = friction.pipe_pressure_drop(**TURBULENT)
    require(r.regime == "turbulent")
    require(math.isclose(r.velocity, 0.9947183943, rel_tol=1e-9))
    require(math.isclose(r.reynolds, 79275.6807357, rel_tol=1e-9))
    require(math.isclose(r.friction_factor, 0.0212184596, rel_tol=1e-8))
    require(math.isclose(r.pressure_drop, 13098.2034843, rel_tol=1e-9))
    require(math.isclose(r.pumping_power, 65.4910174217, rel_tol=1e-9))


def test_laminar_example() -> None:
    """When the laminar example is called, then the fields agree within 1e-8."""
    r = friction.pipe_pressure_drop(**LAMINAR)
    require(r.regime == "laminar")
    require(math.isclose(r.friction_factor, 2.8888208309, rel_tol=1e-8))
    require(math.isclose(r.pressure_drop, 2546.47908947, rel_tol=1e-8))
    require(math.isclose(r.head_loss, 0.2984696567, rel_tol=1e-8))


def test_same_bits_as_the_single_functions() -> None:
    """When the record is built, then it has the bits of the functions it joins."""
    r = friction.pipe_pressure_drop(**TURBULENT)
    fd = friction.friction_factor(r.reynolds, r.relative_roughness)
    require(r.friction_factor == fd)
    require(r.pressure_drop == friction.darcy_weisbach(fd, 100.0, 0.08, 998.2, r.velocity))


def test_record_is_frozen() -> None:
    """When a field is set, then the record refuses."""
    r = friction.pipe_pressure_drop(**TURBULENT)
    with pytest.raises(dataclasses.FrozenInstanceError):
        r.velocity = 1.0  # type: ignore[misc]


def test_invalid_input_names_the_argument() -> None:
    """When an input is NaN or too large, then the error names the argument."""
    with pytest.raises(friction.InvalidInputError) as caught:
        friction.pipe_pressure_drop(**(TURBULENT | {"diameter": math.nan}))
    require(caught.value.input == "diameter")
    with pytest.raises(friction.InvalidInputError) as caught:
        friction.pipe_pressure_drop(**(TURBULENT | {"roughness": 0.08}))
    require(caught.value.input == "roughness")


def test_f32_twin() -> None:
    """When the f32 form is called, then it is close to the f64 result."""
    r = friction.pipe_pressure_drop_f32(**TURBULENT)
    require(math.isclose(r.pressure_drop, 13098.2034843, rel_tol=1e-4))
