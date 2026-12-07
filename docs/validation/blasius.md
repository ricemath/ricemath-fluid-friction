# blasius

Signature: pub fn blasius<T: Float>(re: T) -> Result<T, Error>

Calculates Darcy friction factor according to the Blasius formulation, originally presented in and described more recently in.

```math
f_d=\frac{0.3164}{Re^{0.25}}
```

Stated range: Developed for 3000 < Re < 200000.

## Sources

- source: Blasius, H.'Das Aehnlichkeitsgesetz bei Reibungsvorgängen in Flüssigkeiten.' In Mitteilungen über Forschungsarbeiten auf dem Gebiete des Ingenieurwesens, edited by Verein deutscher Ingenieure, 1-41. Berlin, Heidelberg: Springer Berlin Heidelberg, 1913. http://rd.springer.com/chapter/10.1007/978-3-662-02239-9_1.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Blasius; the source was not read
- source: Hager, W. H. 'Blasius: A Life in Research and Education.' In Experiments in Fluids, 566-571, 2003.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Blasius; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Blasius (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows blasius; |y - o| <= k eps |o| (test: tests/limits.rs)
- Route X: fluids Blasius (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/limits.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/limits.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 9 | 6 | rows=8, no_value=0, max_o_err=7.855e-1, max_k=1.600e1, max_x_err=0.000e0, band_rows=6 |
| f32 | tests/fixtures/friction_f32.tsv | 9 | 6 | rows=8, no_value=0, max_o_err=4.846e-1, max_k=1.600e1, max_x_err=5.777e-8, band_rows=6 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
