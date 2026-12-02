# Copyright (c) 2026 Kevin J. Rice
"""Darcy friction factors over the native C library; Python 3.10 or newer."""

from ._errors import FrictionError as FrictionError
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import UnknownMethodError as UnknownMethodError
from ._functions import LAMINAR_TRANSITION_PIPE as LAMINAR_TRANSITION_PIPE
from ._functions import Method as Method
from ._functions import blasius as blasius
from ._functions import blasius_f32 as blasius_f32
from ._functions import clamond as clamond
from ._functions import clamond_f32 as clamond_f32
from ._functions import colebrook as colebrook
from ._functions import colebrook_f32 as colebrook_f32
from ._functions import friction_factor as friction_factor
from ._functions import friction_factor_f32 as friction_factor_f32
from ._functions import friction_factor_with as friction_factor_with
from ._functions import friction_factor_with_f32 as friction_factor_with_f32
from ._functions import laminar as laminar
from ._functions import laminar_f32 as laminar_f32
from ._functions import prandtl_von_karman_nikuradse as prandtl_von_karman_nikuradse
from ._functions import prandtl_von_karman_nikuradse_f32 as prandtl_von_karman_nikuradse_f32
from ._functions import von_karman as von_karman
from ._functions import von_karman_f32 as von_karman_f32
from ._native import LIB as _LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__: str = _LIB.rm_friction_version().decode()
__all__ = [name for name in globals() if not name.startswith("_")] + ["__version__"]
