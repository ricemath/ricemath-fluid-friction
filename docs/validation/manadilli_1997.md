# manadilli_1997

Signature: pub fn manadilli_1997<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Manadilli (1997) as shown in.

```math
\frac{1}{\sqrt{f_d}} = -2\log_{10}\left[\frac{\epsilon}{3.7D} + \frac{95}{Re^{0.983}} - \frac{96.82}{Re}\right]
```

Stated range: Range is 5.245E3 <= Re <= 1E8; 0 <= eD <= 5E-2

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Manadilli_1997; the source was not read
- source: Manadilli, G.: Replace implicit equations with signomial functions. Chem. Eng. 104, 129 (1997); locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Manadilli_1997; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Manadilli_1997 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows manadilli_1997; |y - o| <= k eps |o| (test: tests/explicit_1984_2002.rs)
- Route X: fluids Manadilli_1997 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_1984_2002.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_1984_2002.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 90 | rows=140, no_value=0, max_o_err=4.698e0, max_k=1.600e1, max_x_err=7.972e-16, band_rows=90 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 81 | rows=140, no_value=0, max_o_err=4.896e0, max_k=3.200e1, max_x_err=5.836e-7, band_rows=81 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
