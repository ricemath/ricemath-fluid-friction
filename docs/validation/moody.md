# moody

Signature: pub fn moody<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Moody (1947) as shown in and originally in.

```math
f_f = 1.375\times 10^{-3}\left[1+\left(2\times10^4\frac{\epsilon}{D} + \frac{10^6}{Re}\right)^{1/3}\right]
```

Stated range: Range is 4E3 <= Re <= 1E8; 0 <= eD < 0.01.

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Moody; the source was not read
- source: Moody, L.F.: An approximate formula for pipe friction factors. Trans. Am. Soc. Mech. Eng. 69,1005-1006 (1947); locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Moody; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Moody (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows moody; |y - o| <= k eps |o| (test: tests/explicit_1947_1973.rs)
- Route X: fluids Moody (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_1947_1973.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_1947_1973.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 88 | rows=140, no_value=0, max_o_err=1.139e0, max_k=1.600e1, max_x_err=3.354e-16, band_rows=88 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 88 | rows=140, no_value=0, max_o_err=8.168e-1, max_k=1.600e1, max_x_err=9.737e-8, band_rows=88 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
