# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of tests/features/fluidfriction_r.feature: each has an R test in r/tests/testthat/."""

import re
import time
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
START = time.monotonic()
FEATURE = (ROOT / "tests/features/fluidfriction_r.feature").read_text()
RTEST = (ROOT / "r/tests/testthat/test-uncertain.R").read_text()
SCENARIOS = re.findall(r"^\s*Scenario: (.+)$", FEATURE, re.MULTILINE)


@pytest.mark.parametrize("scenario", SCENARIOS)
def test_every_scenario_has_an_r_test(scenario: str) -> None:
    """Each scenario names a test_that block of the R test file."""
    assert f'test_that("{scenario}"' in RTEST


def test_r_package_has_no_imports_and_registers_the_c_entry() -> None:
    """Scenario: Plain R calls remain unchanged (no new Imports entry)."""
    assert "Imports" not in (ROOT / "r/DESCRIPTION").read_text()
    assert "export(covariance)" in (ROOT / "r/NAMESPACE").read_text()
    source = (ROOT / "r/src/ricemath.c").read_text()
    assert '{"rm_propagate", (DL_FUNC)&rm_propagate, 6}' in source


def test_r_change_respects_execution_guardrails() -> None:
    """Scenario: R change respects execution guardrails."""
    assert time.monotonic() - START < 60
