# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-friction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-friction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-friction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-friction/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

GnuCOBOL 3 or later calls the C library with `CALL STATIC`. Copy `RMFFCONS` and `RMFFARGS` into
working storage and link with `-lricemath_fluid_friction_capi`.

## Plain calls

```cobol
move 1.0E5 to w-re
move 1.0E-4 to w-ed
call static "rm_friction_colebrook" using by value w-re w-ed
     by reference w-out returning st
```

`st` is 0 when the call worked, and `w-out` holds the result. See `example/pipe_example.cob`.

## Complete program

This program takes the friction factor of a pipe with Reynolds number 1.0E5 and relative roughness 1.0E-4,
then calls the same function with a Reynolds number that is not allowed (-1.0) and shows its status. Save it as
`page.cob` and build it with `cobc -x -fstatic-call -I cobol/copy -o page page.cob -L<folder with the library> -lricemath_fluid_friction_capi`.
Run `page` with the folder of the library on `LD_LIBRARY_PATH`. The output is below the program.

```cobol
>>SOURCE FORMAT FREE
identification division.
program-id. colebrook-page.
data division.
working-storage section.
copy RMFFCONS.
copy RMFFARGS.
01 shown-f    pic 9.99999999.
01 shown-st   pic 9(4).
01 kind-of    pic s9(9) comp-5.
01 shown-kind pic 9.
procedure division.
main.
    move 1.0E5 to w-re
    move 1.0E-4 to w-ed
    call static "rm_friction_colebrook" using by value w-re w-ed
         by reference w-out returning st
    move st to shown-st
    compute shown-f rounded = w-out
    display "colebrook status=" shown-st " f=" shown-f
    move -1.0 to w-re
    call static "rm_friction_colebrook" using by value w-re w-ed
         by reference w-out returning st
    move st to shown-st
    call static "rm_friction_status_kind" using by value st returning kind-of
    move kind-of to shown-kind
    display "bad input status=" shown-st " kind=" shown-kind
    stop run.
```

```text
colebrook status=0000 f=0.01851387
bad input status=0257 kind=1
```

The first line is the friction factor: status 0000 means the call worked. The second line is the refused call:
its status is not 0, and kind 1 is `InvalidInput` (see `RMFFCONS`).

## Functions

Each function has a C call `rm_friction_<name>`. The Rust error `InvalidInput` is status kind 1, and `NoValue` is status kind 2 (see `RMFFCONS`). Call `rm_friction_status_kind` with `st` to get the kind. All the functions of the library are on this page, and each one has a `-U` entry (see "Uncertainty" below). The order is the order of `docs/pages/functions.md`.

The program `example/groups_example.cob` calls one function of each group of inputs: `re` and `ed` (`clamond`), `re` only (`laminar`), `ed` only (`von_karman`), a method number (`friction_factor_with`), pressure drop (`darcy_weisbach`) and ducts (`rectangular_laminar_product`, `rectangular_hydraulic_diameter`). It prints this:

```text
clamond status=0000 f=0.01851387
laminar status=0000 f=0.06400000
von_karman status=0000 f=0.01197980
friction_factor_with status=0000 f=0.01826505
darcy_weisbach status=0000 dp=40000.0000 Pa
rectangular_laminar_product status=0000 fRe=00062.1922
rectangular_hydraulic_diameter status=0000 dh=00001.3333
```

### rectangular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.

Call: `rm_friction_rectangular_laminar_product` takes `aspect_ratio` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs, result and errors:** Divide the result by Reynolds number to get the Darcy factor. Both numbers have no unit. The aspect ratio is the smaller side divided by the larger side, from 0 to 1. Zero gives the limit for parallel plates. Use fully developed laminar flow and Reynolds number based on hydraulic diameter. A nonfinite or out-of-range ratio returns `InvalidInput`.

**Uncertain form:** the `-U` entry `rectangular_laminar_product-U` of `RMFFU.cpy` (the C call is `rm_friction_rectangular_laminar_product_propagate`). See the section on uncertainty.

### annular_laminar_product

**In plain words:** Gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.

Call: `rm_friction_annular_laminar_product` takes `radius_ratio` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs, result and errors:** Divide the result by Reynolds number to get the Darcy factor. Both numbers have no unit. The radius ratio is inner radius divided by outer radius, from 0 up to but excluding 1. Zero gives a round pipe. Use fully developed laminar flow and Reynolds number based on hydraulic diameter. A nonfinite or out-of-range ratio returns `InvalidInput`.

**Uncertain form:** the `-U` entry `annular_laminar_product-U` of `RMFFU.cpy` (the C call is `rm_friction_annular_laminar_product_propagate`). See the section on uncertainty.

### rectangular_hydraulic_diameter

**In plain words:** Turns the width and height of a rectangular duct into its hydraulic diameter.

Call: `rm_friction_rectangular_hydraulic_diameter` takes `width` (double, `COMP-2`), `height` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs, result and errors:** Both sides must be finite and greater than zero. Use the same length unit for both sides; the result has that unit (metres in SI). Either side may come first. Bad sides return `InvalidInput`; an unrepresentable result returns `NoValue`.

**Uncertain form:** the `-U` entry `rectangular_hydraulic_diameter-U` of `RMFFU.cpy` (the C call is `rm_friction_rectangular_hydraulic_diameter_propagate`). See the section on uncertainty.

### annular_hydraulic_diameter

**In plain words:** Gives the hydraulic diameter of the space between concentric round walls.

Call: `rm_friction_annular_hydraulic_diameter` takes `inner_radius` (double, `COMP-2`), `outer_radius` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs, result and errors:** Pass the inner radius first, then the outer radius. Both must be finite, with zero or positive inner radius and a larger outer radius. Use the same length unit for both; the result has that unit (metres in SI). Bad radii return `InvalidInput`; an unrepresentable result returns `NoValue`.

**Uncertain form:** the `-U` entry `annular_hydraulic_diameter-U` of `RMFFU.cpy` (the C call is `rm_friction_annular_hydraulic_diameter_propagate`). See the section on uncertainty.

### laminar

**In plain words:** Tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.

Call: `rm_friction_laminar` takes `re` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `laminar-U` of `RMFFU.cpy` (the C call is `rm_friction_laminar_propagate`). See the section on uncertainty.

### colebrook

**In plain words:** Tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.

Call: `rm_friction_colebrook` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `colebrook-U` of `RMFFU.cpy` (the C call is `rm_friction_colebrook_propagate`). See the section on uncertainty.

### clamond

**In plain words:** Tells you the friction factor for swirling flow. It is almost as exact as `colebrook` and it is faster. It is the best choice for most work.

Call: `rm_friction_clamond` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `clamond-U` of `RMFFU.cpy` (the C call is `rm_friction_clamond_propagate`). See the section on uncertainty.

### blasius

**In plain words:** Tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.

Call: `rm_friction_blasius` takes `re` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The formula was made for 3000 to 200000.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `blasius-U` of `RMFFU.cpy` (the C call is `rm_friction_blasius_propagate`). See the section on uncertainty.

### prandtl_von_karman_nikuradse

**In plain words:** Tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than `blasius`.

Call: `rm_friction_prandtl_von_karman_nikuradse` takes `re` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. It ignores the roughness.

**It fails when:** `re` is not a finite number or is 0 or less (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `prandtl_von_karman_nikuradse-U` of `RMFFU.cpy` (the C call is `rm_friction_prandtl_von_karman_nikuradse_propagate`). See the section on uncertainty.

### von_karman

**In plain words:** Tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.

Call: `rm_friction_von_karman` takes `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The value 0 gives no result.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `ed` is not a finite number or is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number, for example when `ed` is 0 (error `NoValue`).

**Uncertain form:** the `-U` entry `von_karman-U` of `RMFFU.cpy` (the C call is `rm_friction_von_karman_propagate`). See the section on uncertainty.

### moody

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_moody` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to below 0.01.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `moody-U` of `RMFFU.cpy` (the C call is `rm_friction_moody_propagate`). See the section on uncertainty.

### alshul_1952

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_alshul_1952` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `alshul_1952-U` of `RMFFU.cpy` (the C call is `rm_friction_alshul_1952_propagate`). See the section on uncertainty.

### wood_1966

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_wood_1966` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 50 million; roughness 0.00001 to 0.04.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `wood_1966-U` of `RMFFU.cpy` (the C call is `rm_friction_wood_1966_propagate`). See the section on uncertainty.

### churchill_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_churchill_1973` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `churchill_1973-U` of `RMFFU.cpy` (the C call is `rm_friction_churchill_1973_propagate`). See the section on uncertainty.

### eck_1973

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_eck_1973` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `eck_1973-U` of `RMFFU.cpy` (the C call is `rm_friction_eck_1973_propagate`). See the section on uncertainty.

### jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_jain_1976` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 10 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `jain_1976-U` of `RMFFU.cpy` (the C call is `rm_friction_jain_1976_propagate`). See the section on uncertainty.

### swamee_jain_1976

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_swamee_jain_1976` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `swamee_jain_1976-U` of `RMFFU.cpy` (the C call is `rm_friction_swamee_jain_1976_propagate`). See the section on uncertainty.

### churchill_1977

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_churchill_1977` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `churchill_1977-U` of `RMFFU.cpy` (the C call is `rm_friction_churchill_1977_propagate`). See the section on uncertainty.

### chen_1979

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_chen_1979` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0.0000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `chen_1979-U` of `RMFFU.cpy` (the C call is `rm_friction_chen_1979_propagate`). See the section on uncertainty.

### round_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_round_1980` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `round_1980-U` of `RMFFU.cpy` (the C call is `rm_friction_round_1980_propagate`). See the section on uncertainty.

### shacham_1980

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_shacham_1980` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 400 million.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `shacham_1980-U` of `RMFFU.cpy` (the C call is `rm_friction_shacham_1980_propagate`). See the section on uncertainty.

### barr_1981

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_barr_1981` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `barr_1981-U` of `RMFFU.cpy` (the C call is `rm_friction_barr_1981_propagate`). See the section on uncertainty.

### zigrang_sylvester_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_zigrang_sylvester_1` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `zigrang_sylvester_1-U` of `RMFFU.cpy` (the C call is `rm_friction_zigrang_sylvester_1_propagate`). See the section on uncertainty.

### zigrang_sylvester_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_zigrang_sylvester_2` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.00004 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `zigrang_sylvester_2-U` of `RMFFU.cpy` (the C call is `rm_friction_zigrang_sylvester_2_propagate`). See the section on uncertainty.

### haaland

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_haaland` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `haaland-U` of `RMFFU.cpy` (the C call is `rm_friction_haaland_propagate`). See the section on uncertainty.

### serghides_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_serghides_1` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `serghides_1-U` of `RMFFU.cpy` (the C call is `rm_friction_serghides_1_propagate`). See the section on uncertainty.

### serghides_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_serghides_2` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `serghides_2-U` of `RMFFU.cpy` (the C call is `rm_friction_serghides_2_propagate`). See the section on uncertainty.

### tsal_1989

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_tsal_1989` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `tsal_1989-U` of `RMFFU.cpy` (the C call is `rm_friction_tsal_1989_propagate`). See the section on uncertainty.

### manadilli_1997

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_manadilli_1997` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 5245 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `manadilli_1997-U` of `RMFFU.cpy` (the C call is `rm_friction_manadilli_1997_propagate`). See the section on uncertainty.

### romeo_2002

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_romeo_2002` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 150 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `romeo_2002-U` of `RMFFU.cpy` (the C call is `rm_friction_romeo_2002_propagate`). See the section on uncertainty.

### sonnad_goudar_2006

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_sonnad_goudar_2006` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 4000 to 100 million; roughness 0.000001 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `sonnad_goudar_2006-U` of `RMFFU.cpy` (the C call is `rm_friction_sonnad_goudar_2006_propagate`). See the section on uncertainty.

### rao_kumar_2007

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_rao_kumar_2007` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `rao_kumar_2007-U` of `RMFFU.cpy` (the C call is `rm_friction_rao_kumar_2007_propagate`). See the section on uncertainty.

### buzzelli_2008

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_buzzelli_2008` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `buzzelli_2008-U` of `RMFFU.cpy` (the C call is `rm_friction_buzzelli_2008_propagate`). See the section on uncertainty.

### avci_karagoz_2009

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_avci_karagoz_2009` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `avci_karagoz_2009-U` of `RMFFU.cpy` (the C call is `rm_friction_avci_karagoz_2009_propagate`). See the section on uncertainty.

### papaevangelo_2010

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_papaevangelo_2010` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 10000 to 10 million; roughness 0.00001 to 0.001.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `papaevangelo_2010-U` of `RMFFU.cpy` (the C call is `rm_friction_papaevangelo_2010_propagate`). See the section on uncertainty.

### brkic_2011_1

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_brkic_2011_1` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `brkic_2011_1-U` of `RMFFU.cpy` (the C call is `rm_friction_brkic_2011_1_propagate`). See the section on uncertainty.

### brkic_2011_2

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_brkic_2011_2` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. The author gave no range.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `brkic_2011_2-U` of `RMFFU.cpy` (the C call is `rm_friction_brkic_2011_2_propagate`). See the section on uncertainty.

### fang_2011

**In plain words:** Tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.

Call: `rm_friction_fang_2011` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0. Best range: 3000 to 100 million; roughness 0 to 0.05.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `fang_2011-U` of `RMFFU.cpy` (the C call is `rm_friction_fang_2011_propagate`). See the section on uncertainty.

### friction_factor

**In plain words:** Tells you the friction factor when you do not care which formula is used. It uses the smooth-flow formula for slow flow and the Clamond solution for fast flow.

Call: `rm_friction_friction_factor` takes `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more.

**Result:** The Darcy friction factor, a number with no unit, greater than 0.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `friction_factor-U` of `RMFFU.cpy` (the C call is `rm_friction_friction_factor_propagate`). See the section on uncertainty.

### friction_factor_with

**In plain words:** Tells you the friction factor with the method that you pick. Use it when you want to compare methods or to repeat the work of a book.

Call: `rm_friction_friction_factor_with` takes `method` (int32_t, `PIC S9(9) COMP-5`), `re` (double, `COMP-2`), `ed` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `method`: one value of `Method`, for example `Method::Moody`.
- `re`: the Reynolds number. No unit. It must be a finite number greater than 0.
- `ed`: the relative roughness (roughness divided by diameter). No unit. It must be a finite number of 0 or more. The function checks both inputs, even when the method does not use `ed`.

**Result:** The Darcy friction factor, a number with no unit, greater than 0. Below the Reynolds number 2040 every method gives the laminar value.

**It fails when:** `re` or `ed` is not a finite number, `re` is 0 or less, or `ed` is less than 0 (error `InvalidInput`). It also fails when the formula gives no positive finite number (error `NoValue`).

**Uncertain form:** the `-U` entry `friction_factor_with-U` of `RMFFU.cpy` (the C call is `rm_friction_friction_factor_with_propagate`). See the section on uncertainty.

### darcy_weisbach

**In plain words:** Tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.

Call: `rm_friction_darcy_weisbach` takes `fd` (double, `COMP-2`), `l` (double, `COMP-2`), `d` (double, `COMP-2`), `rho` (double, `COMP-2`), `v` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `fd`: the Darcy friction factor. No unit. It must be finite and greater than 0.
- `l`: the pipe length in m. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `v`: the mean speed in m/s. It must be finite and 0 or more.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** `fd`, `l`, `d` or `rho` is not finite or is 0 or less, or `v` is not finite or is less than 0 (error `InvalidInput`). It also fails when the result is not positive and finite, for example when `v` is 0 (error `NoValue`).

**Uncertain form:** the `-U` entry `darcy_weisbach-U` of `RMFFU.cpy` (the C call is `rm_friction_darcy_weisbach_propagate`). See the section on uncertainty.

### one_phase_dp

**In plain words:** Tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.

Call: `rm_friction_one_phase_dp` takes `m` (double, `COMP-2`), `rho` (double, `COMP-2`), `mu` (double, `COMP-2`), `d` (double, `COMP-2`), `roughness` (double, `COMP-2`), `l` (double, `COMP-2`), then the result by reference (`w-out`, `COMP-2`). It returns the status in `st`. Pass the inputs `by value`. The `_f32` form uses `COMP-1` for the real numbers.

**Inputs:**

- `m`: the mass flow in kg/s. It must be finite and greater than 0.
- `rho`: the fluid density in kg/m3. It must be finite and greater than 0.
- `mu`: the dynamic viscosity in Pa s. It must be finite and greater than 0.
- `d`: the inside diameter in m. It must be finite and greater than 0.
- `roughness`: the wall roughness in m (not divided by the diameter). It must be finite and 0 or more. Use 0 for a smooth pipe.
- `l`: the pipe length in m. It must be finite and greater than 0.

**Result:** The pressure drop in Pa, greater than 0.

**It fails when:** An input is outside its range (error `InvalidInput`). It also fails when a value that the function works out, such as the speed, is not finite, or when the result is not positive and finite (error `NoValue`).

**Uncertain form:** the `-U` entry `one_phase_dp-U` of `RMFFU.cpy` (the C call is `rm_friction_one_phase_dp_propagate`). See the section on uncertainty.

### pipe_pressure_drop

**In plain words:** Gives you the whole answer for a full straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power. This function is in Rust, C, WebAssembly and Python now.

In COBOL the call works out the speed, Reynolds number, friction factor, pressure drop, head loss, pressure gradient and pumping power of one fluid in a round pipe, from the volume flow.

Call: `rm_friction_pipe_pressure_drop` takes `volume_flow`, `density`, `viscosity`, `diameter`, `roughness`, `length` and `gravity` (all double, `COMP-2`, `by value`), then the result record by reference (`RM-PIPE-PRESSURE-DROP` of `RMFFARGS`). It returns the status in `st`. The `_f32` form uses `COMP-1`.

```cobol
call static "rm_friction_pipe_pressure_drop" using by value pd-volume-flow p-rho p-mu p-d
     p-roughness p-l pd-gravity by reference rm-pipe-pressure-drop returning st
```

**Inputs, result and errors:** Use SI units (m3/s, kg/m3, Pa s, m). The record holds eight real numbers and the regime (0 laminar, 1 turbulent). An input outside its range returns `InvalidInput`; a result that is not finite returns `NoValue`.

### laminar_transition_pipe

**In plain words:** Gives the Reynolds number below which pipe flow is laminar.

Call: `rm_friction_laminar_transition_pipe` takes no input and returns a double. `RMFFCONS` holds the same value as `RM-FRICTION-LAMINAR-TRANSITION-PIPE` (2040.0).

```cobol
call static "rm_friction_laminar_transition_pipe" returning w-out
```

### method_count

**In plain words:** Tells you how many friction methods the library has.

Call: `rm_friction_method_count` takes no input and returns an `int32_t` (`PIC S9(9) COMP-5`). `RMFFCONS` holds the value as `RM-FRICTION-METHOD-COUNT`.

```cobol
call static "rm_friction_method_count" returning w-method
```

### method_name

**In plain words:** Gives the name of a method from its number.

Call: `rm_friction_method_name` takes the method number (`by value`, `PIC S9(9) COMP-5`) and returns a pointer to a static text ended by a nul byte (`RM-TEXT-PTR`; do not free it). Set the address of `RM-TEXT` to it to read the name. An unknown number returns a null pointer.

```cobol
call static "rm_friction_method_name" using by value w-method returning rm-text-ptr
```

### status_input

**In plain words:** Tells which input caused a refused call, from the status.

Call: `rm_friction_status_input` takes the status (`by value`, `PIC S9(9) COMP-5`) and returns an `int32_t`: the position of the input (0 for the first), or the value that the header gives when the status names no input.

```cobol
call static "rm_friction_status_input" using by value st returning w-method
```

### version

**In plain words:** Gives the version text of the library.

Call: `rm_friction_version` takes no input and returns a pointer to a static text ended by a nul byte (`RM-TEXT-PTR`; do not free it).

```cobol
call static "rm_friction_version" returning rm-text-ptr
```

## Uncertainty (the `-U` entries)

The copybook `RMFFU.cpy` has one entry for each function that has a `_propagate` call in the C
library. The entry name is the plain name with `-U` at the end, for example `colebrook-U`. Put the
name in `FN-NAME`, then `copy RMFFU` inside a paragraph (follow it with `continue.`, because the
`copy` statement takes the period).

Both calls side by side:

```cobol
*> plain
call static "rm_friction_colebrook" using by value w-re w-ed
     by reference w-out returning st
*> with uncertainty
move "colebrook-U" to fn-name
move 1.0E5 to u-x (1)   move 1.0E3 to u-s (1)
move 1.0E-4 to u-x (2)  move 1.0E-5 to u-s (2)
copy RMFFU
```

- Inputs: `U-X` (values) and `U-S` (standard deviations), in the argument order of the plain call.
  The arrays go by reference. Set `U-CORR-FLAG` to `Y` and fill `U-C` (N by N, row by row) for
  correlated inputs; with `N` the inputs are independent. A zero deviation marks an exact input.
- Outputs: `U-VALUE`, `U-STD`, `U-GRAD (1..N)` (partial derivatives), `U-NOTE`, and `ST`.
- Note fields: `U-NOTE-KIND` (0 none, 1 `near_limit`, 2 `unavailable`), `U-NOTE-INPUT` (position of the
  affected input, counted from 1) and `U-NOTE-TEXT` (from `rm_friction_note_text`). Check them after
  every call with `ST` = 0. For kind 2, `U-VALUE` and `U-STD` are NaN.
- Errors: a bad deviation (negative, infinite or NaN) gives a status with 7 in its low 8 bits and the
  detail text `std_dev`. A nominal error keeps the status of the plain call.

Plain calls do not change. `example/uncertain_example.cob` shows a near-limit note. Do not edit
`RMFFU.cpy`; `python3 tools/cobol/gen_u.py` writes it.

## Release notes

Newest first. Each item is a change that a COBOL user can see.

- **Unreleased:** this page now has a section for each function, with its call, inputs, result and errors, and an example for each group of inputs.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-friction/blob/main/CHANGELOG.d/_frame.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
