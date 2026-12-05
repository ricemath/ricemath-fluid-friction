# Changelog

## Unreleased

- SIMD kernels now require the opt-in `simd` feature; default builds use scalar kernels and forbid unsafe code.

- C library `capi/` (static and shared library, header `capi/include/ricemath_fluid_friction.h`, 83 functions, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/fluid-friction`, private, not published); every fixture row replays under Node with the bits of the Rust core.

## 0.1.0 (not yet published)

- Shared API: sealed `Float` trait (`f32`, `f64`, `libm`), `Error`, checked inputs,
  `no_std` support without the default `std` feature, and no allocation.
- Exact and limiting solutions: `laminar`, `colebrook` (Lambert W), `clamond`, `blasius`,
  `prandtl_von_karman_nikuradse`, `von_karman`.
- Explicit correlations: `moody`, `alshul_1952`, `wood_1966`, `churchill_1973`, `eck_1973`,
  `jain_1976`, `swamee_jain_1976`, `churchill_1977`, `chen_1979`, `round_1980`,
  `shacham_1980`, `barr_1981`, `zigrang_sylvester_1`, `zigrang_sylvester_2`, `haaland`,
  `serghides_1`, `serghides_2`, `tsal_1989`, `manadilli_1997`, `romeo_2002`,
  `sonnad_goudar_2006`, `rao_kumar_2007`, `buzzelli_2008`, `avci_karagoz_2009`,
  `papaevangelo_2010`, `brkic_2011_1`, `brkic_2011_2`, `fang_2011`.
- Dispatch and pressure drop: `friction_factor`, `friction_factor_with`, `Method`,
  `darcy_weisbach`, `one_phase_dp`; functions re-exported at the crate root.
- Generated oracle fixtures for `f64` and `f32`; formula (O), fluids (X), and property (P)
  checks. The gate reproduces [the validation report](docs/validation-report.json)
  from `examples/validation_report.rs`; the README lists its measured route O errors.
- Version metadata and [the owner's first-publish checklist](docs/RELEASE.md), with
  the offline locked package file list. Publishing remains disabled.
