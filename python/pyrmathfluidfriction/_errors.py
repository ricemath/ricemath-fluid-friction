# Copyright (c) 2026 Kevin J. Rice
"""Typed calculation failures preserving the C status and input name."""


class FrictionError(Exception):
    """A native calculation failed with a structured status."""

    status: int
    code: str
    input: str | None

    def __init__(self, status: int, code: str, parameter: str | None) -> None:
        """Preserve the native status, code, and optional input name."""
        self.status, self.code, self.input = status, code, parameter
        super().__init__(f"{code} {parameter or ''} (status {status})")


class InvalidInputError(FrictionError, ValueError):
    """An input is outside its permitted domain."""


class NoValueError(FrictionError, ArithmeticError):
    """The calculation has no finite physical value."""


class UnknownMethodError(FrictionError, ValueError):
    """The method number is unknown."""


class LengthMismatchError(FrictionError, ValueError):
    """A batch buffer length differs from the input length (pyo3 module only)."""

    def __init__(self, expected: int, found: int) -> None:
        """Preserve the expected and found buffer lengths."""
        self.expected, self.found = expected, found
        ValueError.__init__(self, "buffer length mismatch")


class BadStdDevError(FrictionError, ValueError):
    """A standard deviation is negative, infinite or NaN; `input` names the argument."""


class BadCorrelationError(FrictionError, ValueError):
    """The correlation matrix is not a valid correlation matrix."""


class UnavailableError(FrictionError, ArithmeticError):
    """The uncertainty of the output is unavailable (a jump near a seam)."""


class NearLimitWarning(UserWarning):
    """An input lies within two standard deviations of a limit or a formula seam."""


class LibraryNotFoundError(OSError):
    """The configured or repository C library could not be loaded."""
