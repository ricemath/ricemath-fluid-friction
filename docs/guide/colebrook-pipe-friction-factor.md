# Compute a Colebrook pipe friction factor

Compute the dimensionless Darcy pipe friction factor from the Colebrook (1939) equation, also called the Colebrook-White equation, with `colebrook`.
It uses a Lambert W solution for Reynolds number and relative roughness in a round pipe.

## Solve the Colebrook equation

Use this block as a function body returning `Result<(), ricemath_fluid_friction::Error>`.

```rust
use ricemath_fluid_friction::colebrook;
let re = 1e5_f64; // Reynolds number, dimensionless
let ed = 1e-4; // absolute roughness / diameter, dimensionless
let fd = colebrook(re, ed)?;
assert!(fd.is_finite() && fd > 0.0);
println!("Colebrook Darcy friction factor = {fd}");
Ok(())
```

The [rustdoc example](../../src/colebrook.rs) gives about 0.018513866077471648 for these inputs.
The [Colebrook spec](../../spec/colebrook.yaml) records the equation and citation provenance.

## Inputs and valid ranges

| Input | Unit | Accepted range | Outside it |
|---|---|---|---|
| `re` | dimensionless | finite, > 0 | `InvalidInput`, name `re` |
| `ed` | dimensionless | finite, >= 0 | `InvalidInput`, name `ed` |

The equation has a solution for re > 0 and 0 <= ed < 3.7; ed >= 3.7 returns `NoValue`.
This mathematical domain is broader than physical applicability: rustdoc says to use the turbulent-flow law above about Re = 4000.
`colebrook` does not switch to laminar flow at low Reynolds number.

## Errors and how to handle them

Use `?` to propagate errors, or match `Error::InvalidInput { name, reason }` and correct that input.
`Error::NoValue { reason }` covers no solution, overflow of the roughness/Reynolds calculation, or a nonpositive or nonfinite computed factor.
Tiny Reynolds numbers can also yield `NoValue`.
Check the mathematical domain and input scale before retrying; a successful result alone does not establish turbulent flow.
Include a wildcard arm when matching the non-exhaustive `Error` enum.

## Accuracy on the validated inputs

The [validation report](../validation-report.json) records 208 Colebrook rows for `f64` and 206 for `f32`.
Maximum oracle errors (`max_o_err`, relative machine-epsilon units) are 13.56 and 7.919, respectively.
Route O compares with the 60-digit oracle; route X compares with fluids; route P includes the equation residual, as the spec describes.
An exact algebraic solution still incurs floating-point error. These fixture measurements are not full-domain or physical error bounds.

## Pitfalls with units and edge inputs

- Relative roughness is absolute roughness divided by diameter in the same length unit. `ed = 0` is allowed.
- The output is a Darcy factor; keep the factor convention consistent in pressure calculations.
- Use [`friction_factor`](../../spec/friction_factor.yaml) for automatic laminar selection below Re = 2040.
- Both `f32` and `f64` are supported. Finite inputs can still cause overflow or underflow; consult the report for the chosen type.

## Related functions and guides

[Default friction factor](pipe-friction-factor-from-reynolds-number.md), [choose a correlation](choose-pipe-friction-correlation.md),
and [compute pressure drop](darcy-weisbach-pipe-pressure-drop.md).
See [`clamond`](../../spec/clamond.yaml) for the other Colebrook solution used by the default dispatcher.
