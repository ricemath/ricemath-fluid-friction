# Copyright (c) 2026 Kevin J. Rice
"""Typed friction factors and stable native method identifiers."""

import ctypes as ct
from collections.abc import Callable

from ._errors import FrictionError, InvalidInputError, NoValueError, UnknownMethodError
from ._native import LIB, PARAMETERS, Method

if LIB.rm_friction_method_count() != len(Method) or any(
    LIB.rm_friction_method_name(m).decode() != m.name.lower() for m in Method
):
    message = "C library and Python method table do not match"
    raise ImportError(message)
LAMINAR_TRANSITION_PIPE: float = LIB.rm_friction_laminar_transition_pipe()


def _call(name: str, *args: float) -> float:
    if name.startswith("friction_factor_with") and not -(2**31) <= args[0] < 2**31:
        args = (-1, *args[1:])
    output = ct.c_float() if name.endswith("_f32") else ct.c_double()
    status = getattr(LIB, "rm_friction_" + name)(*args, ct.byref(output))
    if status:
        parameters = PARAMETERS[name.removesuffix("_f32")]
        position = LIB.rm_friction_status_input(status)
        parameter = parameters[position] if 0 <= position < len(parameters) else None
        error = {1: InvalidInputError, 2: NoValueError, 6: UnknownMethodError}.get(
            LIB.rm_friction_status_kind(status),
            FrictionError,
        )
        raise error(status, LIB.rm_friction_status_name(status).decode(), parameter)
    return output.value


def _unary(name: str) -> Callable[[float], float]:
    def evaluate(re: float) -> float:
        """Return the Darcy friction factor for a Reynolds number."""
        return _call(name, re)

    return evaluate


def _binary(name: str) -> Callable[[float, float], float]:
    def evaluate(re: float, ed: float) -> float:
        """Return the Darcy friction factor for Reynolds number and roughness."""
        return _call(name, re, ed)

    return evaluate


laminar = _unary("laminar")
laminar_f32 = _unary("laminar_f32")
blasius = _unary("blasius")
blasius_f32 = _unary("blasius_f32")
prandtl_von_karman_nikuradse = _unary("prandtl_von_karman_nikuradse")
prandtl_von_karman_nikuradse_f32 = _unary("prandtl_von_karman_nikuradse_f32")
colebrook = _binary("colebrook")
colebrook_f32 = _binary("colebrook_f32")
clamond = _binary("clamond")
clamond_f32 = _binary("clamond_f32")
friction_factor = _binary("friction_factor")
friction_factor_f32 = _binary("friction_factor_f32")


def von_karman(ed: float) -> float:
    """Return the Darcy friction factor using von_karman."""
    return _call("von_karman", ed)


def von_karman_f32(ed: float) -> float:
    """Return the Darcy friction factor using von_karman."""
    return _call("von_karman_f32", ed)


def friction_factor_with(method: Method | int, re: float, ed: float) -> float:
    """Return the Darcy friction factor using friction_factor_with."""
    return _call("friction_factor_with", method, re, ed)


def friction_factor_with_f32(method: Method | int, re: float, ed: float) -> float:
    """Return the Darcy friction factor using friction_factor_with."""
    return _call("friction_factor_with_f32", method, re, ed)
