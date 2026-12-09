#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the package page: the example, the readme metadata and the text rules."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
MAX_DESCRIPTION = 120


def require(condition: object) -> None:
    """Fail a regression check with an observable assertion failure."""
    if not condition:
        pytest.fail("Readme contract failed")


def test_example_prints_the_documented_output(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given the first Python block, when run, then it prints the block after it."""
    code = re.search(r"```python\n(.*?)```\n", README, re.DOTALL)
    if code is None:
        pytest.fail("No python block")
    output = re.search(r"```text\n(.*?)```", README[code.end() :], re.DOTALL)
    if output is None:
        pytest.fail("No output block")
    script = tmp_path / "readme_example.py"
    script.write_text(code[1], encoding="utf-8")
    runpy.run_path(str(script))
    require(capsys.readouterr().out == output[1])


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the readme and the links."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    require('readme = "README.md"' in text.splitlines())
    require(len(project["description"]) <= MAX_DESCRIPTION)
    require({"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"]))


def test_sections_are_in_order() -> None:
    """Given the readme, when read, then the title and sections are in order."""
    require(README.startswith("# pyrmathfluidfriction\n"))
    require(
        re.findall(r"(?m)^## (.+)$", README)
        == [
            "Install",
            "Example",
            "What you can calculate",
            "Errors and number types",
            "Accuracy",
            "Rust core",
            "Licence",
        ],
    )
    require("\npip install pyrmathfluidfriction\n" in README)


def test_links_are_absolute() -> None:
    """Given the readme, when its links are read, then each one starts with https."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"(?m)^\[[^\]]+\]:\s*(\S+)", README)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    require(links)
    require(all(link.startswith("https://") for link in links))
    require("http://" not in README)


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then it has no text about repository work."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(text not in README.lower())
