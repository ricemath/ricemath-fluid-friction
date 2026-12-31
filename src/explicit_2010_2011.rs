//! Explicit Darcy friction factor correlations of 2010 and 2011.
//!
//! Inputs are checked for finiteness and physical sign, without enforcing the
//! published ranges. A formula without a positive finite result gives `Error::NoValue`.

use crate::input::{check_ed, check_re, value};
use crate::{Error, Float};

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Papaevangelo (2010). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Calculates the Darcy friction factor with Papaevangelo (2010).
///
/// With `q = 7 - log10(re)` and `a = log10(ed/3.615 + 7.366/re^0.9142)`,
/// the formula is `f_D = (0.2479 - 0.000_094_7*q^4)/a^2`.
/// The stated range is `1e4 <= re <= 1e7`, `1e-5 <= ed <= 1e-3`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Papaevangelo_2010`;
/// the paper is `read: via fluids` (locator: missing).
///
/// # Usage
/// For its narrow range; within 0.64 % of Colebrook on the crate's band test points.
/// Outside that range use [`fang_2011`] or [`colebrook`](crate::colebrook()).
/// `re`: Reynolds number (dimensionless), finite and `> 0`; stated `1e4..=1e7`.
/// `ed`: roughness / diameter, finite and `>= 0`; stated `1e-5..=1e-3`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// A smooth pipe (`ed = 0`) and very rough pipes are outside the range but are evaluated.
/// Do not pass the roughness in metres as `ed`.
///
/// # Errors
///
/// Where `re` is so small (the largest subnormal) that beta is lost in rounding, it returns `NoValue`, not a wrong finite value.
///
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: no positive finite result, for example `re = 0.5`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{colebrook, papaevangelo_2010};
///
/// let fd = papaevangelo_2010(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.0064 * exact);
/// assert!(papaevangelo_2010(0.5_f64, 1e-4).is_err());
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// Outside the range, use [`crate::fang_2011()`] or [`crate::colebrook()`]. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`fang_2011`]: a wider stated range.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`friction_factor_with`](crate::friction_factor_with): selects a method, handles laminar flow.
///
/// # References
///
/// Method: `docs/methods/explicit_2010_2011.md#papaevangelo_2010`.
///
/// - `papaevangelo2010`: Papaevangelou (2010); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Papaevangelo_2010 (docstring and code)`; read.
pub fn papaevangelo_2010<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let q = T::from_f64(7.0) - re.log10();
    let q2 = q * q;
    let a = (ed / T::from_f64(3.615) + T::from_f64(7.366) / re.powf(T::from_f64(0.9142))).log10();
    let fd = (T::from_f64(0.2479) - T::from_f64(0.000_094_7) * q2 * q2) / (a * a);
    value(fd)
}

// Shared term: beta = ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re)))).
fn brkic_beta<T: Float>(re: T) -> T {
    let scaled_re = T::from_f64(1.1) * re;
    (re / (T::from_f64(1.816) * (scaled_re / scaled_re.ln_1p()).ln())).ln()
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Calculates the Darcy friction factor with the first Brkic (2011) formula.
///
/// With `beta = ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re))))`,
/// the formula is `f_D = [-2 log10(10^(-0.4343 beta) + ed/3.71)]^(-2)`.
/// No range of validity is specified for this equation.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Brkic_2011_1`;
/// the paper is `read: via fluids` (locator: missing).
///
/// # Usage
/// For explicit turbulent flow; within 3.8 % of Colebrook on the crate's band test points.
/// Use [`brkic_2011_2`] for the other form, [`colebrook`](crate::colebrook()) for accuracy.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; no stated range.
/// `ed`: roughness / diameter (both in one length unit), finite and `>= 0`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// Do not pass the roughness in metres as `ed`, or a laminar `re`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: the inputs are valid, but the formula gives no positive finite value.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{brkic_2011_1, colebrook};
///
/// let fd = brkic_2011_1(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.038 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::brkic_2011_2()`] uses the same beta in a different argument of the logarithm. [`crate::clamond()`] is an iterative solution of the Colebrook equation. [`crate::colebrook()`] is the exact equation.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`brkic_2011_2`]: same `beta`, another argument of the logarithm.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`clamond`](crate::clamond): an iterative solution of Colebrook.
///
/// # References
///
/// Method: `docs/methods/explicit_2010_2011.md#brkic_2011_1`.
///
/// - `brkic2011`: Brkić (2011), DOI `10.1016/j.petrol.2011.02.006`; formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Brkic_2011_1 (docstring and code)`; read.
pub fn brkic_2011_1<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let beta = brkic_beta(re);
    // At a tiny `re` the inner logarithm rounds to zero and beta is lost: no value, not a wrong one.
    if !beta.is_finite() {
        return value(T::ZERO);
    }
    // The specified decimal coefficient is not the exact constant log10(e).
    let coefficient = T::from_f64(4343.0 / 10000.0);
    let a = -T::from_f64(2.0)
        * (T::from_f64(10.0).powf(-coefficient * beta) + ed / T::from_f64(3.71)).log10();
    value(T::ONE / (a * a))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Brkic (2011), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Calculates the Darcy friction factor with the second Brkic (2011) formula.
///
/// With `beta = ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re))))`,
/// the formula is `f_D = [-2 log10(2.18 beta/re + ed/3.71)]^(-2)`.
/// No range of validity is specified for this equation.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Brkic_2011_2`;
/// the paper is `read: via fluids` (locator: missing).
///
/// # Usage
/// For explicit turbulent flow; within 3.1 % of Colebrook on the crate's band test points.
/// Use [`brkic_2011_1`] for the other form, [`colebrook`](crate::colebrook()) for accuracy.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; no stated range.
/// `ed`: roughness / diameter (both in one length unit), finite and `>= 0`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// Do not pass the roughness in metres as `ed`, or a laminar `re`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: the inputs are valid, but the formula gives no positive finite value.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{brkic_2011_2, colebrook};
///
/// let fd = brkic_2011_2(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.031 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::brkic_2011_1()`] uses the same beta in a different argument of the logarithm. [`crate::clamond()`] is an iterative solution of the Colebrook equation. [`crate::colebrook()`] is the exact equation.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`brkic_2011_1`]: same `beta`, another argument of the logarithm.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`clamond`](crate::clamond): an iterative solution of Colebrook.
///
/// # References
///
/// Method: `docs/methods/explicit_2010_2011.md#brkic_2011_2`.
///
/// - `brkic2011`: Brkić (2011), DOI `10.1016/j.petrol.2011.02.006`; formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Brkic_2011_2 (docstring and code)`; read.
pub fn brkic_2011_2<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let beta = brkic_beta(re);
    let a = -T::from_f64(2.0) * (T::from_f64(2.18) * beta / re + ed / T::from_f64(3.71)).log10();
    value(T::ONE / (a * a))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Fang (2011). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Calculates the Darcy friction factor with Fang (2011).
///
/// The formula is `f_D = 1.613 / ln(a)^2`, where
/// `a = 0.234 ed^1.1007 - 60.525/re^1.1105 + 56.291/re^1.0712`.
/// The stated range is `3e3 <= re <= 1e8`, `0 <= ed <= 5e-2`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Fang_2011`;
/// the paper is `read: via fluids` (locator: missing).
///
/// # Usage
/// For explicit turbulent flow; within 0.6 % of Colebrook on the crate's band test points.
/// Use [`colebrook`](crate::colebrook()) for the exact solution, `laminar` for laminar flow.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; stated `3e3..=1e8`.
/// `ed`: roughness / diameter, finite and `>= 0`; stated `0..=5e-2`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// Do not pass the roughness in metres as `ed`, or a laminar `re`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: the inputs are valid, but the formula gives no positive finite value.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{colebrook, fang_2011};
///
/// let fd = fang_2011(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.006 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::papaevangelo_2010()`] has a narrower stated range. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`papaevangelo_2010`]: a narrower stated range.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`friction_factor_with`](crate::friction_factor_with): selects a method, handles laminar flow.
///
/// # References
///
/// Method: `docs/methods/explicit_2010_2011.md#fang_2011`.
///
/// - `fang2011`: Fang (2011), DOI `10.1016/j.nucengdes.2010.12.019`; formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Fang_2011 (docstring and code)`; read.
pub fn fang_2011<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = (T::from_f64(0.234) * ed.powf(T::from_f64(1.1007))
        - T::from_f64(60.525) / re.powf(T::from_f64(1.1105))
        + T::from_f64(56.291) / re.powf(T::from_f64(1.0712)))
    .ln();
    value(T::from_f64(1.613) / (a * a))
}

use crate::uncertain::{Dual, re_ed_uncertain};

type D = Dual<2>;

fn grad_of(f: fn(D, D) -> D, x: &[f64; 2]) -> [f64; 2] {
    f(D::var(x[0], 0), D::var(x[1], 1)).g
}

fn dual_beta(re: D) -> D {
    let scaled = 1.1 * re;
    (re / (1.816 * (scaled / (D::c(1.0) + scaled).ln()).ln())).ln()
}

fn dual_papaevangelo(re: D, ed: D) -> D {
    let q = D::c(7.0) - re.log10();
    let q2 = q * q;
    let a = (ed / D::c(3.615) + D::c(7.366) / re.powf(0.9142)).log10();
    (D::c(0.2479) - 0.000_094_7 * q2 * q2) / (a * a)
}

fn dual_brkic_1(re: D, ed: D) -> D {
    let beta = dual_beta(re);
    let coefficient = 4343.0 / 10000.0;
    let ten_power = ((D::c(0.0) - coefficient * beta) * D::c(core::f64::consts::LN_10)).exp();
    let a = -2.0 * (ten_power + ed / D::c(3.71)).log10();
    D::c(1.0) / (a * a)
}

fn dual_brkic_2(re: D, ed: D) -> D {
    let beta = dual_beta(re);
    let a = -2.0 * (2.18 * beta / re + ed / D::c(3.71)).log10();
    D::c(1.0) / (a * a)
}

fn dual_fang(re: D, ed: D) -> D {
    let a = (0.234 * ed.powf(1.1007) - 60.525 * D::c(1.0) / re.powf(1.1105)
        + 56.291 * D::c(1.0) / re.powf(1.0712))
    .ln();
    D::c(1.613) / (a * a)
}

re_ed_uncertain!(
    papaevangelo_2010,
    papaevangelo_2010_u,
    papaevangelo_2010_propagate,
    |x| grad_of(dual_papaevangelo, x),
    f64::INFINITY,
    "papaevangelo_2010"
);
re_ed_uncertain!(
    brkic_2011_1,
    brkic_2011_1_u,
    brkic_2011_1_propagate,
    |x| grad_of(dual_brkic_1, x),
    f64::INFINITY,
    "brkic_2011_1"
);
re_ed_uncertain!(
    brkic_2011_2,
    brkic_2011_2_u,
    brkic_2011_2_propagate,
    |x| grad_of(dual_brkic_2, x),
    f64::INFINITY,
    "brkic_2011_2"
);
re_ed_uncertain!(
    fang_2011,
    fang_2011_u,
    fang_2011_propagate,
    |x| grad_of(dual_fang, x),
    f64::INFINITY,
    "fang_2011"
);

#[rustfmt::skip]
#[path = "generated/explicit_2010_2011.rs"]
mod forms;
pub use forms::*;
