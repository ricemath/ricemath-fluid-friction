//! The Darcy-Weisbach pressure drop of single-phase flow in a round pipe.
//!
//! Inputs and outputs use SI units. Source: fluids (MIT), `fluids/friction.py`,
//! function `one_phase_dP`, as recorded in the pressure specs.

use crate::float::Float;
use crate::input::{Error, check_non_negative, check_positive, value};

/// This function tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
///
/// Calculates the Darcy-Weisbach pressure drop in Pa.
///
/// The formula is `fd * l / d * rho * v * v / 2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `one_phase_dP`.
///
/// # Usage
///
/// Use when the Darcy friction factor `fd` and mean velocity `v` are known;
/// use [`one_phase_dp`] to compute them from mass flow and fluid properties.
/// `fd` is dimensionless, `l` and `d` are pipe length and diameter in m,
/// `rho` is density in kg/m³, and `v` is mean velocity in m/s.
/// All inputs must be finite; `fd`, `l`, `d`, `rho` must be positive and `v >= 0`.
/// Supply a Darcy factor, not a Fanning factor. Zero velocity gives an error.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `fd`, `l`, `d`, or `rho` is not finite and
/// positive, or if `v` is not finite and nonnegative. Returns [`Error::NoValue`]
/// when the result is not positive and finite, including when `v = 0`, or
/// intermediate products overflow or underflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::darcy_weisbach;
/// let dp = darcy_weisbach(0.02_f64, 1.0, 0.1, 1000.0, 1.0)?;
/// let expected = 0.02 * 1.0 / 0.1 * 1000.0 / 2.0;
/// assert_eq!(dp, expected);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// Get the friction factor first with [`crate::friction_factor()`] or [`crate::friction_factor_with()`]. If you only know the mass flow and the fluid, use [`crate::one_phase_dp()`], which does all the steps.
/// Background: [Darcy-Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation).
///
/// # See also
///
/// - [`one_phase_dp`]: computes pressure drop from mass flow and fluid properties.
/// - [`crate::friction_factor`]: supplies the Darcy factor from Reynolds number and roughness.
pub fn darcy_weisbach<T: Float>(fd: T, l: T, d: T, rho: T, v: T) -> Result<T, Error> {
    check_positive("fd", fd)?;
    check_positive("l", l)?;
    check_positive("d", d)?;
    check_positive("rho", rho)?;
    check_non_negative("v", v)?;
    value(fd * l / d * rho * v * v / T::from_f64(2.0))
}

/// This function tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
///
/// Calculates single-phase pipe pressure drop in Pa using the default friction factor.
///
/// # Usage
///
/// Use for a round pipe when mass flow and fluid properties are known;
/// use [`darcy_weisbach`] when the Darcy factor and mean velocity are already known.
/// Mass flow `m` is in kg/s, density `rho` in kg/m³, dynamic viscosity `mu` in Pa s,
/// diameter `d`, absolute `roughness`, and length `l` in m. All must be finite;
/// `m`, `rho`, `mu`, `d`, `l` must be positive, and `roughness >= 0`.
/// Supply absolute roughness, not roughness/diameter, and dynamic, not kinematic, viscosity.
/// Zero mass flow is rejected; smooth pipes use `roughness = 0`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `one_phase_dP`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `m`, `rho`, `mu`, `d`, or `l` is not finite
/// and positive, or if `roughness` is not finite and nonnegative. Also propagates
/// [`Error::InvalidInput`] if derived velocity, Reynolds number or relative
/// roughness becomes nonfinite or leaves its domain through overflow or underflow.
/// Returns [`Error::NoValue`] if the friction factor or pressure calculation has
/// no positive finite result, including after intermediate overflow or underflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::one_phase_dp;
/// let dp = one_phase_dp(10.0_f64, 1000.0, 1e-5, 0.1, 0.0, 1.0)?;
/// let expected = 63.43447321097365; // The pressure spec's example, in Pa.
/// assert!((dp - expected).abs() <= 32.0 * f64::EPSILON * expected);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// It calls [`crate::friction_factor()`] and [`crate::darcy_weisbach()`] for you. Call those two yourself when you already know the friction factor or the speed. Note that `roughness` is in metres here, not divided by the diameter.
/// Background: [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop).
///
/// # See also
///
/// - [`darcy_weisbach`]: takes a Darcy factor and velocity directly.
/// - [`crate::friction_factor`]: selects the laminar or turbulent friction factor used here.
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
