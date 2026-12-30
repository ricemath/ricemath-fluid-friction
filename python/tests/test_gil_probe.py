#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""The import of the package does not turn the GIL on again."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

from test_package import require

PROBE = Path(__file__).resolve().parent / "gil_probe.py"


def gil_state_ok(before: bool, after: bool, free_threaded: bool) -> bool:
    """Compare the two values: equal with a lock, both False with a free-threaded Python."""
    if free_threaded:
        return before is False and after is False
    return before == after


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state does not change."""
    done = subprocess.run(
        [sys.executable, "-I", str(PROBE)],
        capture_output=True,
        text=True,
        check=True,
        env={**os.environ, "PYTHONPATH": str(PROBE.parent.parent)},
    )
    before, after = json.loads(done.stdout)
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    require(gil_state_ok(before, after, free))


def test_compare_finds_a_wrong_pair() -> None:
    """Given a changed pair, when it is compared, then it is rejected."""
    require(not gil_state_ok(False, True, False))
    require(not gil_state_ok(True, False, False))
    require(not gil_state_ok(True, True, True))
    require(not gil_state_ok(False, True, True))
    require(gil_state_ok(True, True, False))
    require(gil_state_ok(False, False, True))
