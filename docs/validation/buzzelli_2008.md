# buzzelli_2008

Signature: pub fn buzzelli_2008<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Buzzelli (2008) as shown in.

```math
\frac{1}{\sqrt{f_d}} = B_1 - \left[\frac{B_1 +2\log_{10}(\frac{B_2}{Re})} {1 + \frac{2.18}{B_2}}\right] ; B_1 = \frac{0.774\ln(Re)-1.41}{1+1.32\sqrt{\frac{\epsilon}{D}}} ; B_2 = \frac{\epsilon}{3.7D}Re+2.51\times B_1
```

Stated range: No range of validity specified for this equation.

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Buzzelli_2008; the source was not read
- source: Buzzelli, D.: Calculating friction in one step. Mach. Des. 80, 54-55 (2008); locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Buzzelli_2008; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Buzzelli_2008 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows buzzelli_2008; |y - o| <= k eps |o| (test: tests/explicit_2006_2009.rs)
- Route X: fluids Buzzelli_2008 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_2006_2009.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_2006_2009.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 110 | rows=140, no_value=0, max_o_err=2.621e0, max_k=1.600e1, max_x_err=6.908e-16, band_rows=110 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 99 | rows=140, no_value=0, max_o_err=2.477e0, max_k=1.600e1, max_x_err=2.952e-7, band_rows=99 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
