"""Typed calculation failures preserving the C status and input name."""


class FrictionError(Exception):
    """A native calculation failed with a structured status."""

    def __init__(self, status: int, code: str, input: str | None) -> None:
        """Preserve the native status, code, and optional input name."""
        self.status, self.code, self.input = status, code, input
        super().__init__(f"{code} {input or ''} (status {status})")


class InvalidInputError(FrictionError, ValueError):
    """An input is outside its permitted domain."""


class NoValueError(FrictionError, ArithmeticError):
    """The calculation has no finite physical value."""


class UnknownMethodError(FrictionError, ValueError):
    """The method number is unknown."""
