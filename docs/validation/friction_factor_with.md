# friction_factor_with

Signature: pub fn friction_factor_with<T: Float>(method: Method, re: T, ed: T) -> Result<T, Error>

Calculates the Darcy friction factor using the selected method, with laminar flow below Re = 2040.

```math
fd = the function of `method` (laminar below Re = 2040 for every method, as fluids friction_factor does)
```

Stated range: A table of the supposed limits of each correlation is as follows. Note that the spaces in the method names are replaced by underscores in the actual function names and when provided as the `Method` argument. The default method is likely to be sufficient.

## Sources

- source: Avila, Kerstin, David Moxey, Alberto de Lozar, Marc Avila, Dwight Barkley, and Björn Hof. 'The Onset of Turbulence in Pipe Flow.' Science 333, no. 6039 (July 8, 2011): 192-96. doi:10.1126/science.1203223.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of friction_factor; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function friction_factor (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows all; |y - o| <= k eps |o| (test: tests/dispatch.rs)
- Route X: fluids friction_factor (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/dispatch.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/dispatch.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 4472 | - | rows=4328, no_value=29, max_o_err=1.356e1, max_k=2.560e2, max_x_err=1.094e-14, band_rows=2891 |
| f32 | tests/fixtures/friction_f32.tsv | 4470 | - | rows=4326, no_value=29, max_o_err=9.949e0, max_k=6.400e1, max_x_err=1.186e-6, band_rows=2540 |

Report values are copied verbatim from `docs/validation-report.json`.

## Limits

None stated in the spec.
