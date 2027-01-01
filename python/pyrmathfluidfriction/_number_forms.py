# Copyright (c) 2026 Kevin J. Rice
"""Select checked number forms without importing NumPy."""

import math
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import wraps
from inspect import signature
from typing import Protocol

from ._errors import InvalidInputError
from ._number_forms_generated import FORMS


class _Float32(Protocol):
    """A NumPy single-precision scalar, recognized without importing NumPy."""

    def __float__(self) -> float:
        """Return its floating value."""
        ...


def _is_float32(value: object) -> bool:
    """Recognize a scalar only from an already imported NumPy module."""
    module = sys.modules.get("numpy")
    scalar = getattr(module, "float32", None)
    return scalar is not None and isinstance(value, scalar)


def _rounded(value: object, name: str) -> object:
    """Convert exact inputs, rejecting integers that would lose bits."""
    if not isinstance(value, int | Fraction):
        return value
    try:
        result = float(value)
    except OverflowError as cause:
        raise InvalidInputError(1, "invalid_input", name) from cause
    if not math.isfinite(result) or (value.denominator == 1 and int(result) != value):
        raise InvalidInputError(1, "invalid_input", name)
    return result


def _wrap(
    plain: Callable[..., object],
    single: Callable[..., object] | None,
    parameters: tuple[str, ...],
    *,
    ratio: bool,
) -> Callable[..., object]:
    """Keep the original call signature and route its real arguments by type."""
    shape = signature(plain)

    @wraps(plain)
    def evaluate(*args: object, **kwargs: object) -> object:
        bound = shape.bind(*args, **kwargs)
        bound.apply_defaults()
        values = [bound.arguments[name] for name in parameters]
        if any(isinstance(value, bool) for value in values):
            message = "bool is not a real-number input"
            raise TypeError(message)
        if single is not None and all(_is_float32(value) for value in values):
            for name in parameters:
                bound.arguments[name] = float(bound.arguments[name])
            return single(*bound.args, **bound.kwargs)
        if ratio:
            for name in parameters:
                bound.arguments[name] = _rounded(bound.arguments[name], name)
        return plain(*bound.args, **bound.kwargs)

    return evaluate


def _install(namespace: dict[str, object]) -> None:
    """Replace only the existing plain names with their generated dispatchers."""
    for name, (parameters, single, ratio) in FORMS.items():
        plain = namespace[name]
        f32 = namespace.get(name + "_f32") if single else None
        if callable(plain) and (f32 is None or callable(f32)):
            namespace[name] = _wrap(plain, f32, parameters, ratio=ratio)
