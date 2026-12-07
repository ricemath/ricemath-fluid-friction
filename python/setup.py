# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: INP001
"""Build the C library with cargo and put it inside a platform wheel."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)
CRATE = "ricemath-fluid-friction-capi"
LIBRARY = {
    "darwin": "libricemath_fluid_friction_capi.dylib",
    "win32": "ricemath_fluid_friction_capi.dll",
}.get(sys.platform, "libricemath_fluid_friction_capi.so")


def built_library() -> Path:
    """Build the C library in the repository root and return its path."""
    home_cargo = Path.home() / ".cargo" / "bin" / "cargo"
    cargo = (
        os.environ.get("CARGO")
        or shutil.which("cargo")
        or (str(home_cargo) if home_cargo.exists() else None)
    )
    if cargo is None:
        message = "cargo is required to build the pyrmfluidfriction C library"
        raise RuntimeError(message)
    command = [cargo, "build", "--release", "--locked", "-p", CRATE]
    subprocess.run(command, cwd=ROOT, check=True)  # noqa: S603
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    triple = os.environ.get("CARGO_BUILD_TARGET")
    release = target / triple / "release" if triple else target / "release"
    return release / LIBRARY


class BuildWithLibrary(build_py):
    """Copy the cargo-built C library into the build copy of the package."""

    def run(self) -> None:
        """Run the normal build, then add `pyrmfluidfriction/_lib/<library>`."""
        super().run()
        library = built_library()
        destination = Path(self.build_lib) / "pyrmfluidfriction" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(library, destination / LIBRARY)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: any Python 3, one platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with native content, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report native content."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    options={
        "build": {"build_base": str(BUILD)},
        "egg_info": {"egg_base": str(BUILD)},
    },
)
