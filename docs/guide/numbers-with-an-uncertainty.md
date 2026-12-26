# Use numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-friction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-friction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-friction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-friction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-friction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-friction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-friction/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-friction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-friction/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-friction/blob/main/cobol/README.md)

Use this page when you know how far each input can be wrong and you want to know how far the result can be wrong.
If you do not, you do not need this page: the plain calls in the other guides do the whole job.

`Measured` is the type of the shared crate `ricemath-core` (`num_core::measured`), so a value with a standard deviation goes into any ricemath library with no conversion. `Measured::new` gives the shared error; `?` changes it into `UncertainError` of this library. `Measured::from_fraction` makes an input with no uncertainty from an exact fraction.

## Without uncertainty nothing changes

- The plain call keeps its name, its arguments, its error messages and its result type.
- A plain call gives the same bits as before and is not slower.
- There is no new argument and nothing more to install.
- Read the [guide for `colebrook`](colebrook-pipe-friction-factor.md) to start with the plain call.

## When to use an uncertain call

Use it when each input is a measurement, such as a Reynolds number from a flow meter, and you need the error of the friction factor.
Give each input as a measured number: a value and a `std_dev`, its standard deviation.
A `std_dev` has the unit of its value. A `std_dev` of 0 means that the input is exact.
If all inputs are exact, the `std_dev` of the result is 0.
A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

The change from the plain call is small: one measured number for each input, in the order of the plain function.
The value of the result has the same bits as the plain result.

## Example: `colebrook`, plain and uncertain

| Plain call | Uncertain call |
|---|---|
| `colebrook(1e5, 1e-4)` | `colebrook_u(re, ed)`, with `re` = 1e5 +/- 1e3 and `ed` = 1e-4 +/- 1e-5 |

The Rust example below makes both calls.
Use this block as a function body returning `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_fluid_friction::uncertain::Measured;
use ricemath_fluid_friction::{colebrook, colebrook_u};
let plain = colebrook(1e5, 1e-4)?;
let re = Measured::new(1e5, 1e3)?; // Reynolds number and its standard deviation
let ed = Measured::new(1e-4, 1e-5)?; // relative roughness and its standard deviation
let measured = colebrook_u(re, ed)?;
assert_eq!(plain, measured.value);
assert_eq!(format!("{plain}"), "0.018513866077471644");
assert_eq!(
    format!("{measured}"),
    "0.018513866077471644 +/- 0.0000613793877096469"
);
println!("plain: {plain}");
println!("uncertain: {measured}");
Ok(())
```

The output is:

```text
plain: 0.018513866077471644
uncertain: 0.018513866077471644 +/- 0.0000613793877096469
```

The same two calls in the other languages. The first line of each pair is the plain call.

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `friction.colebrook(1e5, 1e-4)` | `friction.colebrook(re, ed)` with measured `re` and `ed` |
| R | `colebrook(1e5, 1e-4)` | `colebrook(re, ed)` with measured `re` and `ed` of class `errors` |
| Java | `FluidFriction.colebrook(1e5, 1e-4)` | `FluidFriction.colebrook(new Measured(1e5, 1e3), new Measured(1e-4, 1e-5))` |
| JavaScript | `ff.f64.colebrook(1e5, 1e-4)` | `ff.f64.colebrook({ value: 1e5, stdDev: 1e3 }, { value: 1e-4, stdDev: 1e-5 })` |
| Go | `Colebrook(1e5, 1e-4)` | `ColebrookU(re, ed)` |
| C# | `FluidFriction.Colebrook(1e5, 1e-4)` | `FluidFriction.Colebrook(new Measured(1e5, 1e3), new Measured(1e-4, 1e-5))` |

The uncertain call in Java gives `0.0185138661 +/- 0.0000613794`, as in the [Java README](../../java/README.md).
For JavaScript, Perl and MATLAB the inputs count as independent. If two inputs share a source of error, the result is not right for them.

## A warning

An input can be near the edge of its range. When the nominal value plus or minus 2 standard deviations leaves the range, you get the full result and a warning `near_limit` that names the input.
A warning is not a failure and is never silent.
A nominal value outside the range is an error, as in the plain call.

```rust
use ricemath_fluid_friction::colebrook_u;
use ricemath_fluid_friction::uncertain::Measured;
let re = Measured::new(1e5, 1e3)?;
let ed = Measured::new(3.65, 0.05)?; // 2 standard deviations pass the limit 3.7
let r = colebrook_u(re, ed)?;
let warning = r.warning.ok_or("no warning")?;
assert_eq!(format!("{warning}"), "near_limit: ed");
println!("warning: {warning}");
Ok(())
```

The output is:

```text
warning: near_limit: ed
```

In Python you get a `NearLimitWarning`. In JavaScript the result has `warnings` with `{ kind: "near_limit", input }`.
In Java the result carries the warning with the name of the input.

Near a corner, where the formula changes, the larger `std_dev` is given: the `std_dev` of the side with the larger spread plus the step of the value across the corner.

## An output that is unavailable

At a jump of the formula the `std_dev` of an output has no right value.
That output is unavailable, with the reason, and the other outputs are normal.
A function with one output, or with no output left, gives an error.
A wrong +/- is never given.
What to do: move the nominal value away from the jump, or use a smaller `std_dev`, or use the plain call for the value alone.

## Correlated inputs

Two inputs can share a source of error. Give a correlation matrix, with 1 on the diagonal, to the `_propagate` form of the function.
Without it the inputs count as independent.
The variance of the result is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], where g are the partial derivatives, u the standard deviations and r the correlations.

## The method is first order

The `std_dev` comes from the slope of the formula at the nominal point.
It is right when the error of each input is small and the formula is close to a straight line over that error.
For a large error or a curved formula, the true spread can differ from the `std_dev`.

## Related

[Plain `colebrook` guide](colebrook-pipe-friction-factor.md), [guide index](index.md) and the [function list](../pages/functions.md).

## Release notes

This page is new.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-friction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
