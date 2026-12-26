# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: PLR0913, PLR0917, RUF100
"""The whole pressure drop of a straight round pipe in one call."""

import ctypes as ct
from dataclasses import dataclass
from typing import Literal

from ._errors import FrictionError, InvalidInputError, NoValueError
from ._native import LIB

_NAMES = (
    "volume_flow",
    "density",
    "viscosity",
    "diameter",
    "roughness",
    "length",
    "gravity",
)
_FIELDS = (
    "velocity",
    "reynolds",
    "relative_roughness",
    "friction_factor",
    "pressure_drop",
    "head_loss",
    "pressure_gradient",
    "pumping_power",
)


def _record(scalar: type) -> type[ct.Structure]:
    class Record(ct.Structure):
        _fields_ = [(name, scalar) for name in _FIELDS] + [("regime", ct.c_int32)]

    return Record


_RECORD64 = _record(ct.c_double)
_RECORD32 = _record(ct.c_float)
_PROTOTYPES = {
    suffix: ct.CFUNCTYPE(ct.c_int32, *[scalar] * len(_NAMES), ct.POINTER(record))(
        ("rm_friction_pipe_pressure_drop" + suffix, LIB),
    )
    for suffix, scalar, record in (
        ("", ct.c_double, _RECORD64),
        ("_f32", ct.c_float, _RECORD32),
    )
}


@dataclass(frozen=True)
class PipePressureDrop:
    """The whole answer for a straight round pipe.

    Units: ``velocity`` m/s, ``reynolds`` and ``relative_roughness`` and ``friction_factor``
    (Darcy) have no unit, ``regime`` is ``"laminar"`` or ``"turbulent"``, ``pressure_drop`` Pa,
    ``head_loss`` m of the fluid, ``pressure_gradient`` Pa/m, ``pumping_power`` W (hydraulic).

    Example: ``pipe_pressure_drop(volume_flow=0.005, density=998.2, viscosity=1.002e-3,
    diameter=0.08, roughness=4.5e-5, length=100.0, gravity=9.80665).regime`` is ``"turbulent"``.
    """

    velocity: float
    reynolds: float
    relative_roughness: float
    regime: Literal["laminar", "turbulent"]
    friction_factor: float
    pressure_drop: float
    head_loss: float
    pressure_gradient: float
    pumping_power: float


def _evaluate(
    suffix: str,
    record: type[ct.Structure],
    *args: float,
) -> PipePressureDrop:
    output = record()
    status = _PROTOTYPES[suffix](*args, ct.byref(output))
    if status:
        position = LIB.rm_friction_status_input(status)
        name = _NAMES[position] if 0 <= position < len(_NAMES) else None
        error = {1: InvalidInputError, 2: NoValueError}.get(
            LIB.rm_friction_status_kind(status),
            FrictionError,
        )
        raise error(status, LIB.rm_friction_status_name(status).decode(), name)
    values = {
        name: getattr(output, name) for name in _FIELDS if name != "pressure_gradient"
    }
    regime: Literal["laminar", "turbulent"] = (
        "laminar" if output.regime == 0 else "turbulent"
    )
    return PipePressureDrop(
        regime=regime,
        pressure_gradient=output.pressure_gradient,
        **values,
    )


def pipe_pressure_drop(
    volume_flow: float,
    density: float,
    viscosity: float,
    diameter: float,
    roughness: float,
    length: float,
    gravity: float,
) -> PipePressureDrop:
    """Return the whole answer for a straight round pipe.

    The record holds speed, Reynolds number, friction factor, pressure drop, head loss
    and pumping power.

    Units: ``volume_flow`` m³/s, ``density`` kg/m³, ``viscosity`` Pa s (dynamic), ``diameter`` m,
    ``roughness`` m (absolute, less than ``diameter``), ``length`` m, ``gravity`` m/s².
    Raises ``InvalidInputError`` (``error.input`` names the argument) or ``NoValueError``.
    A caller with measured inputs uses ``one_phase_dp``, ``friction_factor`` and
    ``darcy_weisbach`` with uncertain values.

    Example: ``pipe_pressure_drop(volume_flow=0.005, density=998.2, viscosity=1.002e-3,
    diameter=0.08, roughness=4.5e-5, length=100.0, gravity=9.80665).pressure_drop`` is
    about 13098.2 Pa.
    """
    return _evaluate(
        "",
        _RECORD64,
        volume_flow,
        density,
        viscosity,
        diameter,
        roughness,
        length,
        gravity,
    )


def pipe_pressure_drop_f32(
    volume_flow: float,
    density: float,
    viscosity: float,
    diameter: float,
    roughness: float,
    length: float,
    gravity: float,
) -> PipePressureDrop:
    """Return :func:`pipe_pressure_drop` evaluated in f32 precision."""
    return _evaluate(
        "_f32",
        _RECORD32,
        volume_flow,
        density,
        viscosity,
        diameter,
        roughness,
        length,
        gravity,
    )
