//! Clamond's solution of Colebrook, Blasius, and the smooth-pipe and rough-pipe limit laws.

use crate::input::{check_ed, check_re, value};
use crate::lambert::w0_exp;
use crate::{Error, Float};

/// The Darcy friction factor from Clamond's two-step solution of Colebrook.
///
/// Solves `1/sqrt(fd) = -2 log10(ed/3.7 + 2.51/(re sqrt(fd)))` using
/// `x1 = ed re ln(10)/18.574` and `x2 = ln(re) - ln(5.02/ln(10))`.
/// Two corrections give `fd = (ln(10)/2)^2 / F^2`.
/// The spec states no numerical range; this is a turbulent-flow formula.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Clamond` with
/// `fast=False`. Clamond (2009), paper read: via fluids; locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0`, or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Example
///
/// ```
/// use ricemath_fluid_friction::limits::clamond;
/// let fd = clamond(1e5_f64, 1e-4).unwrap();
/// assert!(fd > 0.018 && fd < 0.019);
/// ```
pub fn clamond<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let one = T::ONE;
    let half = T::from_f64(0.5);
    let third = one / T::from_f64(3.0);
    let fifth = T::from_f64(0.2);
    let x1 = ed * re * T::from_f64(0.123_968_186_335_417_55);
    let x2 = re.ln() - T::from_f64(0.779_397_488_455_681_9);
    let mut f = x2 - fifth;
    let mut sum = x1 + f;
    let mut shifted = one + sum;
    let mut e = (sum.ln() - fifth) / shifted;
    f = f - (shifted + half * e) * e * sum / (shifted + e * (one + third * e));
    sum = x1 + f;
    shifted = one + sum;
    e = (sum.ln() + f - x2) / shifted;
    let b = shifted + e * (one + third * e);
    let inverse = b / (b * f - (shifted + half * e) * e * sum);
    value(T::from_f64(1.325_474_527_619_599_6) * (inverse * inverse))
}

/// The Darcy friction factor from Blasius: `fd = 0.3164 / re^0.25`.
///
/// Developed for `3000 < re < 200000`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Blasius`.
/// Blasius (1913) and Hager (2003), papers read: via fluids; locators: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `re` or `re <= 0`, and
/// [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Example
///
/// ```
/// use ricemath_fluid_friction::limits::blasius;
/// let fd = blasius(1e5_f64).unwrap();
/// assert!(fd > 0.017 && fd < 0.018);
/// ```
pub fn blasius<T: Float>(re: T) -> Result<T, Error> {
    check_re(re)?;
    value(T::from_f64(0.3164) / re.sqrt().sqrt())
}

/// The smooth-pipe Darcy friction factor from Prandtl-von Karman-Nikuradse.
///
/// Solves `1/sqrt(fd) = -2 log10(2.51/(re sqrt(fd)))` as
/// `fd = c^2/W0(c re/2.51)^2`, with `c = ln(10)/2`.
/// The spec states no numerical range. The often quoted constant `0.8` in
/// `1/sqrt(fd) = 2 log10(re sqrt(fd)) - 0.8` is exactly `2 log10(2.51)`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function
/// `Prandtl_von_Karman_Nikuradse`. Rennels and Hudson (2012), and `McGovern` (2011),
/// sources read: via fluids; locators: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `re` or `re <= 0`, and
/// [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Example
///
/// ```
/// use ricemath_fluid_friction::limits::prandtl_von_karman_nikuradse;
/// let fd = prandtl_von_karman_nikuradse(1e5_f64).unwrap();
/// assert!(fd > 0.017 && fd < 0.019);
/// ```
pub fn prandtl_von_karman_nikuradse<T: Float>(re: T) -> Result<T, Error> {
    check_re(re)?;
    let c = T::from_f64(core::f64::consts::LN_10 / 2.0);
    let w = w0_exp(re.ln() + (c / T::from_f64(2.51)).ln());
    value((c * c) / (w * w))
}

/// The rough-pipe Darcy friction factor from von Karman.
///
/// `fd = 1 / (-2 log10(ed/3.7))^2`. This is the limit at infinite Reynolds
/// number, used when roughness makes the friction factor effectively independent
/// of Reynolds number. The spec states no numerical range.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `von_Karman`.
/// Rennels and Hudson (2012), and `McGovern` (2011), sources read: via fluids;
/// locators: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `ed` or `ed < 0`, and
/// [`Error::NoValue`] if the formula gives no positive finite value, including
/// at `ed = 0`.
///
/// # Example
///
/// ```
/// use ricemath_fluid_friction::limits::von_karman;
/// let fd = von_karman(1e-4_f64).unwrap();
/// assert!(fd > 0.011 && fd < 0.013);
/// ```
pub fn von_karman<T: Float>(ed: T) -> Result<T, Error> {
    check_ed(ed)?;
    let den = T::from_f64(-2.0) * (ed / T::from_f64(3.7)).log10();
    value(T::ONE / (den * den))
}
