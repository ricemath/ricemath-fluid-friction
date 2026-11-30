# Changelog

## Unreleased

- Repository seeded from the ricemath-roots seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, the input checks, a Lambert W in the
  log-argument form.
- `laminar` and `colebrook` (exact, Lambert W, no overflow for large `eD * Re`), with unit tests and the
  replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 36 functions; fixtures for all of them with an mpmath oracle and
  fluids values; fixture and spec checks in the gate.
