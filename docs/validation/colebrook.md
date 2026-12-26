# colebrook

Signature: pub fn colebrook<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates the Darcy friction factor from the Colebrook equation using an exact solution with Lambert W.

```math
\frac{1}{\sqrt{f}}=-2\log_{10}\left(\frac{\epsilon/D}{3.7} +\frac{2.51}{\text{Re}\sqrt{f}}\right) ; f_d = \frac{\ln(10)^2\cdot {3.7}^2\cdot{2.51}^2} {\left(\ln(10)\epsilon/D\cdot\text{Re} - 2\cdot 2.51\cdot 3.7\cdot \text{lambertW}\left[\ln(\sqrt{10})\sqrt{ 10^{\left(\frac{\epsilon \text{Re}}{2.51\cdot 3.7D}\right)} \cdot \text{Re}^2/{2.51}^2}\right]\right)} ; y = x\exp(x)
```

Stated range: Inputs: Re > 0 and 0 <= eD < 3.7. The equation is for turbulent flow: use it for Re above approximately 4000.

## Sources

- source: Colebrook, C F.'Turbulent Flow in Pipes, with Particular Reference to the Transition Region Between the Smooth and Rough Pipe Laws.' Journal of the ICE 11, no. 4 (February 1, 1939): 133-156. doi:10.1680/ijoti.1939.13150.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Colebrook; the source was not read
- source: Fritsch, F. N., Shafer, R. E. and Crowley, W. P. (1973), the iteration for w exp(w) = x used in src/lambert.rs (written from the formula as commonly given; the paper was not read); locator: not read: no locator; read: none
- source: Winitzki, S. (2003), the start value ln(1+y)(1 - ln(1+ln(1+y))/(2+ln(1+y))) of src/lambert.rs (written from the formula as commonly given; the paper was not read); locator: not read: no locator; read: none
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Colebrook (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows colebrook; |y - o| <= k eps |o| (test: tests/colebrook.rs)
- Route X: fluids Colebrook (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/colebrook.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs); residual of the equation <= 2 k eps / sqrt(fd) (test: tests/colebrook.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 278 | 278 | rows=208, no_value=0, max_o_err=1.356e1, max_k=2.560e2, max_x_err=1.094e-14, band_rows=0 |
| f32 | tests/fixtures/friction_f32.tsv | 276 | 276 | rows=206, no_value=0, max_o_err=7.919e0, max_k=6.400e1, max_x_err=9.441e-7, band_rows=0 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
