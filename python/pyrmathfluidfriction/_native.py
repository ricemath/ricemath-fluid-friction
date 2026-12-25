# Copyright (c) 2026 Kevin J. Rice
"""Load and describe the complete C ABI using only ctypes."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path

from ._errors import LibraryNotFoundError
from ._methods import Method


def _module_file() -> str | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return spec.origin if spec is not None and spec.origin is not None else None


def load() -> ct.CDLL:
    """Load the selected library and configure all exported prototypes."""
    filename = {
        "darwin": "libricemath_fluid_friction_capi.dylib",
        "win32": "ricemath_fluid_friction_capi.dll",
    }.get(sys.platform, "libricemath_fluid_friction_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target" / "release" / filename
    module = _module_file()
    override = os.environ.get("RICEMATH_FLUID_FRICTION_LIB")
    if override is not None:
        candidates = [override]
    else:
        places = [str(path) for path in (bundled, default) if path.is_file()]
        if module is not None and Path(module).is_file():
            places.append(module)
        candidates = places or [str(default)]
    selected = candidates[0]
    try:
        library = ct.CDLL(selected)
    except OSError as cause:
        message = (
            f"Cannot load RICEMATH_FLUID_FRICTION_LIB={override!r}; "
            f"installed wheel library: {bundled}; repository library: {default}; "
            f"pyo3 module file: {module}; "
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


PARAMETERS = {m.name.lower(): ("re", "ed") for m in Method}
PARAMETERS.update(
    {
        "laminar": ("re",),
        "blasius": ("re",),
        "prandtl_von_karman_nikuradse": ("re",),
        "von_karman": ("ed",),
        "rectangular_laminar_product": ("aspect_ratio",),
        "annular_laminar_product": ("radius_ratio",),
        "rectangular_hydraulic_diameter": ("width", "height"),
        "annular_hydraulic_diameter": ("inner_radius", "outer_radius"),
        "friction_factor": ("re", "ed"),
        "friction_factor_with": ("method", "re", "ed"),
        "darcy_weisbach": ("fd", "l", "d", "rho", "v"),
        "one_phase_dp": ("m", "rho", "mu", "d", "roughness", "l"),
    },
)
LIB = load()
