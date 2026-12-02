#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the public typing contract, metadata, and loader failure."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_fluid_friction as friction

CHECK = TestCase()
ROOT = Path(__file__).resolve().parents[2]


def test_package_contract() -> None:
    """Given exports, when inspected, then stubs and version match."""
    tree = ast.parse((ROOT / "python/ricemath_fluid_friction/__init__.pyi").read_text())
    declarations = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    names = {node.id for node in ast.walk(tree) if isinstance(node, ast.Name)}
    names.update(
        alias.asname or alias.name
        for node in ast.walk(tree)
        if isinstance(node, ast.ImportFrom)
        for alias in node.names
    )
    for name in friction.__all__:
        CHECK.assertIn(name, names | declarations.keys())
        if name in declarations:
            CHECK.assertEqual(
                list(inspect.signature(getattr(friction, name)).parameters),
                [arg.arg for arg in declarations[name].args.args],
            )
    CHECK.assertIn(f'version = "{friction.__version__}"', (ROOT / "Cargo.toml").read_text())
    CHECK.assertEqual(friction.LAMINAR_TRANSITION_PIPE, 2040.0)


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then loading fails clearly."""
    missing = str(tmp_path / "absent.so")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_fluid_friction"],
        env={**os.environ, "RICEMATH_FLUID_FRICTION_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    CHECK.assertNotEqual(result.returncode, 0)
    for text in ("LibraryNotFoundError", missing, "repository library:"):
        CHECK.assertIn(text, result.stderr)
