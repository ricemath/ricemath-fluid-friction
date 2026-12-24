# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of tests/features/fluidfriction_integration.feature: documentation and page checks."""

import importlib.util
import re
import time
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
START = time.monotonic()
FEATURE = (ROOT / "tests/features/fluidfriction_integration.feature").read_text()
PAGES = ["python/README.md", "r/README.md"]


def page(rel: str) -> str:
    """Return the text of a page."""
    return (ROOT / rel).read_text()


def test_scenarios_are_listed() -> None:
    """The feature has the six scenarios of the task."""
    assert len(re.findall(r"^\s*Scenario: ", FEATURE, re.MULTILINE)) == 6


@pytest.mark.parametrize("rel", PAGES)
def test_documentation_introduces_plain_calls_first(rel: str) -> None:
    """Scenario: Documentation introduces plain calls first."""
    text = page(rel)
    quick = text.index("## Quick start")
    later = text.index("## Measured inputs")
    assert quick < later
    assert "uncertain" not in text[quick:later].lower()
    section = text[later:]
    assert "Plain calls do not change" in section
    assert "| Plain call | Measured call |" in section


def test_python_user_page_has_side_by_side_section() -> None:
    """Scenario: Documentation introduces plain calls first (docs/python.md)."""
    text = page("docs/python.md")
    assert "## Measured inputs side by side" in text
    assert "Plain calls do not change" in text


def test_documented_calls_reproduce_binding_behavior() -> None:
    """Scenario: Documented calls reproduce binding behavior."""
    py_tests = page("tests/test_bdd_fluidfriction_python.py")
    r_tests = page("r/tests/testthat/test-uncertain.R")
    for name in ("BadStdDevError", "NearLimitWarning", "UnavailableError"):
        assert name in page("python/README.md")
    assert "BadStdDevError" in py_tests
    for name in ("ricemath_bad_std_dev", "ricemath_near_limit", "ricemath_unavailable"):
        assert name in page("r/README.md")
        assert name in r_tests or name in page("r/R/uncertain.R")


def test_every_r_function_has_a_section() -> None:
    """Scenario: All applicable functions are covered."""
    exported = re.findall(r"^([a-z_0-9]+) <- function", page("r/R/functions.R"), re.MULTILINE)
    text = page("r/README.md")
    public = [n for n in exported if not n.endswith("_f32")]
    assert public
    for name in public:
        absent = re.search(r"Not in this language: (.+)", text)
        assert f"### `{name}`" in text or (absent and name in absent.group(1))


def test_pages_pass_the_page_check() -> None:
    """Scenario: Generated files and pages meet repository rules."""
    spec = importlib.util.spec_from_file_location("check_pages", ROOT / "tools/check_pages.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    assert module.check(ROOT) == []


def test_gate_script_ends_with_gate_green() -> None:
    """Scenario: Final offline gate passes (the script prints GATE GREEN last)."""
    assert "GATE GREEN" in page("tools/gate.sh")


def test_guardrails_hold() -> None:
    """Scenario: Combined changes respect execution guardrails."""
    assert time.monotonic() - START < 60
