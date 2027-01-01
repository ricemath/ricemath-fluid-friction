//! Explicit Darcy friction correlations of 2006 to 2009.
//!
//! Inputs are Reynolds number `re` and relative roughness `ed = epsilon / D`.
//! The stated ranges describe the correlations; valid inputs outside them are evaluated.

use crate::input::{check_ed, check_re, value};
use crate::{Error, Float};

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Sonnad and Goudar (2006). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Sonnad–Goudar (2006) Darcy friction factor.
///
/// With `S = 0.1240 ed Re + ln(0.4587 Re)`, the formula is
/// `1/sqrt(fd) = 0.8686 ln(0.4587 Re / S^(S/(S+1)))`.
/// Stated range: `4e3 <= Re <= 1e8`, `1e-6 <= ed <= 5e-2`.
///
/// Source: fluids (MIT), `fluids/friction.py`, `Sonnad_Goudar_2006`;
/// paper citation `read: via fluids` (see `spec/sonnad_goudar_2006.yaml`).
///
/// # Usage
/// For explicit turbulent flow; within 1.1 % of Colebrook on the crate's band test points.
/// Use [`buzzelli_2008`] or [`colebrook`](crate::colebrook()) for more accuracy.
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
/// use ricemath_fluid_friction::{colebrook, sonnad_goudar_2006};
///
/// let fd = sonnad_goudar_2006(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.011 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::buzzelli_2008()`] is a formula with a smaller error. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
/// - [`buzzelli_2008`]: a formula with a smaller band.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`friction_factor_with`](crate::friction_factor_with): selects a method, handles laminar flow.
///
/// # References
///
/// Method: `docs/methods/explicit_2006_2009.md#sonnad_goudar_2006`.
///
/// - `goudar2003`: Goudar (2003), DOI `10.1021/ie0300676`; formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Sonnad_Goudar_2006 (docstring and code)`; read.
pub fn sonnad_goudar_2006<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let scaled_re = T::from_f64(0.4587) * re;
    let s = T::from_f64(0.1240) * ed * re + scaled_re.ln();
    let inverse_sqrt = T::from_f64(0.8686) * (scaled_re / s.powf(s / (s + T::ONE))).ln();
    value(T::ONE / (inverse_sqrt * inverse_sqrt))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Rao and Kumar (2007). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Rao–Kumar (2007) Darcy friction factor.
///
/// With `beta = 1 - 0.55 exp(-0.33 ln(Re/6.5)^2)`, the formula is
/// `1/sqrt(fd) = 2 log10((2 ed)^(-1) / (((0.444 + 0.135 Re)/Re) beta))`.
/// No validity range is specified. This correlation fits experimental data and
/// needs appropriate consideration before use. At `ed = 0` it returns `NoValue`.
///
/// Source: fluids (MIT), `fluids/friction.py`, `Rao_Kumar_2007`;
/// paper citation `read: via fluids` (see `spec/rao_kumar_2007.yaml`).
///
/// # Usage
/// Only to reproduce this fit to experimental data; its band against Colebrook is 98 %.
/// For design values use [`colebrook`](crate::colebrook()) or [`buzzelli_2008`].
/// `re`: Reynolds number (dimensionless), finite and `> 0`; no stated range.
/// `ed`: roughness / diameter (both in one length unit), finite and `> 0` for a value.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// A smooth pipe (`ed = 0`) gives no value. Do not pass the roughness in metres.
///
/// # Errors
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: `ed = 0`, or other valid inputs with no positive finite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::{Error, colebrook, rao_kumar_2007};
///
/// let fd = rao_kumar_2007(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.98 * exact);
/// assert!(matches!(rao_kumar_2007(1e5_f64, 0.0), Err(Error::NoValue { .. })));
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// For design values, use [`crate::colebrook()`] or [`crate::buzzelli_2008()`]. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
/// - [`colebrook`](crate::colebrook()): the exact turbulent solution.
/// - [`buzzelli_2008`]: an approximation close to Colebrook.
/// - [`friction_factor_with`](crate::friction_factor_with): selects a method, handles laminar flow.
///
/// # References
///
/// Method: `docs/methods/explicit_2006_2009.md#rao_kumar_2007`.
///
/// - `rao2007`: Rao (2007); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Rao_Kumar_2007 (docstring and code)`; read.
pub fn rao_kumar_2007<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let log_re = (re / T::from_f64(6.5)).ln();
    let beta = T::ONE - T::from_f64(0.55) * (-T::from_f64(0.33) * log_re * log_re).exp();
    let denominator = (T::from_f64(0.444) + T::from_f64(0.135) * re) / re * beta;
    let inverse_sqrt =
        T::from_f64(2.0) * ((T::ONE / (T::from_f64(2.0) * ed)) / denominator).log10();
    value(T::ONE / (inverse_sqrt * inverse_sqrt))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Buzzelli (2008). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Buzzelli (2008) Darcy friction factor.
///
/// `B1 = (0.774 ln(Re) - 1.41)/(1 + 1.32 sqrt(ed))`,
/// `B2 = ed Re/3.7 + 2.51 B1`, and
/// `1/sqrt(fd) = B1 - (B1 + 2 log10(B2/Re))/(1 + 2.18/B2)`.
/// No validity range is specified.
///
/// Source: fluids (MIT), `fluids/friction.py`, `Buzzelli_2008`;
/// paper citation `read: via fluids` (see `spec/buzzelli_2008.yaml`).
///
/// # Usage
/// For a close explicit turbulent value: within 0.011 % of Colebrook on the band test points.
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
/// use ricemath_fluid_friction::{buzzelli_2008, colebrook};
///
/// let fd = buzzelli_2008(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 1.1e-4 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::serghides_1()`] is another close multi-step formula. [`crate::sonnad_goudar_2006()`] uses natural logarithms and has a larger error. [`crate::colebrook()`] is the exact equation.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
/// - [`serghides_1`](crate::serghides_1): another close multi-step formula.
/// - [`sonnad_goudar_2006`]: a formula with natural logarithms and a wider band.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
///
/// # References
///
/// Method: `docs/methods/explicit_2006_2009.md#buzzelli_2008`.
///
/// - `buzzelli2008`: Buzzelli (2008); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Buzzelli_2008 (docstring and code)`; read.
pub fn buzzelli_2008<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let b1 = (T::from_f64(0.774) * re.ln() - T::from_f64(1.41))
        / (T::ONE + T::from_f64(1.32) * ed.sqrt());
    let b2 = ed / T::from_f64(3.7) * re + T::from_f64(2.51) * b1;
    let inverse_sqrt =
        b1 - (b1 + T::from_f64(2.0) * (b2 / re).log10()) / (T::ONE + T::from_f64(2.18) / b2);
    value(T::ONE / (inverse_sqrt * inverse_sqrt))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Avci and Karagoz (2009). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Avci–Karagoz (2009) Darcy friction factor.
///
/// `fd = 6.4 / (ln(Re) - ln(1 + 0.01 Re ed (1 + 10 sqrt(ed))))^2.4`.
/// No validity range is specified.
///
/// Source: fluids (MIT), `fluids/friction.py`, `Avci_Karagoz_2009`;
/// paper citation `read: via fluids` (see `spec/avci_karagoz_2009.yaml`).
///
/// # Usage
/// For explicit turbulent flow; within 3.3 % of Colebrook on the crate's band test points.
/// Use [`buzzelli_2008`] or [`colebrook`](crate::colebrook()) for more accuracy.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; no stated range.
/// `ed`: roughness / diameter (both in one length unit), finite and `>= 0`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// Do not pass the roughness in metres as `ed`, or a laminar `re`.
///
/// # Errors
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: no positive finite result, for example `re <= 1` with `ed = 0`.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::{avci_karagoz_2009, colebrook};
///
/// let fd = avci_karagoz_2009(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.033 * exact);
/// assert!(avci_karagoz_2009(0.5_f64, 0.0).is_err());
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::buzzelli_2008()`] is a formula with a smaller error. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
/// - [`buzzelli_2008`]: a formula with a smaller band.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`friction_factor_with`](crate::friction_factor_with): selects a method, handles laminar flow.
///
/// # References
///
/// Method: `docs/methods/explicit_2006_2009.md#avci_karagoz_2009`.
///
/// - `avci2009`: Avci (2009), DOI `10.1115/1.3129132`; formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Avci_Karagoz_2009 (docstring and code)`; read.
pub fn avci_karagoz_2009<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let roughness = T::ONE + T::from_f64(0.01) * re * ed * (T::ONE + T::from_f64(10.0) * ed.sqrt());
    let fd = T::from_f64(6.4) / (re.ln() - roughness.ln()).powf(T::from_f64(2.4));
    value(fd)
}

use crate::uncertain::{Dual, Seam2, re_ed_uncertain};

type D = Dual<2>;

fn grad_of(f: fn(D, D) -> D, x: &[f64; 2]) -> [f64; 2] {
    f(D::var(x[0], 0), D::var(x[1], 1)).g
}

fn dual_sonnad(re: D, ed: D) -> D {
    let scaled = 0.4587 * re;
    let s = 0.1240 * ed * re + scaled.ln();
    let power = (s / (s + D::c(1.0)) * s.ln()).exp();
    let inv = 0.8686 * (scaled / power).ln();
    D::c(1.0) / (inv * inv)
}

fn dual_rao_kumar(re: D, ed: D) -> D {
    let log_re = (re / D::c(6.5)).ln();
    let beta = D::c(1.0) - 0.55 * (-0.33 * log_re * log_re).exp();
    let denominator = (D::c(0.444) + 0.135 * re) / re * beta;
    let inv = 2.0 * ((D::c(1.0) / (2.0 * ed)) / denominator).log10();
    D::c(1.0) / (inv * inv)
}

fn dual_buzzelli(re: D, ed: D) -> D {
    let b1 = (0.774 * re.ln() - D::c(1.41)) / (D::c(1.0) + 1.32 * ed.sqrt());
    let b2 = ed / D::c(3.7) * re + 2.51 * b1;
    let inv = b1 - (b1 + 2.0 * (b2 / re).log10()) / (D::c(1.0) + D::c(2.18) / b2);
    D::c(1.0) / (inv * inv)
}

fn deriv_rao_kumar(x: &[f64; 2]) -> ([f64; 2], Option<Seam2>) {
    (grad_of(dual_rao_kumar, x), None)
}

re_ed_uncertain!(
    sonnad_goudar_2006,
    sonnad_goudar_2006_u,
    sonnad_goudar_2006_propagate,
    |x| grad_of(dual_sonnad, x),
    f64::INFINITY,
    "sonnad_goudar_2006"
);

re_ed_uncertain!(
    rao_kumar_2007,
    rao_kumar_2007_u,
    rao_kumar_2007_propagate,
    deriv_rao_kumar,
    f64::INFINITY,
    "rao_kumar_2007",
    true
);

re_ed_uncertain!(
    buzzelli_2008,
    buzzelli_2008_u,
    buzzelli_2008_propagate,
    |x| grad_of(dual_buzzelli, x),
    f64::INFINITY,
    "buzzelli_2008"
);

fn dual_avci(re: D, ed: D) -> D {
    // ed + 10 ed^1.5 has the finite slope 1 + 15 sqrt(ed), also at ed = 0.
    let roughness = D::c(1.0) + 0.01 * re * (ed + 10.0 * ed.powf(1.5));
    D::c(6.4) / (re.ln() - roughness.ln()).powf(2.4)
}

re_ed_uncertain!(
    avci_karagoz_2009,
    avci_karagoz_2009_u,
    avci_karagoz_2009_propagate,
    |x| grad_of(dual_avci, x),
    f64::INFINITY,
    "avci_karagoz_2009"
);

#[rustfmt::skip]
#[path = "generated/explicit_2006_2009.rs"]
mod forms;
pub use forms::*;
