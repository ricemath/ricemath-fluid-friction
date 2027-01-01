//! Clamond's solution of Colebrook, Blasius, and the smooth-pipe and rough-pipe limit laws.

use crate::input::{check_ed, check_re, value};
use crate::lambert::w0_exp;
use crate::{Error, Float};

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow. It is almost as exact as [`crate::colebrook()`] and it is faster. It is the best choice for most work.
///
/// The Darcy friction factor from Clamond's two-step solution of Colebrook.
///
/// Solves `1/sqrt(fd) = -2 log10(ed/3.7 + 2.51/(re sqrt(fd)))` using
/// `x1 = ed re ln(10)/18.574` and `x2 = ln(re) - ln(5.02/ln(10))`.
/// Two corrections give `fd = (ln(10)/2)^2 / F^2`.
/// The spec states no numerical range; this is a turbulent-flow formula.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Clamond` with
/// `fast=False`. Clamond (2009), paper read: via fluids; locator: not read: no locator.
///
/// # Usage
///
/// Use for the dimensionless Darcy factor in turbulent round-pipe flow.
/// `re` is a finite dimensionless Reynolds number greater than zero; `ed` is finite
/// dimensionless absolute roughness divided by diameter, at least zero.
/// The spec states no numerical applicability range. Use [`crate::friction_factor`]
/// when the flow may be laminar, or [`crate::colebrook()`] for the Lambert W solution.
/// Pass relative roughness, not absolute roughness in metres; `ed = 0` is smooth.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0`, or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::clamond;
/// let fd = clamond(1e5_f64, 1e-4)?;
/// let expected = 0.018513866077471648; // Colebrook value from the crate example.
/// assert!((fd - expected).abs() <= 64.0 * f64::EPSILON * expected);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::colebrook()`] gives the same answer with the Lambert W function. [`crate::friction_factor()`] calls this function above Reynolds number 2040. [`crate::prandtl_von_karman_nikuradse()`] is the smooth-pipe law.
/// Background: [Colebrook-White equation](https://en.wikipedia.org/wiki/Colebrook%E2%80%93White_equation).
///
/// # See also
///
/// - [`crate::colebrook()`]: solves the same equation using Lambert W.
/// - [`crate::friction_factor`]: also handles laminar flow.
/// - [`prandtl_von_karman_nikuradse`]: the smooth-pipe law.
///
/// # References
///
/// Method: `docs/methods/limits.md#clamond`.
///
/// - `clamond2009`: Clamond (2009), DOI `10.1021/ie801626g`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Clamond (docstring and code)`; read.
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

/// This function tells you the friction factor for swirling flow in a smooth pipe, with a simple formula. Use it when the wall is very smooth.
///
/// The Darcy friction factor from Blasius: `fd = 0.3164 / re^0.25`.
///
/// Developed for `3000 < re < 200000`.
/// Source: fluids (MIT), `fluids/friction.py`, function `Blasius`.
/// Blasius (1913) and Hager (2003), papers read: via fluids; locators: not read: no locator.
///
/// # Usage
///
/// Use for a dimensionless Darcy factor in smooth turbulent pipe flow, developed
/// for dimensionless `3000 < re < 200000`. Any finite `re > 0` is accepted;
/// the applicability range is not checked. Use [`clamond`] when roughness matters,
/// or [`prandtl_von_karman_nikuradse`] for the implicit smooth-pipe law.
/// Do not use this approximation for laminar flow or treat it as a Fanning factor.
///
/// # Precision
///
/// For `f32` the result is rounded per item: `re.powf(0.25)` and the division each round once,
/// so expect a relative error of a few `f32::EPSILON`, not `f64` accuracy. Very large `re`
/// gives a small positive `fd`; it may underflow to zero, which returns [`Error::NoValue`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `re` or `re <= 0`, and
/// [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::blasius;
/// let fd = blasius(1e4_f64)?;
/// let expected = 0.3164 / 10.0; // re^(1/4) = 10.
/// assert_eq!(fd, expected);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::prandtl_von_karman_nikuradse()`] is a more exact smooth-pipe law. [`crate::clamond()`] also works for rough pipes. [`crate::laminar()`] is the formula for slow flow.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`prandtl_von_karman_nikuradse`]: the implicit smooth-pipe law.
/// - [`clamond`]: accounts for roughness in turbulent flow.
/// - [`crate::laminar()`]: the laminar-flow formula.
///
/// # References
///
/// Method: `docs/methods/limits.md#blasius`.
///
/// - `blasius1913`: Blasius (1913), DOI `10.1007/978-3-662-02239-9_1`; formula; locator `missing`; taken from `fluids`, not read.
/// - `hager2003`: Hager (2003); formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Blasius (docstring and code)`; read.
pub fn blasius<T: Float>(re: T) -> Result<T, Error> {
    check_re(re)?;
    value(T::from_f64(0.3164) / re.sqrt().sqrt())
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a perfectly smooth pipe, from a well known equation. Use it when you need a smooth-pipe value that is more exact than [`crate::blasius()`].
///
/// The smooth-pipe Darcy friction factor from Prandtl-von Karman-Nikuradse.
///
/// Solves `1/sqrt(fd) = -2 log10(2.51/(re sqrt(fd)))` as
/// `fd = c^2/W0(c re/2.51)^2`, with `c = ln(10)/2`.
/// The spec states no numerical range. The often quoted constant `0.8` in
/// `1/sqrt(fd) = 2 log10(re sqrt(fd)) - 0.8` is exactly `2 log10(2.51)`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function
/// `Prandtl_von_Karman_Nikuradse`. Rennels and Hudson (2012), and `McGovern` (2011),
/// sources read: via fluids; locators: not read: no locator.
///
/// # Usage
///
/// Use for the dimensionless Darcy factor in a smooth turbulent pipe.
/// `re` is a finite dimensionless Reynolds number greater than zero; the spec
/// states no numerical applicability range. Use [`clamond`] for nonzero roughness,
/// or [`crate::friction_factor`] when the flow may be laminar.
/// This is the smooth-pipe law, not the rough-pipe limit [`von_karman`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `re` or `re <= 0`, and
/// [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{colebrook, prandtl_von_karman_nikuradse};
/// let fd = prandtl_von_karman_nikuradse(1e5_f64)?;
/// let smooth = colebrook(1e5_f64, 0.0)?;
/// assert!((fd - smooth).abs() <= 64.0 * f64::EPSILON * smooth);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::blasius()`] is a simpler smooth-pipe formula. [`crate::clamond()`] also takes roughness. [`crate::von_karman()`] is the opposite limit, for a very rough pipe.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`blasius`]: a simple smooth-pipe approximation with a stated range.
/// - [`clamond`]: includes nonzero relative roughness.
/// - [`von_karman`]: the rough-pipe limit at infinite Reynolds number.
///
/// # References
///
/// Method: `docs/methods/limits.md#prandtl_von_karman_nikuradse`.
///
/// - `rennels2012`: Rennels (2012); formula; locator `missing`; taken from `fluids`, not read.
/// - `mcgovern2011`: `McGovern` (2011); formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Prandtl_von_Karman_Nikuradse (docstring and code)`; read.
pub fn prandtl_von_karman_nikuradse<T: Float>(re: T) -> Result<T, Error> {
    check_re(re)?;
    let c = T::from_f64(core::f64::consts::LN_10 / 2.0);
    let w = w0_exp(re.ln() + (c / T::from_f64(2.51)).ln());
    value((c * c) / (w * w))
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for a very rough pipe when the flow is extremely fast. At that point only the roughness matters, and the speed does not.
///
/// The rough-pipe Darcy friction factor from von Karman.
///
/// `fd = 1 / (-2 log10(ed/3.7))^2`. This is the limit at infinite Reynolds
/// number, used when roughness makes the friction factor effectively independent
/// of Reynolds number. The spec states no numerical range.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `von_Karman`.
/// Rennels and Hudson (2012), and `McGovern` (2011), sources read: via fluids;
/// locators: not read: no locator.
///
/// # Usage
///
/// Use for the dimensionless Darcy factor when roughness makes turbulent flow
/// effectively independent of Reynolds number. `ed` is finite dimensionless
/// absolute roughness divided by diameter, at least zero; the spec states no
/// numerical applicability range. Use [`clamond`] when finite Reynolds number matters.
/// Pass relative roughness, not metres. `ed = 0` has no positive result;
/// `ed = 3.7` makes the denominator zero.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `ed` or `ed < 0`, and
/// [`Error::NoValue`] if the formula gives no positive finite value, including
/// at `ed = 0` or `ed = 3.7`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::von_karman;
/// let ed = 1e-4_f64;
/// let fd = von_karman(ed)?;
/// let expected = 1.0 / (-2.0 * (ed / 3.7).log10()).powi(2);
/// assert!((fd - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::clamond()`] and [`crate::colebrook()`] give the value at a finite Reynolds number, which is always a little higher than this limit for the same roughness. [`crate::prandtl_von_karman_nikuradse()`] is the smooth-pipe law.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`clamond`]: includes finite Reynolds number.
/// - [`prandtl_von_karman_nikuradse`]: the smooth-pipe law.
///
/// # References
///
/// Method: `docs/methods/limits.md#von_karman`.
///
/// - `rennels2012`: Rennels (2012); formula; locator `missing`; taken from `fluids`, not read.
/// - `mcgovern2011`: `McGovern` (2011); formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function von_Karman (docstring and code)`; read.
pub fn von_karman<T: Float>(ed: T) -> Result<T, Error> {
    check_ed(ed)?;
    let den = T::from_f64(-2.0) * (ed / T::from_f64(3.7)).log10();
    value(T::ONE / (den * den))
}

use crate::uncertain::{Dual, Range, one_input_uncertain, re_ed_uncertain};

fn clamond_gradient(x: &[f64; 2]) -> [f64; 2] {
    // The result of `clamond` approximates the root of the Colebrook equation, so the slope is
    // the implicit derivative of that equation (see `colebrook_gradient`).
    crate::colebrook::colebrook_gradient(x)
}

re_ed_uncertain!(
    clamond,
    clamond_u,
    clamond_propagate,
    clamond_gradient,
    f64::INFINITY,
    "clamond"
);

fn blasius_slope(re: f64) -> f64 {
    -0.25 * 0.3164 * Float::powf(re, -1.25)
}

one_input_uncertain!(
    blasius,
    blasius_u,
    blasius_propagate,
    blasius_slope,
    Range::new("re", 0.0, true, f64::INFINITY, true),
    re,
    "1e5"
);

/// Implicit slope: `w + ln(w) = ln(re) + ln(c / 2.51)` gives `dw/dre = w / ((1 + w) re)`.
fn pkn_slope(re: f64) -> f64 {
    let c = core::f64::consts::LN_10 / 2.0;
    let w = w0_exp(Float::ln(re) + Float::ln(c / 2.51));
    -2.0 * c * c / (w * w * (1.0 + w) * re)
}

one_input_uncertain!(
    prandtl_von_karman_nikuradse,
    prandtl_von_karman_nikuradse_u,
    prandtl_von_karman_nikuradse_propagate,
    pkn_slope,
    Range::new("re", 0.0, true, f64::INFINITY, true),
    re,
    "1e5"
);

fn von_karman_slope(ed: f64) -> f64 {
    let x = Dual::<1>::var(ed, 0);
    let den = -2.0 * (x / Dual::c(3.7)).log10();
    (Dual::c(1.0) / (den * den)).g[0]
}

one_input_uncertain!(
    von_karman,
    von_karman_u,
    von_karman_propagate,
    von_karman_slope,
    Range::new("ed", 0.0, true, f64::INFINITY, true),
    ed,
    "1e-4"
);

#[rustfmt::skip]
#[path = "generated/limits.rs"]
mod forms;
pub use forms::*;
