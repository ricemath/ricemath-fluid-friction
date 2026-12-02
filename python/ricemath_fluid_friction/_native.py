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
                ct.POINTER(scalar)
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
    "moody": ("re", "ed"),
    "alshul_1952": ("re", "ed"),
    "wood_1966": ("re", "ed"),
    "churchill_1973": ("re", "ed"),
    "eck_1973": ("re", "ed"),
    "jain_1976": ("re", "ed"),
    "swamee_jain_1976": ("re", "ed"),
    "churchill_1977": ("re", "ed"),
    "chen_1979": ("re", "ed"),
    "round_1980": ("re", "ed"),
    "shacham_1980": ("re", "ed"),
    "barr_1981": ("re", "ed"),
    "zigrang_sylvester_1": ("re", "ed"),
    "zigrang_sylvester_2": ("re", "ed"),
    "haaland": ("re", "ed"),
    "serghides_1": ("re", "ed"),
    "serghides_2": ("re", "ed"),
    "tsal_1989": ("re", "ed"),
    "manadilli_1997": ("re", "ed"),
    "romeo_2002": ("re", "ed"),
    "sonnad_goudar_2006": ("re", "ed"),
    "rao_kumar_2007": ("re", "ed"),
    "buzzelli_2008": ("re", "ed"),
    "avci_karagoz_2009": ("re", "ed"),
    "papaevangelo_2010": ("re", "ed"),
    "brkic_2011_1": ("re", "ed"),
    "brkic_2011_2": ("re", "ed"),
    "fang_2011": ("re", "ed"),
    "friction_factor": ("re", "ed"),
    "friction_factor_with": ("method", "re", "ed"),
    "darcy_weisbach": ("fd", "l", "d", "rho", "v"),
    "one_phase_dp": ("m", "rho", "mu", "d", "roughness", "l"),
}
LIB = load()
