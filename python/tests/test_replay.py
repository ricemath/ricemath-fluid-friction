#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay native Rust fixture results through every Python value function."""

import inspect
import os
import re
import struct
from pathlib import Path
from typing import NamedTuple

import pyrmathfluidfriction as friction
import pytest

RESULTS_VARIABLE = "RICEMATH_FLUID_FRICTION_RESULTS"
FORMATS = {"f64": ">d", "f32": ">f"}
END_FIELDS = 2
DUCT_FUNCTION_COUNT = 4
FIELD_COUNTS = {"F": 7, "W": 7, "P": 10, "Q": 9, "U": 8}
ERROR_TYPES = {
    1: friction.InvalidInputError,
    2: friction.NoValueError,
    6: friction.UnknownMethodError,
}


# A record result has no single-value replay line; test_whole_task.py compares its bits.
RECORD_FUNCTIONS = {"pipe_pressure_drop", "pipe_pressure_drop_f32"}


class Row(NamedTuple):
    """One validated replay call and its original line number."""

    line: int
    kind: str
    precision: str
    name: str
    inputs: tuple[str, ...]
    status: int
    bits: str


def check(condition: object, message: str) -> None:
    """Report an observable failure with the replay context."""
    if not condition:
        pytest.fail(message)


def from_bits(pattern: str, precision: str) -> float:
    """Decode a complete hexadecimal IEEE value in the requested precision."""
    width = 16 if precision == "f64" else 8
    check(re.fullmatch(f"[0-9a-f]{{{width}}}", pattern), f"Invalid {precision} bits: {pattern}")
    return struct.unpack(FORMATS[precision], bytes.fromhex(pattern))[0]


def to_bits(value: float, precision: str) -> str:
    """Encode a Python result at the native call's precision."""
    return struct.pack(FORMATS[precision], value).hex()


def load_replay_results() -> tuple[list[Row], int]:
    """Require and read the gate's native results."""
    filename = os.environ.get(RESULTS_VARIABLE)
    if not filename:
        pytest.fail(f"{RESULTS_VARIABLE} must name the native replay results file")
    try:
        lines = Path(filename).read_text(encoding="ascii").splitlines()
    except OSError as error:
        pytest.fail(f"{RESULTS_VARIABLE}: {error}")
    rows: list[Row] = []
    end = None
    for number, line in enumerate(lines, 1):
        fields = line.split("\t")
        context = f"line {number}: {line}"
        check(end is None, f"{context}: data after END")
        if fields[0] == "END":
            check(len(fields) == END_FIELDS and fields[1].isdigit(), f"{context}: invalid END")
            end = int(fields[1])
            continue
        kind = fields[0]
        check(kind in FIELD_COUNTS, f"{context}: unknown kind")
        check(len(fields) == FIELD_COUNTS[kind], f"{context}: field count")
        precision = fields[1]
        check(precision in FORMATS, f"{context}: unknown precision")
        if kind == "U":
            for index in (3, 4, 7):
                for pattern in fields[index].split(","):
                    from_bits(pattern, precision)
            from_bits(fields[5], precision)
            from_bits(fields[6], precision)
            rows.append(Row(number, kind, precision, fields[2], tuple(fields[3:]), 0, fields[5]))
            continue
        name = {"P": "one_phase_dp", "Q": "darcy_weisbach"}.get(kind, fields[2])
        inputs = tuple(fields[2 if kind in {"P", "Q"} else 3 : -2])
        check(kind == "F" or "-" not in inputs, f"{context}: missing input")
        for pattern in inputs:
            if pattern != "-":
                from_bits(pattern, precision)
        check(fields[-2].isdigit(), f"{context}: invalid status")
        status = int(fields[-2])
        if status == 0:
            from_bits(fields[-1], precision)
        else:
            check(fields[-1] == "-", f"{context}: error value must be '-'")
        rows.append(Row(number, kind, precision, name, inputs, status, fields[-1]))
    if end is None:
        pytest.fail("Native replay results have no END count")
    return rows, end


@pytest.fixture(scope="module")
def replay_results() -> tuple[list[Row], int]:
    """Read the gate's native results exactly once per module."""
    return load_replay_results()


def test_fixture_calls_equal_bits(replay_results: tuple[list[Row], int]) -> None:
    """Given native calls, when replayed, then result bits and full statuses match."""
    rows, _ = replay_results
    differences = []
    for row in rows:
        context = f"line {row.line}: {row.kind} {row.name} {row.precision}"
        suffix = "_f32" if row.precision == "f32" else ""
        if row.kind == "U":
            check_uncertain_row(row)
            continue
        name = "friction_factor_with" if row.kind == "W" else row.name
        args = [from_bits(pattern, row.precision) for pattern in row.inputs if pattern != "-"]
        if row.kind == "W":
            args.insert(0, friction.Method[row.name.upper()])
        try:
            value = getattr(friction, name + suffix)(*args)
        except friction.FrictionError as error:
            expected_type = ERROR_TYPES.get(row.status & 255, friction.FrictionError)
            if row.status == 0 or type(error) is not expected_type or error.status != row.status:
                differences.append(
                    f"{context}: expected status {row.status}, bits {row.bits}; "
                    f"actual {type(error).__name__}, status {error.status}, bits -",
                )
        else:
            actual = to_bits(value, row.precision)
            if row.status != 0 or actual != row.bits:
                differences.append(
                    f"{context}: expected status {row.status}, bits {row.bits}; "
                    f"actual status 0, bits {actual}",
                )
    check(
        not differences,
        f"{len(differences)} replay differences:\n" + "\n".join(differences[:10]),
    )


def test_every_function_is_replayed(replay_results: tuple[list[Row], int]) -> None:
    """Given replay rows, when counted, then every exported value function is covered."""
    rows, end = replay_results
    check(len(rows) == end and end > 0, f"END count {end}, replay calls {len(rows)}")
    seen = {
        ("friction_factor_with" if row.kind == "W" else row.name.split("@")[0].removesuffix("_u"))
        + ("_f32" if row.precision == "f32" else "")
        for row in rows
    }
    exports = {
        name for name in vars(friction)["__all__"] if inspect.isroutine(getattr(friction, name))
    } - RECORD_FUNCTIONS
    check(seen == exports, f"Missing functions: {exports - seen}; unexpected: {seen - exports}")
    for precision in FORMATS:
        kinds = {row.kind for row in rows if row.precision == precision}
        check(kinds == set(FIELD_COUNTS), f"{precision}: missing call kinds")


@pytest.mark.parametrize("missing", [False, True], ids=["unset", "missing-file"])
def test_results_variable_is_required(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    *,
    missing: bool,
) -> None:
    """Given absent replay input, when the fixture loads, then it fails naming the variable."""
    if missing:
        monkeypatch.setenv(RESULTS_VARIABLE, str(tmp_path / "missing.tsv"))
    else:
        monkeypatch.delenv(RESULTS_VARIABLE, raising=False)
    with pytest.raises(pytest.fail.Exception, match=RESULTS_VARIABLE):
        load_replay_results()


@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_duct_reference_values(precision: str) -> None:
    """Given velocity references, when ducts run, then the Rust oracle tolerance holds."""
    data = (Path(__file__).resolve().parents[2] / "tests/data/duct_laminar.tsv").read_text()
    rules = next(
        line.removeprefix("# O: ") for line in data.splitlines() if line.startswith("# O: ")
    ).split("; ")
    coefficient = float(rules[precision == "f32"].split()[0])
    epsilon = 2 ** (-23 if precision == "f32" else -52)
    seen = set()
    for line in data.splitlines():
        if line.startswith(("#", "function")):
            continue
        name, first, second, expected, _ = line.split("\t")
        args = [float(first), float(second)]
        if precision == "f32":
            try:
                rounded = [struct.unpack(">f", struct.pack(">f", value))[0] for value in args]
            except OverflowError:
                continue
            if args != rounded:
                continue
        if name.endswith("product"):
            args.pop()
        suffix = "_f32" if precision == "f32" else ""
        actual = getattr(friction, name + suffix)(*args)
        check(
            abs(actual - float(expected)) <= coefficient * epsilon * float(expected),
            f"{name}: {line}",
        )
        seen.add(name)
    check(len(seen) == DUCT_FUNCTION_COUNT, f"missing duct oracle functions: {seen}")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args", "parameter"),
    [
        ("rectangular_laminar_product", (1.01,), "aspect_ratio"),
        ("annular_laminar_product", (1.0,), "radius_ratio"),
        ("rectangular_hydraulic_diameter", (0.0, 1.0), "width"),
        ("rectangular_hydraulic_diameter", (1.0, 0.0), "height"),
        ("annular_hydraulic_diameter", (1.0, 1.0), "inner_radius"),
        ("annular_hydraulic_diameter", (0.0, 0.0), "outer_radius"),
    ],
)
def test_duct_domain_errors(
    name: str,
    args: tuple[float, ...],
    parameter: str,
    suffix: str,
) -> None:
    """Given invalid duct geometry, when evaluated, then the named input is rejected."""
    with pytest.raises(friction.InvalidInputError) as caught:
        getattr(friction, name + suffix)(*args)
    check(caught.value.input == parameter, f"{name}: incorrect error input")


def check_uncertain_row(row: Row) -> None:
    """Given fresh uncertain inputs, replay native values and derivatives through Python."""
    from types import SimpleNamespace

    family, _, method = row.name.partition("@")
    name = family.removesuffix("_u") + ("_f32" if row.precision == "f32" else "")
    values, deviations, _, expected_sd, expected_gradient = row.inputs
    xs = [from_bits(v, row.precision) for v in values.split(",")]
    sd = [from_bits(v, row.precision) for v in deviations.split(",")]
    args = [SimpleNamespace(nominal=v, std_dev=s) for v, s in zip(xs, sd, strict=True)]
    if method:
        args.insert(0, friction.Method[method.upper()])
    result = getattr(friction, name)(*args)
    check(to_bits(result.value, row.precision) == row.bits, f"{row.name}: nominal bits")
    check(to_bits(result.std_dev, row.precision) == expected_sd, f"{row.name}: deviation bits")
    check([to_bits(g, row.precision) for g in result.gradient] == expected_gradient.split(","),
          f"{row.name}: gradient bits")
