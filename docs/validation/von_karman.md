# von_karman

Signature: pub fn von_karman<T: Float>(ed: T) -> Result<T, Error>

Calculates Darcy friction factor for rough pipes at infinite Reynolds number from the von Karman equation (as given in and):

```math
\frac{1}{\sqrt{f_d}} = -2 \log_{10} \left(\frac{\epsilon/D}{3.7}\right)
```

Stated range: This case does not actually occur; Reynolds number is always finite. It is normally applied as a 'limiting' value when a pipe's roughness is so high it has a friction factor curve effectively independent of Reynolds number.

## Sources

- source: Rennels, Donald C., and Hobart M. Hudson. Pipe Flow: A Practical and Comprehensive Guide. 1st edition. Hoboken, N.J: Wiley, 2012.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of von_Karman; the source was not read
- source: McGovern, Jim. 'Technical Note: Friction Factor Diagrams for Pipe Flow.' Paper, October 3, 2011. http://arrow.dit.ie/engschmecart/28.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of von_Karman; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function von_Karman (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows von_karman; |y - o| <= k eps |o| (test: tests/limits.rs)
- Route X: fluids von_Karman (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/limits.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/limits.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 11 | 9 | rows=11, no_value=1, max_o_err=7.707e-1, max_k=1.600e1, max_x_err=0.000e0, band_rows=0 |
| f32 | tests/fixtures/friction_f32.tsv | 11 | 8 | rows=11, no_value=1, max_o_err=1.048e0, max_k=1.600e1, max_x_err=1.250e-7, band_rows=0 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
