# Compute pipe friction factors from Reynolds number and relative roughness

Compute the dimensionless Darcy pipe friction factor from Reynolds number and relative roughness with `friction_factor`.
It uses `64 / Re` below Re = 2040 and Clamond (2009) at and above that boundary.
This covers single-phase flow in a round pipe; it does not select a material roughness.

## Compute the default Darcy factor

Use this block as a function body returning `Result<(), ricemath_fluid_friction::Error>`.

```rust
use ricemath_fluid_friction::friction_factor;
let re = 1e5_f64; // Reynolds number, dimensionless
let ed = 1e-4; // absolute roughness / diameter, dimensionless
let fd = friction_factor(re, ed)?;
assert!(fd.is_finite() && fd > 0.0);
println!("Darcy friction factor = {fd}");
Ok(())
```

## Inputs and valid ranges

| Input | Unit | Accepted range | Outside it |
|---|---|---|---|
| `re` | dimensionless | finite, > 0 | `InvalidInput`, name `re` |
| `ed` | dimensionless | finite, >= 0 | `InvalidInput`, name `ed` |

These are input checks, not a guarantee that the flow model applies.
The [dispatcher spec](../../spec/friction_factor.yaml) records the selection rule.
Use [the laminar law](../../spec/laminar.yaml) directly only for its stated round-pipe range, Re < 2040.

## Errors and how to handle them

Propagate errors with `?`, as above, or match `Error::InvalidInput { name, reason }` to correct the named input.
Both inputs are checked, including roughness in laminar flow.
`Error::NoValue { reason }` means the formula did not produce a positive finite value.
Check the input scale and chosen model before retrying; do not replace an error with zero.
`Error` is non-exhaustive, so include a wildcard arm when matching it.

## Accuracy on the validated inputs

The [validation report](../validation-report.json) records `friction_factor` on 27 rows per type.
Maximum oracle errors (`max_o_err`, relative machine-epsilon units) are 2.435 for `f64` and 2.684 for `f32`.
For the direct `laminar` function, the report has 3 rows per type and maxima 0 and 0.4961, respectively.
Route O uses the 60-digit oracle; route X compares with fluids; route P checks properties, as the specs describe.
These are fixture measurements, not full-domain error bounds or uncertainty in a physical flow prediction.

## Pitfalls with units and edge inputs

- Supply roughness divided by diameter, with both lengths in the same unit. `ed = 0` means a smooth pipe.
- Return values are Darcy factors. Do not supply a Fanning factor where a Darcy factor is required.
- Re = 2040 uses Clamond; the switch is a dispatch rule, not a transition-flow uncertainty model.
- `f32` and `f64` are supported. Rounding, overflow and underflow can affect extreme inputs; use `f64` when the `f32` report is insufficient.

## Related functions and guides

[Choose a correlation](choose-pipe-friction-correlation.md), [solve Colebrook](colebrook-pipe-friction-factor.md),
and [compute pressure drop](darcy-weisbach-pipe-pressure-drop.md).
See also [`laminar`](../../spec/laminar.yaml) and [`clamond`](../../spec/clamond.yaml).
