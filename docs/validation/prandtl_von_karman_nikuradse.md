# prandtl_von_karman_nikuradse

Signature: pub fn prandtl_von_karman_nikuradse<T: Float>(re: T) -> Result<T, Error>

Calculates Darcy friction factor for smooth pipes as a function of Reynolds number from the Prandtl-von Karman Nikuradse equation as given in and:

```math
\frac{1}{\sqrt{f}} = -2\log_{10}\left(\frac{2.51}{Re\sqrt{f}}\right) ; \frac{1}{\sqrt{f}}\approx 2\log_{10}(\text{Re}\sqrt{f})-0.8 ; f_d = \frac{\frac{1}{4}\log_{10}^2}{\left(\text{lambertW}\left(\frac{ \log(10)Re}{2(2.51)}\right)\right)^2}
```

Stated range: This equation is often stated as follows; the correct constant is not 0.8, but 2log10(2.51) or approximately 0.7993474:

## Sources

- source: Rennels, Donald C., and Hobart M. Hudson. Pipe Flow: A Practical and Comprehensive Guide. 1st edition. Hoboken, N.J: Wiley, 2012.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Prandtl_von_Karman_Nikuradse; the source was not read
- source: McGovern, Jim. 'Technical Note: Friction Factor Diagrams for Pipe Flow.' Paper, October 3, 2011. http://arrow.dit.ie/engschmecart/28.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Prandtl_von_Karman_Nikuradse; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Prandtl_von_Karman_Nikuradse (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows prandtl_von_karman_nikuradse; |y - o| <= k eps |o| (test: tests/limits.rs)
- Route X: fluids Prandtl_von_Karman_Nikuradse (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/limits.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/limits.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 25 | 9 | rows=18, no_value=0, max_o_err=2.695e0, max_k=6.400e1, max_x_err=5.983e-16, band_rows=9 |
| f32 | tests/fixtures/friction_f32.tsv | 25 | 9 | rows=18, no_value=0, max_o_err=2.716e0, max_k=6.400e1, max_x_err=3.237e-7, band_rows=9 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
