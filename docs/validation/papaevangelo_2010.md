# papaevangelo_2010

Signature: pub fn papaevangelo_2010<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Papaevangelo (2010) as shown in.

```math
f_D = \frac{0.2479 - 0.0000947(7-\log_{10} Re)^4}{\left[\log_{10}\left (\frac{\epsilon}{3.615D} + \frac{7.366}{Re^{0.9142}}\right)\right]^2}
```

Stated range: Range is 1E4 <= Re <= 1E7; 1E-5 <= eD <= 1E-3

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Papaevangelo_2010; the source was not read
- source: Papaevangelou, G., Evangelides, C., Tzimopoulos, C.: A New Explicit Relation for the Friction Factor Coefficient in the Darcy-Weisbach Equation, pp. 166-172. Protection and Restoration of the Environment Corfu, Greece: University of Ioannina Greece and Stevens Institute of Technology New Jersey (2010); locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Papaevangelo_2010; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Papaevangelo_2010 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows papaevangelo_2010; |y - o| <= k eps |o| (test: tests/explicit_2010_2011.rs)
- Route X: fluids Papaevangelo_2010 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_2010_2011.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_2010_2011.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 28 | rows=140, no_value=0, max_o_err=1.308e0, max_k=1.600e1, max_x_err=2.958e-16, band_rows=28 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 14 | rows=140, no_value=0, max_o_err=1.502e0, max_k=1.600e1, max_x_err=1.791e-7, band_rows=14 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
