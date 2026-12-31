# Python

> **Scope.** PLAN.md (scope of release 0.1) lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; PLAN.md is unchanged. Inputs are dimensionless (`re`, `ed = roughness / diameter`). For `f32` each item rounds separately: expect a relative error of a few `f32::EPSILON`, and large `re` or `ed` can overflow or underflow, which the core reports as an error.

## Install

Install the package:

```sh
pip install pyrmathfluidfriction
```

The wheel needs Python 3.11 or newer. It has no runtime dependency.
It contains the compiled pyo3 module `pyrmathfluidfriction._native_pyo3`.
The wheel platforms are Linux x86_64, Linux aarch64, macOS x86_64, macOS arm64 and Windows AMD64.

Then import the package:

```python
import pyrmathfluidfriction
```

The ctypes layer alone needs Python 3.10 or newer and a compatible shared C library.

If the registry does not have this version, build it from the source.

### Build from source

You need Rust, Cargo and maturin 1.16 or newer, but older than 2.
Run these commands from the repository root.

Build the wheel:

```sh
(cd python && maturin build --locked --release -o ../wheelhouse)
```

Install the wheel:

```sh
pip install wheelhouse/*.whl
```

## Status

| Part | Work | Status |
|---|---|---|
| 1 | ctypes package, loader, errors and typing | done |
| 2 | Every public scalar function in f64 and f32 | done |
| 3 | Fixture replay with equal bits | done |
| 4 | Threads, checked example and documentation | done |

The wheel `pyrmathfluidfriction` is built with maturin from `python/pyproject.toml` and holds the compiled pyo3 module `pyrmathfluidfriction._native_pyo3`; `import pyrmathfluidfriction` uses that module when it is present. The functions, parameter names, error classes and error messages are the same as in the ctypes layer (the pyo3 module raises the classes of `pyrmathfluidfriction._errors`). The ctypes layer remains in the package for a self-built C library: in a source checkout without the compiled module, the package loads the C library given by `RICEMATH_FLUID_FRICTION_LIB` or built in `target/release/`.

## Why ctypes

There is a ctypes binding and a pyo3 package. The ctypes binding
is pure Python over the [C library](c-api.md), using only the Python standard
library. Users need no compiler when a compatible shared library is supplied;
building that library from source requires Rust and Cargo. Calculations run in
the Rust core through the C boundary.

## Setup

From the repository root, build the shared C library:

```sh
cargo build --release -p ricemath-fluid-friction-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes `pyrmathfluidfriction` importable. The loader tries, in
order, `RICEMATH_FLUID_FRICTION_LIB`, the `_lib/` folder next to `_native.py`
(installed wheel), and the repository's `target/release/` for the platform library:
`libricemath_fluid_friction_capi.so` on Linux,
`libricemath_fluid_friction_capi.dylib` on macOS, or
`ricemath_fluid_friction_capi.dll` on Windows. To select another build, set
`RICEMATH_FLUID_FRICTION_LIB` before importing:

```sh
PYTHONPATH=python RICEMATH_FLUID_FRICTION_LIB=/path/to/libricemath_fluid_friction_capi.so python3 python/examples/example.py
```

The override selects the native library; the Python package must still be on
the Python import path. A missing or unloadable library raises
`LibraryNotFoundError` that names all three places.

## API

```python
import pyrmathfluidfriction as friction
fd = friction.colebrook(1e5, 1e-4)
fd32 = friction.colebrook_f32(1e5, 1e-4)
```

All 42 value functions return Python `float` values. Unsuffixed calls calculate
in f64; `_f32` calls round inputs to f32 and return the exact f32 result as a
Python float. The method number stays an integer in either precision. C names
below take the listed inputs followed by an output pointer; Python returns the
value directly or raises an exception.

`re` is Reynolds number and `ed` is relative roughness (roughness / diameter).
Friction factors are dimensionless Darcy factors. Pressure inputs use SI units:
`m` mass flow in kg/s, `rho` density in kg/m³, `mu` viscosity in Pa·s,
`d`, `l` and `roughness` in m, `v` velocity in m/s, and `fd` a Darcy factor.
Pressure results are in Pa.

| Python f64 | Python f32 | Inputs in order | C f64 / C f32 |
|---|---|---|---|
| `rectangular_laminar_product` | `rectangular_laminar_product_f32` | `aspect_ratio` | `rm_friction_rectangular_laminar_product` / `rm_friction_rectangular_laminar_product_f32` |
| `annular_laminar_product` | `annular_laminar_product_f32` | `radius_ratio` | `rm_friction_annular_laminar_product` / `rm_friction_annular_laminar_product_f32` |
| `rectangular_hydraulic_diameter` | `rectangular_hydraulic_diameter_f32` | `width, height` | `rm_friction_rectangular_hydraulic_diameter` / `rm_friction_rectangular_hydraulic_diameter_f32` |
| `annular_hydraulic_diameter` | `annular_hydraulic_diameter_f32` | `inner_radius, outer_radius` | `rm_friction_annular_hydraulic_diameter` / `rm_friction_annular_hydraulic_diameter_f32` |
| `alshul_1952` | `alshul_1952_f32` | `re, ed` | `rm_friction_alshul_1952` / `rm_friction_alshul_1952_f32` |
| `avci_karagoz_2009` | `avci_karagoz_2009_f32` | `re, ed` | `rm_friction_avci_karagoz_2009` / `rm_friction_avci_karagoz_2009_f32` |
| `barr_1981` | `barr_1981_f32` | `re, ed` | `rm_friction_barr_1981` / `rm_friction_barr_1981_f32` |
| `blasius` | `blasius_f32` | `re` | `rm_friction_blasius` / `rm_friction_blasius_f32` |
| `brkic_2011_1` | `brkic_2011_1_f32` | `re, ed` | `rm_friction_brkic_2011_1` / `rm_friction_brkic_2011_1_f32` |
| `brkic_2011_2` | `brkic_2011_2_f32` | `re, ed` | `rm_friction_brkic_2011_2` / `rm_friction_brkic_2011_2_f32` |
| `buzzelli_2008` | `buzzelli_2008_f32` | `re, ed` | `rm_friction_buzzelli_2008` / `rm_friction_buzzelli_2008_f32` |
| `chen_1979` | `chen_1979_f32` | `re, ed` | `rm_friction_chen_1979` / `rm_friction_chen_1979_f32` |
| `churchill_1973` | `churchill_1973_f32` | `re, ed` | `rm_friction_churchill_1973` / `rm_friction_churchill_1973_f32` |
| `churchill_1977` | `churchill_1977_f32` | `re, ed` | `rm_friction_churchill_1977` / `rm_friction_churchill_1977_f32` |
| `clamond` | `clamond_f32` | `re, ed` | `rm_friction_clamond` / `rm_friction_clamond_f32` |
| `colebrook` | `colebrook_f32` | `re, ed` | `rm_friction_colebrook` / `rm_friction_colebrook_f32` |
| `darcy_weisbach` | `darcy_weisbach_f32` | `fd, l, d, rho, v` | `rm_friction_darcy_weisbach` / `rm_friction_darcy_weisbach_f32` |
| `eck_1973` | `eck_1973_f32` | `re, ed` | `rm_friction_eck_1973` / `rm_friction_eck_1973_f32` |
| `fang_2011` | `fang_2011_f32` | `re, ed` | `rm_friction_fang_2011` / `rm_friction_fang_2011_f32` |
| `friction_factor` | `friction_factor_f32` | `re, ed` | `rm_friction_friction_factor` / `rm_friction_friction_factor_f32` |
| `friction_factor_with` | `friction_factor_with_f32` | `method, re, ed` | `rm_friction_friction_factor_with` / `rm_friction_friction_factor_with_f32` |
| `haaland` | `haaland_f32` | `re, ed` | `rm_friction_haaland` / `rm_friction_haaland_f32` |
| `jain_1976` | `jain_1976_f32` | `re, ed` | `rm_friction_jain_1976` / `rm_friction_jain_1976_f32` |
| `laminar` | `laminar_f32` | `re` | `rm_friction_laminar` / `rm_friction_laminar_f32` |
| `manadilli_1997` | `manadilli_1997_f32` | `re, ed` | `rm_friction_manadilli_1997` / `rm_friction_manadilli_1997_f32` |
| `moody` | `moody_f32` | `re, ed` | `rm_friction_moody` / `rm_friction_moody_f32` |
| `one_phase_dp` | `one_phase_dp_f32` | `m, rho, mu, d, roughness, l` | `rm_friction_one_phase_dp` / `rm_friction_one_phase_dp_f32` |
| `pipe_pressure_drop` | `pipe_pressure_drop_f32` | `volume_flow, density, viscosity, diameter, roughness, length, gravity` | `rm_friction_pipe_pressure_drop` / `rm_friction_pipe_pressure_drop_f32` |
| `papaevangelo_2010` | `papaevangelo_2010_f32` | `re, ed` | `rm_friction_papaevangelo_2010` / `rm_friction_papaevangelo_2010_f32` |
| `prandtl_von_karman_nikuradse` | `prandtl_von_karman_nikuradse_f32` | `re` | `rm_friction_prandtl_von_karman_nikuradse` / `rm_friction_prandtl_von_karman_nikuradse_f32` |
| `rao_kumar_2007` | `rao_kumar_2007_f32` | `re, ed` | `rm_friction_rao_kumar_2007` / `rm_friction_rao_kumar_2007_f32` |
| `romeo_2002` | `romeo_2002_f32` | `re, ed` | `rm_friction_romeo_2002` / `rm_friction_romeo_2002_f32` |
| `round_1980` | `round_1980_f32` | `re, ed` | `rm_friction_round_1980` / `rm_friction_round_1980_f32` |
| `serghides_1` | `serghides_1_f32` | `re, ed` | `rm_friction_serghides_1` / `rm_friction_serghides_1_f32` |
| `serghides_2` | `serghides_2_f32` | `re, ed` | `rm_friction_serghides_2` / `rm_friction_serghides_2_f32` |
| `shacham_1980` | `shacham_1980_f32` | `re, ed` | `rm_friction_shacham_1980` / `rm_friction_shacham_1980_f32` |
| `sonnad_goudar_2006` | `sonnad_goudar_2006_f32` | `re, ed` | `rm_friction_sonnad_goudar_2006` / `rm_friction_sonnad_goudar_2006_f32` |
| `swamee_jain_1976` | `swamee_jain_1976_f32` | `re, ed` | `rm_friction_swamee_jain_1976` / `rm_friction_swamee_jain_1976_f32` |
| `tsal_1989` | `tsal_1989_f32` | `re, ed` | `rm_friction_tsal_1989` / `rm_friction_tsal_1989_f32` |
| `von_karman` | `von_karman_f32` | `ed` | `rm_friction_von_karman` / `rm_friction_von_karman_f32` |
| `wood_1966` | `wood_1966_f32` | `re, ed` | `rm_friction_wood_1966` / `rm_friction_wood_1966_f32` |
| `zigrang_sylvester_1` | `zigrang_sylvester_1_f32` | `re, ed` | `rm_friction_zigrang_sylvester_1` / `rm_friction_zigrang_sylvester_1_f32` |
| `zigrang_sylvester_2` | `zigrang_sylvester_2_f32` | `re, ed` | `rm_friction_zigrang_sylvester_2` / `rm_friction_zigrang_sylvester_2_f32` |

`re` must be finite and positive, and `ed` finite and nonnegative. Pressure
parameters must be finite and positive, except `v` and `roughness` may be zero.
Zero velocity produces `NoValueError`. Named correlations evaluate their own
formulas; see the [specs](../spec/) for stated ranges. Outside those ranges a
formula may still return a value. `von_karman(0)` produces `NoValueError`.
Both dispatchers use laminar flow below `re = 2040`; otherwise `friction_factor`
uses Clamond and `friction_factor_with` uses its selected method.

| Other public name | Meaning / C counterpart |
|---|---|
| `PipePressureDrop` | Frozen dataclass: the record of `pipe_pressure_drop` (`velocity`, `reynolds`, `relative_roughness`, `regime`, `friction_factor`, `pressure_drop`, `head_loss`, `pressure_gradient`, `pumping_power`). |
| `Method` | `IntEnum` with 34 stable method IDs, 0 through 33; member names are uppercase correlation names such as `Method.COLEBROOK`. Iterate with `for method in Method`. Corresponds to the C method constants and method helpers. |
| `LAMINAR_TRANSITION_PIPE` | `2040.0`, from `rm_friction_laminar_transition_pipe`. |
| `__version__` | Core version string from `rm_friction_version`. |
| `FrictionError` | Base calculation exception; unexpected native status kinds also use this class. |
| `InvalidInputError` | Invalid domain input; also a `ValueError`; native kind 1. |
| `NoValueError` | No finite positive physical result; also an `ArithmeticError`; native kind 2. |
| `UnknownMethodError` | Unsupported method integer; also a `ValueError`; native kind 6. |
| `BadStdDevError` | An uncertain input has a negative, infinite or NaN `std_dev`; also a `ValueError`; native kind 7; `input` names the argument. |
| `BadCorrelationError` | The correlation matrix is invalid; also a `ValueError`; native kind 8. |
| `UnavailableError` | The uncertainty of the output is unavailable (a jump near a formula seam); also an `ArithmeticError`; native kind 9. |
| `NearLimitWarning` | A `UserWarning`: an input is within two standard deviations of a limit or seam; the text names the input. |
| `LibraryNotFoundError` | Import-time loader failure; an `OSError`. |

Calculation exceptions have `status` (the complete native integer), `code`
(the native kind name, such as `invalid_input`) and `input` (the Python parameter
name, or `None` when the status has no known input position). The loader error
is separate and has no calculation status attributes. The low byte of `status`
is its kind. For invalid input, the higher bytes encode position plus one:
`(status >> 8) - 1` recovers the zero-based position, or -1 when unknown.
For example, `colebrook(-1.0, 1e-4)` raises `InvalidInputError` with
`status=257`, `code='invalid_input'` and `input='re'`.

### Uncertain inputs

In the ctypes layer, an argument that the numeric path rejects is checked for numeric `nominal`
and `std_dev` attributes (no measured-number package is imported or needed). Plain numbers and
such objects may be mixed in any position. The call uses the C `_propagate` function with the
inputs in their original order. When every uncertain object has a `correlation(other)` or
`covariance(other)` method, the correlation matrix is passed to C; a repeated object has
correlation 1; otherwise the inputs are independent. The result is
`value + sum(g[i] * (x[i] - x[i].nominal))`, built with the caller's operators. Batch arrays and the
`*_laminar_product` functions take plain numbers only and raise `TypeError` for an uncertain element.

### Laminar ducts

Call `rectangular_laminar_product(0.5)` or `annular_laminar_product(0.5)`
to obtain dimensionless Darcy factor times Reynolds number. Divide by Reynolds
number based on hydraulic diameter for the Darcy factor. The rectangle ratio
is shorter/longer side in [0, 1]; zero means parallel plates. The annular ratio
is inner/outer radius in [0, 1); zero means a round pipe.

Call `rectangular_hydraulic_diameter(0.1, 0.2)` or
`annular_hydraulic_diameter(0.05, 0.1)` to obtain hydraulic diameter in the
common length unit of the inputs. Rectangle sides must be finite and positive.
Annular radii must be finite with 0 <= inner < outer. Invalid domains raise
`InvalidInputError`; a nonfinite or nonpositive computed diameter raises
`NoValueError`. The `_f32` forms follow each plain call and use f32 precision.

```python
import pyrmathfluidfriction as friction

print(f"{friction.rectangular_laminar_product(0.5):.6f}")
print(f"{friction.annular_laminar_product(0.5):.6f}")
print(f"{friction.rectangular_hydraulic_diameter(0.1, 0.2):.6f} m")
print(f"{friction.annular_hydraulic_diameter(0.05, 0.1):.6f} m")
```

<!-- expected output of laminar duct example -->
```text
62.192225
95.250161
0.133333 m
0.100000 m
```

The individual calls also appear in
[the Python package page](../python/README.md#functions).

## Measured inputs side by side

The sections above describe plain calls. This section shows both call forms under the same function name and argument order. Plain calls do not change: they return the same `float` bits and import no measured-number package.

| Plain call | Measured call |
| --- | --- |
| `colebrook(1e5, 1e-4)` | `colebrook(re, ed)`, with `re` and `ed` measured |
| `colebrook(1e5, 1e-4)` | `colebrook(re, 1e-4)`, with only `re` measured |
| returns a `float` | returns the same nominal value with a `std_dev` |

Give each measured value in the unit of the plain input. No function here takes a temperature difference. A shared measured object keeps its correlation across calls, so `f(re) - f(re)` has `std_dev` 0 and `colebrook(re, ed) - haaland(re, ed)` follows the combined derivative. An input within two standard deviations of a limit or corner gives the result and a `NearLimitWarning`. A jump near a seam raises `UnavailableError`. A bad `std_dev` raises `BadStdDevError` with `input` set. Every in-scope function of `docs/uncertainty-scope.md` takes both forms in the ctypes layer, except batch arrays and the `*_laminar_product` functions.

## Threads

The C library has no mutable global state; calls may run at the same time on
any threads, as described in [C API rules](c-api.md#rules). `ctypes.CDLL` releases
the Python lock during each native C call. Each Python invocation owns its
output storage and exception. The binding does not serialize calculations.

`python/tests/test_threads.py` compares all 84 functions against serial calls
using `ThreadPoolExecutor(max_workers=8)`. Each function runs four times over
200 grid inputs spanning `re = 1e3` to `1e8` and `ed = 0` to `0.05`, plus invalid
inputs for each parameter. It compares result bits and exception classes,
statuses, codes and input names, and requires the test to finish within 20 s.
This proves repeatability for the tested inputs; it does not promise a speedup.

## Equal bits

`python/tests/test_replay.py` reads native Rust results generated by
`wasm/examples/fixture_results.rs` and replays the fixture calls through Python.
It covers every value function in both precisions, the dispatcher methods,
pressure calls and error statuses. The generator option `--ducts` adds the
laminar duct reference rows and invalid inputs for both precisions. Successful results must have exactly equal
IEEE bits to the Rust core; failures must have the same exception class and
complete status. The gate supplies the generated results file through
`RICEMATH_FLUID_FRICTION_RESULTS`.

This checks that the binding preserves native behavior for fixture inputs.
The independent formula accuracy checks remain the core fixture tests and
[validation report](validation-report.json); equal bits are not an accuracy
bound across the entire domain.

## pyo3 package

The compiled binding lives in `python/pyo3/` and imports as
`pyrmathfluidfriction._native_pyo3`. It has its own `Cargo.lock` and is not in the
Cargo workspace. Build from the repository root with maturin and cached Rust
dependencies:

```sh
maturin build --offline --release -m python/pyo3/Cargo.toml
```

The resulting `cp311-abi3` wheel supports Python 3.11 and newer. Install the
wheel from the build output to import the module. It includes type stubs and
`py.typed`; NumPy is not required.

Scalar functions use the same names, parameters and calculation exception
classes as the ctypes package described above, including the `_f32` variants
and the `Method` constants. Calculation exceptions are the classes of
`pyrmathfluidfriction._errors` and carry `status`, `code` and `input`. The compiled module loads directly from its
wheel and does not use the ctypes library loader.

`friction_factor_batch(re, ed, out_value, out_status)`,
`friction_factor_with_batch(method, re, ed, out_value, out_status)` and
`darcy_weisbach_batch(fd, l, d, rho, v, out_value, out_status)` fill caller-owned
output buffers. Their `_f32` variants have the same parameters. Inputs and
outputs use the Python buffer protocol: contiguous one-dimensional buffers
with format `d` for f64, `f` for f32, and `i` for status integers. All buffers
have the same length; outputs must be writable. Standard-library `array.array`
buffers work, as do NumPy arrays through the buffer protocol. NumPy is not
needed. The Python lock is released during a batch. Each lane receives its
result and status; failed lanes receive NaN and their complete error status.
Incompatible buffers raise `BufferError`; mismatched lengths raise
`LengthMismatchError`, with `expected` and `found` attributes.

`python/pyo3/tests/test_replay.py` replays the same native Rust fixture results
as the ctypes tests, supplied by `RICEMATH_FLUID_FRICTION_RESULTS`. Scalar
calls cover all `F`, `W`, `P` and `Q` lines in f64 and f32, with equal result
bits or matching exception classes and complete statuses. Batch calls replay
every method's `W` lines, the default dispatcher's `F` lines, and the `Q`
pressure lines, requiring equal bits and statuses in every successful lane
and equal statuses in failed lanes. The replay contains 18,810 native lines.

Run `python/pyo3/bench/overhead.py` with both packages importable and the
ctypes shared library built. It reports the median of five repeats at
`re = 1e5`, `ed = 1e-4`. `--quick` uses fewer calls. The first three rows give
nanoseconds per call and the ratio ctypes / pyo3. The final row compares a
pyo3 scalar loop with a 10,000-lane Blasius batch, in nanoseconds per lane;
its ratio is loop / batch. A run without `--quick` measured:

| function | ctypes ns/call | pyo3 ns/call | ratio |
|---|---:|---:|---:|
| colebrook | 1987.830 | 214.984 | 9.246 |
| haaland | 1995.544 | 191.641 | 10.413 |
| friction_factor_with (Blasius) | 2016.052 | 113.416 | 17.776 |
| Blasius batch (ns/lane; loop vs batch) | 211.305 | 9.826 | 21.505 |

Machine: x86_64, Python 3.12.3, x86-64-v3 avx2

The numbers vary per machine and the gate does not compare them.

## Example

Source: [python/examples/example.py](../python/examples/example.py).
It prints Colebrook f64, Haaland f32, every method's friction factor, a pressure
drop and an encoded input error. Run it with the setup command above.
`python/tests/test_example.py`, run by the gate's pytest step, requires its
output to equal this block and the [C example output](c-api.md#example).

<!-- expected output of python/examples/example.py -->
```text
0.0185138660774716
0.0182651
laminar 0.00064
colebrook 0.0185138660775
clamond 0.0185138660775
blasius 0.017792479529
prandtl_von_karman_nikuradse 0.0179897730843
von_karman 0.0119797970833
moody 0.0180918566681
alshul_1952 0.0183829978257
wood_1966 0.0215875705601
churchill_1973 0.0184670869448
eck_1973 0.0177566697349
jain_1976 0.0184365603127
swamee_jain_1976 0.0184524244319
churchill_1977 0.0184626245663
chen_1979 0.0185528175075
round_1980 0.0183147539124
shacham_1980 0.018606412151
barr_1981 0.0184983603278
zigrang_sylvester_1 0.018646892426
zigrang_sylvester_2 0.0185002131236
haaland 0.0182650530148
serghides_1 0.0185135898318
serghides_2 0.0184863775607
tsal_1989 0.0183829978257
manadilli_1997 0.0185696464972
romeo_2002 0.0185302912197
sonnad_goudar_2006 0.0185971269898
rao_kumar_2007 0.011977593346
buzzelli_2008 0.0185139484014
avci_karagoz_2009 0.0185705806107
papaevangelo_2010 0.0185251284215
brkic_2011_1 0.0181245587414
brkic_2011_2 0.0186197454107
fang_2011 0.018481390683
63.434473211 Pa
status=257 kind=invalid_input input=0
```
