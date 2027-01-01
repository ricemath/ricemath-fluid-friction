# fluidfriction for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

The Kotlin package `com.ricemath.fluidfriction.kotlin` is a thin layer over the Java package of this project. It gives you named arguments, default values and results with field names. It does no calculation. Each call goes through the Java classes to the C library of this project.

## Install

- **Platforms:** the desktop and server JVM, with Java 22 or later. The package does not run on Android.
- **Tools:** the C library needs `cargo`. The package needs `javac` and `kotlinc`.
- **Build it from the source.** Do these steps in a copy of this repository:
  1. Run `cargo build --release -p ricemath-fluid-friction-capi`. This makes the C library in `target/release/`.
  2. Run `javac --release 22 -d out/java java/src/main/java/com/ricemath/fluidfriction/*.java`.
  3. Run `kotlinc -jvm-target 22 -cp out/java -d out/kotlin kotlin/src/main/kotlin/com/ricemath/fluidfriction/kotlin/*.kt your_program.kt`.
  4. Run your program with `java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-friction.lib=<full path of the C library file> -cp out/java:out/kotlin:<kotlin-stdlib.jar> YourProgramKt`. You can set the environment variable `RICEMATH_FLUID_FRICTION_LIB` instead of the `-D` option.
- **The C library file** is `libricemath_fluid_friction_capi.so` on Linux, `libricemath_fluid_friction_capi.dylib` on macOS and `ricemath_fluid_friction_capi.dll` on Windows.

## Example

This program asks for a pressure drop and for one friction factor. Then it reads a result with a standard deviation, and it makes an error on purpose.

```kotlin
import com.ricemath.fluidfriction.kotlin.FluidFriction
import com.ricemath.fluidfriction.kotlin.FluidFrictionException
import com.ricemath.fluidfriction.kotlin.Measured
import java.util.Locale

fun main() {
    val dp = FluidFriction.onePhaseDp(m = 10.0, rho = 1000.0, mu = 1e-5, d = 0.1, l = 1.0)
    println(String.format(Locale.ROOT, "pressure drop: %.4f Pa", dp))
    println(String.format(Locale.ROOT, "colebrook: %.10f", FluidFriction.colebrook(re = 1e5, ed = 1e-4)))
    val r = FluidFriction.colebrook(Measured(1e5, 1e3), Measured(1e-4, 1e-5))
    println(String.format(Locale.ROOT, "measured: %.10f +/- %.10f", r.value, r.stdDev))
    println("note: " + r.note.ifEmpty { "none" })
    try {
        FluidFriction.colebrook(re = -1.0, ed = 0.0)
    } catch (e: FluidFrictionException) {
        println("${e.kind()} at input ${e.inputIndex()} (${e.kindName()})")
    }
}
```

Output:

```text
pressure drop: 63.4345 Pa
colebrook: 0.0185138661
measured: 0.0185138661 +/- 0.0000613794
note: none
INVALID_INPUT at input 0 (invalid_input)
```

## How to read an error

When the C library rejects an input or has no value, the call throws `FluidFrictionException`. It is an unchecked exception. It has these fields:

- `kind()`: an `ErrorKind`, for example `INVALID_INPUT`, `NO_VALUE`, `BAD_STD_DEV` or `BAD_CORRELATION`.
- `inputIndex()`: the position of the bad input, counted from 0, or -1 when no input is named. In the example, `colebrook(re = -1.0, ed = 0.0)` fails at input 0 because `re` must be greater than 0.
- `kindName()`: the text name that the C library gives to the kind, for example `invalid_input`.

The process does not stop. Catch the exception and go on.

## How to read a result with a standard deviation

A call with `Measured` values takes a value and a standard deviation for each input. The standard deviation is 0 or more. Use `Measured(value)` for an exact number. The call gives an `Uncertain` result with these fields:

- `value`: the result for the values that you gave. It is the same number as the plain call gives.
- `stdDev`: the standard deviation of the result.
- `gradient`: how much the result changes for each input.
- `warnings` and `note`: the warnings as a list, and as one text. The warning `near_limit` means that an input is within 2 standard deviations of the edge of its range. The note is empty when there is no warning.
- `available` and `reason`: `available` is false when the call has no value for this output. `value` and `stdDev` are then NaN, and `reason` says why.

The `Propagate` calls take arrays: `x`, `stdDev` and an optional `correlation` matrix. They give the same `Uncertain` result. A bad standard deviation throws an error with kind `BAD_STD_DEV`. A correlation matrix that is not valid throws an error with kind `BAD_CORRELATION`.

## Functions

Every function has a `Double` form and a `Float` form. A function that takes several numbers also has a `Measured` form and a `Propagate` form, as the table shows. The table has one line for each function. The two forms with a standard deviation share the line of the plain function. The names of the arguments are the names in the table, and you can use them as named arguments.

<!-- functions:begin -->

| Function | Forms | Inputs, with units | Result, with unit |
|---|---|---|---|
| `version` | none | none | the version |
| `methodCount` | none | none | the number of methods |
| `methodName` | none | `method`: the method | the name, for example `moody` |
| `laminarTransitionPipe` | none | none | 2040 |
| `colebrookPropagate` `colebrook` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `clamondPropagate` `clamond` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `moodyPropagate` `moody` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `alshul1952Propagate` `alshul1952` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `wood1966Propagate` `wood1966` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `churchill1973Propagate` `churchill1973` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `eck1973Propagate` `eck1973` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `jain1976Propagate` `jain1976` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `swameeJain1976Propagate` `swameeJain1976` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `churchill1977Propagate` `churchill1977` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `chen1979Propagate` `chen1979` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `round1980Propagate` `round1980` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `shacham1980Propagate` `shacham1980` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `barr1981Propagate` `barr1981` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `zigrangSylvester1Propagate` `zigrangSylvester1` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `zigrangSylvester2Propagate` `zigrangSylvester2` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `haalandPropagate` `haaland` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `serghides1Propagate` `serghides1` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `serghides2Propagate` `serghides2` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `tsal1989Propagate` `tsal1989` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `manadilli1997Propagate` `manadilli1997` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `romeo2002Propagate` `romeo2002` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `sonnadGoudar2006Propagate` `sonnadGoudar2006` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `raoKumar2007Propagate` `raoKumar2007` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `buzzelli2008Propagate` `buzzelli2008` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `avciKaragoz2009Propagate` `avciKaragoz2009` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `papaevangelo2010Propagate` `papaevangelo2010` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `brkic2011_1Propagate` `brkic2011_1` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `brkic2011_2Propagate` `brkic2011_2` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `fang2011Propagate` `fang2011` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `laminarPropagate` `laminar` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `blasiusPropagate` `blasius` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `prandtlVonKarmanNikuradsePropagate` `prandtlVonKarmanNikuradse` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `vonKarmanPropagate` `vonKarman` | Double, Float, Measured, arrays, float arrays | `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `frictionFactorPropagate` `frictionFactor` | Double, Float, Measured, arrays, float arrays | `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `frictionFactorWithPropagate` `frictionFactorWith` | Double, Float, Measured, arrays, float arrays | `method`: the method to use; `re`: the Reynolds number, no unit; `ed`: the relative roughness, no unit | the result (Darcy friction factor, no unit), greater than 0 |
| `darcyWeisbachPropagate` `darcyWeisbach` | Double, Float, Measured, arrays, float arrays | `fd`: the Darcy friction factor, no unit; `l`: the pipe length in m; `d`: the inside diameter in m; `rho`: the fluid density in kg/m3; `v`: the mean speed in m/s | the result (pressure drop in Pa), greater than 0 |
| `onePhaseDpPropagate` `onePhaseDp` | Double, Float, Measured, arrays, float arrays | `m`: the mass flow in kg/s; `rho`: the fluid density in kg/m3; `mu`: the dynamic viscosity in Pa s; `d`: the inside diameter in m; `roughness`: the wall roughness in m; `l`: the pipe length in m | the result (pressure drop in Pa), greater than 0 |
| `rectangularLaminarProductPropagate` `rectangularLaminarProduct` | Double, Float, Measured, arrays, float arrays | `aspectRatio`: the smaller side divided by the larger side, from 0 to 1 | the result (friction factor times Reynolds number, no unit) |
| `annularLaminarProductPropagate` `annularLaminarProduct` | Double, Float, Measured, arrays, float arrays | `radiusRatio`: the inner radius divided by the outer radius, from 0 up to but excluding 1 | the result (friction factor times Reynolds number, no unit) |
| `rectangularHydraulicDiameterPropagate` `rectangularHydraulicDiameter` | Double, Float, Measured, arrays, float arrays | `width`: the width in m; `height`: the height in m | the result (hydraulic diameter in m) |
| `annularHydraulicDiameterPropagate` `annularHydraulicDiameter` | Double, Float, Measured, arrays, float arrays | `innerRadius`: the inner radius in m; `outerRadius`: the outer radius in m | the result (hydraulic diameter in m) |

### Functions of the C library that this package does not have

| C function | Reason |
|---|---|
| `rm_friction_alshul_1952_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_alshul_1952_i64` | the forms of this language come with its own task |
| `rm_friction_alshul_1952_ratio` | the forms of this language come with its own task |
| `rm_friction_annular_hydraulic_diameter_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_annular_hydraulic_diameter_i64` | the forms of this language come with its own task |
| `rm_friction_annular_hydraulic_diameter_ratio` | the forms of this language come with its own task |
| `rm_friction_annular_laminar_product_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_annular_laminar_product_i64` | the forms of this language come with its own task |
| `rm_friction_annular_laminar_product_ratio` | the forms of this language come with its own task |
| `rm_friction_avci_karagoz_2009_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_avci_karagoz_2009_i64` | the forms of this language come with its own task |
| `rm_friction_avci_karagoz_2009_ratio` | the forms of this language come with its own task |
| `rm_friction_barr_1981_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_barr_1981_i64` | the forms of this language come with its own task |
| `rm_friction_barr_1981_ratio` | the forms of this language come with its own task |
| `rm_friction_blasius_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_blasius_i64` | the forms of this language come with its own task |
| `rm_friction_blasius_ratio` | the forms of this language come with its own task |
| `rm_friction_brkic_2011_1_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_brkic_2011_1_i64` | the forms of this language come with its own task |
| `rm_friction_brkic_2011_1_ratio` | the forms of this language come with its own task |
| `rm_friction_brkic_2011_2_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_brkic_2011_2_i64` | the forms of this language come with its own task |
| `rm_friction_brkic_2011_2_ratio` | the forms of this language come with its own task |
| `rm_friction_buzzelli_2008_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_buzzelli_2008_i64` | the forms of this language come with its own task |
| `rm_friction_buzzelli_2008_ratio` | the forms of this language come with its own task |
| `rm_friction_chen_1979_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_chen_1979_i64` | the forms of this language come with its own task |
| `rm_friction_chen_1979_ratio` | the forms of this language come with its own task |
| `rm_friction_churchill_1973_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_churchill_1973_i64` | the forms of this language come with its own task |
| `rm_friction_churchill_1973_ratio` | the forms of this language come with its own task |
| `rm_friction_churchill_1977_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_churchill_1977_i64` | the forms of this language come with its own task |
| `rm_friction_churchill_1977_ratio` | the forms of this language come with its own task |
| `rm_friction_clamond_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_clamond_i64` | the forms of this language come with its own task |
| `rm_friction_clamond_ratio` | the forms of this language come with its own task |
| `rm_friction_colebrook_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_colebrook_i64` | the forms of this language come with its own task |
| `rm_friction_colebrook_ratio` | the forms of this language come with its own task |
| `rm_friction_darcy_weisbach_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_darcy_weisbach_i64` | the forms of this language come with its own task |
| `rm_friction_darcy_weisbach_ratio` | the forms of this language come with its own task |
| `rm_friction_eck_1973_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_eck_1973_i64` | the forms of this language come with its own task |
| `rm_friction_eck_1973_ratio` | the forms of this language come with its own task |
| `rm_friction_fang_2011_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_fang_2011_i64` | the forms of this language come with its own task |
| `rm_friction_fang_2011_ratio` | the forms of this language come with its own task |
| `rm_friction_friction_factor_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_friction_factor_i64` | the forms of this language come with its own task |
| `rm_friction_friction_factor_ratio` | the forms of this language come with its own task |
| `rm_friction_friction_factor_with_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_friction_factor_with_i64` | the forms of this language come with its own task |
| `rm_friction_friction_factor_with_ratio` | the forms of this language come with its own task |
| `rm_friction_haaland_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_haaland_i64` | the forms of this language come with its own task |
| `rm_friction_haaland_ratio` | the forms of this language come with its own task |
| `rm_friction_jain_1976_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_jain_1976_i64` | the forms of this language come with its own task |
| `rm_friction_jain_1976_ratio` | the forms of this language come with its own task |
| `rm_friction_laminar_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_laminar_i64` | the forms of this language come with its own task |
| `rm_friction_laminar_ratio` | the forms of this language come with its own task |
| `rm_friction_manadilli_1997_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_manadilli_1997_i64` | the forms of this language come with its own task |
| `rm_friction_manadilli_1997_ratio` | the forms of this language come with its own task |
| `rm_friction_moody_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_moody_i64` | the forms of this language come with its own task |
| `rm_friction_moody_ratio` | the forms of this language come with its own task |
| `rm_friction_note_text` | The package turns the note of a result into the warnings of the result; no note code reaches your code. |
| `rm_friction_one_phase_dp_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_one_phase_dp_i64` | the forms of this language come with its own task |
| `rm_friction_one_phase_dp_ratio` | the forms of this language come with its own task |
| `rm_friction_papaevangelo_2010_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_papaevangelo_2010_i64` | the forms of this language come with its own task |
| `rm_friction_papaevangelo_2010_ratio` | the forms of this language come with its own task |
| `rm_friction_pipe_pressure_drop` | It gives a record of several results; use onePhaseDp, frictionFactor and darcyWeisbach. |
| `rm_friction_pipe_pressure_drop_f32` | It gives a record of several results; use onePhaseDp, frictionFactor and darcyWeisbach. |
| `rm_friction_pipe_pressure_drop_i64` | the forms of this language come with its own task |
| `rm_friction_pipe_pressure_drop_ratio` | the forms of this language come with its own task |
| `rm_friction_prandtl_von_karman_nikuradse_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_prandtl_von_karman_nikuradse_i64` | the forms of this language come with its own task |
| `rm_friction_prandtl_von_karman_nikuradse_ratio` | the forms of this language come with its own task |
| `rm_friction_rao_kumar_2007_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_rao_kumar_2007_i64` | the forms of this language come with its own task |
| `rm_friction_rao_kumar_2007_ratio` | the forms of this language come with its own task |
| `rm_friction_rectangular_hydraulic_diameter_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_rectangular_hydraulic_diameter_i64` | the forms of this language come with its own task |
| `rm_friction_rectangular_hydraulic_diameter_ratio` | the forms of this language come with its own task |
| `rm_friction_rectangular_laminar_product_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_rectangular_laminar_product_i64` | the forms of this language come with its own task |
| `rm_friction_rectangular_laminar_product_ratio` | the forms of this language come with its own task |
| `rm_friction_romeo_2002_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_romeo_2002_i64` | the forms of this language come with its own task |
| `rm_friction_romeo_2002_ratio` | the forms of this language come with its own task |
| `rm_friction_round_1980_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_round_1980_i64` | the forms of this language come with its own task |
| `rm_friction_round_1980_ratio` | the forms of this language come with its own task |
| `rm_friction_serghides_1_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_serghides_1_i64` | the forms of this language come with its own task |
| `rm_friction_serghides_1_ratio` | the forms of this language come with its own task |
| `rm_friction_serghides_2_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_serghides_2_i64` | the forms of this language come with its own task |
| `rm_friction_serghides_2_ratio` | the forms of this language come with its own task |
| `rm_friction_shacham_1980_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_shacham_1980_i64` | the forms of this language come with its own task |
| `rm_friction_shacham_1980_ratio` | the forms of this language come with its own task |
| `rm_friction_sonnad_goudar_2006_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_sonnad_goudar_2006_i64` | the forms of this language come with its own task |
| `rm_friction_sonnad_goudar_2006_ratio` | the forms of this language come with its own task |
| `rm_friction_status_input` | The package turns a status code into an exception; no status code reaches your code. |
| `rm_friction_status_kind` | The package turns a status code into an exception; no status code reaches your code. |
| `rm_friction_status_name` | The package turns a status code into an exception; no status code reaches your code. |
| `rm_friction_swamee_jain_1976_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_swamee_jain_1976_i64` | the forms of this language come with its own task |
| `rm_friction_swamee_jain_1976_ratio` | the forms of this language come with its own task |
| `rm_friction_tsal_1989_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_tsal_1989_i64` | the forms of this language come with its own task |
| `rm_friction_tsal_1989_ratio` | the forms of this language come with its own task |
| `rm_friction_von_karman_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_von_karman_i64` | the forms of this language come with its own task |
| `rm_friction_von_karman_ratio` | the forms of this language come with its own task |
| `rm_friction_wood_1966_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_wood_1966_i64` | the forms of this language come with its own task |
| `rm_friction_wood_1966_ratio` | the forms of this language come with its own task |
| `rm_friction_zigrang_sylvester_1_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_zigrang_sylvester_1_i64` | the forms of this language come with its own task |
| `rm_friction_zigrang_sylvester_1_ratio` | the forms of this language come with its own task |
| `rm_friction_zigrang_sylvester_2_f32_u` | The Java package has no Measured type for float; use the Measured form in Double, or the Propagate call with float arrays. |
| `rm_friction_zigrang_sylvester_2_i64` | the forms of this language come with its own task |
| `rm_friction_zigrang_sylvester_2_ratio` | the forms of this language come with its own task |

### Each function, with its Kotlin calls

### colebrook

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Kotlin:** `FluidFriction.colebrook(re: Double, ed: Double): Double`; `FluidFriction.colebrook(re: Float, ed: Float): Float`.

### clamond

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Kotlin:** `FluidFriction.clamond(re: Double, ed: Double): Double`; `FluidFriction.clamond(re: Float, ed: Float): Float`.

### moody

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.moody(re: Double, ed: Double): Double`; `FluidFriction.moody(re: Float, ed: Float): Float`.

### alshul_1952

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.alshul1952(re: Double, ed: Double): Double`; `FluidFriction.alshul1952(re: Float, ed: Float): Float`.

### wood_1966

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.wood1966(re: Double, ed: Double): Double`; `FluidFriction.wood1966(re: Float, ed: Float): Float`.

### churchill_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.churchill1973(re: Double, ed: Double): Double`; `FluidFriction.churchill1973(re: Float, ed: Float): Float`.

### eck_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.eck1973(re: Double, ed: Double): Double`; `FluidFriction.eck1973(re: Float, ed: Float): Float`.

### jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.jain1976(re: Double, ed: Double): Double`; `FluidFriction.jain1976(re: Float, ed: Float): Float`.

### swamee_jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.swameeJain1976(re: Double, ed: Double): Double`; `FluidFriction.swameeJain1976(re: Float, ed: Float): Float`.

### churchill_1977

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.churchill1977(re: Double, ed: Double): Double`; `FluidFriction.churchill1977(re: Float, ed: Float): Float`.

### chen_1979

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.chen1979(re: Double, ed: Double): Double`; `FluidFriction.chen1979(re: Float, ed: Float): Float`.

### round_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.round1980(re: Double, ed: Double): Double`; `FluidFriction.round1980(re: Float, ed: Float): Float`.

### shacham_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.shacham1980(re: Double, ed: Double): Double`; `FluidFriction.shacham1980(re: Float, ed: Float): Float`.

### barr_1981

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.barr1981(re: Double, ed: Double): Double`; `FluidFriction.barr1981(re: Float, ed: Float): Float`.

### zigrang_sylvester_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.zigrangSylvester1(re: Double, ed: Double): Double`; `FluidFriction.zigrangSylvester1(re: Float, ed: Float): Float`.

### zigrang_sylvester_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.zigrangSylvester2(re: Double, ed: Double): Double`; `FluidFriction.zigrangSylvester2(re: Float, ed: Float): Float`.

### haaland

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.haaland(re: Double, ed: Double): Double`; `FluidFriction.haaland(re: Float, ed: Float): Float`.

### serghides_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.serghides1(re: Double, ed: Double): Double`; `FluidFriction.serghides1(re: Float, ed: Float): Float`.

### serghides_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.serghides2(re: Double, ed: Double): Double`; `FluidFriction.serghides2(re: Float, ed: Float): Float`.

### tsal_1989

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.tsal1989(re: Double, ed: Double): Double`; `FluidFriction.tsal1989(re: Float, ed: Float): Float`.

### manadilli_1997

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.manadilli1997(re: Double, ed: Double): Double`; `FluidFriction.manadilli1997(re: Float, ed: Float): Float`.

### romeo_2002

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.romeo2002(re: Double, ed: Double): Double`; `FluidFriction.romeo2002(re: Float, ed: Float): Float`.

### sonnad_goudar_2006

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.sonnadGoudar2006(re: Double, ed: Double): Double`; `FluidFriction.sonnadGoudar2006(re: Float, ed: Float): Float`.

### rao_kumar_2007

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.raoKumar2007(re: Double, ed: Double): Double`; `FluidFriction.raoKumar2007(re: Float, ed: Float): Float`.

### buzzelli_2008

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.buzzelli2008(re: Double, ed: Double): Double`; `FluidFriction.buzzelli2008(re: Float, ed: Float): Float`.

### avci_karagoz_2009

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.avciKaragoz2009(re: Double, ed: Double): Double`; `FluidFriction.avciKaragoz2009(re: Float, ed: Float): Float`.

### papaevangelo_2010

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.papaevangelo2010(re: Double, ed: Double): Double`; `FluidFriction.papaevangelo2010(re: Float, ed: Float): Float`.

### brkic_2011_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.brkic2011_1(re: Double, ed: Double): Double`; `FluidFriction.brkic2011_1(re: Float, ed: Float): Float`.

### brkic_2011_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.brkic2011_2(re: Double, ed: Double): Double`; `FluidFriction.brkic2011_2(re: Float, ed: Float): Float`.

### fang_2011

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Kotlin:** `FluidFriction.fang2011(re: Double, ed: Double): Double`; `FluidFriction.fang2011(re: Float, ed: Float): Float`.

### laminar

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Kotlin:** `FluidFriction.laminar(re: Double): Double`; `FluidFriction.laminar(re: Float): Float`.

### blasius

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Kotlin:** `FluidFriction.blasius(re: Double): Double`; `FluidFriction.blasius(re: Float): Float`.

### prandtl_von_karman_nikuradse

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Kotlin:** `FluidFriction.prandtlVonKarmanNikuradse(re: Double): Double`; `FluidFriction.prandtlVonKarmanNikuradse(re: Float): Float`.

### von_karman

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Kotlin:** `FluidFriction.vonKarman(ed: Double): Double`; `FluidFriction.vonKarman(ed: Float): Float`.

### friction_factor

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Kotlin:** `FluidFriction.frictionFactor(re: Double, ed: Double): Double`; `FluidFriction.frictionFactor(re: Float, ed: Float): Float`.

### friction_factor_with

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**Kotlin:** `FluidFriction.frictionFactorWith(method: Method, re: Double, ed: Double): Double`; `FluidFriction.frictionFactorWith(method: Method, re: Float, ed: Float): Float`.

### darcy_weisbach

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Kotlin:** `FluidFriction.darcyWeisbach(fd: Double, l: Double, d: Double, rho: Double, v: Double): Double`; `FluidFriction.darcyWeisbach(fd: Float, l: Float, d: Float, rho: Float, v: Float): Float`.

### one_phase_dp

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**Kotlin:** `FluidFriction.onePhaseDp(m: Double, rho: Double, mu: Double, d: Double, roughness: Double, l: Double): Double`; `FluidFriction.onePhaseDp(m: Float, rho: Float, mu: Float, d: Float, roughness: Float, l: Float): Float`.

### rectangular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**Kotlin:** `FluidFriction.rectangularLaminarProduct(aspectRatio: Double): Double`; `FluidFriction.rectangularLaminarProduct(aspectRatio: Float): Float`.

### annular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**Kotlin:** `FluidFriction.annularLaminarProduct(radiusRatio: Double): Double`; `FluidFriction.annularLaminarProduct(radiusRatio: Float): Float`.

### rectangular_hydraulic_diameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**Kotlin:** `FluidFriction.rectangularHydraulicDiameter(width: Double, height: Double): Double`; `FluidFriction.rectangularHydraulicDiameter(width: Float, height: Float): Float`.

### annular_hydraulic_diameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**Kotlin:** `FluidFriction.annularHydraulicDiameter(innerRadius: Double, outerRadius: Double): Double`; `FluidFriction.annularHydraulicDiameter(innerRadius: Float, outerRadius: Float): Float`.

### colebrook_u

**In plain words:** Tells you the same result as [colebrook](#colebrook), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.colebrook(re: Measured, ed: Measured): Uncertain`.

### colebrook_propagate

**In plain words:** Tells you the same result as [colebrook_u](#colebrook_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.colebrookPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.colebrookPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### clamond_u

**In plain words:** Tells you the same result as [clamond](#clamond), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.clamond(re: Measured, ed: Measured): Uncertain`.

### clamond_propagate

**In plain words:** Tells you the same result as [clamond_u](#clamond_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.clamondPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.clamondPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### moody_u

**In plain words:** Tells you the same result as [moody](#moody), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.moody(re: Measured, ed: Measured): Uncertain`.

### moody_propagate

**In plain words:** Tells you the same result as [moody_u](#moody_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.moodyPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.moodyPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### alshul_1952_u

**In plain words:** Tells you the same result as [alshul_1952](#alshul_1952), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.alshul1952(re: Measured, ed: Measured): Uncertain`.

### alshul_1952_propagate

**In plain words:** Tells you the same result as [alshul_1952_u](#alshul_1952_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.alshul1952Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.alshul1952Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### wood_1966_u

**In plain words:** Tells you the same result as [wood_1966](#wood_1966), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.wood1966(re: Measured, ed: Measured): Uncertain`.

### wood_1966_propagate

**In plain words:** Tells you the same result as [wood_1966_u](#wood_1966_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.wood1966Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.wood1966Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### churchill_1973_u

**In plain words:** Tells you the same result as [churchill_1973](#churchill_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.churchill1973(re: Measured, ed: Measured): Uncertain`.

### churchill_1973_propagate

**In plain words:** Tells you the same result as [churchill_1973_u](#churchill_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.churchill1973Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.churchill1973Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### eck_1973_u

**In plain words:** Tells you the same result as [eck_1973](#eck_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.eck1973(re: Measured, ed: Measured): Uncertain`.

### eck_1973_propagate

**In plain words:** Tells you the same result as [eck_1973_u](#eck_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.eck1973Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.eck1973Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### jain_1976_u

**In plain words:** Tells you the same result as [jain_1976](#jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.jain1976(re: Measured, ed: Measured): Uncertain`.

### jain_1976_propagate

**In plain words:** Tells you the same result as [jain_1976_u](#jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.jain1976Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.jain1976Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### swamee_jain_1976_u

**In plain words:** Tells you the same result as [swamee_jain_1976](#swamee_jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.swameeJain1976(re: Measured, ed: Measured): Uncertain`.

### swamee_jain_1976_propagate

**In plain words:** Tells you the same result as [swamee_jain_1976_u](#swamee_jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.swameeJain1976Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.swameeJain1976Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### churchill_1977_u

**In plain words:** Tells you the same result as [churchill_1977](#churchill_1977), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.churchill1977(re: Measured, ed: Measured): Uncertain`.

### churchill_1977_propagate

**In plain words:** Tells you the same result as [churchill_1977_u](#churchill_1977_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.churchill1977Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.churchill1977Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### chen_1979_u

**In plain words:** Tells you the same result as [chen_1979](#chen_1979), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.chen1979(re: Measured, ed: Measured): Uncertain`.

### chen_1979_propagate

**In plain words:** Tells you the same result as [chen_1979_u](#chen_1979_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.chen1979Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.chen1979Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### round_1980_u

**In plain words:** Tells you the same result as [round_1980](#round_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.round1980(re: Measured, ed: Measured): Uncertain`.

### round_1980_propagate

**In plain words:** Tells you the same result as [round_1980_u](#round_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.round1980Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.round1980Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### shacham_1980_u

**In plain words:** Tells you the same result as [shacham_1980](#shacham_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.shacham1980(re: Measured, ed: Measured): Uncertain`.

### shacham_1980_propagate

**In plain words:** Tells you the same result as [shacham_1980_u](#shacham_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.shacham1980Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.shacham1980Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### barr_1981_u

**In plain words:** Tells you the same result as [barr_1981](#barr_1981), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.barr1981(re: Measured, ed: Measured): Uncertain`.

### barr_1981_propagate

**In plain words:** Tells you the same result as [barr_1981_u](#barr_1981_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.barr1981Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.barr1981Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### zigrang_sylvester_1_u

**In plain words:** Tells you the same result as [zigrang_sylvester_1](#zigrang_sylvester_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.zigrangSylvester1(re: Measured, ed: Measured): Uncertain`.

### zigrang_sylvester_1_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_1_u](#zigrang_sylvester_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.zigrangSylvester1Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.zigrangSylvester1Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### zigrang_sylvester_2_u

**In plain words:** Tells you the same result as [zigrang_sylvester_2](#zigrang_sylvester_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.zigrangSylvester2(re: Measured, ed: Measured): Uncertain`.

### zigrang_sylvester_2_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_2_u](#zigrang_sylvester_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.zigrangSylvester2Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.zigrangSylvester2Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### haaland_u

**In plain words:** Tells you the same result as [haaland](#haaland), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.haaland(re: Measured, ed: Measured): Uncertain`.

### haaland_propagate

**In plain words:** Tells you the same result as [haaland_u](#haaland_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.haalandPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.haalandPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### serghides_1_u

**In plain words:** Tells you the same result as [serghides_1](#serghides_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.serghides1(re: Measured, ed: Measured): Uncertain`.

### serghides_1_propagate

**In plain words:** Tells you the same result as [serghides_1_u](#serghides_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.serghides1Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.serghides1Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### serghides_2_u

**In plain words:** Tells you the same result as [serghides_2](#serghides_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.serghides2(re: Measured, ed: Measured): Uncertain`.

### serghides_2_propagate

**In plain words:** Tells you the same result as [serghides_2_u](#serghides_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.serghides2Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.serghides2Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### tsal_1989_u

**In plain words:** Tells you the same result as [tsal_1989](#tsal_1989), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.tsal1989(re: Measured, ed: Measured): Uncertain`.

### tsal_1989_propagate

**In plain words:** Tells you the same result as [tsal_1989_u](#tsal_1989_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.tsal1989Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.tsal1989Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### manadilli_1997_u

**In plain words:** Tells you the same result as [manadilli_1997](#manadilli_1997), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.manadilli1997(re: Measured, ed: Measured): Uncertain`.

### manadilli_1997_propagate

**In plain words:** Tells you the same result as [manadilli_1997_u](#manadilli_1997_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.manadilli1997Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.manadilli1997Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### romeo_2002_u

**In plain words:** Tells you the same result as [romeo_2002](#romeo_2002), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.romeo2002(re: Measured, ed: Measured): Uncertain`.

### romeo_2002_propagate

**In plain words:** Tells you the same result as [romeo_2002_u](#romeo_2002_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.romeo2002Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.romeo2002Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### sonnad_goudar_2006_u

**In plain words:** Tells you the same result as [sonnad_goudar_2006](#sonnad_goudar_2006), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.sonnadGoudar2006(re: Measured, ed: Measured): Uncertain`.

### sonnad_goudar_2006_propagate

**In plain words:** Tells you the same result as [sonnad_goudar_2006_u](#sonnad_goudar_2006_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.sonnadGoudar2006Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.sonnadGoudar2006Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### rao_kumar_2007_u

**In plain words:** Tells you the same result as [rao_kumar_2007](#rao_kumar_2007), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.raoKumar2007(re: Measured, ed: Measured): Uncertain`.

### rao_kumar_2007_propagate

**In plain words:** Tells you the same result as [rao_kumar_2007_u](#rao_kumar_2007_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.raoKumar2007Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.raoKumar2007Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### buzzelli_2008_u

**In plain words:** Tells you the same result as [buzzelli_2008](#buzzelli_2008), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.buzzelli2008(re: Measured, ed: Measured): Uncertain`.

### buzzelli_2008_propagate

**In plain words:** Tells you the same result as [buzzelli_2008_u](#buzzelli_2008_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.buzzelli2008Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.buzzelli2008Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### avci_karagoz_2009_u

**In plain words:** Tells you the same result as [avci_karagoz_2009](#avci_karagoz_2009), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.avciKaragoz2009(re: Measured, ed: Measured): Uncertain`.

### avci_karagoz_2009_propagate

**In plain words:** Tells you the same result as [avci_karagoz_2009_u](#avci_karagoz_2009_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.avciKaragoz2009Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.avciKaragoz2009Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### papaevangelo_2010_u

**In plain words:** Tells you the same result as [papaevangelo_2010](#papaevangelo_2010), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.papaevangelo2010(re: Measured, ed: Measured): Uncertain`.

### papaevangelo_2010_propagate

**In plain words:** Tells you the same result as [papaevangelo_2010_u](#papaevangelo_2010_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.papaevangelo2010Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.papaevangelo2010Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### brkic_2011_1_u

**In plain words:** Tells you the same result as [brkic_2011_1](#brkic_2011_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.brkic2011_1(re: Measured, ed: Measured): Uncertain`.

### brkic_2011_1_propagate

**In plain words:** Tells you the same result as [brkic_2011_1_u](#brkic_2011_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.brkic2011_1Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.brkic2011_1Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### brkic_2011_2_u

**In plain words:** Tells you the same result as [brkic_2011_2](#brkic_2011_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.brkic2011_2(re: Measured, ed: Measured): Uncertain`.

### brkic_2011_2_propagate

**In plain words:** Tells you the same result as [brkic_2011_2_u](#brkic_2011_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.brkic2011_2Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.brkic2011_2Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### fang_2011_u

**In plain words:** Tells you the same result as [fang_2011](#fang_2011), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.fang2011(re: Measured, ed: Measured): Uncertain`.

### fang_2011_propagate

**In plain words:** Tells you the same result as [fang_2011_u](#fang_2011_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.fang2011Propagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.fang2011Propagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### friction_factor_u

**In plain words:** Tells you the same result as [friction_factor](#friction_factor), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.frictionFactor(re: Measured, ed: Measured): Uncertain`.

### friction_factor_propagate

**In plain words:** Tells you the same result as [friction_factor_u](#friction_factor_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.frictionFactorPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.frictionFactorPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### laminar_u

**In plain words:** Tells you the same result as [laminar](#laminar), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.laminar(re: Measured): Uncertain`.

### laminar_propagate

**In plain words:** Tells you the same result as [laminar_u](#laminar_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.laminarPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.laminarPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### blasius_u

**In plain words:** Tells you the same result as [blasius](#blasius), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.blasius(re: Measured): Uncertain`.

### blasius_propagate

**In plain words:** Tells you the same result as [blasius_u](#blasius_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.blasiusPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.blasiusPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### prandtl_von_karman_nikuradse_u

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.prandtlVonKarmanNikuradse(re: Measured): Uncertain`.

### prandtl_von_karman_nikuradse_propagate

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse_u](#prandtl_von_karman_nikuradse_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.prandtlVonKarmanNikuradsePropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.prandtlVonKarmanNikuradsePropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### von_karman_u

**In plain words:** Tells you the same result as [von_karman](#von_karman), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.vonKarman(ed: Measured): Uncertain`.

### von_karman_propagate

**In plain words:** Tells you the same result as [von_karman_u](#von_karman_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.vonKarmanPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.vonKarmanPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### darcy_weisbach_u

**In plain words:** Tells you the same result as [darcy_weisbach](#darcy_weisbach), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.darcyWeisbach(fd: Measured, l: Measured, d: Measured, rho: Measured, v: Measured): Uncertain`.

### darcy_weisbach_propagate

**In plain words:** Tells you the same result as [darcy_weisbach_u](#darcy_weisbach_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.darcyWeisbachPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.darcyWeisbachPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### one_phase_dp_u

**In plain words:** Tells you the same result as [one_phase_dp](#one_phase_dp), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.onePhaseDp(m: Measured, rho: Measured, mu: Measured, d: Measured, roughness: Measured, l: Measured): Uncertain`.

### one_phase_dp_propagate

**In plain words:** Tells you the same result as [one_phase_dp_u](#one_phase_dp_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.onePhaseDpPropagate(x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.onePhaseDpPropagate(x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

### friction_factor_with_u

**In plain words:** Tells you the same result as [friction_factor_with](#friction_factor_with), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**Kotlin:** `FluidFriction.frictionFactorWith(method: Method, re: Measured, ed: Measured): Uncertain`.

### friction_factor_with_propagate

**In plain words:** Tells you the same result as [friction_factor_with_u](#friction_factor_with_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**Kotlin:** `FluidFriction.frictionFactorWithPropagate(method: Method, x: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>): Uncertain`; `FluidFriction.frictionFactorWithPropagate(method: Method, x: FloatArray, stdDev: FloatArray, correlation: Array<FloatArray>): Uncertain`.

<!-- functions:end -->

## Release notes

The Kotlin package is new. Read the [change log](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md) for the changes of the library.



---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
