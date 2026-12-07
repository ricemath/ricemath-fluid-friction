# Copyright (c) 2026 Kevin J. Rice
"""Darcy friction factors from the compiled pyo3 module, or over the C library with ctypes.

The wheel holds the pyo3 module `pyrmfluidfriction._native_pyo3`; this package imports it when
it is present. Without it (a source checkout with a self-built C library), the ctypes layer
supplies the same names, signatures, error classes and messages.
"""

from ._errors import FrictionError as FrictionError
from ._errors import InvalidInputError as InvalidInputError
from ._errors import LibraryNotFoundError as LibraryNotFoundError
from ._errors import NoValueError as NoValueError
from ._errors import UnknownMethodError as UnknownMethodError
from ._methods import Method as Method

try:
    from . import _native_pyo3 as _impl
except ImportError:
    from . import _functions as _impl
    from ._native import LIB as _LIB

    __version__: str = _LIB.rm_friction_version().decode()
    BACKEND: str = "ctypes"
else:
    __version__ = _impl.__version__
    BACKEND = "pyo3"

FUNCTIONS: tuple[str, ...] = (
    "alshul_1952",
    "alshul_1952_f32",
    "avci_karagoz_2009",
    "avci_karagoz_2009_f32",
    "barr_1981",
    "barr_1981_f32",
    "blasius",
    "blasius_f32",
    "brkic_2011_1",
    "brkic_2011_1_f32",
    "brkic_2011_2",
    "brkic_2011_2_f32",
    "buzzelli_2008",
    "buzzelli_2008_f32",
    "chen_1979",
    "chen_1979_f32",
    "churchill_1973",
    "churchill_1973_f32",
    "churchill_1977",
    "churchill_1977_f32",
    "clamond",
    "clamond_f32",
    "colebrook",
    "colebrook_f32",
    "darcy_weisbach",
    "darcy_weisbach_f32",
    "eck_1973",
    "eck_1973_f32",
    "fang_2011",
    "fang_2011_f32",
    "friction_factor",
    "friction_factor_f32",
    "friction_factor_with",
    "friction_factor_with_f32",
    "haaland",
    "haaland_f32",
    "jain_1976",
    "jain_1976_f32",
    "laminar",
    "laminar_f32",
    "manadilli_1997",
    "manadilli_1997_f32",
    "moody",
    "moody_f32",
    "one_phase_dp",
    "one_phase_dp_f32",
    "papaevangelo_2010",
    "papaevangelo_2010_f32",
    "prandtl_von_karman_nikuradse",
    "prandtl_von_karman_nikuradse_f32",
    "rao_kumar_2007",
    "rao_kumar_2007_f32",
    "romeo_2002",
    "romeo_2002_f32",
    "round_1980",
    "round_1980_f32",
    "serghides_1",
    "serghides_1_f32",
    "serghides_2",
    "serghides_2_f32",
    "shacham_1980",
    "shacham_1980_f32",
    "sonnad_goudar_2006",
    "sonnad_goudar_2006_f32",
    "swamee_jain_1976",
    "swamee_jain_1976_f32",
    "tsal_1989",
    "tsal_1989_f32",
    "von_karman",
    "von_karman_f32",
    "wood_1966",
    "wood_1966_f32",
    "zigrang_sylvester_1",
    "zigrang_sylvester_1_f32",
    "zigrang_sylvester_2",
    "zigrang_sylvester_2_f32",
)
LAMINAR_TRANSITION_PIPE: float = _impl.LAMINAR_TRANSITION_PIPE
globals().update({name: getattr(_impl, name) for name in FUNCTIONS})
__all__ = [
    "BACKEND",
    "FUNCTIONS",
    "LAMINAR_TRANSITION_PIPE",
    "FrictionError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "Method",
    "NoValueError",
    "UnknownMethodError",
    "__version__",
    *FUNCTIONS,
]
