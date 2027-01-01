#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the wheel, the pyo3 module is in use and matches the ctypes layer name for name."""

import inspect
from collections.abc import Callable
from pathlib import Path

import pyrmathfluidfriction as friction
import pytest
from pyrmathfluidfriction import _errors
from pyrmathfluidfriction import _functions as ctypes_layer

native = pytest.importorskip("pyrmathfluidfriction._native_pyo3")

ERRORS = ("FrictionError", "InvalidInputError", "NoValueError", "UnknownMethodError")


def require(condition: object) -> None:
    """Fail the test when the condition is false."""
    if not condition:
        pytest.fail("condition is false")


def shape(function: Callable[..., object]) -> list[tuple[str, object]]:
    """Return parameter names and kinds, without annotations."""
    return [(p.name, p.kind) for p in inspect.signature(function).parameters.values()]


def test_pyo3_module_in_use() -> None:
    """When the package is imported, then the compiled module supplies the functions."""
    require(Path(native.__file__).suffix in {".so", ".pyd"})
    functions = [
        name
        for name, value in vars(ctypes_layer).items()
        if not name.startswith("_")
        and inspect.isfunction(value)
        and value.__module__ == ctypes_layer.__name__
    ]
    require(len(functions) > 1)
    require(getattr(friction, "_BACKEND") == "pyo3")
    for name in functions:
        public = getattr(friction, name)
        require(inspect.unwrap(public) is getattr(native, name))
    require(friction.laminar(128.0).hex() == native.laminar(128.0).hex())


def test_same_names_and_signatures() -> None:
    """When the public names are compared, then each exists in both with the same signature."""
    names = [
        name
        for name, value in vars(ctypes_layer).items()
        if not name.startswith("_")
        and inspect.isfunction(value)
        and value.__module__ == ctypes_layer.__name__
    ]
    require(len(names) > 1)
    for name in names:
        require(hasattr(native, name))
        require(shape(getattr(native, name)) == shape(getattr(ctypes_layer, name)))
    require(native.LAMINAR_TRANSITION_PIPE == ctypes_layer.LAMINAR_TRANSITION_PIPE)
    require(native.__version__ == friction.__version__)


def test_same_error_classes() -> None:
    """When the error classes are compared, then both layers use the same class objects."""
    for name in ERRORS:
        require(getattr(native, name) is getattr(_errors, name))
        require(getattr(friction, name) is getattr(_errors, name))


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("colebrook", (-1.0, 0.0)),
        ("colebrook_f32", (1.0e5, -1.0)),
        ("rao_kumar_2007", (1.0e5, 0.0)),
        ("friction_factor_with", (999, 1.0e5, 0.0)),
        ("darcy_weisbach", (0.02, 1.0, -1.0, 1000.0, 1.0)),
    ],
)
def test_same_errors(name: str, args: tuple[float, ...]) -> None:
    """When a call fails, then both layers raise the same class, message and status."""
    caught = []
    for layer in (ctypes_layer, native):
        with pytest.raises(_errors.FrictionError) as info:
            getattr(layer, name)(*args)
        error = info.value
        caught.append((type(error), str(error), error.status, error.code, error.input))
    require(caught[0] == caught[1])
