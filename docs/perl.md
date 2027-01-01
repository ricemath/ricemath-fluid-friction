# Math::RiceMath::FluidFriction, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe. An engineer who sizes a pump, a plumber who picks a pipe size, and a student who does homework can all use it. For example, you can ask: "Water flows at 10 kg every second in a smooth pipe that is 0.1 m wide and 1 m long. How much pressure does it lose?" The answer is about 63.4 Pa.

The Perl module `Math::RiceMath::FluidFriction` calls the library through a shared C library. The calculations run in the Rust code, so the results are the same as the Rust results.

## Install

- **Perl version:** Perl 5.20 or newer, and the module `FFI::Platypus` 2.00 or newer. This is the only module that you need beyond the standard Perl modules.
- **Platforms:** Linux (the library file ends in `.so`) and macOS (`.dylib`).
- **Registry:** the distribution is `Math::RiceMath::FluidFriction` on CPAN. Its MetaCPAN page is [https://metacpan.org/pod/Math::RiceMath::FluidFriction](https://metacpan.org/pod/Math::RiceMath::FluidFriction). Install it with `cpanm Math::RiceMath::FluidFriction`. If the registry does not have this version, build it from a checkout.

### Install from CPAN

Run `cpanm Math::RiceMath::FluidFriction`. If the registry does not have this version, build it from the source.

1. Download the prebuilt C library for your platform from the releases page: [https://github.com/ricemath/ricemath-fluid-friction/releases](https://github.com/ricemath/ricemath-fluid-friction/releases).
2. Set `RICEMATH_FLUID_FRICTION_LIB` to the full path of the library file. Or install the library in a system folder.
3. The module install command is `cpanm Math::RiceMath::FluidFriction`.

The install does not build the C library. Step 1 or step 2 must work before you make a call.

### Build from a checkout

The build needs Rust and Cargo. Use this when you want the source of the module or a local build of the C library.

From the root of the checkout:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-fluid-friction-capi
perl -Iperl/lib perl/examples/example.pl
```

`-Iperl/lib` lets Perl find the module without an install. Loading the module does not load the native library. The first calculation does. The module looks for the library in this order:

1. The file that the environment variable `RICEMATH_FLUID_FRICTION_LIB` names.
2. The file `target/release/libricemath_fluid_friction_capi.so` in the checkout (`.dylib` on macOS).

If neither file exists, the call throws a `LibraryNotFound` error. To use another build, set the variable to an absolute path before the first call:

```sh
RICEMATH_FLUID_FRICTION_LIB=/path/to/libricemath_fluid_friction_capi.so perl -Iperl/lib perl/examples/example.pl
```

To install the module, run `perl Makefile.PL` and `make install` in the `perl/` folder. Then leave out `-Iperl/lib` and set `RICEMATH_FLUID_FRICTION_LIB`.

The import line names the functions that you want. Nothing is exported by default. The tag `:all` exports all of them:

```text
use Math::RiceMath::FluidFriction qw(colebrook haaland_f32);
use Math::RiceMath::FluidFriction qw(:all);
```

## Quick start

Program 1 gets five results and then catches an error. It is the file `perl/examples/example.pl`. Run it from the root of the checkout, with the command above.

```perl
package main;

use strict;
use warnings;
use Carp                          qw(croak);
use Math::RiceMath::FluidFriction qw(
    laminar colebrook haaland_f32 friction_factor_with one_phase_dp
);

printf "laminar: %.8f\n",            laminar(1000);
printf "colebrook: %.8f\n",          colebrook( 1e5, 1e-4 );
printf "haaland_f32: %.8f\n",        haaland_f32( 1e5, 1e-4 );
printf "selected clamond: %.8f\n",   friction_factor_with( 2, 1e5, 1e-4 );
printf "pressure drop (Pa): %.8f\n", one_phase_dp( 10, 1000, 1e-5, 0.1, 0, 1 );

my $success = eval { colebrook( -1, 1e-4 ); 1 };
if ( !$success ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::FluidFriction::Error::InvalidInput') ) {
        printf "caught: %s at input %d (status %d)\n", $error->kind_name, $error->position,
            $error->status;
    }
    else {
        croak $error;
    }
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
laminar: 0.06400000
colebrook: 0.01851387
haaland_f32: 0.01826506
selected clamond: 0.01851387
pressure drop (Pa): 63.43447321
caught: invalid_input at input 0 (status 257)
```

Program 2 shows the fields of an error object:

```perl
use strict;
use warnings;
use Math::RiceMath::FluidFriction qw(colebrook);

my $ok = eval { colebrook( -1, 1e-4 ); 1 };
if ( !$ok ) {
    my $error = $@;
    print ref($error), "\n";
    printf "kind %d (%s), input position %d, status %d\n", $error->kind, $error->kind_name,
        $error->position, $error->status;
    print "message: ", $error->message, "\n";
}
```

Output:

```text
Math::RiceMath::FluidFriction::Error::InvalidInput
kind 1 (invalid_input), input position 0, status 257
message: invalid_input at input 0 (status 257)
```

## Functions

- **Fluid**: A liquid or a gas that flows.
- **Friction factor (Darcy)**: A number with no unit that says how strongly the pipe wall slows the fluid. A bigger number means more rubbing.
- **Reynolds number**: A number with no unit that says how the fluid moves. A small number means slow, smooth layers. A big number means mixed, swirling flow.
- **Laminar flow**: Smooth flow in straight layers. It happens at a small Reynolds number, below 2040 in a round pipe.
- **Turbulent flow**: Swirling, mixed flow. It happens at a big Reynolds number.
- **Roughness**: The height of the small bumps on the inside wall of the pipe, in metres.
- **Relative roughness**: The roughness divided by the pipe diameter. It has no unit.
- **Diameter**: The width of the inside of the pipe, in metres.
- **Pressure drop**: The pressure that the fluid loses as it flows along the pipe, in pascals (Pa).
- **Density**: The mass of the fluid in one cubic metre, in kg/m3.
- **Dynamic viscosity**: How much the fluid resists flowing, in Pa s. Honey has a high value. Water has a low value.
- **Correlation**: A formula that was fitted to measured data. It gives a good estimate, but not the exact value.
- **Colebrook equation**: The standard equation for the friction factor in turbulent flow. It has no simple closed form, so some functions solve it and others estimate it.
- **Method**: One way to find the friction factor. This library has 34 methods.

Every function gives one Perl number, or throws an error object. All friction functions give the Darcy friction factor (not the Fanning factor), a number with no unit. The pressure functions use SI units: `fd` is the friction factor, `l`, `d` and `roughness` are in m, `rho` is in kg/m3, `v` is in m/s, `m` is in kg/s and `mu` is in Pa s. The result is in Pa.

| Function | Single precision | Inputs |
|---|---|---|
| [`laminar`](#laminar) | `laminar_f32` |  |
| [`colebrook`](#colebrook) | `colebrook_f32` |  |
| [`clamond`](#clamond) | `clamond_f32` |  |
| [`blasius`](#blasius) | `blasius_f32` |  |
| [`prandtl_von_karman_nikuradse`](#prandtl_von_karman_nikuradse) | `prandtl_von_karman_nikuradse_f32` |  |
| [`von_karman`](#von_karman) | `von_karman_f32` |  |
| [`moody`](#moody) | `moody_f32` |  |
| [`alshul_1952`](#alshul_1952) | `alshul_1952_f32` |  |
| [`wood_1966`](#wood_1966) | `wood_1966_f32` |  |
| [`churchill_1973`](#churchill_1973) | `churchill_1973_f32` |  |
| [`eck_1973`](#eck_1973) | `eck_1973_f32` |  |
| [`jain_1976`](#jain_1976) | `jain_1976_f32` |  |
| [`swamee_jain_1976`](#swamee_jain_1976) | `swamee_jain_1976_f32` |  |
| [`churchill_1977`](#churchill_1977) | `churchill_1977_f32` |  |
| [`chen_1979`](#chen_1979) | `chen_1979_f32` |  |
| [`round_1980`](#round_1980) | `round_1980_f32` |  |
| [`shacham_1980`](#shacham_1980) | `shacham_1980_f32` |  |
| [`barr_1981`](#barr_1981) | `barr_1981_f32` |  |
| [`zigrang_sylvester_1`](#zigrang_sylvester_1) | `zigrang_sylvester_1_f32` |  |
| [`zigrang_sylvester_2`](#zigrang_sylvester_2) | `zigrang_sylvester_2_f32` |  |
| [`haaland`](#haaland) | `haaland_f32` |  |
| [`serghides_1`](#serghides_1) | `serghides_1_f32` |  |
| [`serghides_2`](#serghides_2) | `serghides_2_f32` |  |
| [`tsal_1989`](#tsal_1989) | `tsal_1989_f32` |  |
| [`manadilli_1997`](#manadilli_1997) | `manadilli_1997_f32` |  |
| [`romeo_2002`](#romeo_2002) | `romeo_2002_f32` |  |
| [`sonnad_goudar_2006`](#sonnad_goudar_2006) | `sonnad_goudar_2006_f32` |  |
| [`rao_kumar_2007`](#rao_kumar_2007) | `rao_kumar_2007_f32` |  |
| [`buzzelli_2008`](#buzzelli_2008) | `buzzelli_2008_f32` |  |
| [`avci_karagoz_2009`](#avci_karagoz_2009) | `avci_karagoz_2009_f32` |  |
| [`papaevangelo_2010`](#papaevangelo_2010) | `papaevangelo_2010_f32` |  |
| [`brkic_2011_1`](#brkic_2011_1) | `brkic_2011_1_f32` |  |
| [`brkic_2011_2`](#brkic_2011_2) | `brkic_2011_2_f32` |  |
| [`fang_2011`](#fang_2011) | `fang_2011_f32` |  |
| [`friction_factor`](#friction_factor) | `friction_factor_f32` |  |
| [`friction_factor_with`](#friction_factor_with) | `friction_factor_with_f32` |  |
| [`darcy_weisbach`](#darcy_weisbach) | `darcy_weisbach_f32` |  |
| [`one_phase_dp`](#one_phase_dp) | `one_phase_dp_f32` |  |
| [`rectangular_laminar_product`](#rectangular_laminar_product) | `rectangular_laminar_product_f32` |  |
| [`annular_laminar_product`](#annular_laminar_product) | `annular_laminar_product_f32` |  |
| [`rectangular_hydraulic_diameter`](#rectangular_hydraulic_diameter) | `rectangular_hydraulic_diameter_f32` |  |
| [`annular_hydraulic_diameter`](#annular_hydraulic_diameter) | `annular_hydraulic_diameter_f32` |  |
| [`laminar_transition_pipe`](#laminar_transition_pipe) | none |  |

`friction_factor` uses the laminar formula below the Reynolds number 2040, and Clamond above it. `friction_factor_with` uses the laminar formula below 2040, and the method that you pick above it. The method is an integer from 0 to 33, such as 0 for laminar, 1 for Colebrook, 2 for Clamond and 33 for Fang. The full list is in the [C method table](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md#methods). The Perl module has no function that gives the name of a method.

## Measured inputs

Each function in the list above also accepts measured inputs. A measured input is a hash `{ value => ..., std_dev => ... }`. You can mix numbers and records in the order of the arguments. A plain number is exact. Measured inputs are independent of each other.

```perl
use Math::RiceMath::FluidFriction qw(colebrook);

my $plain    = colebrook( 1e5, 1e-4 );
my $measured = colebrook( { value => 1e5, std_dev => 1e3 }, 1e-4 );
printf "plain: %.8f\n", $plain;
printf "measured: %.8f +- %.3e\n", $measured->{value}, $measured->{std_dev};
printf "gradient: %s\n", join q{ }, map { sprintf '%.3e', $_ } @{ $measured->{gradient} };
```

The plain call is unchanged: it takes numbers and returns a number, with the same bits and errors as before. The measured call returns a hash reference with `value`, `std_dev` and `gradient` (the partial derivative for each input, in argument order).

Independence: the library treats each record as independent of every other record. If two inputs depend on each other, the reported `std_dev` can be wrong. Use `gradient` with your own covariance: the variance is the sum over all pairs of `gradient[i] * gradient[j] * covariance(i, j)`.

An invalid `std_dev` (negative, infinite or NaN) throws `Math::RiceMath::FluidFriction::Error::BadStdDev`. RiceMath Uncertain objects are rejected because their correlations would be lost. When an input is within two standard deviations of a limit, the call returns the full result and warns through `carp` with the text `near_limit`. When a seam is near and the step is larger than 0.01 of the largest deviation, the output is unavailable and the call throws `Math::RiceMath::FluidFriction::Error::Unavailable`, because each function has one output. `rectangular_laminar_product` and `annular_laminar_product` take plain numbers only.

Not in this language: avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, clamond_propagate, clamond_u, darcy_weisbach_propagate, darcy_weisbach_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, name, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

### `laminar`

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Call:** `my $result = laminar();` for double precision and `my $result = laminar_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` is not a finite number or is 0 or less. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(laminar laminar_f32);
printf "%.8f\n", laminar( 1000.0 );
printf "%.8f\n", laminar_f32( 1000.0 );
```

Printed:

```text
0.06400000
0.06400000
```

**Method:** It divides 64 by the Reynolds number.

### `colebrook`

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Call:** `my $result = colebrook();` for double precision and `my $result = colebrook_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(colebrook colebrook_f32);
printf "%.8f\n", colebrook( 100000.0, 0.0001 );
printf "%.8f\n", colebrook_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01851387
0.01851387
```

**Method:** It solves the Colebrook equation with the Lambert W function.

### `clamond`

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Call:** `my $result = clamond();` for double precision and `my $result = clamond_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(clamond clamond_f32);
printf "%.8f\n", clamond( 100000.0, 0.0001 );
printf "%.8f\n", clamond_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01851387
0.01851386
```

**Method:** It solves the Colebrook equation with a short, fast series of steps (the method of Clamond).

### `blasius`

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Call:** `my $result = blasius();` for double precision and `my $result = blasius_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` is not a finite number or is 0 or less. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(blasius blasius_f32);
printf "%.8f\n", blasius( 100000.0 );
printf "%.8f\n", blasius_f32( 100000.0 );
```

Printed:

```text
0.01779248
0.01779248
```

**Method:** It divides 0.3164 by the fourth root of the Reynolds number.

### `prandtl_von_karman_nikuradse`

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Call:** `my $result = prandtl_von_karman_nikuradse();` for double precision and `my $result = prandtl_von_karman_nikuradse_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` is not a finite number or is 0 or less. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(prandtl_von_karman_nikuradse prandtl_von_karman_nikuradse_f32);
printf "%.8f\n", prandtl_von_karman_nikuradse( 100000.0 );
printf "%.8f\n", prandtl_von_karman_nikuradse_f32( 100000.0 );
```

Printed:

```text
0.01798977
0.01798977
```

**Method:** It solves the Prandtl-von Karman-Nikuradse equation with the Lambert W function.

### `von_karman`

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Call:** `my $result = von_karman();` for double precision and `my $result = von_karman_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `ed` is not a finite number or is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number, for example when `ed` is 0. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(von_karman von_karman_f32);
printf "%.8f\n", von_karman( 0.0001 );
printf "%.8f\n", von_karman_f32( 0.0001 );
```

Printed:

```text
0.01197980
0.01197980
```

**Method:** It uses the von Karman equation, which depends only on the relative roughness.

### `moody`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = moody();` for double precision and `my $result = moody_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(moody moody_f32);
printf "%.8f\n", moody( 100000.0, 0.0001 );
printf "%.8f\n", moody_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01809186
0.01809186
```

**Method:** It uses the formula of Moody (1947), written as one expression.

### `alshul_1952`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = alshul_1952();` for double precision and `my $result = alshul_1952_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(alshul_1952 alshul_1952_f32);
printf "%.8f\n", alshul_1952( 100000.0, 0.0001 );
printf "%.8f\n", alshul_1952_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01838300
0.01838300
```

**Method:** It uses the formula of Alshul (1952), written as one expression.

### `wood_1966`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = wood_1966();` for double precision and `my $result = wood_1966_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(wood_1966 wood_1966_f32);
printf "%.8f\n", wood_1966( 100000.0, 0.0001 );
printf "%.8f\n", wood_1966_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.02158757
0.02158757
```

**Method:** It uses the formula of Wood (1966), written as one expression.

### `churchill_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = churchill_1973();` for double precision and `my $result = churchill_1973_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(churchill_1973 churchill_1973_f32);
printf "%.8f\n", churchill_1973( 100000.0, 0.0001 );
printf "%.8f\n", churchill_1973_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01846709
0.01846709
```

**Method:** It uses the formula of Churchill (1973), written as one expression.

### `eck_1973`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = eck_1973();` for double precision and `my $result = eck_1973_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(eck_1973 eck_1973_f32);
printf "%.8f\n", eck_1973( 100000.0, 0.0001 );
printf "%.8f\n", eck_1973_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01775667
0.01775667
```

**Method:** It uses the formula of Eck (1973), written as one expression.

### `jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = jain_1976();` for double precision and `my $result = jain_1976_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(jain_1976 jain_1976_f32);
printf "%.8f\n", jain_1976( 100000.0, 0.0001 );
printf "%.8f\n", jain_1976_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01843656
0.01843656
```

**Method:** It uses the formula of Jain (1976), written as one expression.

### `swamee_jain_1976`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = swamee_jain_1976();` for double precision and `my $result = swamee_jain_1976_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(swamee_jain_1976 swamee_jain_1976_f32);
printf "%.8f\n", swamee_jain_1976( 100000.0, 0.0001 );
printf "%.8f\n", swamee_jain_1976_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01845242
0.01845242
```

**Method:** It uses the formula of Swamee and Jain (1976), written as one expression.

### `churchill_1977`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = churchill_1977();` for double precision and `my $result = churchill_1977_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(churchill_1977 churchill_1977_f32);
printf "%.8f\n", churchill_1977( 100000.0, 0.0001 );
printf "%.8f\n", churchill_1977_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01846262
0.01846262
```

**Method:** It uses the formula of Churchill (1977), written as one expression.

### `chen_1979`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = chen_1979();` for double precision and `my $result = chen_1979_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(chen_1979 chen_1979_f32);
printf "%.8f\n", chen_1979( 100000.0, 0.0001 );
printf "%.8f\n", chen_1979_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01855282
0.01855282
```

**Method:** It uses the formula of Chen (1979), written as one expression.

### `round_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = round_1980();` for double precision and `my $result = round_1980_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(round_1980 round_1980_f32);
printf "%.8f\n", round_1980( 100000.0, 0.0001 );
printf "%.8f\n", round_1980_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01831475
0.01831476
```

**Method:** It uses the formula of Round (1980), written as one expression.

### `shacham_1980`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = shacham_1980();` for double precision and `my $result = shacham_1980_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(shacham_1980 shacham_1980_f32);
printf "%.8f\n", shacham_1980( 100000.0, 0.0001 );
printf "%.8f\n", shacham_1980_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01860641
0.01860641
```

**Method:** It uses the formula of Shacham (1980), written as one expression.

### `barr_1981`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = barr_1981();` for double precision and `my $result = barr_1981_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(barr_1981 barr_1981_f32);
printf "%.8f\n", barr_1981( 100000.0, 0.0001 );
printf "%.8f\n", barr_1981_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01849836
0.01849836
```

**Method:** It uses the formula of Barr (1981), written as one expression.

### `zigrang_sylvester_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = zigrang_sylvester_1();` for double precision and `my $result = zigrang_sylvester_1_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(zigrang_sylvester_1 zigrang_sylvester_1_f32);
printf "%.8f\n", zigrang_sylvester_1( 100000.0, 0.0001 );
printf "%.8f\n", zigrang_sylvester_1_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01864689
0.01864689
```

**Method:** It uses the formula of Zigrang and Sylvester (1982), first formula, written as one expression.

### `zigrang_sylvester_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = zigrang_sylvester_2();` for double precision and `my $result = zigrang_sylvester_2_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(zigrang_sylvester_2 zigrang_sylvester_2_f32);
printf "%.8f\n", zigrang_sylvester_2( 100000.0, 0.0001 );
printf "%.8f\n", zigrang_sylvester_2_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01850021
0.01850021
```

**Method:** It uses the formula of Zigrang and Sylvester (1982), second formula, written as one expression.

### `haaland`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = haaland();` for double precision and `my $result = haaland_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(haaland haaland_f32);
printf "%.8f\n", haaland( 100000.0, 0.0001 );
printf "%.8f\n", haaland_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01826505
0.01826506
```

**Method:** It uses the formula of Haaland (1983), written as one expression.

### `serghides_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = serghides_1();` for double precision and `my $result = serghides_1_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(serghides_1 serghides_1_f32);
printf "%.8f\n", serghides_1( 100000.0, 0.0001 );
printf "%.8f\n", serghides_1_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01851359
0.01851359
```

**Method:** It uses the formula of Serghides (1984), first formula, written as one expression.

### `serghides_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = serghides_2();` for double precision and `my $result = serghides_2_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(serghides_2 serghides_2_f32);
printf "%.8f\n", serghides_2( 100000.0, 0.0001 );
printf "%.8f\n", serghides_2_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01848638
0.01848638
```

**Method:** It uses the formula of Serghides (1984), second formula, written as one expression.

### `tsal_1989`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = tsal_1989();` for double precision and `my $result = tsal_1989_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(tsal_1989 tsal_1989_f32);
printf "%.8f\n", tsal_1989( 100000.0, 0.0001 );
printf "%.8f\n", tsal_1989_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01838300
0.01838300
```

**Method:** It uses the formula of Tsal (1989), written as one expression.

### `manadilli_1997`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = manadilli_1997();` for double precision and `my $result = manadilli_1997_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(manadilli_1997 manadilli_1997_f32);
printf "%.8f\n", manadilli_1997( 100000.0, 0.0001 );
printf "%.8f\n", manadilli_1997_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01856965
0.01856965
```

**Method:** It uses the formula of Manadilli (1997), written as one expression.

### `romeo_2002`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = romeo_2002();` for double precision and `my $result = romeo_2002_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(romeo_2002 romeo_2002_f32);
printf "%.8f\n", romeo_2002( 100000.0, 0.0001 );
printf "%.8f\n", romeo_2002_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01853029
0.01853029
```

**Method:** It uses the formula of Romeo (2002), written as one expression.

### `sonnad_goudar_2006`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = sonnad_goudar_2006();` for double precision and `my $result = sonnad_goudar_2006_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(sonnad_goudar_2006 sonnad_goudar_2006_f32);
printf "%.8f\n", sonnad_goudar_2006( 100000.0, 0.0001 );
printf "%.8f\n", sonnad_goudar_2006_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01859713
0.01859713
```

**Method:** It uses the formula of Sonnad and Goudar (2006), written as one expression.

### `rao_kumar_2007`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = rao_kumar_2007();` for double precision and `my $result = rao_kumar_2007_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(rao_kumar_2007 rao_kumar_2007_f32);
printf "%.8f\n", rao_kumar_2007( 100000.0, 0.0001 );
printf "%.8f\n", rao_kumar_2007_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01197759
0.01197759
```

**Method:** It uses the formula of Rao and Kumar (2007), written as one expression.

### `buzzelli_2008`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = buzzelli_2008();` for double precision and `my $result = buzzelli_2008_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(buzzelli_2008 buzzelli_2008_f32);
printf "%.8f\n", buzzelli_2008( 100000.0, 0.0001 );
printf "%.8f\n", buzzelli_2008_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01851395
0.01851395
```

**Method:** It uses the formula of Buzzelli (2008), written as one expression.

### `avci_karagoz_2009`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = avci_karagoz_2009();` for double precision and `my $result = avci_karagoz_2009_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(avci_karagoz_2009 avci_karagoz_2009_f32);
printf "%.8f\n", avci_karagoz_2009( 100000.0, 0.0001 );
printf "%.8f\n", avci_karagoz_2009_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01857058
0.01857058
```

**Method:** It uses the formula of Avci and Karagoz (2009), written as one expression.

### `papaevangelo_2010`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = papaevangelo_2010();` for double precision and `my $result = papaevangelo_2010_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(papaevangelo_2010 papaevangelo_2010_f32);
printf "%.8f\n", papaevangelo_2010( 100000.0, 0.0001 );
printf "%.8f\n", papaevangelo_2010_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01852513
0.01852513
```

**Method:** It uses the formula of Papaevangelo (2010), written as one expression.

### `brkic_2011_1`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = brkic_2011_1();` for double precision and `my $result = brkic_2011_1_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(brkic_2011_1 brkic_2011_1_f32);
printf "%.8f\n", brkic_2011_1( 100000.0, 0.0001 );
printf "%.8f\n", brkic_2011_1_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01812456
0.01812456
```

**Method:** It uses the formula of Brkic (2011), first formula, written as one expression.

### `brkic_2011_2`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = brkic_2011_2();` for double precision and `my $result = brkic_2011_2_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(brkic_2011_2 brkic_2011_2_f32);
printf "%.8f\n", brkic_2011_2( 100000.0, 0.0001 );
printf "%.8f\n", brkic_2011_2_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01861975
0.01861974
```

**Method:** It uses the formula of Brkic (2011), second formula, written as one expression.

### `fang_2011`

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Call:** `my $result = fang_2011();` for double precision and `my $result = fang_2011_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(fang_2011 fang_2011_f32);
printf "%.8f\n", fang_2011( 100000.0, 0.0001 );
printf "%.8f\n", fang_2011_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01848139
0.01848139
```

**Method:** It uses the formula of Fang (2011), written as one expression.

### `friction_factor`

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Call:** `my $result = friction_factor();` for double precision and `my $result = friction_factor_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(friction_factor friction_factor_f32);
printf "%.8f\n", friction_factor( 100000.0, 0.0001 );
printf "%.8f\n", friction_factor_f32( 100000.0, 0.0001 );
```

Printed:

```text
0.01851387
0.01851386
```

**Method:** It calls `friction_factor_with` with the method `Clamond`.

### `friction_factor_with`

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**Call:** `my $result = friction_factor_with();` for double precision and `my $result = friction_factor_with_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the formula gives no positive finite number. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(friction_factor_with friction_factor_with_f32);
printf "%.8f\n", friction_factor_with( 2, 100000.0, 0.0001 );
printf "%.8f\n", friction_factor_with_f32( 2, 100000.0, 0.0001 );
```

Printed:

```text
0.01851387
0.01851386
```

**Method:** It checks the inputs, uses the laminar formula below 2040, and calls the chosen function above it.

### `darcy_weisbach`

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Call:** `my $result = darcy_weisbach();` for double precision and `my $result = darcy_weisbach_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The pressure drop in Pa, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when the result is not positive and finite, for example when `v` is 0. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(darcy_weisbach darcy_weisbach_f32);
printf "%.8f\n", darcy_weisbach( 0.02, 100.0, 0.1, 1000.0, 2.0 );
printf "%.8f\n", darcy_weisbach_f32( 0.02, 100.0, 0.1, 1000.0, 2.0 );
```

Printed:

```text
40000.00000000
40000.00000000
```

**Method:** It multiplies the friction factor, the length divided by the diameter, and half of the density times the speed squared.

### `one_phase_dp`

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**Call:** `my $result = one_phase_dp();` for double precision and `my $result = one_phase_dp_f32();` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** The pressure drop in Pa, greater than 0. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when An input is outside its range. Correct the input that the error names, so that it is inside the limits of the table.
- `Math::RiceMath::FluidFriction::Error::NoValue`: fails when . It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite. Do not correct the call. These inputs have no result. Use other values or another method.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(one_phase_dp one_phase_dp_f32);
printf "%.8f\n", one_phase_dp( 10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0 );
printf "%.8f\n", one_phase_dp_f32( 10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0 );
```

Printed:

```text
63.43447321
63.43448257
```

**Method:** It works out the speed and the Reynolds number, finds the friction factor with `friction_factor`, and then uses `darcy_weisbach`.

### `rectangular_laminar_product`

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

**Call:** `my $result = rectangular_laminar_product(0.5);` for double precision and `my $result = rectangular_laminar_product_f32(0.5);` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `aspect_ratio` | double | none | Short side divided by long side. | finite, 0 to 1 |

**Result:** The product, a number with no unit. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `aspect_ratio` is not finite or is outside 0 to 1. Correct the input.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(rectangular_laminar_product rectangular_laminar_product_f32);
printf "%.8f\n", rectangular_laminar_product(0.5);
printf "%.8f\n", rectangular_laminar_product_f32(0.5);
```

Printed:

```text
62.19222459
62.19222641
```

**Method:** It adds up a series for fully developed laminar flow. Zero gives 96.

### `annular_laminar_product`

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

**Call:** `my $result = annular_laminar_product(0.5);` for double precision and `my $result = annular_laminar_product_f32(0.5);` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius_ratio` | double | none | Inner radius divided by outer radius. | finite, at least 0 and less than 1 |

**Result:** The product, a number with no unit. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `radius_ratio` is not finite, is below 0 or is 1 or more. Correct the input.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(annular_laminar_product annular_laminar_product_f32);
printf "%.8f\n", annular_laminar_product(0.5);
printf "%.8f\n", annular_laminar_product_f32(0.5);
```

Printed:

```text
95.25016064
95.25016022
```

**Method:** It uses the closed form for fully developed laminar flow. Zero gives 64.

### `rectangular_hydraulic_diameter`

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

**Call:** `my $result = rectangular_hydraulic_diameter(0.2, 0.1);` for double precision and `my $result = rectangular_hydraulic_diameter_f32(0.2, 0.1);` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `width` | double | m | Width of the duct. | finite, greater than 0 |
| `height` | double | m | Height of the duct. | finite, greater than 0 |

**Result:** The hydraulic diameter in m. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when `width` or `height` is not finite or is 0 or less. Correct the input.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(rectangular_hydraulic_diameter rectangular_hydraulic_diameter_f32);
printf "%.8f\n", rectangular_hydraulic_diameter(0.2, 0.1);
printf "%.8f\n", rectangular_hydraulic_diameter_f32(0.2, 0.1);
```

Printed:

```text
0.13333333
0.13333334
```

**Method:** It computes 2 * width * height / (width + height).

### `annular_hydraulic_diameter`

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

**Call:** `my $result = annular_hydraulic_diameter(0.05, 0.1);` for double precision and `my $result = annular_hydraulic_diameter_f32(0.05, 0.1);` for single precision. Both names are in `Math::RiceMath::FluidFriction`. The `_f32` call rounds the inputs and the result to single precision and gives the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inner_radius` | double | m | Radius of the inner wall. | finite, at least 0, less than `outer_radius` |
| `outer_radius` | double | m | Radius of the outer wall. | finite, greater than `inner_radius` |

**Result:** The hydraulic diameter in m. Perl gives it as one number, or the call throws an error object.

**Errors:**

- `Math::RiceMath::FluidFriction::Error::InvalidInput`: fails when the radii are not finite, the inner radius is below 0, or it is not less than the outer radius. Correct the input.
- A wrong number of arguments stops with a plain `croak` text, not with an error object. Correct the call.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(annular_hydraulic_diameter annular_hydraulic_diameter_f32);
printf "%.8f\n", annular_hydraulic_diameter(0.05, 0.1);
printf "%.8f\n", annular_hydraulic_diameter_f32(0.05, 0.1);
```

Printed:

```text
0.10000000
0.10000000
```

**Method:** It subtracts the inner diameter from the outer diameter.

### `laminar_transition_pipe`

**In plain words:** Gives the Reynolds number below which the dispatchers use laminar flow in a round pipe.

**Call:** `my $result = laminar_transition_pipe();`. It has no `_f32` form. The name is in `Math::RiceMath::FluidFriction`.

**Inputs:** none.

**Result:** The number 2040, with no unit, as a double-precision Perl number.

**Errors:**

- A call with arguments stops with a plain `croak` text. Call it with no argument.

**Example:**

```perl
use Math::RiceMath::FluidFriction qw(laminar_transition_pipe);
printf "%.1f\n", laminar_transition_pipe();
```

Printed:

```text
2040.0
```

**Method:** It returns the constant of the C library.

## Errors

Catch an error with `eval`. Save `$@` at once, and test its class with `->isa`. Each class below is in the package `Math::RiceMath::FluidFriction::Error::` followed by its name, and inherits from `Math::RiceMath::FluidFriction::Error`.

| Class | Native kind | Meaning |
|---|---|---|
| `InvalidInput` | 1 | An input is not finite or is outside its limits. |
| `NoValue` | 2 | The formula gives no positive finite result. |
| `NullPointer` | 3 | The native library got a null output pointer. |
| `Panic` | 4 | The native library caught a panic at its edge. |
| `UnknownError` | 5 | The native library gave an unknown error. |
| `UnknownMethod` | 6 | The method number is not known. |
| `LibraryNotFound` | none | Neither the chosen library file nor the default file exists. |

The accessors of a calculation error are:

- `status`: the full native status number.
- `kind`: the low byte of the status. This is the native kind in the table.
- `kind_name`: a text such as `invalid_input`.
- `position`: the zero-based position of the input that is wrong, or -1 if it is not known.
- `field` and `reason`: both are undef for a calculation error in this module. `LibraryNotFound` has a `reason`.
- `message`, and the text of the object when you print it: the error text.

For example, `colebrook(-1, 1e-4)` gives the status 257, the kind 1 and the position 0. A call with a wrong number of arguments stops with a plain text, not with an error object.

```text
my $ok = eval { colebrook( -1, 1e-4 ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::FluidFriction::Error::InvalidInput') ) {
        print $error->kind_name, "\n";
    }
}
```

## Number types

- Every input and result is a Perl number. The functions without a suffix work in double precision (`f64`). Use a Perl build with at least 64-bit floating point numbers, so that no bit of a result is lost.
- The functions with the suffix `_f32` round each input to single precision (`f32`), work in single precision, and give the result as a Perl number.
- The method of `friction_factor_with` is an integer in both kinds.
- `re` and the other inputs have no unit, except in the pressure functions, which use SI units.

## Accuracy

The library has a validation report: [validation-report.json](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/validation-report.json).
It holds 4,484 test inputs for `float64` (double precision) and 4,482 for `float32` (single precision).
Each formula was compared with a reference answer that was worked out with 60 digits (the mpmath library).

- The error unit is the *machine epsilon*: the smallest step between two numbers of that type. It is about 2.2e-16 for `float64` and 1.2e-7 for `float32`.
- The largest error for `float64` is 13.56 machine epsilons, for `colebrook`. That is a relative error of about 3.0e-15.
- The largest error for `float32` is 9.95 machine epsilons, for `clamond`.
- These numbers are for the test inputs. They are not a limit for all possible inputs.
- A correlation is a fitted formula. It is close to the Colebrook equation only inside its own range, and this library does not check that range. Read the formula page of the method before you rely on it.
- The Perl module adds no formula. It calls the same native code as the C library, so its results have the same bits as the Rust results. The tests compare the Perl results with the native results for each test row.

## Release notes

- **0.1.2:** Install the Perl module with `cpanm Math::RiceMath::FluidFriction`. You can also build it from a checkout.
- **0.1.1 (2026-12-08):** The Rust crate 0.1.1 is available from Cargo. The Perl module had version 0.1.1 and the same functions.
- **0.1.0 (2026-12-08):** First release of the Rust crate. It has all the functions that this page lists, except `name`.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-friction/issues).

## Technical notes

These notes are for people who work on the Perl module.

### Scope

> The scope statement of release 0.1 lists other languages and the Python package as later work, outside the 0.1 core crate. This binding is an extra layer over the core contract and is not part of the 0.1 scope statement; that statement is unchanged.

### Why this route

The binding uses FFI::Platypus 2.00 or newer to call the shared
[C library](c-api.md). Calculations run in the Rust core. The binding adds no
formulas and needs no Perl XS compilation. A compatible shared library must
be supplied separately; it is not bundled in the Perl tarball. FFI::Platypus
is the only runtime dependency beyond Perl's standard library.

### Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -Iperl/lib -c` for every `.pm`, `.t`, `.pl` and `Makefile.PL`, plus
  `podchecker -warnings -warnings` for module POD.
- `perlcritic --profile perl/.perlcriticrc` at severity 3.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source file.
- Build the release C library and generate native fixture results with the
  Rust `fixture_results` example, then `prove -I perl/lib -r perl/t` with
  `RICEMATH_FLUID_FRICTION_LIB` and `RICEMATH_FLUID_FRICTION_RESULTS` set.

Tests require Test2::V0. No dependency is installed by the gate. A necessary
lint exception uses `## no critic (Policy::Name) -- reason`, naming the
specific policy and explaining why it applies.

`perl/t/20-docs.t` checks every export name, the exact example source, and each
output line against this page, reporting the output line number on a
mismatch. `perl/t/21-dist.t` copies the distribution into a temporary directory
outside the checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`,
and checks that the tarball contains the example and both tests. It skips
with a reason if `make` is missing and removes its temporary directory on
exit. It never runs packaging commands in the checkout. The existing replay
tests check native bits and error fields using the gate's generated results.

`perl/t/22-examples.t` runs each example block of this page and compares its output with the block after it.

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, swamee_jain_1976_propagate, swamee_jain_1976_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Method metadata and whole pipe

`method_count` (`method_count()`) returns the number of friction methods; `method_name` (`method_name($method)`)
returns the name of a zero-based identifier. Invalid identifiers call `croak`.
`pipe_pressure_drop` (`pipe_pressure_drop($volume_flow, $density, $viscosity, $diameter, $roughness, $length, $gravity)`)
accepts plain numbers in SI units (m³/s, kg/m³, Pa s, m, m, m, m/s²) and returns
a hash reference with `velocity`, `reynolds`, `relative_roughness`, `friction_factor`,
`pressure_drop`, `head_loss`, `pressure_gradient`, `pumping_power`, and `regime`
(0 laminar, 1 turbulent). Inputs must be positive and finite, except roughness
may be zero and must be less than diameter. Errors use the scalar functions' typed
exceptions. Derived outputs must be positive and finite.
