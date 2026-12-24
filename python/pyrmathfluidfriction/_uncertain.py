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
_BAD_STD_DEV, _BAD_CORRELATION, _UNAVAILABLE = 7, 8, 9
_NOTE_NEAR_LIMIT, _NOTE_UNAVAILABLE = 1, 2


def is_uncertain(value: object) -> bool:
    """Return True for an object with numeric-looking `nominal` and `std_dev` attributes."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def reject_batch_elements(values: object) -> None:
    """Raise TypeError when a batch array holds an uncertain element."""
    for index, element in enumerate(values):  # type: ignore[attr-defined]
        if is_uncertain(element):
            message = (
                f"batch element {index} is an uncertain value; batch arrays take plain numbers"
            )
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


def _name(names: list[str], position: int, default: str | None = None) -> str | None:
    return names[position] if 0 <= position < len(names) else default


def _fail(status: int, names: list[str]) -> None:
    kind = status & 255
    if kind == _BAD_STD_DEV:
        raise BadStdDevError(status, "bad std_dev", _name(names, (status >> 8) - 1))
    if kind == _BAD_CORRELATION:
        raise BadCorrelationError(status, "bad correlation", None)
    parameter = _name(names, LIB.rm_friction_status_input(status))
    if kind == _UNAVAILABLE:
        raise UnavailableError(status, "unavailable output", parameter)
    code = LIB.rm_friction_status_name(status).decode()
    raise _KINDS.get(LIB.rm_friction_status_kind(status), FrictionError)(status, code, parameter)


def _read(arg: object, name: str) -> tuple[float, float]:
    """Return the checked nominal and standard deviation of an uncertain argument."""
    try:
        nominal = float(arg.nominal)  # type: ignore[attr-defined]
    except (TypeError, ValueError) as cause:
        raise InvalidInputError(1, "invalid nominal", name) from cause
    try:
        std_dev = float(arg.std_dev)  # type: ignore[attr-defined]
    except (TypeError, ValueError) as cause:
        raise BadStdDevError(7, "bad std_dev", name) from cause
    if not (math.isfinite(std_dev) and std_dev >= 0.0):
        raise BadStdDevError(7, "bad std_dev", name)
    return nominal, std_dev


def _full_matrix(items: list[object], index: list[int], n: int) -> list[float] | None:
    """Return the n by n matrix with identity for exact inputs, or None when independent."""
    matrix = _correlation(items)
    if matrix is None:
        return None
    full = [0.0] * (n * n)
    for k in range(n):
        full[k * n + k] = 1.0
    for a, i in enumerate(index):
        for b, j in enumerate(index):
            full[i * n + j] = matrix[a * len(index) + b]
    return full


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
    scalar = ct.c_float if suffix else ct.c_double
    n = len(args)
    xs, sds, items, index = [], [], [], []
    for i, arg in enumerate(args):
        if is_uncertain(arg):
            nominal, std_dev = _read(arg, names[i])
            xs.append(nominal)
            sds.append(std_dev)
            items.append(arg)
            index.append(i)
        else:
            xs.append(float(arg))
            sds.append(0.0)
    full = _full_matrix(items, index, n)
    corr = (scalar * (n * n))(*full) if full is not None else None
    value, std, note, grad = scalar(), scalar(), ct.c_int32(), (scalar * n)()
    detail = ct.c_char_p()
    status = _prepare(base, suffix)(
        *method,
        (scalar * n)(*xs),
        (scalar * n)(*sds),
        corr,
        ct.byref(value),
        ct.byref(std),
        ct.byref(note),
        grad,
        ct.byref(detail),
    )
    if status:
        _fail(status, names)
    parameter = _name(names, (note.value >> 8) - 1, "input")
    if note.value & 255 == _NOTE_UNAVAILABLE:
        raise UnavailableError(9, "unavailable output", parameter)
    if note.value & 255 == _NOTE_NEAR_LIMIT:
        warnings.warn(NearLimitWarning(f"near limit: input {parameter}"), stacklevel=4)
    result = value.value
    for item, i in zip(items, index, strict=True):
        result = result + grad[i] * (args[i] - item.nominal)  # type: ignore[attr-defined]
    return result
