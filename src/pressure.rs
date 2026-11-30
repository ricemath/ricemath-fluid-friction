//! The Darcy-Weisbach pressure drop of single-phase flow in a round pipe.
//!
//! Inputs and outputs use SI units. Source: fluids (MIT), `fluids/friction.py`,
//! function `one_phase_dP`, as recorded in the pressure specs.

use crate::float::Float;
use crate::input::{Error, check_non_negative, check_positive, value};

/// Calculates the Darcy-Weisbach pressure drop in Pa.
///
/// `fd` is the Darcy friction factor, `l` and `d` are pipe length and diameter in m,
/// `rho` is density in kg/m³, and `v` is mean velocity in m/s.
/// The formula is `fd * l / d * rho * v * v / 2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `one_phase_dP`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] if `fd`, `l`, `d`, or `rho` is not finite and
/// positive, or if `v` is not finite and nonnegative. Returns [`Error::NoValue`]
/// when the result is not positive and finite, including when `v = 0`.
pub fn darcy_weisbach<T: Float>(fd: T, l: T, d: T, rho: T, v: T) -> Result<T, Error> {
    check_positive("fd", fd)?;
    check_positive("l", l)?;
    check_positive("d", d)?;
    check_positive("rho", rho)?;
    check_non_negative("v", v)?;
    value(fd * l / d * rho * v * v / T::from_f64(2.0))
}

/// Calculates single-phase pipe pressure drop in Pa using the default friction factor.
///
/// SI units: mass flow `m` in kg/s, density `rho` in kg/m³, dynamic viscosity `mu`
/// in Pa s, diameter `d`, absolute `roughness`, and length `l` in m.
/// Source: fluids (MIT), `fluids/friction.py`, function `one_phase_dP`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] if `m`, `rho`, `mu`, `d`, or `l` is not finite
/// and positive, or if `roughness` is not finite and nonnegative. Propagates
/// errors from the friction factor and pressure calculation, including
/// [`Error::NoValue`] when the formula gives no positive finite value.
///
/// # Example
/// The example from fluids gives about 63.434 Pa:
/// ```
/// use ricemath_fluid_friction::pressure::one_phase_dp;
/// let dp = one_phase_dp(10.0_f64, 1000.0, 1e-5, 0.1, 0.0, 1.0)?;
/// assert!((dp - 63.434).abs() < 0.001);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn one_phase_dp<T: Float>(m: T, rho: T, mu: T, d: T, roughness: T, l: T) -> Result<T, Error> {
    check_positive("m", m)?;
    check_positive("rho", rho)?;
    check_positive("mu", mu)?;
    check_positive("d", d)?;
    check_non_negative("roughness", roughness)?;
    check_positive("l", l)?;
    let pi = T::from_f64(core::f64::consts::PI);
    let v = m / (pi / T::from_f64(4.0) * d * d * rho);
    let re = rho * v * d / mu;
    let fd = crate::dispatch::friction_factor(re, roughness / d)?;
    darcy_weisbach(fd, l, d, rho, v)
}
