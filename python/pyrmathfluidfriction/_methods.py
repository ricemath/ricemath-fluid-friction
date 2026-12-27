# Copyright (c) 2026 Kevin J. Rice
"""Stable native method identifiers, shared by the ctypes layer and the pyo3 module."""

from enum import IntEnum


class Method(IntEnum):
    """The friction method identifiers; the value is the native method number."""

    LAMINAR = 0
    COLEBROOK = 1
    CLAMOND = 2
    BLASIUS = 3
    PRANDTL_VON_KARMAN_NIKURADSE = 4
    VON_KARMAN = 5
    MOODY = 6
