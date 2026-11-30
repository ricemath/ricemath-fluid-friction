# ricemath-fluid-friction

The Darcy friction factor of single-phase flow in a round pipe, in Rust for `f32` and `f64`: laminar flow,
the Colebrook equation solved exactly (Lambert W), Clamond's solution, the smooth-pipe and rough-pipe limit
laws, 28 explicit correlations, a dispatcher and the Darcy-Weisbach pressure drop. `no_std`, no allocation,
no unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, `laminar`, `colebrook`, the oracle fixtures of every planned
function and the gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on
crates.io; the crate has `publish = false`.

Every function is checked against its formula at 60 digits (mpmath), against the function of the same name
in the Python library fluids (Caleb Bell, MIT), and by properties (a band around the exact Colebrook value,
the fall with the Reynolds number, the rejection of bad inputs).

## Functions

The release row fills this table (function, source, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
