# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of tests/features/fluidfriction_python.feature (plain pytest, offline test doubles)."""

import ast
import csv
import ctypes
import math
import struct
import sys
import time
import warnings
from pathlib import Path
from typing import Any

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
import pyrmathfluidfriction as friction  # noqa: E402
from pyrmathfluidfriction import _uncertain  # noqa: E402

START = time.monotonic()
pytestmark = pytest.mark.skipif(
    friction._BACKEND != "ctypes",  # noqa: SLF001
    reason="uncertain inputs are implemented in the ctypes layer",
)


class Meas:
    """Offline test double: a linear-uncertainty number with shared independent atoms."""

    _count = 0

    def __init__(
        self, nominal: float, std_dev: float, atoms: dict[int, float] | None = None
    ) -> None:
        """Make an independent atom, or a combination of atoms."""
        self.nominal = nominal
        if atoms is None:
            Meas._count += 1
            atoms = {Meas._count: std_dev}
        self.atoms = atoms
        self.std_dev = math.sqrt(sum(v * v for v in atoms.values()))

    def _combine(self, nominal: float, other: Any, a: float, b: float) -> "Meas":  # noqa: ANN401
        atoms = {k: a * v for k, v in self.atoms.items()}
        if isinstance(other, Meas):
            for k, v in other.atoms.items():
                atoms[k] = atoms.get(k, 0.0) + b * v
        return Meas(nominal, 0.0, atoms)

    def __add__(self, other: Any) -> "Meas":  # noqa: ANN401
        """Operator used by the library result construction."""
        o = other.nominal if isinstance(other, Meas) else other
        return self._combine(self.nominal + o, other, 1.0, 1.0)

    __radd__ = __add__

    def __sub__(self, other: Any) -> "Meas":  # noqa: ANN401
        """Operator used by the library result construction."""
        o = other.nominal if isinstance(other, Meas) else other
        return self._combine(self.nominal - o, other, 1.0, -1.0)

    def __rsub__(self, other: Any) -> "Meas":  # noqa: ANN401
        """Reflected subtraction."""
        return (self - other).__neg__()

    def __neg__(self) -> "Meas":
        """Negation."""
        return Meas(-self.nominal, 0.0, {k: -v for k, v in self.atoms.items()})

    def __mul__(self, other: Any) -> "Meas":  # noqa: ANN401
        """Scale by a plain number."""
        if isinstance(other, Meas):
            message = "product of two measured numbers is not needed"
            raise NotImplementedError(message)
        return Meas(self.nominal * other, 0.0, {k: v * other for k, v in self.atoms.items()})

    __rmul__ = __mul__

    def covariance(self, other: "Meas") -> float:
        """Return the covariance with another double."""
        return sum(v * other.atoms.get(k, 0.0) for k, v in self.atoms.items())


def bits(value: float) -> bytes:
    """Return the IEEE bits of a float."""
    return struct.pack("d", value)


def rows() -> list[dict[str, str]]:
    """Read the reference table."""
    with (ROOT / "tests/data/uncertain_reference.tsv").open() as handle:
        return [
            r
            for r in csv.DictReader(
                (line for line in handle if not line.startswith("#")), delimiter="\t"
            )
        ]


def test_plain_python_calls_remain_unchanged() -> None:
    """Scenario: Plain Python calls remain unchanged."""
    value = friction.colebrook(1e5, 1e-4)
    assert type(value) is float
    assert bits(value) == bits(friction.friction_factor_with(friction.Method.COLEBROOK, 1e5, 1e-4))
    assert "pyrmathuncertain" not in sys.modules
    with pytest.raises(friction.InvalidInputError):
        friction.colebrook(-1.0, 1e-4)
    with pytest.raises(ctypes.ArgumentError, match="argument 1"):
        friction.colebrook("x", 1e-4)


@pytest.mark.parametrize("row", rows(), ids=lambda r: r["function"])
def test_python_propagates_measured_inputs(row: dict[str, str]) -> None:
    """Scenario: Python propagates measured inputs."""
    function = getattr(friction, row["function"])
    if row["function"].endswith("_laminar_product"):
        pytest.skip("no measured form")
    if "-" in (row["x1"], row["x2"]):
        k = "x2" if row["x1"] == "-" else "x1"
        x1, d1, s1 = float(row[k]), float(row["d_" + k]), abs(float(row[k])) * 1e-3
        value = function(x1)
        for first, expected in ((Meas(x1, s1), abs(d1) * s1), (Meas(x1, 0.0), 0.0)):
            result = function(first)
            assert bits(result.nominal) == bits(value)
            assert result.std_dev == pytest.approx(expected, rel=2e-5, abs=1e-300)
        return
    x1, x2, value = float(row["x1"]), float(row["x2"]), function(float(row["x1"]), float(row["x2"]))
    d1, d2 = float(row["d_x1"]), float(row["d_x2"])
    s1, s2 = abs(x1) * 1e-3, abs(x2) * 1e-3
    for first, second, expected in (
        (Meas(x1, s1), Meas(x2, s2), math.hypot(d1 * s1, d2 * s2)),
        (Meas(x1, s1), x2, abs(d1) * s1),
        (x1, Meas(x2, s2), abs(d2) * s2),
        (Meas(x1, 0.0), Meas(x2, 0.0), 0.0),
    ):
        result = function(first, second)
        assert bits(result.nominal) == bits(value)
        assert result.std_dev == pytest.approx(expected, rel=2e-5, abs=1e-300)


def test_python_preserves_correlations_across_calls() -> None:
    """Scenario: Python preserves correlations across calls."""
    re = Meas(1e5, 1e3)
    ed = Meas(1e-4, 1e-6)
    same = friction.colebrook(re, ed) - friction.colebrook(re, ed)
    assert same.std_dev == pytest.approx(0.0, abs=1e-15)
    a, b = friction.colebrook(re, 1e-4), friction.haaland(re, 1e-4)
    d_a = friction.colebrook(Meas(1e5, 1e3), 1e-4).std_dev
    d_b = friction.haaland(Meas(1e5, 1e3), 1e-4).std_dev
    assert (a - b).std_dev == pytest.approx(abs(d_a - d_b), rel=1e-6)
    assert (a - b).std_dev < d_a + d_b
    # Two inputs that are fully correlated through the caller's covariance method.
    root = Meas(1.0, 1e-3)
    both = friction.colebrook(root * 1e5, root * 1e-4).std_dev
    h = 1e-4
    slope = (
        friction.colebrook(1e5 * (1 + h), 1e-4 * (1 + h))
        - friction.colebrook(1e5 * (1 - h), 1e-4 * (1 - h))
    ) / (2 * h)
    assert both == pytest.approx(abs(slope) * 1e-3, rel=1e-3)


@pytest.mark.parametrize("bad", [-1.0, float("nan"), float("inf")])
def test_python_rejects_bad_std_dev(bad: float) -> None:
    """Scenario: Python rejects invalid inputs (standard deviation)."""
    with pytest.raises(friction.BadStdDevError, match="std_dev") as error:
        measured = Meas(1e5, 1.0)
        measured.std_dev = bad
        friction.colebrook(measured, 1e-4)
    assert error.value.input == "re"


def test_python_rejects_bad_nominal_and_batch_elements() -> None:
    """Scenario: Python rejects invalid inputs (nominal, C failure, batch)."""
    with pytest.raises(friction.InvalidInputError) as error:
        friction.colebrook(Meas(-5.0, 1.0), 1e-4)
    assert error.value.input == "re"
    with pytest.raises(friction.InvalidInputError) as error:
        friction.colebrook(1e5, Meas(float("nan"), 1e-6))
    assert error.value.input == "ed"
    bad = Meas.__new__(Meas)
    bad.nominal, bad.std_dev = "x", 1.0
    with pytest.raises(friction.InvalidInputError, match="nominal"):
        friction.colebrook(bad, 1e-4)
    with pytest.raises(TypeError, match="uncertain"):
        _uncertain.reject_batch_elements([1.0, Meas(2.0, 0.1)])
    with pytest.raises(TypeError):
        friction.rectangular_laminar_product(Meas(2.0, 0.1))


def test_python_reports_limits_and_corners() -> None:
    """Scenario: Python reports limits and corners."""
    with pytest.warns(friction.NearLimitWarning, match="ed") as caught:
        result = friction.colebrook(1e5, Meas(1e-4, 1e-4))
    assert issubclass(friction.NearLimitWarning, UserWarning)
    assert math.isfinite(result.std_dev)
    assert caught
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        friction.colebrook(1e5, Meas(1e-2, 1e-6))


def test_python_reports_jumps_by_output() -> None:
    """Scenario: Python reports jumps by output (single output raises)."""
    found = False
    for ed in (6.0e-4, 6.3e-4, 6.4e-4, 6.5e-4, 6.6e-4):
        try:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                friction.tsal_1989(1e6, Meas(ed, 1e-6))
        except friction.UnavailableError as error:
            found = True
            assert isinstance(error, ArithmeticError)
            assert str(error)
    assert found


def test_python_exposes_both_call_forms() -> None:
    """Scenario: Python exposes both call forms."""
    tree = ast.parse((ROOT / "python/pyrmathfluidfriction/__init__.pyi").read_text())
    seen = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef) and node.name in ("colebrook", "one_phase_dp_f32"):
            seen.setdefault(node.name, []).append(node)
    for nodes in seen.values():
        assert len(nodes) == 2
        plain, measured = nodes
        assert ast.unparse(plain.args).count("float") == len(plain.args.args)
        assert "_Measured" in ast.unparse(measured.args)
        assert [a.arg for a in plain.args.args] == [a.arg for a in measured.args.args]


def test_python_change_respects_execution_guardrails() -> None:
    """Scenario: Python change respects execution guardrails."""
    assert time.monotonic() - START < 60
