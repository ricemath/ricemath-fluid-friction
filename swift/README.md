# fluidfriction for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe.

The Swift package `RiceMathFluidFriction` calls the C library of this project. Its functions throw an error when an input is not valid. They have a `Double` form and a `Float` form, and most have a form with a standard deviation. The results are `Sendable` structs, so you can use them from many threads.

## Install

- **Platforms:** Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
- **Tools:** `cargo` for the C library and `swift` 6 or later.
- **Build it from the source.** Do these steps in a copy of this repository:
  1. Run `cargo build --release -p ricemath-fluid-friction-capi`. This makes `libricemath_fluid_friction_capi.so` in `target/release/`.
  2. In your own package, add a path dependency on the `swift/` folder of the copy: `.package(path: "../ricemath-fluid-friction/swift")`, and add the product `RiceMathFluidFriction` to your target.
  3. Build and run with `swift run -Xlinker -L<full path of target/release> -Xlinker -rpath -Xlinker <full path of target/release>`.
- The package has no other dependency. It is not on a package index.

## Example

This program asks for a pressure drop and for one friction factor. Then it reads a result with a standard deviation, and it makes an error on purpose.

```swift
import Foundation
import RiceMathFluidFriction

do {
    let dp = try FluidFriction.onePhaseDp(m: 10.0, rho: 1000.0, mu: 1e-5, d: 0.1, roughness: 0.0, l: 1.0)
    print(String(format: "pressure drop: %.4f Pa", dp))
    print(String(format: "colebrook: %.10f", try FluidFriction.colebrook(re: 1e5, ed: 1e-4)))
    let r = try FluidFriction.colebrook(re: Measured(1e5, stdDev: 1e3), ed: Measured(1e-4, stdDev: 1e-5))
    print(String(format: "measured: %.10f +/- %.10f", r.value, r.stdDev))
    print("note: " + (r.note.isEmpty ? "none" : r.note))
    _ = try FluidFriction.colebrook(re: -1.0, ed: 0.0)
} catch let e as FluidFrictionError {
    print("\(e.kind) at input \(e.inputIndex ?? -1) (\(e.kindName))")
}
```

Output:

```text
pressure drop: 63.4345 Pa
colebrook: 0.0185138661
measured: 0.0185138661 +/- 0.0000613794
note: none
invalidInput at input 0 (invalid_input)
```

## How to read an error

When the C library rejects an input or has no value, the call throws a `FluidFrictionError`. It has these fields:

- `kind`: an `ErrorKind`, for example `.invalidInput`, `.noValue`, `.badStdDev` or `.badCorrelation`.
- `inputIndex`: the position of the bad input, counted from 0, or `nil` when no input is named. In the example, `colebrook(re: -1.0, ed: 0.0)` fails at input 0 because `re` must be greater than 0.
- `kindName`: the text name that the C library gives to the status, for example `invalid_input`.
- `detail`: for a call with a standard deviation, a text that names `std_dev`, `correlation` or the bad input, or `nil`.

The process does not stop. Use `do` and `catch` and go on.

## How to read a result with a standard deviation

A call with `Measured` values takes a value and a standard deviation for each input. The standard deviation is 0 or more. Use `Measured(value)` for an exact number. The call gives an `Uncertain` result with these fields:

- `value`: the result for the values that you gave. It is the same number as the plain call gives.
- `stdDev`: the standard deviation of the result.
- `gradient`: how much the result changes for each input. The `Propagate` calls fill it. The `Measured` calls leave it empty.
- `note` and `noteKind`: the note as a text, and its kind. The note `near_limit` means that an input is within 2 standard deviations of the edge of its range. The note is an empty text when there is nothing to report.
- `available`: false when the call has no value for this output. `value` and `stdDev` are then NaN.

The `Propagate` calls take arrays: `x`, `stdDev` and an optional `correlation` matrix with one row after the other. They give the same `Uncertain` result. A bad standard deviation throws an error with kind `.badStdDev`. A correlation matrix that is not valid throws an error with kind `.badCorrelation`.

## Functions

Every function has a `Double` form and a `Float` form. A function that takes several numbers also has a `Measured` form and a `Propagate` form, as the table shows. The `Measured` form is in `Double` only. The table has one line for each function. The forms with a standard deviation share the line of the plain function. Write the arguments with their names, as in the example. This version has no `bulk` call and no `batch` call.

<!-- functions:begin -->

| Function | Forms | Inputs, with units | Result, with unit |
|---|---|---|---|
| `version` | none | none | the version text of the C library, no unit |
| `methodCount` | none | none | the number of methods, no unit |
| `methodName` | none | `method`: one `Method` | the short text name, no unit |
| `laminarTransitionPipe` | none | none | the Reynolds number 2040, no unit |
| `alshul1952` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `annularHydraulicDiameter` | Double, Float, Measured, Propagate | `inner_radius`, `outer_radius` | the result, no unit |
| `annularLaminarProduct` | Double, Float, Measured, Propagate | `radius_ratio` | the result, no unit |
| `avciKaragoz2009` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `barr1981` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `blasius` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit | The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness |
| `brkic20111` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `brkic20112` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `buzzelli2008` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `chen1979` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `churchill1973` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `churchill1977` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `clamond` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `colebrook` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `darcyWeisbach` | Double, Float, Measured, Propagate | `fd`: the Darcy friction factor. No unit; `l`: the pipe length in m; `d`: the inside diameter in m; `rho`: the fluid density in kg/m3; `v`: the mean speed in m/s | The pressure drop in Pa, greater than 0 |
| `eck1973` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `fang2011` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `frictionFactor` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `frictionFactorWith` | Double, Float, Measured, Propagate | `method`: one value of `Method`, for example `Method::Moody`; `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value |
| `haaland` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `jain1976` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `laminar` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `manadilli1997` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `moody` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `onePhaseDp` | Double, Float, Measured, Propagate | `m`: the mass flow in kg/s; `rho`: the fluid density in kg/m3; `mu`: the dynamic viscosity in Pa s; `d`: the inside diameter in m; `roughness`: the wall roughness in m (not divided by the diameter); `l`: the pipe length in m | The pressure drop in Pa, greater than 0 |
| `papaevangelo2010` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `pipePressureDrop` | Double, Float | `volume_flow`: the volume flow in m3/s; `density`: the fluid density in kg/m3; `viscosity`: the dynamic viscosity in Pa s; `diameter`: the inside diameter in m; `roughness`: the absolute wall roughness in m; `length`: the pipe length in m; `gravity`: the gravity in m/s2. The library has no built-in value; give 9.80665 for standard gravity | A record with velocity (m/s), reynolds, relative_roughness, regime (laminar below 2040, else turbulent), friction_factor, pressure_drop (Pa), head_loss (m), pressure_gradient (Pa/m) and pumping_power (W) |
| `prandtlVonKarmanNikuradse` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit | The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness |
| `raoKumar2007` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `rectangularHydraulicDiameter` | Double, Float, Measured, Propagate | `width`, `height` | the result, no unit |
| `rectangularLaminarProduct` | Double, Float, Measured, Propagate | `aspect_ratio` | the result, no unit |
| `romeo2002` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `round1980` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `serghides1` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `serghides2` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `shacham1980` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `sonnadGoudar2006` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `swameeJain1976` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `tsal1989` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `vonKarman` | Double, Float, Measured, Propagate | `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `wood1966` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `zigrangSylvester1` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |
| `zigrangSylvester2` | Double, Float, Measured, Propagate | `re`: the Reynolds number. No unit; `ed`: the relative roughness (roughness divided by diameter). No unit | The Darcy friction factor, a number with no unit, greater than 0 |

### Functions of the C library that this package does not have

| C function | Reason |
|---|---|
| `rm_friction_alshul_1952_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_alshul_1952_i64` | the forms of this language come with its own task |
| `rm_friction_alshul_1952_ratio` | the forms of this language come with its own task |
| `rm_friction_annular_hydraulic_diameter_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_annular_hydraulic_diameter_i64` | the forms of this language come with its own task |
| `rm_friction_annular_hydraulic_diameter_ratio` | the forms of this language come with its own task |
| `rm_friction_annular_laminar_product_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_annular_laminar_product_i64` | the forms of this language come with its own task |
| `rm_friction_annular_laminar_product_ratio` | the forms of this language come with its own task |
| `rm_friction_avci_karagoz_2009_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_avci_karagoz_2009_i64` | the forms of this language come with its own task |
| `rm_friction_avci_karagoz_2009_ratio` | the forms of this language come with its own task |
| `rm_friction_barr_1981_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_barr_1981_i64` | the forms of this language come with its own task |
| `rm_friction_barr_1981_ratio` | the forms of this language come with its own task |
| `rm_friction_blasius_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_blasius_i64` | the forms of this language come with its own task |
| `rm_friction_blasius_ratio` | the forms of this language come with its own task |
| `rm_friction_brkic_2011_1_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_brkic_2011_1_i64` | the forms of this language come with its own task |
| `rm_friction_brkic_2011_1_ratio` | the forms of this language come with its own task |
| `rm_friction_brkic_2011_2_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_brkic_2011_2_i64` | the forms of this language come with its own task |
| `rm_friction_brkic_2011_2_ratio` | the forms of this language come with its own task |
| `rm_friction_buzzelli_2008_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_buzzelli_2008_i64` | the forms of this language come with its own task |
| `rm_friction_buzzelli_2008_ratio` | the forms of this language come with its own task |
| `rm_friction_chen_1979_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_chen_1979_i64` | the forms of this language come with its own task |
| `rm_friction_chen_1979_ratio` | the forms of this language come with its own task |
| `rm_friction_churchill_1973_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_churchill_1973_i64` | the forms of this language come with its own task |
| `rm_friction_churchill_1973_ratio` | the forms of this language come with its own task |
| `rm_friction_churchill_1977_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_churchill_1977_i64` | the forms of this language come with its own task |
| `rm_friction_churchill_1977_ratio` | the forms of this language come with its own task |
| `rm_friction_clamond_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_clamond_i64` | the forms of this language come with its own task |
| `rm_friction_clamond_ratio` | the forms of this language come with its own task |
| `rm_friction_colebrook_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_colebrook_i64` | the forms of this language come with its own task |
| `rm_friction_colebrook_ratio` | the forms of this language come with its own task |
| `rm_friction_darcy_weisbach_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_darcy_weisbach_i64` | the forms of this language come with its own task |
| `rm_friction_darcy_weisbach_ratio` | the forms of this language come with its own task |
| `rm_friction_eck_1973_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_eck_1973_i64` | the forms of this language come with its own task |
| `rm_friction_eck_1973_ratio` | the forms of this language come with its own task |
| `rm_friction_fang_2011_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_fang_2011_i64` | the forms of this language come with its own task |
| `rm_friction_fang_2011_ratio` | the forms of this language come with its own task |
| `rm_friction_friction_factor_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_friction_factor_i64` | the forms of this language come with its own task |
| `rm_friction_friction_factor_ratio` | the forms of this language come with its own task |
| `rm_friction_friction_factor_with_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_friction_factor_with_i64` | the forms of this language come with its own task |
| `rm_friction_friction_factor_with_ratio` | the forms of this language come with its own task |
| `rm_friction_haaland_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_haaland_i64` | the forms of this language come with its own task |
| `rm_friction_haaland_ratio` | the forms of this language come with its own task |
| `rm_friction_jain_1976_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_jain_1976_i64` | the forms of this language come with its own task |
| `rm_friction_jain_1976_ratio` | the forms of this language come with its own task |
| `rm_friction_laminar_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_laminar_i64` | the forms of this language come with its own task |
| `rm_friction_laminar_ratio` | the forms of this language come with its own task |
| `rm_friction_manadilli_1997_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_manadilli_1997_i64` | the forms of this language come with its own task |
| `rm_friction_manadilli_1997_ratio` | the forms of this language come with its own task |
| `rm_friction_moody_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_moody_i64` | the forms of this language come with its own task |
| `rm_friction_moody_ratio` | the forms of this language come with its own task |
| `rm_friction_one_phase_dp_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_one_phase_dp_i64` | the forms of this language come with its own task |
| `rm_friction_one_phase_dp_ratio` | the forms of this language come with its own task |
| `rm_friction_papaevangelo_2010_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_papaevangelo_2010_i64` | the forms of this language come with its own task |
| `rm_friction_papaevangelo_2010_ratio` | the forms of this language come with its own task |
| `rm_friction_pipe_pressure_drop_i64` | the forms of this language come with its own task |
| `rm_friction_pipe_pressure_drop_ratio` | the forms of this language come with its own task |
| `rm_friction_prandtl_von_karman_nikuradse_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_prandtl_von_karman_nikuradse_i64` | the forms of this language come with its own task |
| `rm_friction_prandtl_von_karman_nikuradse_ratio` | the forms of this language come with its own task |
| `rm_friction_rao_kumar_2007_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_rao_kumar_2007_i64` | the forms of this language come with its own task |
| `rm_friction_rao_kumar_2007_ratio` | the forms of this language come with its own task |
| `rm_friction_rectangular_hydraulic_diameter_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_rectangular_hydraulic_diameter_i64` | the forms of this language come with its own task |
| `rm_friction_rectangular_hydraulic_diameter_ratio` | the forms of this language come with its own task |
| `rm_friction_rectangular_laminar_product_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_rectangular_laminar_product_i64` | the forms of this language come with its own task |
| `rm_friction_rectangular_laminar_product_ratio` | the forms of this language come with its own task |
| `rm_friction_romeo_2002_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_romeo_2002_i64` | the forms of this language come with its own task |
| `rm_friction_romeo_2002_ratio` | the forms of this language come with its own task |
| `rm_friction_round_1980_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_round_1980_i64` | the forms of this language come with its own task |
| `rm_friction_round_1980_ratio` | the forms of this language come with its own task |
| `rm_friction_serghides_1_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_serghides_1_i64` | the forms of this language come with its own task |
| `rm_friction_serghides_1_ratio` | the forms of this language come with its own task |
| `rm_friction_serghides_2_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_serghides_2_i64` | the forms of this language come with its own task |
| `rm_friction_serghides_2_ratio` | the forms of this language come with its own task |
| `rm_friction_shacham_1980_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_shacham_1980_i64` | the forms of this language come with its own task |
| `rm_friction_shacham_1980_ratio` | the forms of this language come with its own task |
| `rm_friction_sonnad_goudar_2006_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_sonnad_goudar_2006_i64` | the forms of this language come with its own task |
| `rm_friction_sonnad_goudar_2006_ratio` | the forms of this language come with its own task |
| `rm_friction_swamee_jain_1976_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_swamee_jain_1976_i64` | the forms of this language come with its own task |
| `rm_friction_swamee_jain_1976_ratio` | the forms of this language come with its own task |
| `rm_friction_tsal_1989_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_tsal_1989_i64` | the forms of this language come with its own task |
| `rm_friction_tsal_1989_ratio` | the forms of this language come with its own task |
| `rm_friction_von_karman_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_von_karman_i64` | the forms of this language come with its own task |
| `rm_friction_von_karman_ratio` | the forms of this language come with its own task |
| `rm_friction_wood_1966_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_wood_1966_i64` | the forms of this language come with its own task |
| `rm_friction_wood_1966_ratio` | the forms of this language come with its own task |
| `rm_friction_zigrang_sylvester_1_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_zigrang_sylvester_1_i64` | the forms of this language come with its own task |
| `rm_friction_zigrang_sylvester_1_ratio` | the forms of this language come with its own task |
| `rm_friction_zigrang_sylvester_2_f32_u` | The Measured type holds Double; use the Measured form in Double, or the Propagate call with Float arrays. |
| `rm_friction_zigrang_sylvester_2_i64` | the forms of this language come with its own task |
| `rm_friction_zigrang_sylvester_2_ratio` | the forms of this language come with its own task |

### Each function, with its Swift calls

### rectangular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**Swift:** `FluidFriction.rectangularLaminarProduct`.

### annular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**Swift:** `FluidFriction.annularLaminarProduct`.

### rectangular_hydraulic_diameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**Swift:** `FluidFriction.rectangularHydraulicDiameter`.

### annular_hydraulic_diameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**Swift:** `FluidFriction.annularHydraulicDiameter`.

### laminar

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Swift:** `FluidFriction.laminar`.

### colebrook

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Swift:** `FluidFriction.colebrook`.

### clamond

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Swift:** `FluidFriction.clamond`.

### blasius

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Swift:** `FluidFriction.blasius`.

### prandtl_von_karman_nikuradse

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Swift:** `FluidFriction.prandtlVonKarmanNikuradse`.

### von_karman

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Swift:** `FluidFriction.vonKarman`.

### moody

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.moody`.

### alshul_1952

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.alshul1952`.

### wood_1966

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.wood1966`.

### churchill_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.churchill1973`.

### eck_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.eck1973`.

### jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.jain1976`.

### swamee_jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.swameeJain1976`.

### churchill_1977

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.churchill1977`.

### chen_1979

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.chen1979`.

### round_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.round1980`.

### shacham_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.shacham1980`.

### barr_1981

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.barr1981`.

### zigrang_sylvester_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.zigrangSylvester1`.

### zigrang_sylvester_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.zigrangSylvester2`.

### haaland

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.haaland`.

### serghides_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.serghides1`.

### serghides_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.serghides2`.

### tsal_1989

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.tsal1989`.

### manadilli_1997

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.manadilli1997`.

### romeo_2002

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.romeo2002`.

### sonnad_goudar_2006

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.sonnadGoudar2006`.

### rao_kumar_2007

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.raoKumar2007`.

### buzzelli_2008

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.buzzelli2008`.

### avci_karagoz_2009

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.avciKaragoz2009`.

### papaevangelo_2010

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.papaevangelo2010`.

### brkic_2011_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.brkic20111`.

### brkic_2011_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.brkic20112`.

### fang_2011

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Swift:** `FluidFriction.fang2011`.

### friction_factor

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Swift:** `FluidFriction.frictionFactor`.

### friction_factor_with

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**Swift:** `FluidFriction.frictionFactorWith`.

### darcy_weisbach

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Swift:** `FluidFriction.darcyWeisbach`.

### one_phase_dp

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**Swift:** `FluidFriction.onePhaseDp`.

### pipe_pressure_drop

**In plain words:** Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now.

**Swift:** `FluidFriction.pipePressureDrop`.

### alshul_1952_propagate

**In plain words:** Tells you the same result as [alshul_1952_u](#alshul_1952_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.alshul1952Propagate`.

### alshul_1952_u

**In plain words:** Tells you the same result as [alshul_1952](#alshul_1952), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.alshul1952`.

### barr_1981_propagate

**In plain words:** Tells you the same result as [barr_1981_u](#barr_1981_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.barr1981Propagate`.

### barr_1981_u

**In plain words:** Tells you the same result as [barr_1981](#barr_1981), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.barr1981`.

### buzzelli_2008_propagate

**In plain words:** Tells you the same result as [buzzelli_2008_u](#buzzelli_2008_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.buzzelli2008Propagate`.

### buzzelli_2008_u

**In plain words:** Tells you the same result as [buzzelli_2008](#buzzelli_2008), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.buzzelli2008`.

### chen_1979_propagate

**In plain words:** Tells you the same result as [chen_1979_u](#chen_1979_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.chen1979Propagate`.

### chen_1979_u

**In plain words:** Tells you the same result as [chen_1979](#chen_1979), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.chen1979`.

### churchill_1973_propagate

**In plain words:** Tells you the same result as [churchill_1973_u](#churchill_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.churchill1973Propagate`.

### churchill_1973_u

**In plain words:** Tells you the same result as [churchill_1973](#churchill_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.churchill1973`.

### churchill_1977_propagate

**In plain words:** Tells you the same result as [churchill_1977_u](#churchill_1977_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.churchill1977Propagate`.

### churchill_1977_u

**In plain words:** Tells you the same result as [churchill_1977](#churchill_1977), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.churchill1977`.

### colebrook_propagate

**In plain words:** Tells you the same result as [colebrook_u](#colebrook_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.colebrookPropagate`.

### colebrook_u

**In plain words:** Tells you the same result as [colebrook](#colebrook), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.colebrook`.

### eck_1973_propagate

**In plain words:** Tells you the same result as [eck_1973_u](#eck_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.eck1973Propagate`.

### eck_1973_u

**In plain words:** Tells you the same result as [eck_1973](#eck_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.eck1973`.

### haaland_propagate

**In plain words:** Tells you the same result as [haaland_u](#haaland_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.haalandPropagate`.

### haaland_u

**In plain words:** Tells you the same result as [haaland](#haaland), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.haaland`.

### jain_1976_propagate

**In plain words:** Tells you the same result as [jain_1976_u](#jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.jain1976Propagate`.

### jain_1976_u

**In plain words:** Tells you the same result as [jain_1976](#jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.jain1976`.

### manadilli_1997_propagate

**In plain words:** Tells you the same result as [manadilli_1997_u](#manadilli_1997_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.manadilli1997Propagate`.

### manadilli_1997_u

**In plain words:** Tells you the same result as [manadilli_1997](#manadilli_1997), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.manadilli1997`.

### moody_propagate

**In plain words:** Tells you the same result as [moody_u](#moody_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.moodyPropagate`.

### moody_u

**In plain words:** Tells you the same result as [moody](#moody), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.moody`.

### rao_kumar_2007_propagate

**In plain words:** Tells you the same result as [rao_kumar_2007_u](#rao_kumar_2007_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.raoKumar2007Propagate`.

### rao_kumar_2007_u

**In plain words:** Tells you the same result as [rao_kumar_2007](#rao_kumar_2007), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.raoKumar2007`.

### romeo_2002_propagate

**In plain words:** Tells you the same result as [romeo_2002_u](#romeo_2002_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.romeo2002Propagate`.

### romeo_2002_u

**In plain words:** Tells you the same result as [romeo_2002](#romeo_2002), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.romeo2002`.

### round_1980_propagate

**In plain words:** Tells you the same result as [round_1980_u](#round_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.round1980Propagate`.

### round_1980_u

**In plain words:** Tells you the same result as [round_1980](#round_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.round1980`.

### serghides_1_propagate

**In plain words:** Tells you the same result as [serghides_1_u](#serghides_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.serghides1Propagate`.

### serghides_1_u

**In plain words:** Tells you the same result as [serghides_1](#serghides_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.serghides1`.

### serghides_2_propagate

**In plain words:** Tells you the same result as [serghides_2_u](#serghides_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.serghides2Propagate`.

### serghides_2_u

**In plain words:** Tells you the same result as [serghides_2](#serghides_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.serghides2`.

### shacham_1980_propagate

**In plain words:** Tells you the same result as [shacham_1980_u](#shacham_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.shacham1980Propagate`.

### shacham_1980_u

**In plain words:** Tells you the same result as [shacham_1980](#shacham_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.shacham1980`.

### sonnad_goudar_2006_propagate

**In plain words:** Tells you the same result as [sonnad_goudar_2006_u](#sonnad_goudar_2006_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.sonnadGoudar2006Propagate`.

### sonnad_goudar_2006_u

**In plain words:** Tells you the same result as [sonnad_goudar_2006](#sonnad_goudar_2006), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.sonnadGoudar2006`.

### swamee_jain_1976_propagate

**In plain words:** Tells you the same result as [swamee_jain_1976_u](#swamee_jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.swameeJain1976Propagate`.

### swamee_jain_1976_u

**In plain words:** Tells you the same result as [swamee_jain_1976](#swamee_jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.swameeJain1976`.

### tsal_1989_propagate

**In plain words:** Tells you the same result as [tsal_1989_u](#tsal_1989_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.tsal1989Propagate`.

### tsal_1989_u

**In plain words:** Tells you the same result as [tsal_1989](#tsal_1989), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.tsal1989`.

### wood_1966_propagate

**In plain words:** Tells you the same result as [wood_1966_u](#wood_1966_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.wood1966Propagate`.

### wood_1966_u

**In plain words:** Tells you the same result as [wood_1966](#wood_1966), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.wood1966`.

### zigrang_sylvester_1_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_1_u](#zigrang_sylvester_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.zigrangSylvester1Propagate`.

### zigrang_sylvester_1_u

**In plain words:** Tells you the same result as [zigrang_sylvester_1](#zigrang_sylvester_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.zigrangSylvester1`.

### zigrang_sylvester_2_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_2_u](#zigrang_sylvester_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.zigrangSylvester2Propagate`.

### zigrang_sylvester_2_u

**In plain words:** Tells you the same result as [zigrang_sylvester_2](#zigrang_sylvester_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.zigrangSylvester2`.

### avci_karagoz_2009_propagate

**In plain words:** Tells you the same result as [avci_karagoz_2009_u](#avci_karagoz_2009_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.avciKaragoz2009Propagate`.

### avci_karagoz_2009_u

**In plain words:** Tells you the same result as [avci_karagoz_2009](#avci_karagoz_2009), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.avciKaragoz2009`.

### blasius_propagate

**In plain words:** Tells you the same result as [blasius_u](#blasius_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.blasiusPropagate`.

### blasius_u

**In plain words:** Tells you the same result as [blasius](#blasius), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.blasius`.

### brkic_2011_1_propagate

**In plain words:** Tells you the same result as [brkic_2011_1_u](#brkic_2011_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.brkic20111Propagate`.

### brkic_2011_1_u

**In plain words:** Tells you the same result as [brkic_2011_1](#brkic_2011_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.brkic20111`.

### brkic_2011_2_propagate

**In plain words:** Tells you the same result as [brkic_2011_2_u](#brkic_2011_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.brkic20112Propagate`.

### brkic_2011_2_u

**In plain words:** Tells you the same result as [brkic_2011_2](#brkic_2011_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.brkic20112`.

### clamond_propagate

**In plain words:** Tells you the same result as [clamond_u](#clamond_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.clamondPropagate`.

### clamond_u

**In plain words:** Tells you the same result as [clamond](#clamond), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.clamond`.

### darcy_weisbach_propagate

**In plain words:** Tells you the same result as [darcy_weisbach_u](#darcy_weisbach_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.darcyWeisbachPropagate`.

### darcy_weisbach_u

**In plain words:** Tells you the same result as [darcy_weisbach](#darcy_weisbach), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.darcyWeisbach`.

### fang_2011_propagate

**In plain words:** Tells you the same result as [fang_2011_u](#fang_2011_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.fang2011Propagate`.

### fang_2011_u

**In plain words:** Tells you the same result as [fang_2011](#fang_2011), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.fang2011`.

### friction_factor_propagate

**In plain words:** Tells you the same result as [friction_factor_u](#friction_factor_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.frictionFactorPropagate`.

### friction_factor_u

**In plain words:** Tells you the same result as [friction_factor](#friction_factor), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.frictionFactor`.

### friction_factor_with_propagate

**In plain words:** Tells you the same result as [friction_factor_with_u](#friction_factor_with_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.frictionFactorWithPropagate`.

### friction_factor_with_u

**In plain words:** Tells you the same result as [friction_factor_with](#friction_factor_with), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.frictionFactorWith`.

### laminar_propagate

**In plain words:** Tells you the same result as [laminar_u](#laminar_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.laminarPropagate`.

### laminar_u

**In plain words:** Tells you the same result as [laminar](#laminar), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.laminar`.

### one_phase_dp_propagate

**In plain words:** Tells you the same result as [one_phase_dp_u](#one_phase_dp_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.onePhaseDpPropagate`.

### one_phase_dp_u

**In plain words:** Tells you the same result as [one_phase_dp](#one_phase_dp), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.onePhaseDp`.

### papaevangelo_2010_propagate

**In plain words:** Tells you the same result as [papaevangelo_2010_u](#papaevangelo_2010_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.papaevangelo2010Propagate`.

### papaevangelo_2010_u

**In plain words:** Tells you the same result as [papaevangelo_2010](#papaevangelo_2010), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.papaevangelo2010`.

### prandtl_von_karman_nikuradse_propagate

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse_u](#prandtl_von_karman_nikuradse_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.prandtlVonKarmanNikuradsePropagate`.

### prandtl_von_karman_nikuradse_u

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.prandtlVonKarmanNikuradse`.

### von_karman_propagate

**In plain words:** Tells you the same result as [von_karman_u](#von_karman_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Swift:** `FluidFriction.vonKarmanPropagate`.

### von_karman_u

**In plain words:** Tells you the same result as [von_karman](#von_karman), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Swift:** `FluidFriction.vonKarman`.

Not in this language: pipe_pressure_drop_u.

<!-- functions:end -->

## Release notes

No release yet. The package is built from the source, as the Install section says.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
