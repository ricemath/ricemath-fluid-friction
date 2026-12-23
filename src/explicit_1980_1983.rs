//! Explicit Darcy friction correlations of 1980 to 1983.
//!
//! Inputs are checked for finiteness and sign; stated validity ranges are advisory.
//! Transcendental operations use [`Float`] and therefore libm.

use crate::input::{check_ed, check_re, value};
use crate::{Error, Float};

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Shacham (1980). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Darcy friction factor from Shacham (1980).
///
/// With `a = ed/3.7`, `t = -4 log10(a - (5.02/re) log10(a + 14.5/re))`,
/// the Darcy factor is `4/t²`. Stated range: `4e3 <= re <= 4e8`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Shacham_1980`,
/// as recorded in `spec/shacham_1980.yaml`. Shacham's paper: read via fluids.
///
/// # Usage
/// For explicit turbulent flow; within 0.96 % of Colebrook on the crate's band test points.
/// Use [`colebrook`](crate::colebrook()) for the exact solution, `laminar` for laminar flow.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; stated `4e3..=4e8`.
/// `ed`: roughness / diameter (both in one length unit), finite and `>= 0`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// Do not pass the roughness in metres as `ed`. The range is not enforced.
///
/// # Errors
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: the inputs are valid, but the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::{colebrook, shacham_1980};
///
/// let fd = shacham_1980(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.0096 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::zigrang_sylvester_1()`] has the same nested form with other numbers. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`zigrang_sylvester_1`]: same nested form with other constants.
/// - [`friction_factor_with`](crate::friction_factor_with): selects a method, handles laminar flow.
pub fn shacham_1980<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = ed / T::from_f64(3.7);
    let inner = a + T::from_f64(14.5) / re;
    let term = -T::from_f64(4.0) * (a - T::from_f64(5.02) / re * inner.log10()).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Barr (1981). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Darcy friction factor from Barr (1981).
///
/// With `a = ed/3.7 + 4.518 log10(re/7)/(re (1 + re^0.52 ed^0.7/29))`,
/// the factor is `1/(-2 log10(a))²`. No validity range is specified.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Barr_1981`,
/// as recorded in `spec/barr_1981.yaml`. Barr's paper: read via fluids.
///
/// # Usage
/// For explicit turbulent flow; within 0.59 % of Colebrook on the crate's band test points.
/// Use [`colebrook`](crate::colebrook()) for the exact solution, `laminar` for laminar flow.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; no stated range.
/// `ed`: roughness / diameter (both in one length unit), finite and `>= 0`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// Do not pass the roughness in metres as `ed`, or a laminar `re`.
///
/// # Errors
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: the inputs are valid, but the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::{barr_1981, colebrook};
///
/// let fd = barr_1981(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.0059 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::haaland()`] is a shorter formula of the same period. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`haaland`]: a shorter formula of the same period.
/// - [`friction_factor_with`](crate::friction_factor_with): selects a method, handles laminar flow.
pub fn barr_1981<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let correction =
        T::ONE + re.powf(T::from_f64(0.52)) / T::from_f64(29.0) * ed.powf(T::from_f64(0.7));
    let a = ed / T::from_f64(3.7)
        + T::from_f64(4.518) * (re / T::from_f64(7.0)).log10() / (re * correction);
    let term = -T::from_f64(2.0) * a.log10();
    value(T::ONE / (term * term))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Darcy friction factor from the first Zigrang–Sylvester (1982) approximation.
///
/// With `a = ed/3.7`, `A5 = a + 13/re`, and
/// `t = -4 log10(a - (5.02/re) log10(A5))`, the Darcy factor is `4/t²`.
/// Stated range: `4e3 <= re <= 1e8`, `4e-5 <= ed <= 5e-2`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Zigrang_Sylvester_1`,
/// as recorded in `spec/zigrang_sylvester_1.yaml`; `A5` is defined in
/// `spec/zigrang_sylvester_2.yaml`. Zigrang and Sylvester's paper: read via fluids.
///
/// # Usage
/// For explicit turbulent flow; within 0.95 % of Colebrook on the crate's band test points.
/// Use [`zigrang_sylvester_2`] (one more logarithm) to be closer to Colebrook.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; stated `4e3..=1e8`.
/// `ed`: roughness / diameter, finite and `>= 0`; stated `4e-5..=5e-2`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// A smooth pipe (`ed = 0`) is evaluated but is outside the stated range.
/// Do not pass the roughness in metres as `ed`.
///
/// # Errors
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: the inputs are valid, but the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::{colebrook, zigrang_sylvester_1};
///
/// let fd = zigrang_sylvester_1(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.0095 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::zigrang_sylvester_2()`] adds one more nesting step. [`crate::shacham_1980()`] has the same nested form with other numbers. [`crate::colebrook()`] is the exact equation.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
/// - [`zigrang_sylvester_2`]: the second, more nested approximation.
/// - [`shacham_1980`]: same nested form with other constants.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
pub fn zigrang_sylvester_1<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = ed / T::from_f64(3.7);
    let a5 = a + T::from_f64(13.0) / re;
    let term = -T::from_f64(4.0) * (a - T::from_f64(5.02) / re * a5.log10()).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Zigrang and Sylvester (1982), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Darcy friction factor from the second Zigrang–Sylvester (1982) approximation.
///
/// With `a = ed/3.7`, `A5 = a + 13/re`, `A6 = a - (5.02/re) log10(A5)`,
/// and `t = -4 log10(a - (5.02/re) log10(A6))`, the Darcy factor is `4/t²`.
/// Stated range: `4e3 <= re <= 1e8`, `4e-5 <= ed <= 5e-2`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Zigrang_Sylvester_2`,
/// as recorded in `spec/zigrang_sylvester_2.yaml`.
/// Zigrang and Sylvester's paper: read via fluids.
///
/// # Usage
/// For explicit turbulent flow; within 0.12 % of Colebrook on the crate's band test points.
/// Use [`zigrang_sylvester_1`] for one logarithm less.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; stated `4e3..=1e8`.
/// `ed`: roughness / diameter, finite and `>= 0`; stated `4e-5..=5e-2`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// A smooth pipe (`ed = 0`) is evaluated but is outside the stated range.
/// Do not pass the roughness in metres as `ed`.
///
/// # Errors
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: the inputs are valid, but the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::{colebrook, zigrang_sylvester_2};
///
/// let fd = zigrang_sylvester_2(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.0012 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::zigrang_sylvester_1()`] is the first, shorter approximation. [`crate::serghides_1()`] is another multi-step formula. [`crate::colebrook()`] is the exact equation.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
/// - [`zigrang_sylvester_1`]: the first, shorter approximation.
/// - [`serghides_1`](crate::serghides_1): another multi-step approximation.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
pub fn zigrang_sylvester_2<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = ed / T::from_f64(3.7);
    let b = T::from_f64(5.02) / re;
    let a5 = a + T::from_f64(13.0) / re;
    let a6 = a - b * a5.log10();
    let term = -T::from_f64(4.0) * (a - b * a6.log10()).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Haaland (1983). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Darcy friction factor from Haaland (1983).
///
/// With `a = (ed/3.7)^1.11 + 6.9/re`, the Darcy factor is
/// `1/(-1.8 log10(a))²`, evaluated as `4/(-3.6 log10(a))²` as in fluids.
/// Stated range: `4e3 <= re <= 1e8`, `1e-6 <= ed <= 5e-2`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Haaland`,
/// as recorded in `spec/haaland.yaml`. Haaland's paper: read via fluids.
///
/// # Usage
/// A short, single-logarithm turbulent estimate; within 1.5 % of Colebrook on the band test points.
/// Use [`zigrang_sylvester_2`] or [`colebrook`](crate::colebrook()) for more accuracy.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; stated `4e3..=1e8`.
/// `ed`: roughness / diameter, finite and `>= 0`; stated `1e-6..=5e-2`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// Do not pass the roughness in metres as `ed`, or a laminar `re`.
///
/// # Errors
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: the inputs are valid, but the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::{colebrook, haaland};
///
/// let fd = haaland(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.015 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::swamee_jain_1976()`] is another single-logarithm formula. [`crate::colebrook()`] is the exact equation. For many inputs at once, the `batch` module has `friction_factor_with_batch`.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`swamee_jain_1976`](crate::swamee_jain_1976): another single-logarithm formula.
/// - [`friction_factor_with_batch`](crate::batch::friction_factor_with_batch): many inputs at once.
pub fn haaland<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = (ed / T::from_f64(3.7)).powf(T::from_f64(1.11)) + T::from_f64(6.9) / re;
    let term = -T::from_f64(3.6) * a.log10();
    value(T::from_f64(4.0) / (term * term))
}
