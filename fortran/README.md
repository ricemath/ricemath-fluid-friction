# ricemath-fluid-friction for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

## In plain words

Water, oil and air rub against the wall of a pipe when they flow. This rubbing wastes some of the push that moves the fluid. This library tells you how strong the rubbing is. It gives you one number, the *friction factor*. It can also turn that number into a *pressure drop*, which is the pressure that the fluid loses along the pipe.

This page is for Fortran programmers. The module `ricemath_fluid_friction` calls the C library of this project through `iso_c_binding`. It has 34 methods for the friction factor, a choice by method number, and the pressure drop. Each function comes in double precision and in single precision (suffix `_f32`).

## Install

You need a Fortran 2008 compiler (for example `gfortran`), the [Fortran Package Manager](https://fpm.fortran-lang.org) (`fpm`), and the C library of this project. Build the C library first, from the top folder of the source:

```sh
cargo build --release -p ricemath-fluid-friction-capi
```

Then, in your own `fpm.toml`, name the folder `fortran` of the source as a path dependency:

```toml
[dependencies]
ricemath-fluid-friction = { path = "ricemath-fluid-friction/fortran" }
```

The linker must find `libricemath_fluid_friction_capi` in `target/release`. Set `LIBRARY_PATH` to that folder when you build, and `LD_LIBRARY_PATH` when you run a program that uses the shared library.

To build and test the module itself, go to the folder `fortran` and run `fpm test`.

## Example

```fortran
program pipe_example
  use ricemath_fluid_friction
  implicit none
  integer :: status
  real(c_double) :: f, dp

  status = colebrook(1.0e5_c_double, 1.0e-4_c_double, f)
  print '(a, i0, a, f10.8)', 'colebrook status=', status, ' f=', f

  status = haaland(1.0e5_c_double, 1.0e-4_c_double, f)
  print '(a, i0, a, f10.8)', 'haaland status=', status, ' f=', f

  status = one_phase_dp(10.0_c_double, 1000.0_c_double, 1.0e-5_c_double, 0.1_c_double, &
                        0.0_c_double, 1.0_c_double, dp)
  print '(a, i0, a, f9.4, a)', 'one_phase_dp status=', status, ' dp=', dp, ' Pa'

  status = colebrook(-1.0_c_double, 1.0e-4_c_double, f)
  print '(a, i0, a, a, a, i0)', 'bad input status=', status, ' name=', status_name(status), &
    ' input=', status_input(status)
end program pipe_example
```

The output:

```text
colebrook status=0 f=0.01851387
haaland status=0 f=0.01826505
one_phase_dp status=0 dp=  63.4345 Pa
bad input status=257 name=invalid_input input=0
```

## How to read an error

Each value function is an integer function. It returns a status. The status 0 means success, and the result argument holds the answer. Any other status means no answer: the result argument keeps the value that it had, and your program goes on. The program does not stop.

- `status_kind(status)` gives the kind of error: `RM_FRICTION_INVALID_INPUT` (1) when an input is outside its range, `RM_FRICTION_NO_VALUE` (2) when the formula gives no positive finite number, and `RM_FRICTION_UNKNOWN_METHOD` (6) when the method number is not known.
- `status_input(status)` gives the position of the bad input, counted from 0, when the kind is invalid input.
- `status_name(status)` gives a short text for the status.

## Words to know

Fluid, friction factor, Reynolds number (`re`), relative roughness (`ed`, the roughness divided by the diameter), laminar flow (a Reynolds number below 2040 in a round pipe) and pressure drop have the same meaning as on the other pages of this library. Lengths are in m, densities in kg/m3, viscosity in Pa s, speed in m/s, mass flow in kg/s and pressure in Pa.

Other helpers:

- `version()` gives the version text of the C library.
- `method_count()` gives the number of methods (34).
- `laminar_transition_pipe()` gives 2040, the Reynolds number below which the flow in a round pipe counts as laminar.

## Exact and limiting solutions


### laminar

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

**Fortran call:** `status = laminar(re, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### colebrook

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

**Fortran call:** `status = colebrook(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### clamond

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

**Fortran call:** `status = clamond(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### blasius

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

**Fortran call:** `status = blasius(re, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The formula was made for 3000 to 200000.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### prandtl_von_karman_nikuradse

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

**Fortran call:** `status = prandtl_von_karman_nikuradse(re, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### von_karman

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

**Fortran call:** `status = von_karman(ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The value 0 gives no result.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `ed` is not a finite number or is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (error `NoValue`).

## Explicit formulas, 1947 to 1973


An explicit formula gives the friction factor in one step. It does not repeat any solving.

### moody

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = moody(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### alshul_1952

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = alshul_1952(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### wood_1966

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = wood_1966(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### churchill_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = churchill_1973(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### eck_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = eck_1973(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

## Explicit formulas, 1976 to 1980


An explicit formula gives the friction factor in one step. It does not repeat any solving.

### jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = jain_1976(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### swamee_jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = swamee_jain_1976(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### churchill_1977

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = churchill_1977(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### chen_1979

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = chen_1979(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### round_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = round_1980(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

## Explicit formulas, 1980 to 1983


An explicit formula gives the friction factor in one step. It does not repeat any solving.

### shacham_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = shacham_1980(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### barr_1981

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = barr_1981(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### zigrang_sylvester_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = zigrang_sylvester_1(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### zigrang_sylvester_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = zigrang_sylvester_2(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### haaland

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = haaland(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

## Explicit formulas, 1984 to 2002


An explicit formula gives the friction factor in one step. It does not repeat any solving.

### serghides_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = serghides_1(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### serghides_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = serghides_2(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### tsal_1989

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = tsal_1989(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### manadilli_1997

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = manadilli_1997(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### romeo_2002

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = romeo_2002(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

## Explicit formulas, 2006 to 2009


An explicit formula gives the friction factor in one step. It does not repeat any solving.

### sonnad_goudar_2006

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = sonnad_goudar_2006(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### rao_kumar_2007

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = rao_kumar_2007(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### buzzelli_2008

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = buzzelli_2008(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### avci_karagoz_2009

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = avci_karagoz_2009(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

## Explicit formulas, 2010 to 2011


An explicit formula gives the friction factor in one step. It does not repeat any solving.

### papaevangelo_2010

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = papaevangelo_2010(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### brkic_2011_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = brkic_2011_1(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### brkic_2011_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = brkic_2011_2(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### fang_2011

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

**Fortran call:** `status = fang_2011(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

## Choosing a method


### friction_factor

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

**Fortran call:** `status = friction_factor(re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### friction_factor_with

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

**In Fortran:** pass the method as an integer. Use a constant such as `RM_FRICTION_METHOD_MOODY`, or a number from 0 to `method_count() - 1`.

**Fortran call:** `status = friction_factor_with(method, re, ed, f)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `method`: one value of `Method`, for example `Method::Moody`.
- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).


### name

**In plain words:** Tells you the short text name of a method, for example for a menu or a report. You call it as `Method::name`.

**In Fortran:** call `method_name(method)`. It gives a text, for example `moody`. `method_count()` gives the number of methods.

**Inputs:**

- `self`: one value of `Method`. The list `Method::ALL` holds all 34 values.

**Result:** A fixed text, for example `moody`.

**It fails when:** It never fails.


`LAMINAR_TRANSITION_PIPE` is a constant, not a function. Its value is 2040. Below this Reynolds number the flow in a round pipe counts as laminar.

## Pressure drop


### darcy_weisbach

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

**Fortran call:** `status = darcy_weisbach(fd, l, d, rho, v, dp)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `fd`: the Darcy friction factor. No unit. It must be finite and greater than 0.
- `l`: the pipe length in m. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `v`: the mean speed in m/s. It must be finite and 0 or more.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (error `InvalidInput`). It also fails when the result is not positive and finite, for example when `v` is 0 (error `NoValue`).


### one_phase_dp

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

**Fortran call:** `status = one_phase_dp(m, rho, mu, d, roughness, l, dp)`. Add the suffix `_f32` to the name for single precision (`real(c_float)`).

**Inputs:**

- `m`: the mass flow in kg/s. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `mu`: the dynamic viscosity in Pa s. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `roughness`: the wall roughness in m (not divided by the diameter). It must be finite and 0 or more. Use 0 for a smooth pipe.
- `l`: the pipe length in m. It must be finite and greater than 0.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** An input is outside its range (error `InvalidInput`). It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite (error `NoValue`).

## Measured inputs and uncertainty

This section is for readers who know the measured value of an input only up to an error. A plain call does not change, and it needs nothing from this section.

Each function that has a measured form in the C library has a second form with the same name. Pass each real input as a `measured` value (the value and its standard deviation, in the unit of the value; for a temperature the deviation is a temperature difference). The output is a `measured_result`. A standard deviation of 0 means the input is exact.

```fortran
type(measured_result) :: r
real(c_double) :: f

! Plain call: one number.
status = colebrook(1.0e5_c_double, 1.0e-4_c_double, f)

! Measured call: the same arguments in the same order, each with its standard deviation.
status = colebrook(measured(1.0e5_c_double, 100.0_c_double), measured(1.0e-4_c_double, 1.0e-6_c_double), r)
print '(f10.8, 1x, es10.3)', r%value, r%std_dev
print '(es10.3, 1x, es10.3)', r%grad(1), r%grad(2)   ! partial derivatives, r%n_grad of them
```

- `r%value` is the same number as the plain call gives. `r%std_dev` is the standard deviation of the result, and `r%grad(1:r%n_grad)` holds the partial derivatives in the order of the plain arguments.
- Optional `correlation` is a square matrix with one row and one column for each measured input. Leave it out when the inputs are independent. Optional `detail` receives a short text, for example `std_dev` when a standard deviation is negative, infinite or not a number.
- The status is 0 on success. A bad standard deviation gives `RM_FRICTION_BAD_STD_DEV` (7), a bad matrix gives `RM_FRICTION_BAD_CORRELATION` (8), and a result that has no usable value gives `RM_FRICTION_UNAVAILABLE` (9). Read the kind with `iand(status, 255)`. A plain error of a nominal input keeps its plain status. On any status other than 0 the result keeps its old value.
- **Look at the note after every call that returns 0.** `r%note` is 0 when there is nothing to report. Otherwise `note_kind(r%note)` is `RM_FRICTION_NOTE_NEAR_LIMIT` (1: an input is within two standard deviations of the edge of its range, and `note_input(r%note)` is its position, counted from 1) or `RM_FRICTION_NOTE_UNAVAILABLE` (2). `note_text(r%note)` gives a text.
- Plain calls do not change: the same names, arguments, results and error messages as before.

The functions `rectangular_laminar_product` and `annular_laminar_product` have no measured form. The measured forms are in double precision only.

## Release notes

Newest first. Each item is a change that a Fortran user can see.

- **Unreleased:** the first version of the Fortran module. It has all the functions on this page, in double and single precision. Most functions also have a measured form with the same name, for inputs with a standard deviation.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md).

## Source

The source of this module is in the folder [fortran](https://github.com/ricemath/ricemath-fluid-friction/tree/main/fortran).

Not in this language: alshul_1952_propagate, alshul_1952_u, avci_karagoz_2009_propagate, avci_karagoz_2009_u, barr_1981_propagate, barr_1981_u, blasius_propagate, blasius_u, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2_propagate, brkic_2011_2_u, buzzelli_2008_propagate, buzzelli_2008_u, chen_1979_propagate, chen_1979_u, churchill_1973_propagate, churchill_1973_u, churchill_1977_propagate, churchill_1977_u, clamond_propagate, clamond_u, colebrook_propagate, colebrook_u, darcy_weisbach_propagate, darcy_weisbach_u, eck_1973_propagate, eck_1973_u, fang_2011_propagate, fang_2011_u, friction_factor_propagate, friction_factor_u, friction_factor_with_propagate, friction_factor_with_u, haaland_propagate, haaland_u, jain_1976_propagate, jain_1976_u, laminar_propagate, laminar_u, manadilli_1997_propagate, manadilli_1997_u, moody_propagate, moody_u, one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010_propagate, papaevangelo_2010_u, prandtl_von_karman_nikuradse_propagate, prandtl_von_karman_nikuradse_u, rao_kumar_2007_propagate, rao_kumar_2007_u, romeo_2002_propagate, romeo_2002_u, round_1980_propagate, round_1980_u, serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u, shacham_1980_propagate, shacham_1980_u, sonnad_goudar_2006_propagate, sonnad_goudar_2006_u, swamee_jain_1976_propagate, swamee_jain_1976_u, tsal_1989_propagate, tsal_1989_u, von_karman_propagate, von_karman_u, wood_1966_propagate, wood_1966_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u, zigrang_sylvester_2_propagate, zigrang_sylvester_2_u

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Composite pipe result

`status = pipe_pressure_drop(volume_flow, density, viscosity, diameter, roughness,
length, gravity, out)` accepts SI inputs (m³/s, kg/m³, Pa s, m, m, m, m/s²).
Declare `out` as `type(pipe_output)`. On success, its fields are `velocity`,
`reynolds`, `relative_roughness`, `friction_factor`, `pressure_drop`, `head_loss`,
`pressure_gradient`, `pumping_power` and `regime` (0 laminar, 1 turbulent).
On error the result remains unchanged. Use `status_input(status)` to identify the
first bad input, counted from zero. This entry point uses `real(c_double)`.
