//! Explicit Darcy friction correlations of 1976 to 1980.
//!
//! Inputs are checked for finite positive Reynolds number and finite nonnegative
//! relative roughness. Stated validity ranges are advisory, not input limits.

use crate::input::{check_ed, check_re, value};
use crate::{Error, Float};

/// Jain (1976) Darcy friction factor.
///
/// With `s = 2.28 - 4 log10(ed + (29.843 / re)^0.9)`, returns `4 / s^2`.
/// Stated range: `5e3 <= re <= 1e7`, `4e-5 <= ed <= 5e-2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Jain_1976`;
/// Jain's paper is cited `read: via fluids` (locator: missing).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`]
/// if the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::explicit_1976_1980::jain_1976;
/// let fd = jain_1976(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn jain_1976<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let term = T::from_f64(2.28)
        - T::from_f64(4.0) * (ed + (T::from_f64(29.843) / re).powf(T::from_f64(0.9))).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// Swamee-Jain (1976) Darcy friction factor.
///
/// With `s = -4 log10((6.97 / re)^0.9 + ed / 3.7)`, returns `4 / s^2`.
/// Stated range: `5e3 <= re <= 1e8`, `1e-6 <= ed <= 5e-2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Swamee_Jain_1976`;
/// Swamee and Jain's paper is cited `read: via fluids` (locator: missing).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`]
/// if the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::explicit_1976_1980::swamee_jain_1976;
/// let fd = swamee_jain_1976(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn swamee_jain_1976<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let term = T::from_f64(-4.0)
        * ((T::from_f64(6.97) / re).powf(T::from_f64(0.9)) + ed / T::from_f64(3.7)).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// Churchill (1977) Darcy friction factor across flow regimes.
///
/// Returns `8 [(8/re)^12 + (A2 + A3)^(-1.5)]^(1/12)`, where
/// `A2 = {2.457 ln[(7/re)^0.9 + 0.27 ed]}^16` and `A3 = (37530/re)^16`.
/// No range of validity is specified.
/// Source: fluids (MIT), `fluids/friction.py`, function `Churchill_1977`;
/// Churchill's paper is cited `read: via fluids` (locator: missing).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`]
/// if the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::explicit_1976_1980::churchill_1977;
/// let fd = churchill_1977(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn churchill_1977<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a2 = (T::from_f64(2.457)
        * ((T::from_f64(7.0) / re).powf(T::from_f64(0.9)) + T::from_f64(0.27) * ed).ln())
    .powf(T::from_f64(16.0));
    let a3 = (T::from_f64(37530.0) / re).powf(T::from_f64(16.0));
    let fd = T::from_f64(8.0)
        * ((T::from_f64(8.0) / re).powf(T::from_f64(12.0)) + (a2 + a3).powf(T::from_f64(-1.5)))
            .powf(T::from_f64(1.0 / 12.0));
    value(fd)
}

/// Chen (1979) Darcy friction factor.
///
/// With `A4 = ed^1.1098 / 2.8257 + (7.149/re)^0.8981` and
/// `s = -4 log10(ed/3.7065 - (5.0452/re) log10(A4))`, returns `4 / s^2`.
/// Stated range: `4e3 <= re <= 4e8`, `1e-7 <= ed <= 5e-2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Chen_1979`;
/// Chen's paper is cited `read: via fluids` (locator: missing).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`]
/// if the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::explicit_1976_1980::chen_1979;
/// let fd = chen_1979(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn chen_1979<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a4 = ed.powf(T::from_f64(1.1098)) / T::from_f64(2.8257)
        + (T::from_f64(7.149) / re).powf(T::from_f64(0.8981));
    let term = T::from_f64(-4.0)
        * (ed / T::from_f64(3.7065) - T::from_f64(5.0452) / re * a4.log10()).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// Round (1980) Darcy friction factor.
///
/// With `s = -3.6 log10(re / (0.135 re ed + 6.5))`, returns `4 / s^2`.
/// Stated range: `4e3 <= re <= 4e8`, `0 <= ed <= 5e-2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Round_1980`;
/// Round's paper is cited `read: via fluids` (locator: missing).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, or [`Error::NoValue`]
/// if the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::explicit_1976_1980::round_1980;
/// let fd = round_1980(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn round_1980<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let term = T::from_f64(-3.6) * (re / (T::from_f64(0.135) * re * ed + T::from_f64(6.5))).log10();
    value(T::from_f64(4.0) / (term * term))
}
