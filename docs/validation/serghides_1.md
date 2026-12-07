# serghides_1

Signature: pub fn serghides_1<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Serghides (1984) as shown in.

```math
f=\left[A-\frac{(B-A)^2}{C-2B+A}\right]^{-2} ; A=-2\log_{10}\left[\frac{\epsilon/D}{3.7}+\frac{12}{Re}\right] ; B=-2\log_{10}\left[\frac{\epsilon/D}{3.7}+\frac{2.51A}{Re}\right] ; C=-2\log_{10}\left[\frac{\epsilon/D}{3.7}+\frac{2.51B}{Re}\right]
```

Stated range: No range of validity specified for this equation.

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Serghides_1; the source was not read
- source: Serghides, T. K. (1984). 'Estimate friction factor accurately' Chemical Engineering, Vol. 91(5), pp. 63-64.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Serghides_1; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Serghides_1 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows serghides_1; |y - o| <= k eps |o| (test: tests/explicit_1984_2002.rs)
- Route X: fluids Serghides_1 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_1984_2002.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_1984_2002.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 110 | rows=140, no_value=0, max_o_err=2.306e0, max_k=1.600e1, max_x_err=3.867e-16, band_rows=110 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 99 | rows=140, no_value=0, max_o_err=1.441e0, max_k=1.600e1, max_x_err=1.717e-7, band_rows=99 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
