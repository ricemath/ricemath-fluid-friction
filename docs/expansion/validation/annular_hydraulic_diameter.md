# annular_hydraulic_diameter

Signature: pub fn annular_hydraulic_diameter<T: Float>(inner_radius: T, outer_radius: T) -> Result<T, Error>

## Sources

- source: Area and wetted perimeter of a concentric annulus; derivation in src/duct_laminar.rs; locator: not read: no locator; read: none

## Validation routes

- Route O: 90-digit independent generator, tests/data/duct_laminar.tsv; 64 eps relative f64, 8 eps f32 (test: tests/duct_laminar.rs)
- Route X: Independent velocity quadrature for flow, exact arithmetic for geometry; 1e-7 relative (test: tests/duct_laminar.rs)
- Route P: Parallel-plate and circular limits; geometry symmetry and scaling; invalid arguments (test: tests/duct_laminar.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
|---|---|---|---|---|
| f64 | tests/data/duct_laminar.tsv | 6 | 0 | rows=6, no_value=0, max_o_err=0.000e0, max_k=6.400e1, max_x_err=0.000e0, band_rows=0 |
| f32 | tests/data/duct_laminar.tsv | 4 | 0 | rows=4, no_value=0, max_o_err=0.000e0, max_k=8.000e0, max_x_err=0.000e0, band_rows=0 |

## Limits

The Rust test checks valid input limits and invalid arguments. This extension uses its own
independent velocity table, rather than the round-pipe correlation report. The in-range column
is zero because this table does not encode turbulent correlation ranges. Both float types
are replayed at their exactly represented inputs. See the module docs for the derivations.
