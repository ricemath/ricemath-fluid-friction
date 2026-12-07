# clamond

Signature: pub fn clamond<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using a solution accurate to almost machine precision. Recommended very strongly. For details of the algorithm, see.

```math
missing
```

Stated range: This is a highly optimized function, 4 times faster than the solution using the LambertW function, and faster than many other approximations which are much less accurate.

## Sources

- source: Clamond, Didier. 'Efficient Resolution of the Colebrook Equation.' Industrial & Engineering Chemistry Research 48, no. 7 (April 1, 2009): 3665-71. doi:10.1021/ie801626g. http://math.unice.fr/%7Edidierc/DidPublis/ICR_2009.pdf; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Clamond; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Clamond (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows clamond; |y - o| <= k eps |o| (test: tests/limits.rs)
- Route X: fluids Clamond (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/limits.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/limits.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 190 | 152 | rows=160, no_value=0, max_o_err=8.735e0, max_k=6.400e1, max_x_err=3.551e-16, band_rows=128 |
| f32 | tests/fixtures/friction_f32.tsv | 190 | 152 | rows=160, no_value=0, max_o_err=9.949e0, max_k=6.400e1, max_x_err=1.186e-6, band_rows=128 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
