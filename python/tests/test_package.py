# Copyright (c) 2026 Kevin J. Rice
"""Check package metadata and the public typing contract."""

import ricemath_fluid_friction as friction


def test_package_exports() -> None:
    """Given the package, when imported, then its exports exist."""
    assert friction.__all__
    assert all(hasattr(friction, name) for name in friction.__all__)
