# romeo_2002

Signature: pub fn romeo_2002<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Romeo (2002) as shown in.

```math
\frac{1}{\sqrt{f_d}} = -2\log_{10}\left\{\frac{\epsilon}{3.7065D} - \frac{5.0272}{Re}\times\log_{10}\left[\frac{\epsilon}{3.827D} - \frac{4.567}{Re}\times\log_{10}\left(\frac{\epsilon}{7.7918D}^{0.9924} + \left(\frac{5.3326}{208.815+Re}\right)^{0.9345}\right)\right]\right\}
```

Stated range: Range is 3E3 <= Re <= 1.5E8; 0 <= eD <= 5E-2

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Romeo_2002; the source was not read
- source: Romeo, Eva, Carlos Royo, and Antonio Monzon. 'Improved Explicit Equations for Estimation of the Friction Factor in Rough and Smooth Pipes.' Chemical Engineering Journal 86, no. 3 (April 28, 2002): 369-74. doi:10.1016/S1385-8947(01)00254-6.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Romeo_2002; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Romeo_2002 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows romeo_2002; |y - o| <= k eps |o| (test: tests/explicit_1984_2002.rs)
- Route X: fluids Romeo_2002 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_1984_2002.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_1984_2002.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 130 | rows=140, no_value=0, max_o_err=1.650e0, max_k=1.600e1, max_x_err=4.775e-16, band_rows=130 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 117 | rows=140, no_value=0, max_o_err=1.339e0, max_k=1.600e1, max_x_err=1.596e-7, band_rows=117 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
