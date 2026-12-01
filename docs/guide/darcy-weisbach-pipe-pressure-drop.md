# Compute Darcy-Weisbach pipe pressure drop

Compute Darcy-Weisbach frictional pressure drop in pascals (Pa) for single-phase flow in a round pipe with `one_phase_dp` or `darcy_weisbach`.
Use `one_phase_dp` for mass flow and fluid properties; use `darcy_weisbach` when the Darcy factor and mean velocity are known.

## Compute pressure drop from mass flow or a supplied factor

Use this block as a function body returning `Result<(), ricemath_fluid_friction::Error>`.

```rust
use ricemath_fluid_friction::{darcy_weisbach, friction_factor, one_phase_dp};
let m = 10.0_f64; // mass flow, kg/s
let rho = 1000.0; // density, kg/m³
let mu = 1e-5; // dynamic viscosity, Pa·s
let d = 0.1; // inside diameter, m
let roughness = 0.0; // absolute roughness, m
let l = 1.0; // pipe length, m
let dp = one_phase_dp(m, rho, mu, d, roughness, l)?;
let v = m / (core::f64::consts::PI / 4.0 * d * d * rho);
let re = rho * v * d / mu;
let fd = friction_factor(re, roughness / d)?;
let supplied = darcy_weisbach(fd, l, d, rho, v)?;
assert_eq!(dp, supplied);
assert!((dp - 63.434).abs() < 0.001);
println!("Mass-flow pressure drop = {dp} Pa; supplied-factor drop = {supplied} Pa");
Ok(())
```

The [rustdoc example](../../src/pressure.rs) gives about 63.434 Pa for these inputs.
The [specs](../../spec/one_phase_dp.yaml) give velocity, Reynolds number and pressure-drop formulas.

## Inputs and valid ranges

| Input | Unit | Accepted range | Outside it |
|---|---|---|---|
| `m` (mass-flow call) | kg/s | finite, > 0 | `InvalidInput`, name `m` |
| `rho` | kg/m³ | finite, > 0 | `InvalidInput`, name `rho` |
| `mu` (mass-flow call) | Pa·s | finite, > 0 | `InvalidInput`, name `mu` |
| `d`, `l` | m | finite, > 0 | `InvalidInput`, name `d` or `l` |
| `roughness` (mass-flow call) | m | finite, >= 0 | `InvalidInput`, name `roughness` |
| `fd` (supplied-factor call) | dimensionless | finite, > 0 | `InvalidInput`, name `fd` |
| `v` (supplied-factor call) | m/s | finite, >= 0 | `InvalidInput`, name `v` |

## Errors and how to handle them

Propagate errors with `?` or match `Error::InvalidInput { name, reason }` to correct units or values.
`one_phase_dp` also propagates errors from its derived Reynolds number, roughness ratio and friction factor.
`Error::NoValue { reason }` indicates no positive finite result, including zero velocity in `darcy_weisbach`.
Check the scale of intermediate calculations; finite inputs can still overflow or underflow.
Include a wildcard arm when matching the non-exhaustive `Error` enum.

## Accuracy on the validated inputs

The [validation report](../validation-report.json) has 129 `one_phase_dp` rows per type.
Maximum oracle errors (`max_o_err`, relative machine-epsilon units) are 2.890 for `f64` and 5.360 for `f32`.
There is no separate report entry for `darcy_weisbach`; its [spec](../../spec/darcy_weisbach.yaml) names pressure replay tests.
The example also calls `friction_factor`: its 27 rows per type have maxima 2.435 and 2.684, respectively.
Routes O, X and P check oracle agreement, fluids agreement and properties. These fixture measurements are not full-domain or physical error bounds.

## Pitfalls with units and edge inputs

- Supply dynamic viscosity in Pa·s, mass flow in kg/s and absolute roughness in m; `friction_factor` takes a roughness ratio instead.
- Supply a Darcy factor to `darcy_weisbach`. Use consistent SI inputs to obtain Pa.
- Zero mass flow and zero length are invalid; zero velocity passes the input check but returns `NoValue`.
- `one_phase_dp` uses the default laminar/Clamond dispatch. With `f32`, intermediate velocity or Reynolds calculations can lose range or precision.

## Related functions and guides

[Default friction factor](pipe-friction-factor-from-reynolds-number.md), [choose a correlation](choose-pipe-friction-correlation.md),
and [solve Colebrook](colebrook-pipe-friction-factor.md). See [`darcy_weisbach`](../../spec/darcy_weisbach.yaml).
