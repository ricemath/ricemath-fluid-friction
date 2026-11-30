//! The Darcy-Weisbach pressure drop of single-phase flow in a round pipe.
//!
//! Status: planned. Row `DARCY-WEISBACH-PRESSURE-DROP` writes this module and its test file
//! `tests/pressure.rs`, and sets `status: implemented` in `spec/darcy_weisbach.yaml` and
//! `spec/one_phase_dp.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; SI units: kg/s, kg/m^3, Pa s, m, m/s, Pa):
//!
//! ```text
//! pub fn darcy_weisbach<T: Float>(fd: T, l: T, d: T, rho: T, v: T) -> Result<T, Error>
//! pub fn one_phase_dp<T: Float>(m: T, rho: T, mu: T, d: T, roughness: T, l: T) -> Result<T, Error>
//! ```
//!
//! `darcy_weisbach`: `dp = fd * l / d * rho * v^2 / 2`. `one_phase_dp`: `v = m / (pi/4 d^2 rho)`,
//! `re = rho v d / mu`, `fd = crate::dispatch::friction_factor(re, roughness / d)`, then
//! `darcy_weisbach(fd, l, d, rho, v)`. Inputs: `m`, `rho`, `mu`, `d`, `l` and `fd` are checked
//! with `crate::input::check_positive`, `roughness` and `v` with `check_non_negative` (the names
//! of the arguments are the error names). Source: fluids (MIT), fluids/friction.py, `one_phase_dP`.
