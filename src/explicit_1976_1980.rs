//! Explicit Darcy friction correlations of 1976 to 1980.
//!
//! Inputs are checked for finite positive Reynolds number and finite nonnegative
//! relative roughness. Stated validity ranges are advisory, not input limits.

use crate::input::{check_ed, check_re, value};
use crate::{Error, Float};

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Jain (1976) Darcy friction factor.
///
/// With `s = 2.28 - 4 log10(ed + (29.843 / re)^0.9)`, returns `4 / s^2`.
/// Stated range: `5e3 <= re <= 1e7`, `4e-5 <= ed <= 5e-2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Jain_1976`;
/// Jain's paper is cited `read: via fluids` (locator: missing).
///
/// # Usage
///
/// Use Jain's explicit estimate; use [`crate::colebrook()`] for the exact equation.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// Stated range: `5e3 <= re <= 1e7`, `4e-5 <= ed <= 5e-2` (not enforced).
/// Do not treat a successful call outside that range as an accuracy guarantee.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value
/// (for example, after intermediate overflow or a logarithm outside its domain).
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::jain_1976;
/// let fd = jain_1976(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::swamee_jain_1976()`] is a similar single-logarithm formula from the same year. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::swamee_jain_1976()`] has a different stated range.
/// [`crate::colebrook()`] solves the implicit equation.
///
/// # References
///
/// Method: `docs/methods/explicit_1976_1980.md#jain_1976`.
///
/// - `jain1976`: Jain (1976); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Jain_1976 (docstring and code)`; read.
pub fn jain_1976<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let term = T::from_f64(2.28)
        - T::from_f64(4.0) * (ed + (T::from_f64(29.843) / re).powf(T::from_f64(0.9))).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Swamee and Jain (1976). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Swamee-Jain (1976) Darcy friction factor.
///
/// With `s = -4 log10((6.97 / re)^0.9 + ed / 3.7)`, returns `4 / s^2`.
/// Stated range: `5e3 <= re <= 1e8`, `1e-6 <= ed <= 5e-2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Swamee_Jain_1976`;
/// Swamee and Jain's paper is cited `read: via fluids` (locator: missing).
///
/// # Usage
///
/// Use Swamee-Jain's explicit estimate; use [`crate::colebrook()`] for the exact equation.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// Stated range: `5e3 <= re <= 1e8`, `1e-6 <= ed <= 5e-2` (not enforced).
/// Do not treat a successful call outside that range as an accuracy guarantee.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value
/// (for example, after intermediate overflow or a logarithm outside its domain).
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::swamee_jain_1976;
/// let fd = swamee_jain_1976(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::haaland()`] is another single-logarithm formula. [`crate::jain_1976()`] is from the same year. [`crate::colebrook()`] is the exact equation that both approximate.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::jain_1976()`] has a different stated range.
/// [`crate::colebrook()`] solves the implicit equation.
///
/// # References
///
/// Method: `docs/methods/explicit_1976_1980.md#swamee_jain_1976`.
///
/// - `swameejain1976`: Swamee (1976); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Swamee_Jain_1976 (docstring and code)`; read.
pub fn swamee_jain_1976<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let term = T::from_f64(-4.0)
        * ((T::from_f64(6.97) / re).powf(T::from_f64(0.9)) + ed / T::from_f64(3.7)).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1977). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Churchill (1977) Darcy friction factor across flow regimes.
///
/// Returns `8 [(8/re)^12 + (A2 + A3)^(-1.5)]^(1/12)`, where
/// `A2 = {2.457 ln[(7/re)^0.9 + 0.27 ed]}^16` and `A3 = (37530/re)^16`.
/// No range of validity is specified.
/// Source: fluids (MIT), `fluids/friction.py`, function `Churchill_1977`;
/// Churchill's paper is cited `read: via fluids` (locator: missing).
///
/// # Usage
///
/// Use this correlation across flow regimes; use [`crate::friction_factor()`] for regime dispatch.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// No empirical validity range is specified; extreme inputs can overflow intermediate powers.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value
/// (for example, after intermediate overflow or a logarithm outside its domain).
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::churchill_1977;
/// let fd = churchill_1977(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::churchill_1973()`] is the earlier formula for fast flow only. [`crate::friction_factor()`] also switches between slow and fast flow, but it does so at Reynolds number 2040. [`crate::colebrook()`] is the exact equation for fast flow.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::churchill_1973()`] is the earlier logarithmic correlation.
/// [`crate::friction_factor()`] switches between laminar flow and Clamond.
///
/// # References
///
/// Method: `docs/methods/explicit_1976_1980.md#churchill_1977`.
///
/// - `churchill1977`: Churchill (1977); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Churchill_1977 (docstring and code)`; read.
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

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Chen (1979). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Chen (1979) Darcy friction factor.
///
/// With `A4 = ed^1.1098 / 2.8257 + (7.149/re)^0.8981` and
/// `s = -4 log10(ed/3.7065 - (5.0452/re) log10(A4))`, returns `4 / s^2`.
/// Stated range: `4e3 <= re <= 4e8`, `1e-7 <= ed <= 5e-2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Chen_1979`;
/// Chen's paper is cited `read: via fluids` (locator: missing).
///
/// # Usage
///
/// Use Chen's nested-log estimate; use [`crate::colebrook()`] for the exact equation.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// Stated range: `4e3 <= re <= 4e8`, `1e-7 <= ed <= 5e-2` (not enforced).
/// Do not treat a successful call outside that range as an accuracy guarantee.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value
/// (for example, after intermediate overflow or a logarithm outside its domain).
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::chen_1979;
/// let fd = chen_1979(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::round_1980()`] is another formula from the same period. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::round_1980()`] uses a single logarithm.
/// [`crate::colebrook()`] solves the implicit equation.
///
/// # References
///
/// Method: `docs/methods/explicit_1976_1980.md#chen_1979`.
///
/// - `chen1979`: Chen (1979), DOI `10.1021/i160071a019`; formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Chen_1979 (docstring and code)`; read.
pub fn chen_1979<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a4 = ed.powf(T::from_f64(1.1098)) / T::from_f64(2.8257)
        + (T::from_f64(7.149) / re).powf(T::from_f64(0.8981));
    let term = T::from_f64(-4.0)
        * (ed / T::from_f64(3.7065) - T::from_f64(5.0452) / re * a4.log10()).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Round (1980). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Round (1980) Darcy friction factor.
///
/// With `s = -3.6 log10(re / (0.135 re ed + 6.5))`, returns `4 / s^2`.
/// Stated range: `4e3 <= re <= 4e8`, `0 <= ed <= 5e-2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Round_1980`;
/// Round's paper is cited `read: via fluids` (locator: missing).
///
/// # Usage
///
/// Use Round's explicit estimate; use [`crate::colebrook()`] for the exact equation.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// Stated range: `4e3 <= re <= 4e8`, `0 <= ed <= 5e-2` (not enforced).
/// Do not treat a successful call outside that range as an accuracy guarantee.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value
/// (for example, after intermediate overflow or a logarithm outside its domain).
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::round_1980;
/// let fd = round_1980(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::chen_1979()`] is another formula from the same period. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor()`] picks the flow regime for you.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::chen_1979()`] uses nested logarithms.
/// [`crate::colebrook()`] solves the implicit equation.
///
/// # References
///
/// Method: `docs/methods/explicit_1976_1980.md#round_1980`.
///
/// - `round1980`: Round (1980), DOI `10.1002/cjce.5450580119`; formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Round_1980 (docstring and code)`; read.
pub fn round_1980<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let term = T::from_f64(-3.6) * (re / (T::from_f64(0.135) * re * ed + T::from_f64(6.5))).log10();
    value(T::from_f64(4.0) / (term * term))
}
use crate::uncertain::{Dual, re_ed_uncertain};

type D = Dual<2>;

fn dual_jain(re: D, ed: D) -> D {
    let term = D::c(2.28) - 4.0 * (ed + (D::c(29.843) / re).powf(0.9)).log10();
    D::c(4.0) / (term * term)
}

fn dual_swamee_jain(re: D, ed: D) -> D {
    let term = -4.0 * ((D::c(6.97) / re).powf(0.9) + ed / D::c(3.7)).log10();
    D::c(4.0) / (term * term)
}

fn dual_churchill_1977(re: D, ed: D) -> D {
    let a2 = (2.457 * ((D::c(7.0) / re).powf(0.9) + 0.27 * ed).ln()).powf(16.0);
    let a3 = (D::c(37530.0) / re).powf(16.0);
    8.0 * ((D::c(8.0) / re).powf(12.0) + (a2 + a3).powf(-1.5)).powf(1.0 / 12.0)
}

fn dual_chen(re: D, ed: D) -> D {
    let a4 = ed.powf(1.1098) / D::c(2.8257) + (D::c(7.149) / re).powf(0.8981);
    let term = -4.0 * (ed / D::c(3.7065) - D::c(5.0452) / re * a4.log10()).log10();
    D::c(4.0) / (term * term)
}

fn grad_of(f: fn(D, D) -> D, x: &[f64; 2]) -> [f64; 2] {
    f(D::var(x[0], 0), D::var(x[1], 1)).g
}

re_ed_uncertain!(
    jain_1976,
    jain_1976_u,
    jain_1976_propagate,
    |x| grad_of(dual_jain, x),
    f64::INFINITY,
    "jain_1976"
);
re_ed_uncertain!(
    swamee_jain_1976,
    swamee_jain_1976_u,
    swamee_jain_1976_propagate,
    |x| grad_of(dual_swamee_jain, x),
    f64::INFINITY,
    "swamee_jain_1976"
);
re_ed_uncertain!(
    churchill_1977,
    churchill_1977_u,
    churchill_1977_propagate,
    |x| grad_of(dual_churchill_1977, x),
    f64::INFINITY,
    "churchill_1977"
);
re_ed_uncertain!(
    chen_1979,
    chen_1979_u,
    chen_1979_propagate,
    |x| grad_of(dual_chen, x),
    f64::INFINITY,
    "chen_1979"
);
fn dual_round(re: D, ed: D) -> D {
    let term = -3.6 * (re / (0.135 * re * ed + D::c(6.5))).log10();
    D::c(4.0) / (term * term)
}

re_ed_uncertain!(
    round_1980,
    round_1980_u,
    round_1980_propagate,
    |x| grad_of(dual_round, x),
    f64::INFINITY,
    "round_1980"
);

#[rustfmt::skip]
#[path = "generated/explicit_1976_1980.rs"]
mod forms;
pub use forms::*;
