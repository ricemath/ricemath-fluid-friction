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
MIN_EXAMPLES = 38


def require(condition: object) -> None:
    """Fail a regression check with an observable assertion failure."""
    if not condition:
        pytest.fail("Readme contract failed")


def test_examples_print_the_documented_output(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given each python block, when run, then it prints the text block after it."""
    pattern = r"```python\n((?:(?!```).)*)```\n\n[^`\n][^\n]*\n\n```text\n(.*?)```"
    blocks = list(re.finditer(pattern, README, re.DOTALL))
    require(len(blocks) >= MIN_EXAMPLES)
    for index, block in enumerate(blocks):
        script = tmp_path / f"readme_example_{index}.py"
        script.write_text(block[1], encoding="utf-8")
        runpy.run_path(str(script))
        require(capsys.readouterr().out == block[2])


def test_every_printing_block_has_an_output() -> None:
    """Given the readme, when read, then each python block that prints has an output block."""
    code = [m for m in re.findall(r"```python\n(.*?)```", README, re.DOTALL) if "print(" in m]
    require(len(code) == len(re.findall(r"```text\n", README)))


def test_each_function_has_a_section() -> None:
    """Given the type stub, when compared, then each function has a complete section."""
    stub = (PYTHON / "pyrmathfluidfriction" / "__init__.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"(?m)^def (\w+)\(", stub) if not n.endswith("_f32")]
    for name in names:
        match = re.search(rf"(?ms)^### `{name}`\n(.*?)(?=^### |^## )", README)
        require(match)
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            require(f"**{label}:**" in match[1])
        require(f"{name}_f32(" in match[1])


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
            "Quick start",
            "Functions",
            "Errors",
            "Number types",
            "Accuracy",
            "Measured inputs",
            "Release notes",
            "Help",
        ],
    )
    require("\npip install pyrmathfluidfriction\n" in README)


def test_links_are_absolute() -> None:
    """Given the readme, when its links are read, then each one is absolute or inside the page."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"(?m)^\[[^\]]+\]:\s*(\S+)", README)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    require(links)
    require(all(link.startswith(("https://", "#")) for link in links))
    require("http://" not in README)


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then it has no text about repository work."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(text not in README.lower())
