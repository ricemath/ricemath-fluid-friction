# churchill_1977

Signature: pub fn churchill_1977<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method of Churchill (1977) as shown in.

```math
f_f = 2\left[(\frac{8}{Re})^{12} + (A_2 + A_3)^{-1.5}\right]^{1/12} ; A_2 = \left\{2.457\ln\left[(\frac{7}{Re})^{0.9} + 0.27\frac{\epsilon}{D}\right]\right\}^{16} ; A_3 = \left( \frac{37530}{Re}\right)^{16}
```

Stated range: No range of validity specified for this equation.

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Churchill_1977; the source was not read
- source: Churchill, S.W.: Friction factor equation spans all fluid flow regimes. Chem. Eng. J. 91, 91-92 (1977); locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Churchill_1977; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Churchill_1977 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows churchill_1977; |y - o| <= k eps |o| (test: tests/explicit_1976_1980.rs)
- Route X: fluids Churchill_1977 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_1976_1980.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_1976_1980.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 110 | rows=140, no_value=0, max_o_err=3.488e0, max_k=1.600e1, max_x_err=6.436e-16, band_rows=110 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 99 | rows=140, no_value=0, max_o_err=2.946e0, max_k=1.600e1, max_x_err=3.512e-7, band_rows=99 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
