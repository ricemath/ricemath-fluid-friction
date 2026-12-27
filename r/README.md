# fluidfriction for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This package tells you how strong the rubbing is. It gives you the Darcy friction factor, a number with no unit, and the pressure drop along a round pipe.

## Install

You need R, a C compiler and Rust (`cargo`). Run these commands in a shell, in a fresh clone.

```sh
git clone https://github.com/ricemath/ricemath-fluid-friction.git
cd ricemath-fluid-friction
cargo build --release -p ricemath-fluid-friction-capi
RICEMATH_FLUID_FRICTION_LIBDIR="$PWD/target/release" R CMD INSTALL r
```

The package links the static library, so you may delete or move the source folder after the install.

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

### `laminar`

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Call:** `laminar(re)` and `laminar_f32(re)`. Inputs: `re`: Reynolds number, no unit.

### `blasius`

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Call:** `blasius(re)` and `blasius_f32(re)`. Inputs: `re`: Reynolds number, no unit.

### `prandtl_von_karman_nikuradse`

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Call:** `prandtl_von_karman_nikuradse(re)` and `prandtl_von_karman_nikuradse_f32(re)`. Inputs: `re`: Reynolds number, no unit.

### `von_karman`

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Call:** `von_karman(ed)` and `von_karman_f32(ed)`. Inputs: `ed`: roughness divided by diameter, no unit.

### `colebrook`

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Call:** `colebrook(re, ed)` and `colebrook_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `clamond`

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Call:** `clamond(re, ed)` and `clamond_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `moody`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `moody(re, ed)` and `moody_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `alshul_1952`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `alshul_1952(re, ed)` and `alshul_1952_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `wood_1966`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `wood_1966(re, ed)` and `wood_1966_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `churchill_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `churchill_1973(re, ed)` and `churchill_1973_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `eck_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `eck_1973(re, ed)` and `eck_1973_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `jain_1976(re, ed)` and `jain_1976_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `swamee_jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `swamee_jain_1976(re, ed)` and `swamee_jain_1976_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `churchill_1977`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `churchill_1977(re, ed)` and `churchill_1977_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `chen_1979`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `chen_1979(re, ed)` and `chen_1979_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `round_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `round_1980(re, ed)` and `round_1980_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `shacham_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `shacham_1980(re, ed)` and `shacham_1980_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `barr_1981`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `barr_1981(re, ed)` and `barr_1981_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `zigrang_sylvester_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `zigrang_sylvester_1(re, ed)` and `zigrang_sylvester_1_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `zigrang_sylvester_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `zigrang_sylvester_2(re, ed)` and `zigrang_sylvester_2_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `haaland`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `haaland(re, ed)` and `haaland_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `serghides_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `serghides_1(re, ed)` and `serghides_1_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `serghides_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `serghides_2(re, ed)` and `serghides_2_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `tsal_1989`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `tsal_1989(re, ed)` and `tsal_1989_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `manadilli_1997`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `manadilli_1997(re, ed)` and `manadilli_1997_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `romeo_2002`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `romeo_2002(re, ed)` and `romeo_2002_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `sonnad_goudar_2006`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `sonnad_goudar_2006(re, ed)` and `sonnad_goudar_2006_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `rao_kumar_2007`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `rao_kumar_2007(re, ed)` and `rao_kumar_2007_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `buzzelli_2008`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `buzzelli_2008(re, ed)` and `buzzelli_2008_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `avci_karagoz_2009`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `avci_karagoz_2009(re, ed)` and `avci_karagoz_2009_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `papaevangelo_2010`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `papaevangelo_2010(re, ed)` and `papaevangelo_2010_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `brkic_2011_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `brkic_2011_1(re, ed)` and `brkic_2011_1_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `brkic_2011_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `brkic_2011_2(re, ed)` and `brkic_2011_2_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `fang_2011`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `fang_2011(re, ed)` and `fang_2011_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `friction_factor`

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Call:** `friction_factor(re, ed)` and `friction_factor_f32(re, ed)`. Inputs: `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `friction_factor_with`

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**Call:** `friction_factor_with(method, re, ed)` and `friction_factor_with_f32(method, re, ed)`. Inputs: `method`: method name, text; `re`: Reynolds number, no unit; `ed`: roughness divided by diameter, no unit.

### `darcy_weisbach`

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Call:** `darcy_weisbach(fd, l, d, rho, v)` and `darcy_weisbach_f32(fd, l, d, rho, v)`. Inputs: `fd`: Darcy friction factor, no unit; `l`: length, m; `d`: diameter, m; `rho`: density, kg/m³; `v`: velocity, m/s.

### `one_phase_dp`

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**Call:** `one_phase_dp(m, rho, mu, d, roughness, l)` and `one_phase_dp_f32(m, rho, mu, d, roughness, l)`. Inputs: `m`: mass flow, kg/s; `rho`: density, kg/m³; `mu`: dynamic viscosity, Pa·s; `d`: diameter, m; `roughness`: roughness, m; `l`: length, m.

### `rectangular_laminar_product`

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**Call:** `rectangular_laminar_product(aspect_ratio)` and `rectangular_laminar_product_f32(aspect_ratio)`. Inputs: `aspect_ratio`: shorter side divided by longer side, no unit.

### `annular_laminar_product`

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**Call:** `annular_laminar_product(radius_ratio)` and `annular_laminar_product_f32(radius_ratio)`. Inputs: `radius_ratio`: inner radius divided by outer radius, no unit.

### `rectangular_hydraulic_diameter`

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**Call:** `rectangular_hydraulic_diameter(width, height)` and `rectangular_hydraulic_diameter_f32(width, height)`. Inputs: `width`: side, m; `height`: side, m.

### `annular_hydraulic_diameter`

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**Call:** `annular_hydraulic_diameter(inner_radius, outer_radius)` and `annular_hydraulic_diameter_f32(inner_radius, outer_radius)`. Inputs: `inner_radius`: radius, m; `outer_radius`: radius, m.

## Measured inputs

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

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

## Release notes

Newest first. Each item is a change that an R user can see.

- **Unreleased:** measured inputs of class `errors` are accepted by every function, and this page is new. Plain calls do not change.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

The C function `rm_friction_pipe_pressure_drop` has no form in R. It gives a record of several results; the single functions that it joins are in this language.

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
