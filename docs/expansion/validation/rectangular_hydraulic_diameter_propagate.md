# rectangular_hydraulic_diameter_propagate

Signature: pub fn rectangular_hydraulic_diameter_propagate<T: Float>(x: [T; 2], std_dev: [T; 2], correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>

## Sources

- source: Area and wetted perimeter derivation in src/duct_laminar.rs; differentiation and covariance propagation; locator: not read: no locator; read: none

## Validation routes

- Route O: Nominal geometry values replay the independent 90-digit reference through tests/common/mod.rs. (test: tests/duct_laminar.rs)
- Route X: Nominal geometry values replay the independent exact geometry reference through tests/common/mod.rs. (test: tests/duct_laminar.rs)
- Route P: hydraulic_diameters checks analytic gradients, standard deviations, bit equality, corners, range warnings, and correlated cancellation. (test: tests/uncertain_duct.rs)

## Fixture rows

| type | fixture file | fixture rows | in-range rows | report values |
|---|---|---|---|---|
| f64 | tests/data/duct_laminar.tsv | 6 | 0 | no report entry |
| f32 | tests/data/duct_laminar.tsv | 4 | 0 | no report entry |

## Limits

The Rust test checks valid input limits and invalid arguments. This extension uses its own
independent velocity table, rather than the round-pipe correlation report. The in-range column
is zero because this table does not encode turbulent correlation ranges. Both float types
are replayed at their exactly represented inputs. See the module docs for the derivations.
