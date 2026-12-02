#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay native Rust fixture results through every Python value function."""

import os
import re
import struct
from array import array
from pathlib import Path
from typing import NamedTuple

import pytest
import ricemath_fluid_friction_pyo3 as friction

RESULTS_VARIABLE = "RICEMATH_FLUID_FRICTION_RESULTS"
FORMATS = {"f64": ">d", "f32": ">f"}
END_FIELDS = 2
FIELD_COUNTS = {"F": 7, "W": 7, "P": 10, "Q": 9}
ERROR_TYPES = {
    1: friction.InvalidInputError,
    2: friction.NoValueError,
    6: friction.UnknownMethodError,
}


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
    check(len(rows) == end and end > 0, f"END count {end}, replay calls {len(rows)}")
    for precision in FORMATS:
        check(
            {row.kind for row in rows if row.precision == precision} == set(FIELD_COUNTS),
            f"{precision}: missing call kinds",
        )
    return rows, end


@pytest.fixture(scope="module")
def replay_results() -> tuple[list[Row], int]:
    """Read the gate's native results exactly once per module."""
    return load_replay_results()


def test_fixture_lines_pyo3(replay_results: tuple[list[Row], int]) -> None:
    """Given native calls, when replayed, then result bits and full statuses match."""
    rows, _ = replay_results
    differences = []
    for row in rows:
        context = f"line {row.line}: {row.kind} {row.name} {row.precision}"
        suffix = "_f32" if row.precision == "f32" else ""
        name = "friction_factor_with" if row.kind == "W" else row.name
        args = [from_bits(pattern, row.precision) for pattern in row.inputs if pattern != "-"]
        if row.kind == "W":
            args.insert(0, getattr(friction.Method, row.name.upper()))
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
def test_fixture_lines_batch(replay_results: tuple[list[Row], int], precision: str) -> None:
    """Given fixture lanes, when batched by method, then bits and full statuses match."""
    rows, _ = replay_results
    groups: dict[tuple[str, str], list[Row]] = {}
    for row in rows:
        if row.precision == precision and (
            row.kind in {"W", "Q"} or (row.kind == "F" and row.name == "friction_factor")
        ):
            groups.setdefault((row.kind, row.name), []).append(row)
    methods = {name for kind, name in groups if kind == "W"}
    expected = {name.lower() for name in vars(friction.Method) if name.isupper()}
    check(methods == expected, f"{precision}: missing batch methods {expected - methods}")
    check(
        any(kind == "Q" for kind, _ in groups) and ("F", "friction_factor") in groups,
        f"{precision}: missing default friction or pressure batch",
    )
    differences = []
    for (kind, name), lanes in groups.items():
        code = "d" if precision == "f64" else "f"
        inputs = [
            array(code, (from_bits(row.inputs[column], precision) for row in lanes))
            for column in range(len(lanes[0].inputs))
        ]
        values, statuses = array(code, [0]) * len(lanes), array("i", [0]) * len(lanes)
        function = "friction_factor_with" if kind == "W" else name
        prefix = (getattr(friction.Method, name.upper()),) if kind == "W" else ()
        suffix = "_f32" if precision == "f32" else ""
        getattr(friction, function + "_batch" + suffix)(*prefix, *inputs, values, statuses)
        for row, value, status in zip(lanes, values, statuses, strict=True):
            actual = to_bits(value, precision)
            if status != row.status or (status == 0 and actual != row.bits):
                differences.append(
                    f"line {row.line}: {kind} {name} {precision}: "
                    f"expected status {row.status}, bits {row.bits}; "
                    f"actual status {status}, bits {actual}",
                )
    check(not differences, f"{len(differences)} batch differences:\n" + "\n".join(differences[:10]))
