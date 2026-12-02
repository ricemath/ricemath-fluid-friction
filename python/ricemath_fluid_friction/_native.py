# Copyright (c) Kevin J. Rice
"""Load and describe the complete C ABI using only ctypes."""

import ctypes as ct
import os
import sys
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


PARAMETERS = {
    "laminar": ("re",),
    "colebrook": ("re", "ed"),
    "clamond": ("re", "ed"),
    "blasius": ("re",),
    "prandtl_von_karman_nikuradse": ("re",),
    "von_karman": ("ed",),
    "friction_factor": ("re", "ed"),
    "friction_factor_with": ("method", "re", "ed"),
    "darcy_weisbach": ("fd", "l", "d", "rho", "v"),
    "one_phase_dp": ("m", "rho", "mu", "d", "roughness", "l"),
}
PARAMETERS.update(
    dict.fromkeys(
        [
            "moody",
            "alshul_1952",
            "wood_1966",
            "churchill_1973",
            "eck_1973",
            "jain_1976",
            "swamee_jain_1976",
            "churchill_1977",
            "chen_1979",
            "round_1980",
            "shacham_1980",
            "barr_1981",
            "zigrang_sylvester_1",
            "zigrang_sylvester_2",
            "haaland",
            "serghides_1",
            "serghides_2",
            "tsal_1989",
            "manadilli_1997",
            "romeo_2002",
            "sonnad_goudar_2006",
            "rao_kumar_2007",
            "buzzelli_2008",
            "avci_karagoz_2009",
            "papaevangelo_2010",
            "brkic_2011_1",
            "brkic_2011_2",
            "fang_2011",
        ],
        ("re", "ed"),
    )
)
LIB = load()
