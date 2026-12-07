# laminar

Signature: pub fn laminar<T: Float>(re: T) -> Result<T, Error>

Calculates Darcy friction factor for laminar flow, as shown in or anywhere else.

```math
f_d = \frac{64}{Re}
```

Stated range: For round pipes, this is valid for :math:`Re < 2040`.

## Sources

- source: Cengel, Yunus, and John Cimbala. Fluid Mechanics: Fundamentals and Applications. Boston: McGraw Hill Higher Education, 2006.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of friction_laminar; the source was not read
- source: McKEON, B. J., C. J. SWANSON, M. V. ZAGAROLA, R. J. DONNELLY, and A. J. SMITS. 'Friction Factors for Smooth Pipe Flow.' Journal of Fluid Mechanics 511 (July 1, 2004): 41-44. doi:10.1017/S0022112004009796.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of friction_laminar; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function friction_laminar (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows laminar; |y - o| <= k eps |o| (test: tests/laminar.rs)
- Route X: fluids friction_laminar (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/laminar.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs); fd * re = 64 within 2 eps (test: tests/laminar.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 12 | 10 | rows=3, no_value=0, max_o_err=0.000e0, max_k=1.600e1, max_x_err=0.000e0, band_rows=0 |
| f32 | tests/fixtures/friction_f32.tsv | 12 | 10 | rows=3, no_value=0, max_o_err=4.961e-1, max_k=1.600e1, max_x_err=5.914e-8, band_rows=0 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
