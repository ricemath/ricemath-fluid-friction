# shacham_1980

Signature: pub fn shacham_1980<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Shacham (1980) as shown in.

```math
\frac{1}{\sqrt{f_f}} = -4\log_{10}\left[\frac{\epsilon}{3.7D} - \frac{5.02}{Re} \log_{10}\left(\frac{\epsilon}{3.7D} + \frac{14.5}{Re}\right)\right]
```

Stated range: Range is 4E3 <= Re <= 4E8

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Shacham_1980; the source was not read
- source: Shacham, M. 'Comments on: 'An Explicit Equation for Friction Factor in Pipe.'' Industrial & Engineering Chemistry Fundamentals 19, no. 2 (May 1, 1980): 228-228. doi:10.1021/i160074a019.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Shacham_1980; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Shacham_1980 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows shacham_1980; |y - o| <= k eps |o| (test: tests/explicit_1980_1983.rs)
- Route X: fluids Shacham_1980 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_1980_1983.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_1980_1983.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 130 | rows=140, no_value=0, max_o_err=1.649e0, max_k=1.600e1, max_x_err=3.536e-16, band_rows=130 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 130 | rows=140, no_value=0, max_o_err=1.208e0, max_k=1.600e1, max_x_err=1.439e-7, band_rows=130 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
