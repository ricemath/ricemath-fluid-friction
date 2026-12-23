#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the runnable Python example and the documented public API."""

import os
import runpy
import subprocess
import sys
from pathlib import Path

import pyrmathfluidfriction as friction
import pytest
from test_package import ROOT, require


def expected_output(path: Path, source: str) -> str:
    """Extract the first text block after the exact marker, as the C gate does."""
    marker = False
    block = False
    output = []
    for line in path.read_text().splitlines():
        if line == f"<!-- expected output of {source} -->":
            marker = True
            continue
        if marker and line == "```text":
            block = True
            continue
        if block and line == "```":
            break
        if block:
            output.append(line + "\n")
    require(output)
    return "".join(output)


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    expected = expected_output(ROOT / "docs/python.md", "python/examples/example.py")
    require(expected == expected_output(ROOT / "docs/c-api.md", "capi/examples/example.c"))
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        env=os.environ.copy(),
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    require(result.stdout == expected)
    require(not result.stderr)


def test_python_document_covers_public_api() -> None:
    """Given the document, when inspected, then all sections and exports are present."""
    document = (ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        require(f"\n## {section}\n" in document)
    api = document.split("\n## API\n")[1].split("\n## Threads\n")[0]
    for name in vars(friction)["__all__"]:
        require(f"`{name}`" in api)


def test_duct_example_matches_document(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given the duct example, when run, then its output matches the user page."""
    path = ROOT / "docs/python.md"
    section = path.read_text().split("### Laminar ducts\n")[1].split("## Threads\n")[0]
    code = section.split("```python\n")[1].split("```")[0]
    script = tmp_path / "duct_example.py"
    script.write_text(code)
    runpy.run_path(str(script))
    require(capsys.readouterr().out == expected_output(path, "laminar duct example"))
