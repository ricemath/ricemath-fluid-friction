#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the gate wheel, verify its ABI, typed contents and Cargo version."""

import tomllib
import zipfile
from email.parser import BytesParser
from pathlib import Path

from test_dispatch import check

ROOT = Path(__file__).resolve().parents[3]


def test_build_metadata() -> None:
    """Given pyproject metadata, then the offline build uses the specified maturin backend."""
    config = tomllib.loads((ROOT / "python/pyo3/pyproject.toml").read_text())
    check(
        config["build-system"]
        == {
            "requires": ["maturin>=1.16,<2"],
            "build-backend": "maturin",
        },
    )
    check(
        config["project"]
        == {
            "name": "ricemath-fluid-friction-pyo3",
            "requires-python": ">=3.11",
            "dynamic": ["version"],
        },
    )


def test_wheel() -> None:
    """When the sole wheel is inspected, then ABI, module, typing and version match."""
    wheels = list((ROOT / "target/pyo3/wheels").glob("*.whl"))
    check(len(wheels) == 1)
    wheel = wheels[0]
    check(wheel.name.split("-")[-3:-1] == ["cp311", "abi3"])
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text())
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        module = "ricemath_fluid_friction_pyo3"
        check(
            any(
                Path(name).name.startswith(module) and name.endswith((".so", ".pyd"))
                for name in names
            ),
        )
        check(
            archive.read(module + "/__init__.pyi")
            == (ROOT / "python/pyo3/ricemath_fluid_friction_pyo3.pyi").read_bytes(),
        )
        check(module + "/py.typed" in names)
        metadata_files = [name for name in names if name.endswith(".dist-info/METADATA")]
        check(len(metadata_files) == 1)
        metadata = BytesParser().parsebytes(archive.read(metadata_files[0]))
        check(metadata["Version"] == manifest["package"]["version"])
        check(metadata["Requires-Python"] == ">=3.11")
        wheel_metadata = next(name for name in names if name.endswith(".dist-info/WHEEL"))
        tags = BytesParser().parsebytes(archive.read(wheel_metadata)).get_all("Tag", [])
        check(bool(tags) and all(tag.startswith("cp311-abi3-") for tag in tags))
