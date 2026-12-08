#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay native Rust fixture results through every Python value function."""

import runpy
from array import array
from pathlib import Path

import pytest
from pyrmathfluidfriction import _native_pyo3 as friction  # pyright: ignore[reportMissingModuleSource]

# Load by path because both binding suites have a module named test_replay.
_reference = runpy.run_path(str(Path(__file__).resolve().parents[2] / "tests/test_replay.py"))
Row = _reference["Row"]
FORMATS = _reference["FORMATS"]
FIELD_COUNTS = _reference["FIELD_COUNTS"]
check = _reference["check"]
from_bits = _reference["from_bits"]
to_bits = _reference["to_bits"]
load_replay_results = _reference["load_replay_results"]
ERROR_TYPES = {
    1: friction.InvalidInputError,
    2: friction.NoValueError,
    6: friction.UnknownMethodError,
}


@pytest.fixture(scope="module")
def replay_results() -> tuple[list[Row], int]:
    """Read the gate's native results exactly once per module."""
    rows, end = load_replay_results()
    check(len(rows) == end and end > 0, f"END count {end}, replay calls {len(rows)}")
    for precision in FORMATS:
        check(
            {row.kind for row in rows if row.precision == precision} == set(FIELD_COUNTS),
            f"{precision}: missing call kinds",
        )
    return rows, end


def test_fixture_lines_pyo3(
    replay_results: tuple[list[Row], int],
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    """Given native calls, when replayed, then result bits and full statuses match."""
    for missing in (False, True):
        with monkeypatch.context() as patch:
            _reference["test_results_variable_is_required"](patch, tmp_path, missing=missing)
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
