# sonnad_goudar_2006

Signature: pub fn sonnad_goudar_2006<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Sonnad and Goudar (2006) as shown in.

```math
\frac{1}{\sqrt{f_d}} = 0.8686\ln\left(\frac{0.4587Re}{S^{S/(S+1)}}\right) ; S = 0.1240\times\frac{\epsilon}{D}\times Re + \ln(0.4587Re)
```

Stated range: Range is 4E3 <= Re <= 1E8; 1E-6 <= eD <= 5E-2

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Sonnad_Goudar_2006; the source was not read
- source: Goudar, Chetan T., and Jagadeesh R. Sonnad. 'Explicit Friction Factor Correlation for Turbulent Flow in Smooth Pipes.' Industrial & Engineering Chemistry Research 42, no. 12 (2003): 2878-80. https://doi.org/10.1021/ie0300676.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Sonnad_Goudar_2006; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Sonnad_Goudar_2006 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows sonnad_goudar_2006; |y - o| <= k eps |o| (test: tests/explicit_2006_2009.rs)
- Route X: fluids Sonnad_Goudar_2006 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_2006_2009.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_2006_2009.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 88 | rows=140, no_value=0, max_o_err=2.899e0, max_k=1.600e1, max_x_err=5.818e-16, band_rows=88 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 66 | rows=140, no_value=0, max_o_err=2.957e0, max_k=1.600e1, max_x_err=3.525e-7, band_rows=66 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
