# rao_kumar_2007

Signature: pub fn rao_kumar_2007<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Rao and Kumar (2007) as shown in.

```math
\frac{1}{\sqrt{f_d}} = 2\log_{10}\left(\frac{(2\frac{\epsilon}{D})^{-1}} {\left(\frac{0.444 + 0.135Re}{Re}\right)\beta}\right) ; \beta = 1 - 0.55\exp(-0.33\ln\left[\frac{Re}{6.5}\right]^2)
```

Stated range: No range of validity specified for this equation. This equation is fit to original experimental friction factor data. Accordingly, this equation should not be used unless appropriate consideration is given.

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Rao_Kumar_2007; the source was not read
- source: Rao, A.R., Kumar, B.: Friction factor for turbulent pipe flow. Division of Mechanical Sciences, Civil Engineering Indian Institute of Science Bangalore, India ID Code 9587 (2007); locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Rao_Kumar_2007; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Rao_Kumar_2007 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows rao_kumar_2007; |y - o| <= k eps |o| (test: tests/explicit_2006_2009.rs)
- Route X: fluids Rao_Kumar_2007 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_2006_2009.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_2006_2009.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 99 | rows=140, no_value=14, max_o_err=1.649e0, max_k=1.600e1, max_x_err=5.494e-16, band_rows=99 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 88 | rows=140, no_value=14, max_o_err=1.231e0, max_k=1.600e1, max_x_err=1.467e-7, band_rows=88 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
