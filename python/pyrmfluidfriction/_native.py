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
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target" / "release" / filename
    override = os.environ.get("RICEMATH_FLUID_FRICTION_LIB")
    if override is not None:
        candidates = [override]
    else:
        candidates = [str(path) for path in (bundled, default) if path.is_file()] or [str(default)]
    selected = candidates[0]
    try:
        library = ct.CDLL(selected)
    except OSError as cause:
        message = (
            f"Cannot load RICEMATH_FLUID_FRICTION_LIB={override!r}; "
            f"installed wheel library: {bundled}; repository library: {default}; "
            f"selected: {selected!r}"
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


Method = IntEnum(
    "Method",
    "LAMINAR COLEBROOK CLAMOND BLASIUS PRANDTL_VON_KARMAN_NIKURADSE VON_KARMAN MOODY "
    "ALSHUL_1952 WOOD_1966 CHURCHILL_1973 ECK_1973 JAIN_1976 SWAMEE_JAIN_1976 CHURCHILL_1977 "
    "CHEN_1979 ROUND_1980 SHACHAM_1980 BARR_1981 ZIGRANG_SYLVESTER_1 ZIGRANG_SYLVESTER_2 "
    "HAALAND SERGHIDES_1 SERGHIDES_2 TSAL_1989 MANADILLI_1997 ROMEO_2002 SONNAD_GOUDAR_2006 "
    "RAO_KUMAR_2007 BUZZELLI_2008 AVCI_KARAGOZ_2009 PAPAEVANGELO_2010 BRKIC_2011_1 BRKIC_2011_2 "
    "FANG_2011 ",
    start=0,
)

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
    },
)
LIB = load()
