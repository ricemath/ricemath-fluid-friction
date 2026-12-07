# friction_factor

Signature: pub fn friction_factor<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates the Darcy friction factor: laminar flow below Re = 2040, otherwise Clamond.

```math
fd = 64/Re for Re < 2040 (LAMINAR_TRANSITION_PIPE), else Clamond(Re, eD)
```

Stated range: A table of the supposed limits of each correlation is as follows. Note that the spaces in the method names are replaced by underscores in the actual function names and when provided as the `Method` argument. The default method is likely to be sufficient.

## Sources

- source: Avila, Kerstin, David Moxey, Alberto de Lozar, Marc Avila, Dwight Barkley, and Björn Hof. 'The Onset of Turbulence in Pipe Flow.' Science 333, no. 6039 (July 8, 2011): 192-96. doi:10.1126/science.1203223.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of friction_factor; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function friction_factor (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows friction_factor; |y - o| <= k eps |o| (test: tests/dispatch.rs)
- Route X: fluids friction_factor (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/dispatch.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/dispatch.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 27 | 27 | rows=27, no_value=0, max_o_err=2.435e0, max_k=1.600e1, max_x_err=0.000e0, band_rows=0 |
| f32 | tests/fixtures/friction_f32.tsv | 27 | 27 | rows=27, no_value=0, max_o_err=2.684e0, max_k=1.600e1, max_x_err=3.200e-7, band_rows=0 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
