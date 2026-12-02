# Copyright (c) 2026 Kevin J. Rice
"""Darcy friction factors over the native C library; Python 3.10 or newer."""

from ._errors import FrictionError, InvalidInputError, NoValueError, UnknownMethodError
from ._functions import (
    LAMINAR_TRANSITION_PIPE,
    Method,
    blasius,
    blasius_f32,
    clamond,
    clamond_f32,
    colebrook,
    colebrook_f32,
    friction_factor,
    friction_factor_f32,
    friction_factor_with,
    friction_factor_with_f32,
    laminar,
    laminar_f32,
    prandtl_von_karman_nikuradse,
    prandtl_von_karman_nikuradse_f32,
    von_karman,
    von_karman_f32,
)
from ._native import LIB, LibraryNotFoundError

__version__: str = LIB.rm_friction_version().decode()
__all__ = [
    "LAMINAR_TRANSITION_PIPE",
    "FrictionError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "Method",
    "NoValueError",
    "UnknownMethodError",
    "__version__",
    "blasius",
    "blasius_f32",
    "clamond",
    "clamond_f32",
    "colebrook",
    "colebrook_f32",
    "friction_factor",
    "friction_factor_f32",
    "friction_factor_with",
    "friction_factor_with_f32",
    "laminar",
    "laminar_f32",
    "prandtl_von_karman_nikuradse",
    "prandtl_von_karman_nikuradse_f32",
    "von_karman",
    "von_karman_f32",
]
