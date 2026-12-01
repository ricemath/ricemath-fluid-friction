# Choose a pipe friction correlation

Choose a dimensionless Darcy pipe friction factor using Clamond (2009), Haaland (1983), Swamee-Jain (1976) or another named correlation with `friction_factor_with`.
Choose a method whose stated range covers the flow conditions; the [README function index](../../README.md) links every method spec.

## Compare named methods at the same flow conditions

Use this block as a function body returning `Result<(), ricemath_fluid_friction::Error>`.

```rust
use ricemath_fluid_friction::{Method, friction_factor_with};
let re = 1e5_f64; // Reynolds number, dimensionless
let ed = 1e-4; // absolute roughness / diameter, dimensionless
for method in [Method::Clamond, Method::Haaland, Method::SwameeJain1976] {
    let fd = friction_factor_with(method, re, ed)?;
    assert!(fd.is_finite() && fd > 0.0);
    println!("{method:?}: Darcy friction factor = {fd}");
}
Ok(())
```

## Inputs and correlation ranges

| Input | Unit | Accepted range | Outside it |
|---|---|---|---|
| `method` | none | a `Method` variant | select a variant from the public enum |
| `re` | dimensionless | finite, > 0 | `InvalidInput`, name `re` |
| `ed` | dimensionless | finite, >= 0 | `InvalidInput`, name `ed` |

The [Haaland spec](../../spec/haaland.yaml) states 4e3 <= Re <= 1e8 and 1e-6 <= ed <= 5e-2.
The [Swamee-Jain spec](../../spec/swamee_jain_1976.yaml) states 5e3 <= Re <= 1e8 and the same roughness range.
The [Clamond spec](../../spec/clamond.yaml) gives no numerical applicability range.
Inputs outside a stated correlation range are not rejected solely for that reason.

## Errors and how to handle them

Use `?` to propagate errors, or match `Error::InvalidInput { name, reason }` and correct that input.
Both inputs must pass validation even if the method uses only one.
`Error::NoValue { reason }` means the selected formula gave no positive finite value.
Check the method domain and input scale; a different method needs its own applicability check.
Include a wildcard arm when matching the non-exhaustive `Error` enum.

## Accuracy on the validated inputs

The [validation report](../validation-report.json) covers selection per method; it has no separate `friction_factor_with` entry.
Maximum oracle errors (`max_o_err`, relative machine-epsilon units) on its fixture rows are:

| Method | Rows per type | `f64` | `f32` |
|---|---|---|---|
| Clamond | 160 | 8.735 | 9.949 |
| Haaland | 140 | 2.468 | 1.999 |
| Swamee-Jain | 140 | 1.499 | 1.557 |

These measure each formula against its 60-digit oracle, not the correlation's deviation from Colebrook.
Routes X and P also check fluids agreement and properties, including measured Colebrook bands where present.
The report does not establish a full-domain error bound or a ranking of physical accuracy.

## Pitfalls with dispatch and precision

- Below Re = 2040, every `Method` uses laminar flow. At Re = 2040 the selected method applies.
- Call [`haaland`](../../spec/haaland.yaml) or another named function directly to bypass that switch; this does not extend its stated range.
- `ed` is a ratio, not roughness in metres. All results are Darcy factors.
- `f32` has different measured errors; extreme inputs can overflow or underflow even when finite.

## Related functions and guides

[Default friction factor](pipe-friction-factor-from-reynolds-number.md), [Colebrook solution](colebrook-pipe-friction-factor.md),
and [pressure drop](darcy-weisbach-pipe-pressure-drop.md).
See [`friction_factor_with`](../../spec/friction_factor_with.yaml) for dispatch details and citations.
