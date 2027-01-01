# rectangular_laminar_product_propagate

Signature: pub fn rectangular_laminar_product_propagate<T: Float>(x: [T; 1], std_dev: [T; 1], correlation: Option<&[[T; 1]; 1]>) -> Result<Propagated<T, 1>, UncertainError>

## Sources

- source: Fourier separation of the no-slip Poisson velocity equation; derivation in src/duct_laminar.rs; locator: not read: no locator; read: none

## Validation routes

- Route O: 90-digit independent generator, tests/data/duct_laminar.tsv; 64 eps relative f64, 8 eps f32 (test: tests/duct_laminar.rs)
- Route X: Independent velocity quadrature for flow, exact arithmetic for geometry; 1e-7 relative (test: tests/duct_laminar.rs)
- Route P: Parallel-plate and circular limits; geometry symmetry and scaling; invalid arguments (test: tests/duct_laminar.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
|---|---|---|---|---|
| f64 | tests/data/duct_laminar.tsv | 23 | 0 | no report entry |
| f32 | tests/data/duct_laminar.tsv | 14 | 0 | no report entry |

## Limits

The Rust test checks valid input limits and invalid arguments. This extension uses its own
independent velocity table, rather than the round-pipe correlation report. The in-range column
is zero because this table does not encode turbulent correlation ranges. Both float types
are replayed at their exactly represented inputs. See the module docs for the derivations.
