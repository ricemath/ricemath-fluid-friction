# Copyright (c) 2026 Kevin J. Rice
"""Number-form dispatch follows the shared index without changing plain results."""

from fractions import Fraction

import pyrmathfluidfriction as friction
import pytest


def test_large_integer_refused() -> None:
    """Given an inexact integer, when rounded, then report an input error."""
    with pytest.raises(friction.InvalidInputError):
        friction.laminar(2**53 + 1)


def test_boolean_refused() -> None:
    """Given a bool, when used as a real input, then refuse it."""
    with pytest.raises(TypeError):
        friction.laminar(re=True)


def test_fraction_dispatch() -> None:
    """Given an exact ratio, when evaluated, then match the plain result."""
    if friction.laminar(Fraction(128)) != friction.laminar(128.0):
        pytest.fail("ratio did not match plain call")
