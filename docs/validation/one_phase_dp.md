# one_phase_dp

Signature: pub fn one_phase_dp<T: Float>(m: T, rho: T, mu: T, d: T, roughness: T, l: T) -> Result<T, Error>

Calculates single-phase pipe pressure drop from mass flow, fluid properties, pipe dimensions and roughness.

```math
V = m / (pi/4 D^2 rho); Re = rho V D / mu; fd = friction_factor(Re, roughness/D); dP = fd L / D * rho V^2 / 2
```

Stated range: Inputs: m, rho, mu, d and l > 0; roughness >= 0. No other range of validity is specified for this equation.

## Sources

- source: Crane Co. Flow of Fluids Through Valves, Fittings, and Pipe. Crane, 2009.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of one_phase_dP; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function one_phase_dP (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/pressure.tsv and the _f32 file, rows pressure; |y - o| <= k eps |o| (test: tests/pressure.rs)
- Route X: fluids one_phase_dP (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/pressure.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/pressure.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/pressure.tsv | 129 | - | rows=129, no_value=0, max_o_err=2.890e0, max_k=3.200e1, max_x_err=9.571e-16, band_rows=0 |
| f32 | tests/fixtures/pressure_f32.tsv | 129 | - | rows=129, no_value=0, max_o_err=5.360e0, max_k=3.200e1, max_x_err=6.389e-7, band_rows=0 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
