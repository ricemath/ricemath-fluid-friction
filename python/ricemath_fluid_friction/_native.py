# Copyright (c) 2026 Kevin J. Rice
"""Load and describe the complete C ABI using only ctypes."""

import ctypes as ct
import os
import sys
from enum import IntEnum
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository C library could not be loaded."""


def load() -> ct.CDLL:
    """Load the selected library and configure all exported prototypes."""
    filename = {
        "darwin": "libricemath_fluid_friction_capi.dylib",
        "win32": "ricemath_fluid_friction_capi.dll",
    }.get(sys.platform, "libricemath_fluid_friction_capi.so")
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    selected = os.environ.get("RICEMATH_FLUID_FRICTION_LIB", str(default))
    try:
        library = ct.CDLL(selected)
    except OSError as cause:
        message = (
            f"Cannot load RICEMATH_FLUID_FRICTION_LIB={selected!r}; repository library: {default}"
        )
        raise LibraryNotFoundError(message) from cause
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        for name, parameters in PARAMETERS.items():
            function = getattr(library, "rm_friction_" + name + suffix)
            function.argtypes = [ct.c_int32 if p == "method" else scalar for p in parameters] + [
                ct.POINTER(scalar),
            ]
            function.restype = ct.c_int32
    for name, arguments, result in (
        ("status_kind", [ct.c_int32], ct.c_int32),
        ("status_input", [ct.c_int32], ct.c_int32),
        ("status_name", [ct.c_int32], ct.c_char_p),
        ("version", [], ct.c_char_p),
        ("method_count", [], ct.c_int32),
        ("method_name", [ct.c_int32], ct.c_char_p),
        ("laminar_transition_pipe", [], ct.c_double),
    ):
        function = getattr(library, "rm_friction_" + name)
        function.argtypes, function.restype = arguments, result
    return library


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


PARAMETERS = {m.name.lower(): ("re", "ed") for m in Method}
PARAMETERS.update(
    {
        "laminar": ("re",),
        "blasius": ("re",),
        "prandtl_von_karman_nikuradse": ("re",),
        "von_karman": ("ed",),
        "friction_factor": ("re", "ed"),
        "friction_factor_with": ("method", "re", "ed"),
        "darcy_weisbach": ("fd", "l", "d", "rho", "v"),
        "one_phase_dp": ("m", "rho", "mu", "d", "roughness", "l"),
    }
)
LIB = load()
