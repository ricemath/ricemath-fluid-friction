# fluidfriction for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

The PHP package `ricemath/fluid-friction` calls the C library of this project. It uses the FFI extension of PHP. It needs no other package. The classes are in the namespace `RiceMath\FluidFriction`.

## Install

- **PHP version:** PHP 8.2 or newer, with the extension `ffi`. The package works with PHP 8.2 to 8.5.
- **The C library:** build it with `cargo build --release -p ricemath-fluid-friction-capi`. The file is `libricemath_fluid_friction_capi.so` on Linux, `libricemath_fluid_friction_capi.dylib` on macOS and `ricemath_fluid_friction_capi.dll` on Windows. It is in the folder `target/release/`.
- **How the package finds the library:** it uses the first place that works. (1) The file that the environment variable `RICEMATH_FLUID_FRICTION_LIB` names. (2) The file in the folder `php/lib/` of the package. (3) The search of the system, for example `LD_LIBRARY_PATH`. When no place works, the exception names each place that it tried.

The package is not in a package index. Install it from the source:

1. Copy the folder `php/` of this repository into your project, for example to `libs/fluid-friction`.
2. Build the C library with cargo, as above. Copy the file into `libs/fluid-friction/lib/`, or set `RICEMATH_FLUID_FRICTION_LIB`.
3. Add a Composer path repository to the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "libs/fluid-friction"}],
    "require": {"ricemath/fluid-friction": "*"}
}
```

4. Run `composer update`. Then `require 'vendor/autoload.php';` in your program. A program that does not use Composer can use `require 'libs/fluid-friction/src/autoload.php';`.

**The FFI extension.** The command line of PHP allows FFI with the default setting `ffi.enable=preload`. A web server does not: in a web request, the setting `preload` allows FFI only in preloaded files. This package loads the library when your code first calls a function, so in a web server set `ffi.enable=1` in `php.ini`. Do this only when you trust all the PHP code on the server. A preload file (`opcache.preload`) can load the package classes to make requests faster, but it does not remove the need for `ffi.enable=1`. To run a program on the command line with FFI on, use `php -d ffi.enable=1 program.php`.

## Example

This program asks for a pressure drop, for one friction factor, and for a friction factor with a standard deviation. Then it makes an error on purpose.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\FluidFriction\FluidFriction;
use RiceMath\FluidFriction\FluidFrictionException;
use RiceMath\FluidFriction\Measured;

$dp = FluidFriction::onePhaseDp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0);
printf("pressure drop: %.4f Pa\n", $dp);
printf("colebrook: %.10f\n", FluidFriction::colebrook(1e5, 1e-4));
$r = FluidFriction::colebrookU(new Measured(1e5, 1e3), new Measured(1e-4, 1e-5));
printf("measured: %.10f +/- %.10f (note %d)\n", $r->value, $r->stdDev, $r->note);
try {
    FluidFriction::colebrook(-1.0, 0.0);
} catch (FluidFrictionException $e) {
    echo $e->kind->name, ' at input ', $e->inputIndex, ' (', $e->kindName, ")\n";
}
```

Output:

```text
pressure drop: 63.4345 Pa
colebrook: 0.0185138661
measured: 0.0185138661 +/- 0.0000613794 (note 0)
InvalidInput at input 0 (invalid_input)
```

## How to read an error

When the C library rejects an input or has no value, the call throws `FluidFrictionException`. It has these fields:

- `kind`: an `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `UnknownMethod`, `BadStdDev`, `BadCorrelation`, `Unavailable`, `Unknown` or `LibraryNotFound`.
- `inputIndex`: the zero-based position of the invalid input, or -1 when the library names none. In the example, `colebrook(-1.0, 0.0)` fails at input 0 because `re` is not greater than 0.
- `kindName`: the text name of the kind, for example `invalid_input`.
- `detail`: a text from the library, for example `std_dev` or `correlation`, or `null`.

The process does not stop. Catch the exception and go on.

## Results with a standard deviation

A call with `U` in its name (for example `colebrookU`) takes `Measured` objects. A `Measured` holds a value and its standard deviation, in the same unit. The call gives an `UncertainResult` with `value`, `stdDev`, `note` and `gradient`. A call with `Propagate` in its name takes the arrays `$x` and `$stdDev` (and an optional `$correlation`, a square array of rows) and also fills `gradient`, the partial derivatives of the result.

**Always read the note after a call.** `noteKind()` is 0 when there is nothing to report. It is 1 (`near_limit`) when an input is near the edge of the range of the method. It is 2 (`unavailable`) when `value` and `stdDev` are not numbers. `noteInput()` gives the zero-based position of the input that the note names, and `noteText()` gives a text. A standard deviation that is not valid throws `FluidFrictionException` with the kind `BadStdDev`.

## Functions

Every function has a `float` form that works in 32 bits. Its name ends with `F32` (plain), `F32U` (measured) or `PropagateF32` (arrays). The column "All forms" lists each name. No function takes a callback. The names are the C names in lower camel case: `alshul1952`, `zigrangSylvester1` and `brkic2011_1`. All calls are static methods of `FluidFriction`. The method `frictionFactorWith` takes a `Method` or the number of a method. The unit of `ed` is 1 because it is a roughness divided by a diameter. The pressure functions use SI units. `pipePressureDrop` gives a `PipePressureDrop` record in one call.

<!-- BEGIN GENERATED: function table -->

| Function | Inputs (unit) | Result (unit) | All forms |
|---|---|---|---|
| `colebrook` | re (1), ed (1) | friction factor (1) | `colebrook`, `colebrookF32`, `colebrookPropagate`, `colebrookPropagateF32`, `colebrookU`, `colebrookF32U` |
| `clamond` | re (1), ed (1) | friction factor (1) | `clamond`, `clamondF32`, `clamondPropagate`, `clamondPropagateF32`, `clamondU`, `clamondF32U` |
| `moody` | re (1), ed (1) | friction factor (1) | `moody`, `moodyF32`, `moodyPropagate`, `moodyPropagateF32`, `moodyU`, `moodyF32U` |
| `alshul1952` | re (1), ed (1) | friction factor (1) | `alshul1952`, `alshul1952F32`, `alshul1952Propagate`, `alshul1952PropagateF32`, `alshul1952U`, `alshul1952F32U` |
| `wood1966` | re (1), ed (1) | friction factor (1) | `wood1966`, `wood1966F32`, `wood1966Propagate`, `wood1966PropagateF32`, `wood1966U`, `wood1966F32U` |
| `churchill1973` | re (1), ed (1) | friction factor (1) | `churchill1973`, `churchill1973F32`, `churchill1973Propagate`, `churchill1973PropagateF32`, `churchill1973U`, `churchill1973F32U` |
| `eck1973` | re (1), ed (1) | friction factor (1) | `eck1973`, `eck1973F32`, `eck1973Propagate`, `eck1973PropagateF32`, `eck1973U`, `eck1973F32U` |
| `jain1976` | re (1), ed (1) | friction factor (1) | `jain1976`, `jain1976F32`, `jain1976Propagate`, `jain1976PropagateF32`, `jain1976U`, `jain1976F32U` |
| `swameeJain1976` | re (1), ed (1) | friction factor (1) | `swameeJain1976`, `swameeJain1976F32`, `swameeJain1976Propagate`, `swameeJain1976PropagateF32`, `swameeJain1976U`, `swameeJain1976F32U` |
| `churchill1977` | re (1), ed (1) | friction factor (1) | `churchill1977`, `churchill1977F32`, `churchill1977Propagate`, `churchill1977PropagateF32`, `churchill1977U`, `churchill1977F32U` |
| `chen1979` | re (1), ed (1) | friction factor (1) | `chen1979`, `chen1979F32`, `chen1979Propagate`, `chen1979PropagateF32`, `chen1979U`, `chen1979F32U` |
| `round1980` | re (1), ed (1) | friction factor (1) | `round1980`, `round1980F32`, `round1980Propagate`, `round1980PropagateF32`, `round1980U`, `round1980F32U` |
| `shacham1980` | re (1), ed (1) | friction factor (1) | `shacham1980`, `shacham1980F32`, `shacham1980Propagate`, `shacham1980PropagateF32`, `shacham1980U`, `shacham1980F32U` |
| `barr1981` | re (1), ed (1) | friction factor (1) | `barr1981`, `barr1981F32`, `barr1981Propagate`, `barr1981PropagateF32`, `barr1981U`, `barr1981F32U` |
| `zigrangSylvester1` | re (1), ed (1) | friction factor (1) | `zigrangSylvester1`, `zigrangSylvester1F32`, `zigrangSylvester1Propagate`, `zigrangSylvester1PropagateF32`, `zigrangSylvester1U`, `zigrangSylvester1F32U` |
| `zigrangSylvester2` | re (1), ed (1) | friction factor (1) | `zigrangSylvester2`, `zigrangSylvester2F32`, `zigrangSylvester2Propagate`, `zigrangSylvester2PropagateF32`, `zigrangSylvester2U`, `zigrangSylvester2F32U` |
| `haaland` | re (1), ed (1) | friction factor (1) | `haaland`, `haalandF32`, `haalandPropagate`, `haalandPropagateF32`, `haalandU`, `haalandF32U` |
| `serghides1` | re (1), ed (1) | friction factor (1) | `serghides1`, `serghides1F32`, `serghides1Propagate`, `serghides1PropagateF32`, `serghides1U`, `serghides1F32U` |
| `serghides2` | re (1), ed (1) | friction factor (1) | `serghides2`, `serghides2F32`, `serghides2Propagate`, `serghides2PropagateF32`, `serghides2U`, `serghides2F32U` |
| `tsal1989` | re (1), ed (1) | friction factor (1) | `tsal1989`, `tsal1989F32`, `tsal1989Propagate`, `tsal1989PropagateF32`, `tsal1989U`, `tsal1989F32U` |
| `manadilli1997` | re (1), ed (1) | friction factor (1) | `manadilli1997`, `manadilli1997F32`, `manadilli1997Propagate`, `manadilli1997PropagateF32`, `manadilli1997U`, `manadilli1997F32U` |
| `romeo2002` | re (1), ed (1) | friction factor (1) | `romeo2002`, `romeo2002F32`, `romeo2002Propagate`, `romeo2002PropagateF32`, `romeo2002U`, `romeo2002F32U` |
| `sonnadGoudar2006` | re (1), ed (1) | friction factor (1) | `sonnadGoudar2006`, `sonnadGoudar2006F32`, `sonnadGoudar2006Propagate`, `sonnadGoudar2006PropagateF32`, `sonnadGoudar2006U`, `sonnadGoudar2006F32U` |
| `raoKumar2007` | re (1), ed (1) | friction factor (1) | `raoKumar2007`, `raoKumar2007F32`, `raoKumar2007Propagate`, `raoKumar2007PropagateF32`, `raoKumar2007U`, `raoKumar2007F32U` |
| `buzzelli2008` | re (1), ed (1) | friction factor (1) | `buzzelli2008`, `buzzelli2008F32`, `buzzelli2008Propagate`, `buzzelli2008PropagateF32`, `buzzelli2008U`, `buzzelli2008F32U` |
| `avciKaragoz2009` | re (1), ed (1) | friction factor (1) | `avciKaragoz2009`, `avciKaragoz2009F32`, `avciKaragoz2009Propagate`, `avciKaragoz2009PropagateF32`, `avciKaragoz2009U`, `avciKaragoz2009F32U` |
| `papaevangelo2010` | re (1), ed (1) | friction factor (1) | `papaevangelo2010`, `papaevangelo2010F32`, `papaevangelo2010Propagate`, `papaevangelo2010PropagateF32`, `papaevangelo2010U`, `papaevangelo2010F32U` |
| `brkic2011_1` | re (1), ed (1) | friction factor (1) | `brkic2011_1`, `brkic2011_1F32`, `brkic2011_1Propagate`, `brkic2011_1PropagateF32`, `brkic2011_1U`, `brkic2011_1F32U` |
| `brkic2011_2` | re (1), ed (1) | friction factor (1) | `brkic2011_2`, `brkic2011_2F32`, `brkic2011_2Propagate`, `brkic2011_2PropagateF32`, `brkic2011_2U`, `brkic2011_2F32U` |
| `fang2011` | re (1), ed (1) | friction factor (1) | `fang2011`, `fang2011F32`, `fang2011Propagate`, `fang2011PropagateF32`, `fang2011U`, `fang2011F32U` |
| `laminar` | re (1) | friction factor (1) | `laminar`, `laminarF32`, `laminarPropagate`, `laminarPropagateF32`, `laminarU`, `laminarF32U` |
| `blasius` | re (1) | friction factor (1) | `blasius`, `blasiusF32`, `blasiusPropagate`, `blasiusPropagateF32`, `blasiusU`, `blasiusF32U` |
| `prandtlVonKarmanNikuradse` | re (1) | friction factor (1) | `prandtlVonKarmanNikuradse`, `prandtlVonKarmanNikuradseF32`, `prandtlVonKarmanNikuradsePropagate`, `prandtlVonKarmanNikuradsePropagateF32`, `prandtlVonKarmanNikuradseU`, `prandtlVonKarmanNikuradseF32U` |
| `vonKarman` | ed (1) | friction factor (1) | `vonKarman`, `vonKarmanF32`, `vonKarmanPropagate`, `vonKarmanPropagateF32`, `vonKarmanU`, `vonKarmanF32U` |
| `frictionFactor` | re (1), ed (1) | friction factor (1) | `frictionFactor`, `frictionFactorF32`, `frictionFactorPropagate`, `frictionFactorPropagateF32`, `frictionFactorU`, `frictionFactorF32U` |
| `frictionFactorWith` | method (Method or int), re (1), ed (1) | friction factor (1) | `frictionFactorWith`, `frictionFactorWithF32`, `frictionFactorWithPropagate`, `frictionFactorWithPropagateF32`, `frictionFactorWithU`, `frictionFactorWithF32U` |
| `darcyWeisbach` | fd (1), l (m), d (m), rho (kg/m^3), v (m/s) | pressure drop (Pa) | `darcyWeisbach`, `darcyWeisbachF32`, `darcyWeisbachPropagate`, `darcyWeisbachPropagateF32`, `darcyWeisbachU`, `darcyWeisbachF32U` |
| `onePhaseDp` | m (kg/s), rho (kg/m^3), mu (Pa s), d (m), roughness (m), l (m) | pressure drop (Pa) | `onePhaseDp`, `onePhaseDpF32`, `onePhaseDpPropagate`, `onePhaseDpPropagateF32`, `onePhaseDpU`, `onePhaseDpF32U` |
| `pipePressureDrop` | volume_flow (m^3/s), density (kg/m^3), viscosity (Pa s), diameter (m), roughness (m), length (m), gravity (m/s^2) | PipePressureDrop record: m/s, 1, 1, 1, Pa, m, Pa/m, W, regime | `pipePressureDrop`, `pipePressureDropF32` |
| `rectangularLaminarProduct` | aspect_ratio (1) | friction factor times Reynolds number (1) | `rectangularLaminarProduct`, `rectangularLaminarProductF32`, `rectangularLaminarProductPropagate`, `rectangularLaminarProductPropagateF32`, `rectangularLaminarProductU`, `rectangularLaminarProductF32U` |
| `annularLaminarProduct` | radius_ratio (1) | friction factor times Reynolds number (1) | `annularLaminarProduct`, `annularLaminarProductF32`, `annularLaminarProductPropagate`, `annularLaminarProductPropagateF32`, `annularLaminarProductU`, `annularLaminarProductF32U` |
| `rectangularHydraulicDiameter` | width (m), height (m) | hydraulic diameter (m) | `rectangularHydraulicDiameter`, `rectangularHydraulicDiameterF32`, `rectangularHydraulicDiameterPropagate`, `rectangularHydraulicDiameterPropagateF32`, `rectangularHydraulicDiameterU`, `rectangularHydraulicDiameterF32U` |
| `annularHydraulicDiameter` | inner_radius (m), outer_radius (m) | hydraulic diameter (m) | `annularHydraulicDiameter`, `annularHydraulicDiameterF32`, `annularHydraulicDiameterPropagate`, `annularHydraulicDiameterPropagateF32`, `annularHydraulicDiameterU`, `annularHydraulicDiameterF32U` |
| `statusKind` | int status | error kind code (1) | `statusKind` |
| `statusInput` | int status | input position (1) | `statusInput` |
| `statusName` | int status | status name text | `statusName` |
| `version` | none | version text | `version` |
| `methodCount` | none | number of methods (1) | `methodCount` |
| `methodName` | Method or int method | method name text | `methodName` |
| `laminarTransitionPipe` | none | Reynolds number (1) | `laminarTransitionPipe` |
| `noteText` | int note | note text | `noteText` |

<!-- END GENERATED: function table -->

## Reference

<!-- BEGIN GENERATED: reference -->

### colebrook

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**PHP:** `FluidFriction::colebrook(float $re, float $ed): float`. The `float` form is in the table.

### clamond

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**PHP:** `FluidFriction::clamond(float $re, float $ed): float`. The `float` form is in the table.

### moody

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::moody(float $re, float $ed): float`. The `float` form is in the table.

### alshul_1952

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::alshul1952(float $re, float $ed): float`. The `float` form is in the table.

### wood_1966

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::wood1966(float $re, float $ed): float`. The `float` form is in the table.

### churchill_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::churchill1973(float $re, float $ed): float`. The `float` form is in the table.

### eck_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::eck1973(float $re, float $ed): float`. The `float` form is in the table.

### jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::jain1976(float $re, float $ed): float`. The `float` form is in the table.

### swamee_jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::swameeJain1976(float $re, float $ed): float`. The `float` form is in the table.

### churchill_1977

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::churchill1977(float $re, float $ed): float`. The `float` form is in the table.

### chen_1979

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::chen1979(float $re, float $ed): float`. The `float` form is in the table.

### round_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::round1980(float $re, float $ed): float`. The `float` form is in the table.

### shacham_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::shacham1980(float $re, float $ed): float`. The `float` form is in the table.

### barr_1981

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::barr1981(float $re, float $ed): float`. The `float` form is in the table.

### zigrang_sylvester_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::zigrangSylvester1(float $re, float $ed): float`. The `float` form is in the table.

### zigrang_sylvester_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::zigrangSylvester2(float $re, float $ed): float`. The `float` form is in the table.

### haaland

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::haaland(float $re, float $ed): float`. The `float` form is in the table.

### serghides_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::serghides1(float $re, float $ed): float`. The `float` form is in the table.

### serghides_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::serghides2(float $re, float $ed): float`. The `float` form is in the table.

### tsal_1989

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::tsal1989(float $re, float $ed): float`. The `float` form is in the table.

### manadilli_1997

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::manadilli1997(float $re, float $ed): float`. The `float` form is in the table.

### romeo_2002

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::romeo2002(float $re, float $ed): float`. The `float` form is in the table.

### sonnad_goudar_2006

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::sonnadGoudar2006(float $re, float $ed): float`. The `float` form is in the table.

### rao_kumar_2007

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::raoKumar2007(float $re, float $ed): float`. The `float` form is in the table.

### buzzelli_2008

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::buzzelli2008(float $re, float $ed): float`. The `float` form is in the table.

### avci_karagoz_2009

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::avciKaragoz2009(float $re, float $ed): float`. The `float` form is in the table.

### papaevangelo_2010

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::papaevangelo2010(float $re, float $ed): float`. The `float` form is in the table.

### brkic_2011_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::brkic2011_1(float $re, float $ed): float`. The `float` form is in the table.

### brkic_2011_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::brkic2011_2(float $re, float $ed): float`. The `float` form is in the table.

### fang_2011

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**PHP:** `FluidFriction::fang2011(float $re, float $ed): float`. The `float` form is in the table.

### laminar

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**PHP:** `FluidFriction::laminar(float $re): float`. The `float` form is in the table.

### blasius

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**PHP:** `FluidFriction::blasius(float $re): float`. The `float` form is in the table.

### prandtl_von_karman_nikuradse

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**PHP:** `FluidFriction::prandtlVonKarmanNikuradse(float $re): float`. The `float` form is in the table.

### von_karman

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**PHP:** `FluidFriction::vonKarman(float $ed): float`. The `float` form is in the table.

### friction_factor

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**PHP:** `FluidFriction::frictionFactor(float $re, float $ed): float`. The `float` form is in the table.

### friction_factor_with

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**PHP:** `FluidFriction::frictionFactorWith(Method|int $method, float $re, float $ed): float`. The `float` form is in the table.

### darcy_weisbach

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**PHP:** `FluidFriction::darcyWeisbach(float $fd, float $l, float $d, float $rho, float $v): float`. The `float` form is in the table.

### one_phase_dp

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**PHP:** `FluidFriction::onePhaseDp(float $m, float $rho, float $mu, float $d, float $roughness, float $l): float`. The `float` form is in the table.

### pipe_pressure_drop

**In plain words:** Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now.

**PHP:** `FluidFriction::pipePressureDrop(float $volumeFlow, float $density, float $viscosity, float $diameter, float $roughness, float $length, float $gravity): PipePressureDrop`. The `float` form is in the table.

### rectangular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**PHP:** `FluidFriction::rectangularLaminarProduct(float $aspectRatio): float`. The `float` form is in the table.

### annular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**PHP:** `FluidFriction::annularLaminarProduct(float $radiusRatio): float`. The `float` form is in the table.

### rectangular_hydraulic_diameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**PHP:** `FluidFriction::rectangularHydraulicDiameter(float $width, float $height): float`. The `float` form is in the table.

### annular_hydraulic_diameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**PHP:** `FluidFriction::annularHydraulicDiameter(float $innerRadius, float $outerRadius): float`. The `float` form is in the table.

### colebrook_propagate

**In plain words:** Tells you the same result as [colebrook_u](#colebrook_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::colebrookPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### clamond_propagate

**In plain words:** Tells you the same result as [clamond_u](#clamond_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::clamondPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### moody_propagate

**In plain words:** Tells you the same result as [moody_u](#moody_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::moodyPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### alshul_1952_propagate

**In plain words:** Tells you the same result as [alshul_1952_u](#alshul_1952_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::alshul1952Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### wood_1966_propagate

**In plain words:** Tells you the same result as [wood_1966_u](#wood_1966_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::wood1966Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### churchill_1973_propagate

**In plain words:** Tells you the same result as [churchill_1973_u](#churchill_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::churchill1973Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### eck_1973_propagate

**In plain words:** Tells you the same result as [eck_1973_u](#eck_1973_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::eck1973Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### jain_1976_propagate

**In plain words:** Tells you the same result as [jain_1976_u](#jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::jain1976Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### swamee_jain_1976_propagate

**In plain words:** Tells you the same result as [swamee_jain_1976_u](#swamee_jain_1976_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::swameeJain1976Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### churchill_1977_propagate

**In plain words:** Tells you the same result as [churchill_1977_u](#churchill_1977_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::churchill1977Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### chen_1979_propagate

**In plain words:** Tells you the same result as [chen_1979_u](#chen_1979_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::chen1979Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### round_1980_propagate

**In plain words:** Tells you the same result as [round_1980_u](#round_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::round1980Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### shacham_1980_propagate

**In plain words:** Tells you the same result as [shacham_1980_u](#shacham_1980_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::shacham1980Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### barr_1981_propagate

**In plain words:** Tells you the same result as [barr_1981_u](#barr_1981_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::barr1981Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### zigrang_sylvester_1_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_1_u](#zigrang_sylvester_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::zigrangSylvester1Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### zigrang_sylvester_2_propagate

**In plain words:** Tells you the same result as [zigrang_sylvester_2_u](#zigrang_sylvester_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::zigrangSylvester2Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### haaland_propagate

**In plain words:** Tells you the same result as [haaland_u](#haaland_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::haalandPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### serghides_1_propagate

**In plain words:** Tells you the same result as [serghides_1_u](#serghides_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::serghides1Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### serghides_2_propagate

**In plain words:** Tells you the same result as [serghides_2_u](#serghides_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::serghides2Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### tsal_1989_propagate

**In plain words:** Tells you the same result as [tsal_1989_u](#tsal_1989_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::tsal1989Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### manadilli_1997_propagate

**In plain words:** Tells you the same result as [manadilli_1997_u](#manadilli_1997_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::manadilli1997Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### romeo_2002_propagate

**In plain words:** Tells you the same result as [romeo_2002_u](#romeo_2002_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::romeo2002Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### sonnad_goudar_2006_propagate

**In plain words:** Tells you the same result as [sonnad_goudar_2006_u](#sonnad_goudar_2006_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::sonnadGoudar2006Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### rao_kumar_2007_propagate

**In plain words:** Tells you the same result as [rao_kumar_2007_u](#rao_kumar_2007_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::raoKumar2007Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### buzzelli_2008_propagate

**In plain words:** Tells you the same result as [buzzelli_2008_u](#buzzelli_2008_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::buzzelli2008Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### avci_karagoz_2009_propagate

**In plain words:** Tells you the same result as [avci_karagoz_2009_u](#avci_karagoz_2009_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::avciKaragoz2009Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### papaevangelo_2010_propagate

**In plain words:** Tells you the same result as [papaevangelo_2010_u](#papaevangelo_2010_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::papaevangelo2010Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### brkic_2011_1_propagate

**In plain words:** Tells you the same result as [brkic_2011_1_u](#brkic_2011_1_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::brkic2011_1Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### brkic_2011_2_propagate

**In plain words:** Tells you the same result as [brkic_2011_2_u](#brkic_2011_2_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::brkic2011_2Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### fang_2011_propagate

**In plain words:** Tells you the same result as [fang_2011_u](#fang_2011_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::fang2011Propagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### friction_factor_propagate

**In plain words:** Tells you the same result as [friction_factor_u](#friction_factor_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::frictionFactorPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### laminar_propagate

**In plain words:** Tells you the same result as [laminar_u](#laminar_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::laminarPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### blasius_propagate

**In plain words:** Tells you the same result as [blasius_u](#blasius_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::blasiusPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### prandtl_von_karman_nikuradse_propagate

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse_u](#prandtl_von_karman_nikuradse_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::prandtlVonKarmanNikuradsePropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### von_karman_propagate

**In plain words:** Tells you the same result as [von_karman_u](#von_karman_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::vonKarmanPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### darcy_weisbach_propagate

**In plain words:** Tells you the same result as [darcy_weisbach_u](#darcy_weisbach_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::darcyWeisbachPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### one_phase_dp_propagate

**In plain words:** Tells you the same result as [one_phase_dp_u](#one_phase_dp_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::onePhaseDpPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### friction_factor_with_propagate

**In plain words:** Tells you the same result as [friction_factor_with_u](#friction_factor_with_u), from arrays of values and standard deviations and an optional correlation matrix, and gives the gradient too.

**PHP:** `FluidFriction::frictionFactorWithPropagate(array $x, array $stdDev, ?array $correlation = null): UncertainResult`. The `float` form is in the table.

### colebrook_u

**In plain words:** Tells you the same result as [colebrook](#colebrook), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::colebrookU(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### clamond_u

**In plain words:** Tells you the same result as [clamond](#clamond), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::clamondU(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### moody_u

**In plain words:** Tells you the same result as [moody](#moody), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::moodyU(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### alshul_1952_u

**In plain words:** Tells you the same result as [alshul_1952](#alshul_1952), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::alshul1952U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### wood_1966_u

**In plain words:** Tells you the same result as [wood_1966](#wood_1966), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::wood1966U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### churchill_1973_u

**In plain words:** Tells you the same result as [churchill_1973](#churchill_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::churchill1973U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### eck_1973_u

**In plain words:** Tells you the same result as [eck_1973](#eck_1973), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::eck1973U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### jain_1976_u

**In plain words:** Tells you the same result as [jain_1976](#jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::jain1976U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### swamee_jain_1976_u

**In plain words:** Tells you the same result as [swamee_jain_1976](#swamee_jain_1976), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::swameeJain1976U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### churchill_1977_u

**In plain words:** Tells you the same result as [churchill_1977](#churchill_1977), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::churchill1977U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### chen_1979_u

**In plain words:** Tells you the same result as [chen_1979](#chen_1979), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::chen1979U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### round_1980_u

**In plain words:** Tells you the same result as [round_1980](#round_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::round1980U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### shacham_1980_u

**In plain words:** Tells you the same result as [shacham_1980](#shacham_1980), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::shacham1980U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### barr_1981_u

**In plain words:** Tells you the same result as [barr_1981](#barr_1981), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::barr1981U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### zigrang_sylvester_1_u

**In plain words:** Tells you the same result as [zigrang_sylvester_1](#zigrang_sylvester_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::zigrangSylvester1U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### zigrang_sylvester_2_u

**In plain words:** Tells you the same result as [zigrang_sylvester_2](#zigrang_sylvester_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::zigrangSylvester2U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### haaland_u

**In plain words:** Tells you the same result as [haaland](#haaland), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::haalandU(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### serghides_1_u

**In plain words:** Tells you the same result as [serghides_1](#serghides_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::serghides1U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### serghides_2_u

**In plain words:** Tells you the same result as [serghides_2](#serghides_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::serghides2U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### tsal_1989_u

**In plain words:** Tells you the same result as [tsal_1989](#tsal_1989), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::tsal1989U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### manadilli_1997_u

**In plain words:** Tells you the same result as [manadilli_1997](#manadilli_1997), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::manadilli1997U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### romeo_2002_u

**In plain words:** Tells you the same result as [romeo_2002](#romeo_2002), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::romeo2002U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### sonnad_goudar_2006_u

**In plain words:** Tells you the same result as [sonnad_goudar_2006](#sonnad_goudar_2006), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::sonnadGoudar2006U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### rao_kumar_2007_u

**In plain words:** Tells you the same result as [rao_kumar_2007](#rao_kumar_2007), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::raoKumar2007U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### buzzelli_2008_u

**In plain words:** Tells you the same result as [buzzelli_2008](#buzzelli_2008), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::buzzelli2008U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### avci_karagoz_2009_u

**In plain words:** Tells you the same result as [avci_karagoz_2009](#avci_karagoz_2009), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::avciKaragoz2009U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### papaevangelo_2010_u

**In plain words:** Tells you the same result as [papaevangelo_2010](#papaevangelo_2010), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::papaevangelo2010U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### brkic_2011_1_u

**In plain words:** Tells you the same result as [brkic_2011_1](#brkic_2011_1), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::brkic2011_1U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### brkic_2011_2_u

**In plain words:** Tells you the same result as [brkic_2011_2](#brkic_2011_2), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::brkic2011_2U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### fang_2011_u

**In plain words:** Tells you the same result as [fang_2011](#fang_2011), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::fang2011U(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### friction_factor_u

**In plain words:** Tells you the same result as [friction_factor](#friction_factor), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::frictionFactorU(Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.

### laminar_u

**In plain words:** Tells you the same result as [laminar](#laminar), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::laminarU(Measured $re): UncertainResult`. The `float` form is in the table.

### blasius_u

**In plain words:** Tells you the same result as [blasius](#blasius), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::blasiusU(Measured $re): UncertainResult`. The `float` form is in the table.

### prandtl_von_karman_nikuradse_u

**In plain words:** Tells you the same result as [prandtl_von_karman_nikuradse](#prandtl_von_karman_nikuradse), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::prandtlVonKarmanNikuradseU(Measured $re): UncertainResult`. The `float` form is in the table.

### von_karman_u

**In plain words:** Tells you the same result as [von_karman](#von_karman), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::vonKarmanU(Measured $ed): UncertainResult`. The `float` form is in the table.

### darcy_weisbach_u

**In plain words:** Tells you the same result as [darcy_weisbach](#darcy_weisbach), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::darcyWeisbachU(Measured $fd, Measured $l, Measured $d, Measured $rho, Measured $v): UncertainResult`. The `float` form is in the table.

### one_phase_dp_u

**In plain words:** Tells you the same result as [one_phase_dp](#one_phase_dp), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::onePhaseDpU(Measured $m, Measured $rho, Measured $mu, Measured $d, Measured $roughness, Measured $l): UncertainResult`. The `float` form is in the table.

### friction_factor_with_u

**In plain words:** Tells you the same result as [friction_factor_with](#friction_factor_with), for inputs that are measured numbers with an uncertainty, and gives the uncertainty of the result too. The value is the same as the plain call.

**PHP:** `FluidFriction::frictionFactorWithU(Method|int $method, Measured $re, Measured $ed): UncertainResult`. The `float` form is in the table.


<!-- END GENERATED: reference -->

## Release notes

No release yet. The package is not in a package index.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
