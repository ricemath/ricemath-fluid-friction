#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the public typing contract, metadata, and loader failure."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path

import pyrmathfluidfriction as friction
import pytest


def require(condition: object) -> None:
    """Fail a regression check with an observable assertion failure."""
    if not condition:
        pytest.fail("Package contract failed")


ROOT = Path(__file__).resolve().parents[2]


def test_package_contract() -> None:
    """Given exports, when inspected, then stubs and version match."""
    tree = ast.parse((ROOT / "python/pyrmathfluidfriction/__init__.pyi").read_text())
    names = set()
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            names.add(node.name)
            require(
                list(inspect.signature(getattr(friction, node.name)).parameters)
                == [arg.arg for arg in node.args.args],
            )
        elif isinstance(node, ast.AnnAssign):
            names.add(node.target.id)
        elif isinstance(node, ast.ImportFrom):
            names.update(alias.asname or alias.name for alias in node.names)
    require(set(friction.__all__) == names)
    require(f'version = "{friction.__version__}"' in (ROOT / "Cargo.toml").read_text())


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then loading fails clearly."""
    missing = str(tmp_path / "absent.so")
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathfluidfriction"],
        env=os.environ | {"RICEMATH_FLUID_FRICTION_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    require(result.returncode != 0)
    for text in ("LibraryNotFoundError", missing, "repository library:"):
        require(text in result.stderr)
