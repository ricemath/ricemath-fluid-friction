#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given an installed wheel, verify its public types, signatures and lockfile."""

import ast
import inspect
import tomllib
from pathlib import Path

import ricemath_fluid_friction_pyo3 as native
from test_dispatch import check

PACKAGE = Path(__file__).resolve().parents[1]


def test_package() -> None:
    """When the wheel loads, then each public name has a complete stub."""
    tree = ast.parse((PACKAGE / "ricemath_fluid_friction_pyo3.pyi").read_text())
    declarations = {
        node.name if isinstance(node, (ast.FunctionDef, ast.ClassDef)) else node.target.id: node
        for node in tree.body
        if isinstance(node, (ast.FunctionDef, ast.ClassDef, ast.AnnAssign))
    }
    for name in dir(native):
        if (name.startswith("_") and name != "__version__") or inspect.ismodule(
            getattr(native, name)
        ):
            continue
        check(name in declarations)
        declaration = declarations[name]
        if isinstance(declaration, ast.FunctionDef):
            check(
                list(inspect.signature(getattr(native, name)).parameters)
                == [arg.arg for arg in declaration.args.args]
            )
        elif name == "Method":
            check(
                {node.target.id for node in declaration.body if isinstance(node, ast.AnnAssign)}
                == {name for name in dir(native.Method) if name.isupper()}
            )
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    check(native.__version__ == native.VERSION == manifest["package"]["version"])


def test_lockfile() -> None:
    """Given the isolated lock, then only the approved registry crates are used."""
    approved = (
        "libm heck libc once_cell portable-atomic proc-macro2 pyo3 pyo3-build-config "
        "pyo3-ffi pyo3-macros pyo3-macros-backend quote syn target-lexicon unicode-ident"
    )
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text())
    check({p["name"] for p in lock["package"] if "source" in p} == set(approved.split()))
