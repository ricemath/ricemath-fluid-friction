#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the C example's values and structured error through the Python API."""

import sys

import ricemath_fluid_friction as friction

sys.stdout.write(f"{friction.colebrook(1e5, 1e-4):.15g}\n")
sys.stdout.write(f"{friction.haaland_f32(1e5, 1e-4):.6g}\n")
for method in friction.Method:
    value = friction.friction_factor_with(method, 1e5, 1e-4)
    sys.stdout.write(f"{method.name.lower()} {value:.12g}\n")
sys.stdout.write(f"{friction.one_phase_dp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0):.12g} Pa\n")
try:
    friction.colebrook(-1.0, 1e-4)
except friction.InvalidInputError as error:
    position = (error.status >> 8) - 1
    sys.stdout.write(f"status={error.status} kind={error.code} input={position}\n")
