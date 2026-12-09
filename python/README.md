# pyrmathfluidfriction

This package calculates the Darcy friction factor and the pressure drop in round pipes.
It is for engineers and scientists who model single-phase flow in Python.
It uses laminar flow, Colebrook, Clamond, the Darcy-Weisbach equation and many explicit correlations.
The formulas follow the `fluids` library by Caleb Bell.

## Install

```sh
pip install pyrmathfluidfriction
```

The package needs Python 3.11 or newer.
We build wheels for these platforms:

- Linux x86_64
- Linux aarch64
- macOS x86_64
- macOS arm64
- Windows AMD64

A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/python-notes.md).

## Example

This example calculates a friction factor, a pressure drop and an input error.

```python
import pyrmathfluidfriction as friction

# Reynolds number and relative roughness (roughness / diameter).
fd = friction.friction_factor(1e5, 1e-4)
print(f"Darcy friction factor: {fd:.6f}")

# Mass flow kg/s, density kg/m³, viscosity Pa·s, diameter m, roughness m, length m.
dp = friction.one_phase_dp(0.6, 1000.0, 1e-3, 0.05, 1e-5, 10.0)
print(f"Pressure drop: {dp:.1f} Pa")

try:
    friction.colebrook(-1.0, 1e-4)
except friction.InvalidInputError as error:
    print(f"{error.code}: {error.input}")
```

The example prints this output:

```text
Darcy friction factor: 0.018514
Pressure drop: 262.0 Pa
invalid_input: re
```

## What you can calculate

`re` is the Reynolds number.
`ed` is the roughness divided by the pipe diameter.
Friction factors are dimensionless Darcy factors.
Each function below also has an `_f32` form, for example `colebrook_f32`.

Default and selected methods, with inputs `re, ed`:

- `friction_factor`: laminar flow below `re = 2040`, otherwise Clamond.
- `friction_factor_with`: inputs `method, re, ed`; laminar flow below `re = 2040`, otherwise your method.

Solutions of the Colebrook equation, with inputs `re, ed`:

- `colebrook`, `clamond`

Laminar and smooth-pipe laws, with input `re`:

- `laminar`, `blasius`, `prandtl_von_karman_nikuradse`

Fully rough pipe law, with input `ed`:

- `von_karman`

Explicit correlations, with inputs `re, ed`:

- `alshul_1952`, `moody`, `wood_1966`, `churchill_1973`, `eck_1973`
- `jain_1976`, `swamee_jain_1976`, `churchill_1977`, `chen_1979`, `round_1980`
- `shacham_1980`, `barr_1981`, `zigrang_sylvester_1`, `zigrang_sylvester_2`, `haaland`
- `serghides_1`, `serghides_2`, `tsal_1989`, `manadilli_1997`, `romeo_2002`
- `sonnad_goudar_2006`, `rao_kumar_2007`, `buzzelli_2008`, `avci_karagoz_2009`
- `papaevangelo_2010`, `brkic_2011_1`, `brkic_2011_2`, `fang_2011`

Pressure drop in Pa:

- `darcy_weisbach`: inputs `fd, l, d, rho, v`.
- `one_phase_dp`: inputs `m, rho, mu, d, roughness, l`.

Pressure inputs use SI units:
`m` in kg/s, `rho` in kg/m³, `mu` in Pa·s, `v` in m/s, and `d`, `l` and `roughness` in m.
`fd` is a Darcy factor.

Other names:

- `Method`: the method numbers for `friction_factor_with`, for example `Method.COLEBROOK`.
- `LAMINAR_TRANSITION_PIPE`: the value `2040.0`.
- `__version__`: the version of the calculation core.

## Errors and number types

`re` must be finite and positive.
`ed` must be finite and zero or positive.
Pressure inputs must be finite and positive, but `v` and `roughness` can be zero.
A correlation can return a value outside its stated range.

The package has these exception classes:

- `FrictionError`: the base class for calculation errors.
- `InvalidInputError`: an input is outside its domain. It is also a `ValueError`.
- `NoValueError`: there is no finite positive result. It is also an `ArithmeticError`.
- `UnknownMethodError`: the method number is not known. It is also a `ValueError`.
- `LibraryNotFoundError`: the import cannot load the C library. It is also an `OSError`.

Zero velocity and `von_karman(0)` raise `NoValueError`.
Each calculation error has the attributes `status`, `code` and `input`.

The functions accept `float` and `int` inputs.
Each function that calculates a value returns a Python `float`.
Functions without a suffix calculate in 64-bit precision.
The `_f32` functions round the inputs to 32-bit precision.
They return the exact 32-bit result as a `float`.
With `_f32`, large `re` or `ed` values can overflow or underflow, and this raises an error.

## Accuracy

Tests compare each formula with an `mpmath` reference at 60 digits, and with `fluids`.
The [validation report](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/validation-report.json) has 36 entries for each precision.
It uses 4,484 test rows for 64-bit and 4,482 test rows for 32-bit.
These results apply to the test inputs only. They are not an error limit for all inputs.
The [Python documentation](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/python.md) gives more detail.

## Rust core

The package calls the Rust crate [`ricemath-fluid-friction`](https://crates.io/crates/ricemath-fluid-friction).

## Licence

`MIT OR Apache-2.0`
