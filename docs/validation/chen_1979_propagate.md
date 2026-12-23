# chen_1979_propagate

Signature: pub fn chen_1979_propagate<T: Float>(x: [T; 2], std_dev: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>

First-order uncertainty for chen_1979; includes the full gradient.

```math
\frac{1}{\sqrt{f_f}} = -4\log_{10}\left[\frac{\epsilon}{3.7065D} -\frac{5.0452}{Re}\log_{10} A_4\right] ; A_4 = \frac{(\epsilon/D)^{1.1098}}{2.8257} + \left(\frac{7.149}{Re}\right)^{0.8981}
```

Stated range: Range is 4E3 <= Re <= 4E8; 1E-7 <= eD <= 5E-2.

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Chen_1979; the source was not read
- source: Chen, Ning Hsing. 'An Explicit Equation for Friction Factor in Pipe.' Industrial & Engineering Chemistry Fundamentals 18, no. 3 (August 1, 1979): 296-97. doi:10.1021/i160071a019.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Chen_1979; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Chen_1979 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows chen_1979; |y - o| <= k eps |o| (test: tests/explicit_1976_1980.rs)
- Route X: fluids Chen_1979 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_1976_1980.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_1976_1980.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 117 | no report entry |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 104 | no report entry |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
