# pyrmathfluidfriction wheels

## Platforms

The workflow `.github/workflows/wheels.yml` builds these wheels with maturin.

| Operating system | CPU | Wheel platform tag | Python and ABI tag | Build runner |
|---|---|---|---|---|
| Linux | x86_64 | `manylinux`, `x86_64` | `cp311-abi3` | `ubuntu-24.04` |
| Linux | aarch64 | `manylinux`, `aarch64` | `cp311-abi3` | `ubuntu-24.04-arm` |
| macOS | x86_64 | `macosx`, `x86_64` | `cp311-abi3` | `macos-15-intel` |
| macOS | arm64 | `macosx`, `arm64` | `cp311-abi3` | `macos-15` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` | `windows-2022` |

The workflow and `pyproject.toml` set no minimum glibc version and no minimum macOS version.
maturin selects the version numbers in the platform tag during the build.
The file name of each wheel shows them.
The workflow builds no `musllinux` wheel.

## Content of a wheel

- The compiled pyo3 module `pyrmathfluidfriction._native_pyo3`. It contains the Rust calculation core.
- The Python files of the package, which include the `ctypes` layer.
- The type stubs (`.pyi` files).
- The `py.typed` marker.

A wheel contains no separate C library.
A wheel has no runtime dependency.

## Source distribution

The workflow builds no source distribution.
To use another platform, [build from source](python-install.md#build-from-source).

## Checks before upload

Each build job sets up Python 3.12 with actions/setup-python before it runs pip install.
The macOS runners need this: their python3 refuses pip install.
Each build job installs its wheel.
Then it compares the results of the pyo3 module with the native Rust results for the test fixtures.

## Releases

A tag `py-v<version>` starts the workflow.
The `publish` job checks that the tag agrees with the version in `python/pyproject.toml`.
Then it uploads the wheels with PyPI trusted publishing. It uses no token.
The [release procedure](python-release.md) gives the steps.
