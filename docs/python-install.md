# Install pyrmathfluidfriction

## Requirements

The package needs Python 3.11 or newer (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3`. One wheel serves Python 3.11 and all newer versions on its platform.
The package has no runtime dependency.
The [wheel notes](python-wheels.md) list the platforms.

## Install from PyPI

Make a virtual environment. Then install the package in it.

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathfluidfriction
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathfluidfriction
```

## Check the installation

Run this Python code:

```python
import pyrmathfluidfriction as friction

print(f"{friction.friction_factor(1e5, 1e-4):.6f}")
```

The code prints `0.018514`.

## Build from source

Use this procedure when no wheel matches your platform.
The release workflow builds no source distribution, so you need a copy of the repository.

1. Get the [repository](https://github.com/ricemath/ricemath-fluid-friction).
2. Install Rust 1.100.1, the version in `rust-toolchain.toml`.
3. Install maturin with `pip install "maturin>=1.16,<2"`.
4. Go to the repository root.
5. Build the wheel with the command below.
6. Install the wheel with `pip install target/wheels/*.whl`.

This is the build command of the repository checks (`tools/gate.sh`):

```sh
(cd python && CARGO_TARGET_DIR="$OLDPWD/target/pyo3" maturin build --offline --locked --release -j 2 -i python3 -o "$OLDPWD/target/wheels")
```

The option `--offline` uses only the crates that Cargo already has.
Remove this option for your first build.

## Use a self-built C library

A source checkout has no compiled pyo3 module.
In this case, the package loads the C library with `ctypes`.

1. Build the library with `cargo build --release -p ricemath-fluid-friction-capi`.
2. Set `RICEMATH_FLUID_FRICTION_LIB` to the full path of the library file.
3. Add the `python` folder of the repository to `PYTHONPATH`.

The library file is in `target/release/`. Its name depends on the system:

- Linux: `libricemath_fluid_friction_capi.so`
- macOS: `libricemath_fluid_friction_capi.dylib`
- Windows: `ricemath_fluid_friction_capi.dll`

If you do not set the variable, the package looks for a library in its `_lib` folder.
Then it looks in `target/release/` of the repository.
The package does not read the variable when the pyo3 module is present.

## Error: library not found

The import raises `LibraryNotFoundError`, a subclass of `OSError`, when it cannot load the library.
The message has this form:

```text
Cannot load RICEMATH_FLUID_FRICTION_LIB=<value>; installed wheel library: <path>; repository library: <path>; selected: <path>
```

## Uninstall

```sh
pip uninstall pyrmathfluidfriction
```
