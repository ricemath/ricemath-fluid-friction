# rectangular_laminar_product

Signature: pub fn rectangular_laminar_product<T: Float>(aspect_ratio: T) -> Result<T, Error>

## Sources

- source: Fourier separation of the no-slip Poisson velocity equation; derivation in src/duct_laminar.rs; locator: not read: no locator; read: none

## Validation routes

- Route O: 90-digit independent generator, tests/data/duct_laminar.tsv; 64 eps relative f64, 8 eps f32 (test: tests/duct_laminar.rs)
- Route X: Independent velocity quadrature for flow, exact arithmetic for geometry; 1e-7 relative (test: tests/duct_laminar.rs)
- Route P: Parallel-plate and circular limits; geometry symmetry and scaling; invalid arguments (test: tests/duct_laminar.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
|---|---|---|---|---|
| f64 | tests/data/duct_laminar.tsv | 23 | 0 | rows=23, no_value=0, max_o_err=2.811e0, max_k=6.400e1, max_x_err=1.108e-8, band_rows=0 |
| f32 | tests/data/duct_laminar.tsv | 14 | 0 | rows=14, no_value=0, max_o_err=2.631e-1, max_k=8.000e0, max_x_err=3.272e-8, band_rows=0 |

## Limits

The Rust test checks valid input limits and invalid arguments. This extension uses its own
independent velocity table, rather than the round-pipe correlation report. The in-range column
is zero because this table does not encode turbulent correlation ranges. Both float types
are replayed at their exactly represented inputs. See the module docs for the derivations.
