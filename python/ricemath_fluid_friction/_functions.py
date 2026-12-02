"""Typed friction factors and stable native method identifiers."""

import ctypes as ct
from enum import IntEnum

from ._errors import FrictionError, InvalidInputError, NoValueError, UnknownMethodError
from ._native import LIB, PARAMETERS


class Method(IntEnum):
    """Stable C method numbers."""

    LAMINAR = 0
    COLEBROOK = 1
    CLAMOND = 2
    BLASIUS = 3
    PRANDTL_VON_KARMAN_NIKURADSE = 4
    VON_KARMAN = 5
    MOODY = 6
    ALSHUL_1952 = 7
    WOOD_1966 = 8
    CHURCHILL_1973 = 9
    ECK_1973 = 10
    JAIN_1976 = 11
    SWAMEE_JAIN_1976 = 12
    CHURCHILL_1977 = 13
    CHEN_1979 = 14
    ROUND_1980 = 15
    SHACHAM_1980 = 16
    BARR_1981 = 17
    ZIGRANG_SYLVESTER_1 = 18
    ZIGRANG_SYLVESTER_2 = 19
    HAALAND = 20
    SERGHIDES_1 = 21
    SERGHIDES_2 = 22
    TSAL_1989 = 23
    MANADILLI_1997 = 24
    ROMEO_2002 = 25
    SONNAD_GOUDAR_2006 = 26
    RAO_KUMAR_2007 = 27
    BUZZELLI_2008 = 28
    AVCI_KARAGOZ_2009 = 29
    PAPAEVANGELO_2010 = 30
    BRKIC_2011_1 = 31
    BRKIC_2011_2 = 32
    FANG_2011 = 33


if LIB.rm_friction_method_count() != 34 or any(
    LIB.rm_friction_method_name(m).decode() != m.name.lower() for m in Method
):
    message = "C library and Python method table do not match"
    raise ImportError(message)
LAMINAR_TRANSITION_PIPE: float = LIB.rm_friction_laminar_transition_pipe()


def _call(name: str, *args: float) -> float:
    output = ct.c_float() if name.endswith("_f32") else ct.c_double()
    status = getattr(LIB, "rm_friction_" + name)(*args, ct.byref(output))
    if status:
        parameters = PARAMETERS[name.removesuffix("_f32")]
        position = LIB.rm_friction_status_input(status)
        parameter = parameters[position] if 0 <= position < len(parameters) else None
        error = {1: InvalidInputError, 2: NoValueError, 6: UnknownMethodError}.get(
            LIB.rm_friction_status_kind(status), FrictionError
        )
        raise error(status, LIB.rm_friction_status_name(status).decode(), parameter)
    return output.value


def laminar(re: float) -> float:
    """Return the laminar Darcy friction factor."""
    return _call("laminar", re)


def laminar_f32(re: float) -> float:
    """Return the laminar Darcy friction factor in f32."""
    return _call("laminar_f32", re)


def blasius(re: float) -> float:
    """Return the blasius Darcy friction factor."""
    return _call("blasius", re)


def blasius_f32(re: float) -> float:
    """Return the blasius Darcy friction factor in f32."""
    return _call("blasius_f32", re)


def prandtl_von_karman_nikuradse(re: float) -> float:
    """Return the prandtl_von_karman_nikuradse Darcy friction factor."""
    return _call("prandtl_von_karman_nikuradse", re)


def prandtl_von_karman_nikuradse_f32(re: float) -> float:
    """Return the prandtl_von_karman_nikuradse Darcy friction factor in f32."""
    return _call("prandtl_von_karman_nikuradse_f32", re)


def von_karman(ed: float) -> float:
    """Return the von_karman Darcy friction factor."""
    return _call("von_karman", ed)


def von_karman_f32(ed: float) -> float:
    """Return the von_karman Darcy friction factor in f32."""
    return _call("von_karman_f32", ed)


def colebrook(re: float, ed: float) -> float:
    """Return the colebrook Darcy friction factor."""
    return _call("colebrook", re, ed)


def colebrook_f32(re: float, ed: float) -> float:
    """Return the colebrook Darcy friction factor in f32."""
    return _call("colebrook_f32", re, ed)


def clamond(re: float, ed: float) -> float:
    """Return the clamond Darcy friction factor."""
    return _call("clamond", re, ed)


def clamond_f32(re: float, ed: float) -> float:
    """Return the clamond Darcy friction factor in f32."""
    return _call("clamond_f32", re, ed)


def friction_factor(re: float, ed: float) -> float:
    """Return the friction_factor Darcy friction factor."""
    return _call("friction_factor", re, ed)


def friction_factor_f32(re: float, ed: float) -> float:
    """Return the friction_factor Darcy friction factor in f32."""
    return _call("friction_factor_f32", re, ed)


def friction_factor_with(method: Method | int, re: float, ed: float) -> float:
    """Return the friction_factor_with Darcy friction factor."""
    return _call("friction_factor_with", method, re, ed)


def friction_factor_with_f32(method: Method | int, re: float, ed: float) -> float:
    """Return the friction_factor_with Darcy friction factor in f32."""
    return _call("friction_factor_with_f32", method, re, ed)
