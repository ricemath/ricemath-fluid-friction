//! Explicit Darcy friction factor correlations of 1947 to 1973.
//!
//! Inputs are validated, but the stated empirical ranges are not enforced.
//! Source: fluids (MIT), `fluids/friction.py`; the papers are `read: via fluids`.

use crate::input::{check_ed, check_re, value};
use crate::{Error, Float};

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Moody (1947). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Moody's Darcy friction factor:
/// `fd = 0.0055 * (1 + (20000 * ed + 1000000 / re)^(1/3))`.
/// This is four times the Fanning factor in the spec.
///
/// Stated range: `4000 <= re <= 1e8`, `0 <= ed < 0.01`.
/// Source: `fluids/friction.py`, function `Moody`; paper `read: via fluids`
/// (locator: missing).
///
/// # Usage
///
/// Use Moody's explicit estimate; use [`crate::colebrook()`] for the exact equation.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// Stated range: `4000 <= re <= 1e8`, `0 <= ed < 0.01` (not enforced).
/// The result is Darcy, not Fanning, friction factor.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] if the result is not positive and finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::moody;
/// assert!(moody(1e5_f64, 1e-4).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`crate::alshul_1952()`] is another power-law estimate. [`crate::colebrook()`] is the exact equation that formulas like this approximate. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::alshul_1952()`] is another power-law estimate.
/// [`crate::colebrook()`] solves the implicit equation.
///
/// # References
///
/// Method: `docs/methods/explicit_1947_1973.md#moody`.
///
/// - `moody1947`: Moody (1947); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Moody (docstring and code)`; read.
pub fn moody<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let fd =
        T::from_f64(0.0055) * (T::ONE + (T::from_f64(20000.0) * ed + T::from_f64(1e6) / re).cbrt());
    value(fd)
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Alshul (1952). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Alshul's Darcy friction factor: `fd = 0.11 * (68 / re + ed)^0.25`.
///
/// No range of validity is specified.
/// Source: `fluids/friction.py`, function `Alshul_1952`; paper `read: via fluids`
/// (locator: missing).
///
/// # Usage
///
/// Use Alshul's power-law estimate; use [`crate::colebrook()`] for the exact equation.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// No empirical validity range is specified; a successful call does not establish accuracy.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] if the result is not positive and finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::alshul_1952;
/// assert!(alshul_1952(1e5_f32, 1e-4).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`crate::moody()`] is another estimate without a logarithm. [`crate::tsal_1989()`] uses the same first step and then corrects it. [`crate::colebrook()`] is the exact equation.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::moody()`] is another power-law estimate.
/// [`crate::friction_factor()`] selects the flow regime automatically.
///
/// # References
///
/// Method: `docs/methods/explicit_1947_1973.md#alshul_1952`.
///
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Alshul_1952 (docstring and code)`; read.
pub fn alshul_1952<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let fd = T::from_f64(0.11) * (T::from_f64(68.0) / re + ed).powf(T::from_f64(0.25));
    value(fd)
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Wood (1966). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Wood's Darcy friction factor:
/// `fd = 0.094 * ed^0.225 + 0.53 * ed + 88 * ed^0.4 * re^(-a)`,
/// where `a = 1.62 * ed^0.134`.
///
/// Stated range: `4000 <= re <= 5e7`, `1e-5 <= ed <= 0.04`.
/// Source: `fluids/friction.py`, function `Wood_1966`; paper `read: via fluids`
/// (locator: missing).
///
/// # Usage
///
/// Use Wood's rough-pipe estimate; use [`crate::colebrook()`] for smooth pipes.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// Stated range: `4000 <= re <= 5e7`, `1e-5 <= ed <= 0.04` (not enforced).
/// `ed = 0` gives an error, not a smooth-pipe estimate.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] if the result is not positive and finite, including
/// the zero result at `ed = 0`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::wood_1966;
/// assert!(wood_1966(1e5_f64, 1e-4).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`crate::moody()`] accepts a relative roughness of 0. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::moody()`] permits zero roughness.
/// [`crate::colebrook()`] solves the implicit equation.
///
/// # References
///
/// Method: `docs/methods/explicit_1947_1973.md#wood_1966`.
///
/// - `wood1966`: Wood (1966); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Wood_1966 (docstring and code)`; read.
pub fn wood_1966<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = T::from_f64(1.62) * ed.powf(T::from_f64(0.134));
    let fd = T::from_f64(0.094) * ed.powf(T::from_f64(0.225))
        + T::from_f64(0.53) * ed
        + T::from_f64(88.0) * ed.powf(T::from_f64(0.4)) * re.powf(-a);
    value(fd)
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Churchill (1973). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Churchill's 1973 Darcy friction factor:
/// `1 / sqrt(fd) = -2 * log10(ed / 3.7 + (7 / re)^0.9)`.
///
/// No range of validity is specified.
/// Source: `fluids/friction.py`, function `Churchill_1973`; paper `read: via fluids`
/// (locator: missing).
///
/// # Usage
///
/// Use Churchill's 1973 estimate; use [`crate::churchill_1977()`] across flow regimes.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// No empirical validity range is specified; a successful call does not establish accuracy.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] if the result is not positive and finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::churchill_1973;
/// assert!(churchill_1973(1e5_f32, 1e-4).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`crate::churchill_1977()`] is the later formula that also covers slow flow. [`crate::colebrook()`] solves the implicit equation. [`crate::eck_1973()`] uses a different Reynolds-number term.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::churchill_1977()`] includes terms for multiple flow regimes.
/// [`crate::colebrook()`] solves the implicit equation.
///
/// # References
///
/// Method: `docs/methods/explicit_1947_1973.md#churchill_1973`.
///
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `churchill1973`: Churchill (1973), DOI `10.1002/aic.690190228`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Churchill_1973 (docstring and code)`; read.
pub fn churchill_1973<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let log = (ed / T::from_f64(3.7) + (T::from_f64(7.0) / re).powf(T::from_f64(0.9))).log10();
    let fd = T::from_f64(0.25) / (log * log);
    value(fd)
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Eck (1973). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Eck's Darcy friction factor:
/// `1 / sqrt(fd) = -2 * log10(ed / 3.715 + 15 / re)`.
///
/// No range of validity is specified.
/// Source: `fluids/friction.py`, function `Eck_1973`; paper `read: via fluids`
/// (locator: missing).
///
/// # Usage
///
/// Use Eck's logarithmic estimate; use [`crate::colebrook()`] for the exact equation.
/// `re` is a finite Reynolds number > 0; `ed` is finite relative roughness >= 0.
/// Both are dimensionless: pass roughness / diameter, not absolute roughness.
/// No empirical validity range is specified; a successful call does not establish accuracy.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] if the result is not positive and finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::eck_1973;
/// assert!(eck_1973(1e5_f64, 1e-4).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`crate::churchill_1973()`] uses a different Reynolds-number term. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor()`] picks the flow regime for you.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// [`crate::churchill_1973()`] uses a different Reynolds-number term.
/// [`crate::friction_factor()`] selects the flow regime automatically.
///
/// # References
///
/// Method: `docs/methods/explicit_1947_1973.md#eck_1973`.
///
/// - `eck1973`: Eck (1973); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Eck_1973 (docstring and code)`; read.
pub fn eck_1973<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let log = (ed / T::from_f64(3.715) + T::from_f64(15.0) / re).log10();
    let fd = T::from_f64(0.25) / (log * log);
    value(fd)
}
use crate::uncertain::{Dual, re_ed_uncertain};

type D = Dual<2>;

fn dual_moody(re: D, ed: D) -> D {
    0.0055 * (D::c(1.0) + (20000.0 * ed + D::c(1e6) / re).cbrt())
}

fn dual_alshul(re: D, ed: D) -> D {
    0.11 * (D::c(68.0) / re + ed).powf(0.25)
}

fn dual_wood(re: D, ed: D) -> D {
    let a = 1.62 * ed.powf(0.134);
    0.094 * ed.powf(0.225) + 0.53 * ed + 88.0 * ed.powf(0.4) * (D::c(0.0) - a * re.ln()).exp()
}

fn dual_churchill(re: D, ed: D) -> D {
    let log = (ed / D::c(3.7) + (D::c(7.0) / re).powf(0.9)).log10();
    D::c(0.25) / (log * log)
}

fn dual_eck(re: D, ed: D) -> D {
    let log = (ed / D::c(3.715) + D::c(15.0) / re).log10();
    D::c(0.25) / (log * log)
}

fn grad_of(f: fn(D, D) -> D, x: &[f64; 2]) -> [f64; 2] {
    f(D::var(x[0], 0), D::var(x[1], 1)).g
}

re_ed_uncertain!(
    moody,
    moody_u,
    moody_propagate,
    |x| grad_of(dual_moody, x),
    f64::INFINITY,
    "moody"
);
re_ed_uncertain!(
    alshul_1952,
    alshul_1952_u,
    alshul_1952_propagate,
    |x| grad_of(dual_alshul, x),
    f64::INFINITY,
    "alshul_1952"
);
re_ed_uncertain!(
    wood_1966,
    wood_1966_u,
    wood_1966_propagate,
    |x| grad_of(dual_wood, x),
    f64::INFINITY,
    "wood_1966"
);
re_ed_uncertain!(
    churchill_1973,
    churchill_1973_u,
    churchill_1973_propagate,
    |x| grad_of(dual_churchill, x),
    f64::INFINITY,
    "churchill_1973"
);
re_ed_uncertain!(
    eck_1973,
    eck_1973_u,
    eck_1973_propagate,
    |x| grad_of(dual_eck, x),
    f64::INFINITY,
    "eck_1973"
);

#[rustfmt::skip]
#[path = "generated/explicit_1947_1973.rs"]
mod forms;
pub use forms::*;
