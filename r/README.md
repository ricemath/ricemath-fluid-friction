# fluidfriction for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#vb)

Water, oil and air rub against the wall of a pipe when they flow. This package tells you how strong the rubbing is. It gives you the Darcy friction factor, a number with no unit, and the pressure drop along a round pipe.

## Quick start

`re` is the Reynolds number. `ed` is the roughness divided by the pipe diameter. Both have no unit.

```r
library(ricemathfluidfriction)

fd <- friction_factor(1e5, 1e-4)
cat(sprintf("Darcy friction factor: %.6f\n", fd))
```

The program prints this:

```text
Darcy friction factor: 0.018514
```

Pressure drop uses SI units: mass flow in kg/s, density in kg/m³, viscosity in Pa·s, and diameter, roughness and length in m. The result is in Pa.

```r
dp <- one_phase_dp(0.6, 1000.0, 1e-3, 0.05, 1e-5, 10.0)
cat(sprintf("Pressure drop: %.1f Pa\n", dp))
```

The program prints this:

```text
Pressure drop: 262.0 Pa
```

Each function also has a 32-bit form with the suffix `_f32`, for example `colebrook_f32`. A point outside the limits of a function raises a condition of class `ricemath_invalid_input`. The field `input` names the argument.

## Functions

All functions take plain numbers and return a double: `laminar`, `blasius`, `prandtl_von_karman_nikuradse`, `von_karman`, `colebrook`, `clamond`, `moody`, `alshul_1952`, `wood_1966`, `churchill_1973`, `eck_1973`, `jain_1976`, `swamee_jain_1976`, `churchill_1977`, `chen_1979`, `round_1980`, `shacham_1980`, `barr_1981`, `zigrang_sylvester_1`, `zigrang_sylvester_2`, `haaland`, `serghides_1`, `serghides_2`, `tsal_1989`, `manadilli_1997`, `romeo_2002`, `sonnad_goudar_2006`, `rao_kumar_2007`, `buzzelli_2008`, `avci_karagoz_2009`, `papaevangelo_2010`, `brkic_2011_1`, `brkic_2011_2`, `fang_2011`, `friction_factor`, `friction_factor_with`, `darcy_weisbach`, `one_phase_dp`, `rectangular_laminar_product`, `annular_laminar_product`, `rectangular_hydraulic_diameter` and `annular_hydraulic_diameter`.

## Measured inputs

A call with plain numbers and a call with measured numbers use the same function name and the same argument order. Plain calls do not change: they give the same double, with the same bits, as before.

A measured number is an S3 object of class `errors`. Its value is the number, and `attr(x, "errors")` is its standard deviation, in the same unit as the value. Plain numbers and measured numbers may be mixed in any position. No other package is loaded.

| Plain call | Measured call |
| --- | --- |
| `colebrook(1e5, 1e-4)` | `colebrook(re, ed)`, with `re` and `ed` of class `errors` |
| `colebrook(1e5, 1e-4)` | `colebrook(re, 1e-4)`, with only `re` measured |
| returns a double | returns the same value, with a propagated standard deviation |

Rules for measured inputs:

- Give each measured value in the unit of the plain input. No function of this package takes a temperature difference; inputs are lengths, flows, densities, viscosities or numbers with no unit.
- The result is built with the operators of the class. A result such as `colebrook(re, ed) - haaland(re, ed)` keeps the shared dependence on `re`, so its standard deviation is that of the combined derivative and not that of independent values. The same object used twice is fully correlated: `f(re) - f(re)` has a standard deviation of 0.
- If the class has a `covariance(x, y)` method, the correlation of different inputs is used.
- A bad standard deviation (negative, infinite or NaN) raises `ricemath_bad_std_dev`. A bad nominal value raises `ricemath_invalid_input`. Both name the input in the field `input`.
- An input whose interval of two standard deviations leaves its limit, or lies near a corner of the formula, gives the result and a warning of class `ricemath_near_limit`.
- A jump near a seam of a formula makes the standard deviation unavailable. The call raises `ricemath_unavailable`.
- The `*_laminar_product` functions and measured arrays are not accepted: they raise `ricemath_type_error`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
