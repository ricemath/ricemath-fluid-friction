#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Compare all Python value functions on eight threads against serial calls."""

import inspect
import struct
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from itertools import starmap
from time import monotonic

import pyrmathfluidfriction as friction
from test_package import require

FUNCTION_COUNT = 86
TIME_LIMIT = 20.0


def inputs(function: Callable[..., float]) -> list[tuple[float, ...]]:
    """Build a 200-point grid and invalid cases for every signature parameter."""
    parameters = tuple(inspect.signature(function).parameters)
    cases = []
    for i in range(20):
        for j in range(10):
            re, ed = 10 ** (3 + 5 * i / 19), 0.05 * j / 9
            values = {
                "re": re,
                "ed": ed,
                "method": (i * 10 + j) % len(friction.Method),
                "fd": 0.02,
                "l": 1.0,
                "d": 0.1,
                "rho": 1000.0,
                "v": re * 1e-7,
                "m": re * 1e-6,
                "mu": 1e-5,
                "roughness": ed * 0.1,
                "aspect_ratio": i / 19,
                "radius_ratio": i / 20,
                "width": 0.1 + i * 0.01,
                "height": 0.1 + j * 0.01,
                "inner_radius": i * 0.01,
                "outer_radius": 1.0 + j * 0.01,
                "volume_flow": re * 1e-8,
                "density": 1000.0,
                "viscosity": 1e-3,
                "diameter": 0.1,
                "length": 10.0,
                "gravity": 9.80665,
            }
            cases.append(tuple(values[p] for p in parameters))
    for position, parameter in enumerate(parameters):
        bad_values = (
            (-1,) if parameter == "method" else (-1.0, float("nan"), float("inf"))
        )
        for bad in bad_values:
            args = list(cases[51])
            args[position] = bad
            cases.append(tuple(args))
    return cases


def outcomes(
    function: Callable[..., float], cases: list[tuple[float, ...]]
) -> list[object]:
    """Capture exact native result bits or the complete structured error."""
    results = []
    for args in cases:
        try:
            value = function(*args)
        except friction.FrictionError as error:
            results.append((type(error), error.status, error.code, error.input))
        else:
            numbers = (
                [v for v in vars(value).values() if isinstance(v, float)]
                if hasattr(value, "__dict__")
                else [value]
            )
            results.append(b"".join(struct.pack(">d", v) for v in numbers))
    return results


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all functions repeat four times, then serial bits match."""
    started = monotonic()
    functions = [getattr(friction, name) for name in vars(friction)["__all__"]]
    functions = [function for function in functions if inspect.isfunction(function)]
    require(len(functions) == FUNCTION_COUNT)
    work = [(function, inputs(function)) for function in functions]
    serial = list(starmap(outcomes, work))
    for (function, _), results in zip(work, serial, strict=True):
        if any(
            p in inspect.signature(function).parameters
            for p in ("aspect_ratio", "radius_ratio", "width", "inner_radius")
        ):
            require(all(isinstance(result, bytes) for result in results[:200]))
        require(all(isinstance(result, tuple) for result in results[200:]))
    # docs/c-api.md: no mutable global state; calls may run at the same time.
    # ctypes.CDLL releases the Python lock during the C call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        jobs = [
            (index, pool.submit(outcomes, function, cases))
            for _ in range(4)
            for index, (function, cases) in enumerate(work)
        ]
        for index, job in jobs:
            require(job.result() == serial[index])
    require(monotonic() - started < TIME_LIMIT)
