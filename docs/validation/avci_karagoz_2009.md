# avci_karagoz_2009

Signature: pub fn avci_karagoz_2009<T: Float>(re: T, ed: T) -> Result<T, Error>

Calculates Darcy friction factor using the method in Avci and Karagoz (2009) as shown in.

```math
f_D = \frac{6.4} {\left\{\ln(Re) - \ln\left[ 1 + 0.01Re\frac{\epsilon}{D}\left(1 + 10(\frac{\epsilon}{D})^{0.5} \right)\right]\right\}^{2.4}}
```

Stated range: No range of validity specified for this equation.

## Sources

- source: Winning, H. and T. Coole. 'Explicit Friction Factor Accuracy and Computational Efficiency for Turbulent Flow in Pipes.' Flow, Turbulence and Combustion 90, no. 1 (January 1, 2013): 1-27. doi:10.1007/s10494-012-9419-7; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Avci_Karagoz_2009; the source was not read
- source: Avci, Atakan, and Irfan Karagoz. 'A Novel Explicit Equation for Friction Factor in Smooth and Rough Pipes.' Journal of Fluids Engineering 131, no. 6 (2009): 061203. doi:10.1115/1.3129132.; locator: not read: no locator; read: via; via: fluids commit 7737f7051109d4de62cfccfc38af37a9214c3103, fluids/friction.py, references of Avci_Karagoz_2009; the source was not read
- source: fluids (Caleb Bell, MIT), fluids/friction.py, commit 7737f7051109d4de62cfccfc38af37a9214c3103; locator: function Avci_Karagoz_2009 (docstring and code); read: direct

## Validation routes

- Route O: mpmath at 60 digits from the formula text, tests/fixtures/friction.tsv and the _f32 file, rows avci_karagoz_2009; |y - o| <= k eps |o| (test: tests/explicit_2006_2009.rs)
- Route X: fluids Avci_Karagoz_2009 (float64) at the same inputs; |y - x| <= k eps |x| + |x - o| (test: tests/explicit_2006_2009.rs)
- Route P: the replay properties of tests/common/mod.rs (band of Colebrook where the row has one, fall with re where mono = yes, InvalidInput for bad inputs) (test: tests/explicit_2006_2009.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
| --- | --- | --- | --- | --- |
| f64 | tests/fixtures/friction.tsv | 140 | 110 | rows=140, no_value=0, max_o_err=4.244e0, max_k=1.600e1, max_x_err=2.110e-16, band_rows=110 |
| f32 | tests/fixtures/friction_f32.tsv | 140 | 99 | rows=140, no_value=0, max_o_err=3.398e0, max_k=1.600e1, max_x_err=4.050e-7, band_rows=99 |

Report values are copied verbatim from `docs/validation-report.json`.
The report measures `max_o_err` in units of `eps * |o|` and `max_x_err` as relative error `|y - x| / |x|`.
Route O allows `k * eps * |o|`; route X allows `k * eps * |x| + |x - o|`.
`max_k` is the largest fixture tolerance factor; `rows`, `no_value` and `band_rows` count report observations, missing oracle values and band checks.
Report rows can differ from fixture rows: the report dispatches each method only at Re >= 2040 (using a turbulent Reynolds number for the rough-pipe limit).

## Limits

None stated in the spec.
