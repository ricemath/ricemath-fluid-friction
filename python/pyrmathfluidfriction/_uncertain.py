# Copyright (c) 2026 Kevin J. Rice
"""Uncertain inputs for the ctypes layer: duck-typed objects with `nominal` and `std_dev`.

This module is reached only after the numeric call path rejected an argument. It never imports
a measured-number package; it reads the attributes `nominal` and `std_dev` and, when present,
the methods `correlation(other)` or `covariance(other)`.
"""

import ctypes as ct
import math
import warnings

from ._errors import (
    BadCorrelationError,
    BadStdDevError,
    FrictionError,
    InvalidInputError,
    NearLimitWarning,
    NoValueError,
    UnavailableError,
    UnknownMethodError,
)
from ._native import LIB, PARAMETERS

_KINDS = {1: InvalidInputError, 2: NoValueError, 6: UnknownMethodError}
_READY: set[str] = set()


def is_uncertain(value: object) -> bool:
    """Return True for an object with numeric-looking `nominal` and `std_dev` attributes."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def reject_batch_elements(values: object) -> None:
    """Raise TypeError when a batch array holds an uncertain element."""
    for index, element in enumerate(values):  # type: ignore[attr-defined]
        if is_uncertain(element):
            message = f"batch element {index} is an uncertain value; batch arrays take plain numbers"
            raise TypeError(message)


def _prepare(base: str, suffix: str) -> object:
    scalar = ct.c_float if suffix else ct.c_double
    function = getattr(LIB, f"rm_friction_{base}_propagate{suffix}")
    key = base + suffix
    if key not in _READY:
        pointer = ct.POINTER(scalar)
        head = [ct.c_int32] if base == "friction_factor_with" else []
        function.argtypes = [
            *head,
            pointer,
            pointer,
            pointer,
            pointer,
            pointer,
            ct.POINTER(ct.c_int32),
            pointer,
            ct.POINTER(ct.c_char_p),
        ]
        function.restype = ct.c_int32
        _READY.add(key)
    return function


def _correlation(items: list[object]) -> list[float] | None:
    """Return the row-major correlation matrix, or None for independent inputs."""
    n = len(items)
    matrix = [0.0] * (n * n)
    known = False
    for i in range(n):
        matrix[i * n + i] = 1.0
        for j in range(i):
            a, b = items[i], items[j]
            r = 0.0
            if a is b:
                r = 1.0
            else:
                getter = getattr(a, "correlation", None)
                if callable(getter):
                    r = float(getter(b))
                else:
                    getter = getattr(a, "covariance", None)
                    if callable(getter):
                        sa, sb = float(a.std_dev), float(b.std_dev)  # type: ignore[attr-defined]
                        r = float(getter(b)) / (sa * sb) if sa > 0 and sb > 0 else 0.0
            if r != 0.0:
                known = True
            matrix[i * n + j] = matrix[j * n + i] = r
    return matrix if known else None


def _fail(status: int, base: str, names: list[str]) -> None:
    kind = LIB.rm_friction_status_kind(status)
    position = LIB.rm_friction_status_input(status)
    parameter = names[position] if 0 <= position < len(names) else None
    code = LIB.rm_friction_status_name(status).decode()
    if status & 255 == 7:
        position = (status >> 8) - 1
        parameter = names[position] if 0 <= position < len(names) else None
        raise BadStdDevError(status, "bad std_dev", parameter)
    if status & 255 == 8:
        raise BadCorrelationError(status, "bad correlation", None)
    if status & 255 == 9:
        raise UnavailableError(status, "unavailable output", parameter)
    raise _KINDS.get(kind, FrictionError)(status, code, parameter)


def evaluate(name: str, args: tuple) -> object:
    """Evaluate a native function whose arguments include uncertain objects."""
    suffix = "_f32" if name.endswith("_f32") else ""
    base = name.removesuffix("_f32")
    if base.endswith("_laminar_product"):
        message = f"{base} has no uncertain form; pass plain numbers"
        raise TypeError(message)
    names = list(PARAMETERS[base])
    method = []
    if base == "friction_factor_with":
        method, args, names = [args[0]], args[1:], names[1:]
    if not any(is_uncertain(a) for a in args):
        message = f"{base}: no argument is a number or an object with nominal and std_dev"
        raise TypeError(message)
    scalar = ct.c_float if suffix else ct.c_double
    n = len(args)
    xs, sds, items, index = [], [], [], []
    for i, arg in enumerate(args):
        if is_uncertain(arg):
            try:
                xs.append(float(arg.nominal))
            except (TypeError, ValueError) as cause:
                raise InvalidInputError(1, "invalid nominal", names[i]) from cause
            try:
                sds.append(float(arg.std_dev))
            except (TypeError, ValueError) as cause:
                raise BadStdDevError(7, "bad std_dev", names[i]) from cause
            if not (math.isfinite(sds[-1]) and sds[-1] >= 0.0):
                raise BadStdDevError(7, "bad std_dev", names[i])
            items.append(arg)
            index.append(i)
        else:
            xs.append(float(arg))
            sds.append(0.0)
    function = _prepare(base, suffix)
    matrix = _correlation(items)
    if matrix is not None:
        full = [0.0] * (n * n)
        for k in range(n):
            full[k * n + k] = 1.0
        for a, i in enumerate(index):
            for b, j in enumerate(index):
                full[i * n + j] = matrix[a * len(index) + b]
        corr = (scalar * (n * n))(*full)
    else:
        corr = None
    x, sd = (scalar * n)(*xs), (scalar * n)(*sds)
    value, std, note, grad = scalar(), scalar(), ct.c_int32(), (scalar * n)()
    detail = ct.c_char_p()
    status = function(
        *method,
        x,
        sd,
        corr,
        ct.byref(value),
        ct.byref(std),
        ct.byref(note),
        grad,
        ct.byref(detail),
    )
    if status:
        _fail(status, base, names)
    if note.value & 255 == 2:
        position = (note.value >> 8) - 1
        parameter = names[position] if 0 <= position < n else None
        raise UnavailableError(9, "unavailable output", parameter)
    if note.value & 255 == 1:
        position = (note.value >> 8) - 1
        parameter = names[position] if 0 <= position < n else "input"
        warnings.warn(NearLimitWarning(f"near limit: input {parameter}"), stacklevel=4)
    result = value.value
    for item, i in zip(items, index, strict=True):
        result = result + grad[i] * (args[i] - item.nominal)
    return result
