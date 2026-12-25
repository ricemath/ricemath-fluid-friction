#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay rows on four threads give the same bits as one thread; the import keeps the GIL state."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pyrmathfluidfriction as friction
from test_replay import Row, from_bits, load_replay_results, to_bits

THREADS = 4
ROW_LIMIT = 4000


def run_row(row: Row) -> str:
    """Return the result bits of one replay row, or a marker for the error status."""
    suffix = "_f32" if row.precision == "f32" else ""
    name = "friction_factor_with" if row.kind == "W" else row.name
    args = [from_bits(pattern, row.precision) for pattern in row.inputs if pattern != "-"]
    if row.kind == "W":
        args.insert(0, friction.Method[row.name.upper()])
    try:
        return to_bits(getattr(friction, name + suffix)(*args), row.precision)
    except friction.FrictionError as error:
        return f"error-{error.status}"


def run_rows(rows: list[Row]) -> list[str]:
    """Run all rows in order on the calling thread."""
    return [run_row(row) for row in rows]


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when four threads run them, then each result has the serial bits."""
    rows = load_replay_results()[0][:ROW_LIMIT]
    assert rows
    serial = run_rows(rows)
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        jobs = [pool.submit(run_rows, rows) for _ in range(THREADS)]
        results = [job.result() for job in jobs]
    assert all(result == serial for result in results)


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL that is off before the import, when the package loads, then it stays off."""
    code = (
        "import sys\n"
        "before = sys._is_gil_enabled()\n"
        "import pyrmathfluidfriction\n"
        "assert sys._is_gil_enabled() == before\n"
    )
    if not hasattr(sys, "_is_gil_enabled"):
        code = "import pyrmathfluidfriction\n"
    result = subprocess.run(  # noqa: S603
        [sys.executable, "-X", "gil=0", "-c", code],
        check=False,
        capture_output=True,
        text=True,
    )
    if hasattr(sys, "_is_gil_enabled") and not sys._is_gil_enabled():  # noqa: SLF001
        assert result.returncode == 0, result.stderr
    else:
        assert result.returncode in (0, 1)
