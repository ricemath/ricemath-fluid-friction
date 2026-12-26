# pipe_pressure_drop

Signature: pub fn pipe_pressure_drop<T: Float>(volume_flow: T, density: T, viscosity: T, diameter: T, roughness: T, length: T, gravity: T) -> Result<PipePressureDrop<T>, Error>

Calculates velocity, Reynolds number, friction factor, pressure drop, head loss and pumping power of a straight round pipe in one call.

```math
v = q / (pi/4 d^2); Re = rho v d / mu; fd = friction_factor(Re, e/d); dP = fd L / d * rho v^2 / 2; h = dP / (rho g); P = dP q
```

Stated range: Inputs: q, rho, mu, d, l and g > 0; 0 <= roughness < d. A straight pipe with no fittings and constant density.

## Sources

- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function one_phase_dP (docstring and code); read: direct

## Validation routes

- Route O: worked examples calculated apart from this crate (tests/whole_task.rs, relative tolerance 1e-9 and 1e-8) (test: tests/whole_task.rs)
- Route X: each field equals the direct call of the crate function that makes it (same bits); pressure_drop agrees with one_phase_dp within 1e-12 (test: tests/whole_task.rs)
- Route P: InvalidInput that names the argument, for NaN, infinity and each limit (test: tests/whole_task.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/pressure.tsv | 129 | - | no report entry |
| f32 | tests/fixtures/pressure_f32.tsv | 129 | - | no report entry |

Report values are copied verbatim from `docs/validation-report.json`.

## Limits

None stated in the spec.
