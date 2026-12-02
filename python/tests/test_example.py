#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the runnable Python example and the documented public API."""

import os
import subprocess
import sys
from pathlib import Path

import ricemath_fluid_friction as friction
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
    command = [sys.executable, "python/examples/example.py"]
    result = subprocess.run(
        command,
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
    for name in friction.__all__:
        require(f"`{name}`" in api)
