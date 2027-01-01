#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Number-form dispatch follows the shared index without changing plain results."""

import csv
import inspect
import subprocess
import sys
from fractions import Fraction
from operator import itemgetter
from pathlib import Path

import pyrmathfluidfriction as friction
import pytest
from pyrmathfluidfriction import _whole_task
from pyrmathfluidfriction._number_forms import _wrap
from pyrmathfluidfriction._number_forms_generated import FORMS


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


def _rows() -> list[dict[str, str]]:
    """Read the shared examples independently of the dispatch generator."""
    path = Path(__file__).resolve().parents[2] / "docs/number-forms.tsv"
    return list(csv.DictReader(path.read_text().splitlines(), delimiter="\t"))


ROWS = [row for row in _rows() if row["f64"] != "-"]


def _arguments(row: dict[str, str]) -> list[float | friction.Method]:
    """Translate scalar examples from the table without evaluating source code."""
    args = []
    for item in row["example"].split(","):
        token = item.strip().replace("_f64", "")
        args.append(
            friction.Method[token.split("::")[1].upper()] if "::" in token else float(token),
        )
    return args


@pytest.mark.parametrize("row", ROWS, ids=itemgetter("function"))
def test_index_coverage(row: dict[str, str]) -> None:
    """Given every index row, then provide its forms or a documented binding limit."""
    name = row["function"]
    if row["module"] == "batch":
        page = (Path(__file__).resolve().parents[1] / "README.md").read_text()
        if name not in page or "caller-owned" not in page:
            pytest.fail(f"No array binding explanation for {name}")
        return
    if name not in FORMS:
        pytest.fail(f"Missing number forms: {name}")
    parameters, single, ratio = FORMS[name]
    if single != (row["f32"] != "-") or ratio != (row["ratio"] != "-"):
        pytest.fail(f"Wrong form availability: {name}")
    if not parameters or not callable(getattr(friction, name)):
        pytest.fail(f"No callable form: {name}")


SCALARS = [row for row in ROWS if row["module"] != "batch"]


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
def test_each_ratio_example(row: dict[str, str]) -> None:
    """Given each index example, when ratios run, then match the plain backend bits."""
    name = row["function"]
    function = getattr(friction, name)
    plain = getattr(_whole_task if name == "pipe_pressure_drop" else vars(friction)["_impl"], name)
    args = _arguments(row)
    ratios = [arg if isinstance(arg, friction.Method) else Fraction(arg) for arg in args]
    if function(*ratios) != plain(*args):
        pytest.fail(f"Ratio differs from plain: {name}")
    if function(**dict(zip(inspect.signature(function).parameters, ratios, strict=True))) != plain(
        *args,
    ):
        pytest.fail(f"Keyword ratio differs: {name}")


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
def test_each_f32_example(row: dict[str, str]) -> None:
    """Given float32 examples, when dispatched, then match the explicit f32 form."""
    np = pytest.importorskip("numpy")
    args = _arguments(row)
    rounded = [arg if isinstance(arg, friction.Method) else np.float32(arg) for arg in args]
    name = row["function"]
    if getattr(friction, name)(*rounded) != getattr(friction, name + "_f32")(*rounded):
        pytest.fail(f"f32 dispatch differs: {name}")


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
def test_each_large_integer(row: dict[str, str]) -> None:
    """Given a lossy integer in each real argument, then reject it before rounding."""
    args = _arguments(row)
    for position, arg in enumerate(args):
        if isinstance(arg, friction.Method):
            continue
        bad: list[float | friction.Method | Fraction] = args.copy()
        bad[position] = 2**53 + 1
        with pytest.raises(friction.InvalidInputError):
            getattr(friction, row["function"])(*bad)
        bad[position] = Fraction(2**53 + 1)
        with pytest.raises(friction.InvalidInputError):
            getattr(friction, row["function"])(*bad)


def test_zero_denominator() -> None:
    """Given a zero denominator, when making an input ratio, then reject it."""
    with pytest.raises(ZeroDivisionError):
        friction.laminar(Fraction(1, 0))


def test_f32_range() -> None:
    """Given a value above f32 range, when called explicitly, then reject infinity."""
    with pytest.raises(friction.InvalidInputError):
        friction.laminar_f32(2.0**128)


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
def test_each_integer_example(row: dict[str, str]) -> None:
    """Given integer versions of each example, then match plain values or errors."""
    args = [int(value) for value in _arguments(row)]
    name = row["function"]
    if name == "friction_factor_with":
        args[0] = friction.Method.COLEBROOK
    plain = inspect.unwrap(getattr(friction, name))
    converted = [value if isinstance(value, friction.Method) else float(value) for value in args]
    try:
        expected = plain(*converted)
    except friction.FrictionError as error:
        with pytest.raises(type(error)):
            getattr(friction, name)(*args)
    else:
        if getattr(friction, name)(*args) != expected:
            pytest.fail(f"Integer differs from plain: {name}")


def test_no_numpy_import() -> None:
    """Given a fresh process, when using the package, then NumPy stays unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; import pyrmathfluidfriction as f; "
                "f.laminar(128); print('numpy' in sys.modules)"
            ),
        ],
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    if result.stdout != "False\n":
        pytest.fail("The package imported numpy")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_bool_all_forms(suffix: str) -> None:
    """Given a bool, then both existing number-form names refuse it."""
    with pytest.raises(TypeError):
        getattr(friction, "laminar" + suffix)(re=True)


def test_mixed_types_and_exact_integer_boundary() -> None:
    """Given mixed real types, then use plain bits and check integer conversion."""
    np = pytest.importorskip("numpy")
    plain = inspect.unwrap(friction.colebrook)
    if friction.colebrook(100000, 0.0001).hex() != plain(100000.0, 0.0001).hex():
        pytest.fail("Mixed integer call changed plain bits")
    if (
        friction.colebrook(np.float32(100000), Fraction(1, 10000)).hex()
        != plain(
            100000.0,
            0.0001,
        ).hex()
    ):
        pytest.fail("Mixed float32/ratio call did not use plain bits")
    for integer in (2**53, 2**53 + 2, 2**100):
        if (
            friction.laminar(integer).hex()
            != inspect.unwrap(friction.laminar)(float(integer)).hex()
        ):
            pytest.fail("An exactly representable integer was rounded incorrectly")
    with pytest.raises(friction.InvalidInputError):
        friction.laminar(2**1024)


def test_dispatch_reaches_selected_backend(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a backend spy, when a plain package call runs, then that backend runs."""
    called = []

    def plain(re: float) -> float:
        """Record the input delivered to the selected backend."""
        called.append(re)
        return re

    wrapper = _wrap(plain, None, ("re",), ratio=True)
    monkeypatch.setattr(friction, "laminar", wrapper)
    friction.laminar(128.0)
    if called != [128.0]:
        pytest.fail("The selected backend did not receive the plain call")
