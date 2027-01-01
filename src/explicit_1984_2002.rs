//! Explicit Darcy friction correlations of 1984 to 2002.
//!
//! Formulas and stated ranges: fluids (MIT), `fluids/friction.py`, the functions
//! named below. The papers were not read (`read: via fluids`).

use crate::Float;
use crate::input::{Error, check_ed, check_re, value};

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), first formula. You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Serghides' first correlation: `f = [A - (B-A)^2/(C-2B+A)]^-2`, where
/// `A = -2 log10(ed/3.7 + 12/re)`, `B = -2 log10(ed/3.7 + 2.51 A/re)`,
/// and `C = -2 log10(ed/3.7 + 2.51 B/re)`.
///
/// No validity range is specified. Source: `fluids/friction.py`, `Serghides_1`;
/// Serghides (1984), paper `read: via fluids`.
///
/// # Usage
/// For a close explicit turbulent value: within 0.0035 % of Colebrook on the band test points.
/// Use [`serghides_2`] for one logarithm less, `laminar` for laminar flow.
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
/// use ricemath_fluid_friction::{colebrook, serghides_1};
///
/// let fd = serghides_1(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 3.5e-5 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::serghides_2()`] is the shorter form with a fixed number. [`crate::colebrook()`] is the exact equation. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`serghides_2`]: the shorter form with a fixed constant.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`friction_factor_with`](crate::friction_factor_with): selects a method, handles laminar flow.
///
/// # References
///
/// Method: `docs/methods/explicit_1984_2002.md#serghides_1`.
///
/// - `serghides1984`: Serghides (1984); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Serghides_1 (docstring and code)`; read.
pub fn serghides_1<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let two = T::from_f64(2.0);
    let roughness = ed / T::from_f64(3.7);
    let a = -two * (roughness + T::from_f64(12.0) / re).log10();
    let b = -two * (roughness + T::from_f64(2.51) * a / re).log10();
    let c = -two * (roughness + T::from_f64(2.51) * b / re).log10();
    let difference = b - a;
    let inverse_sqrt = a - difference * difference / (c - two * b + a);
    value(T::ONE / (inverse_sqrt * inverse_sqrt))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Serghides (1984), second formula. You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Serghides' second correlation: `f = [4.781 - (A-4.781)^2/(B-2A+4.781)]^-2`,
/// where `A = -2 log10(ed/3.7 + 12/re)` and
/// `B = -2 log10(ed/3.7 + 2.51 A/re)`.
///
/// No validity range is specified. Source: `fluids/friction.py`, `Serghides_2`;
/// Serghides (1984), paper `read: via fluids`.
///
/// # Usage
/// For explicit turbulent flow; within 0.5 % of Colebrook on the crate's band test points.
/// Use [`serghides_1`] (one more logarithm) to be closer to Colebrook.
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
/// use ricemath_fluid_friction::{colebrook, serghides_2};
///
/// let fd = serghides_2(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.005 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::serghides_1()`] is the full three-step form and is closer to [`crate::colebrook()`]. [`crate::friction_factor_with()`] can call this formula by name.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`serghides_1`]: the full three-step form.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
/// - [`friction_factor_with`](crate::friction_factor_with): selects a method, handles laminar flow.
///
/// # References
///
/// Method: `docs/methods/explicit_1984_2002.md#serghides_2`.
///
/// - `serghides1984`: Serghides (1984); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Serghides_2 (docstring and code)`; read.
pub fn serghides_2<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let two = T::from_f64(2.0);
    let roughness = ed / T::from_f64(3.7);
    let a = -two * (roughness + T::from_f64(12.0) / re).log10();
    let b = -two * (roughness + T::from_f64(2.51) * a / re).log10();
    let initial = T::from_f64(4.781);
    let difference = a - initial;
    let inverse_sqrt = initial - difference * difference / (b - two * a + initial);
    value(T::ONE / (inverse_sqrt * inverse_sqrt))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Tsal (1989). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Tsal's correlation: `A = 0.11 (68/re + ed)^0.25`; `f = A` for `A >= 0.018`,
/// otherwise `f = 0.0028 + 0.85 A`.
///
/// Stated range: `4e3 <= re <= 1e8`, `0 <= ed <= 0.05` (not enforced).
/// Source: `fluids/friction.py`, `Tsal_1989`; Tsal (1989), paper `read: via fluids`.
///
/// # Usage
/// A rough turbulent estimate without logarithms; the band against Colebrook is 31 %.
/// Use [`serghides_1`] or [`colebrook`](crate::colebrook()) when accuracy matters.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; stated `4e3..=1e8`.
/// `ed`: roughness / diameter, finite and `>= 0`; stated `0..=0.05`.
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
/// use ricemath_fluid_friction::{colebrook, tsal_1989};
///
/// let fd = tsal_1989(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.31 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::alshul_1952()`] has the same first step A. [`crate::moody()`] is another estimate without a logarithm. [`crate::colebrook()`] is the exact turbulent solution.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`alshul_1952`](crate::alshul_1952): another power-law formula.
/// - [`moody`](crate::moody): another estimate without logarithms.
/// - [`colebrook`](crate::colebrook()): the exact turbulent solution.
///
/// # References
///
/// Method: `docs/methods/explicit_1984_2002.md#tsal_1989`.
///
/// - `tsal1989`: Tsal (1989); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Tsal_1989 (docstring and code)`; read.
pub fn tsal_1989<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = T::from_f64(0.11) * (T::from_f64(68.0) / re + ed).powf(T::from_f64(0.25));
    let fd = if a >= T::from_f64(0.018) {
        a
    } else {
        T::from_f64(0.0028) + T::from_f64(0.85) * a
    };
    value(fd)
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Manadilli (1997). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Manadilli's correlation: `1/sqrt(f) = -2 log10(ed/3.7 + 95/re^0.983 - 96.82/re)`.
///
/// Stated range: `5.245e3 <= re <= 1e8`, `0 <= ed <= 0.05` (not enforced).
/// Source: `fluids/friction.py`, `Manadilli_1997`; Manadilli (1997),
/// paper `read: via fluids`.
///
/// # Usage
/// A single-logarithm turbulent estimate; within 2.3 % of Colebrook on the band test points.
/// Use [`romeo_2002`] or [`colebrook`](crate::colebrook()) for more accuracy.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; stated `5.245e3..=1e8`.
/// `ed`: roughness / diameter, finite and `>= 0`; stated `0..=0.05`.
/// Takes `f32` or `f64`. The result is the Darcy factor, 4 times the Fanning factor.
/// Do not pass the roughness in metres as `ed`. The lower `re` limit is not `4e3`.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or `<= 0`; `ed` is NaN, infinite or `< 0`.
/// - [`Error::NoValue`]: the inputs are valid, but the formula gives no positive finite value.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{colebrook, manadilli_1997};
///
/// let fd = manadilli_1997(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.023 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::haaland()`] is another single-logarithm formula. [`crate::romeo_2002()`] is a nested formula with a smaller error. [`crate::colebrook()`] is the exact equation.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`haaland`](crate::haaland): another single-logarithm formula.
/// - [`romeo_2002`]: a nested formula with a smaller band.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
///
/// # References
///
/// Method: `docs/methods/explicit_1984_2002.md#manadilli_1997`.
///
/// - `manadilli1997`: Manadilli (1997); formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Manadilli_1997 (docstring and code)`; read.
pub fn manadilli_1997<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let argument = ed / T::from_f64(3.7) + T::from_f64(95.0) / re.powf(T::from_f64(0.983))
        - T::from_f64(96.82) / re;
    let inverse_sqrt = -T::from_f64(2.0) * argument.log10();
    value(T::ONE / (inverse_sqrt * inverse_sqrt))
}

/// This function tells you the friction factor for swirling flow in a rough pipe, with the formula of Romeo (2002). You need it when you want to compare this formula with others, or to repeat a published result.
///
/// Romeo's correlation: `I = (ed/7.7918)^0.9924 + (5.3326/(208.815+re))^0.9345`,
/// `M = ed/3.827 - (4.567/re) log10(I)`, and
/// `1/sqrt(f) = -2 log10(ed/3.7065 - (5.0272/re) log10(M))`.
///
/// Stated range: `3e3 <= re <= 1.5e8`, `0 <= ed <= 0.05` (not enforced).
/// Source: `fluids/friction.py`, `Romeo_2002`; Romeo, Royo and Monzon (2002),
/// paper `read: via fluids`.
///
/// # Usage
/// For explicit turbulent flow; within 0.17 % of Colebrook on the crate's band test points.
/// Use [`manadilli_1997`] for a shorter formula, `laminar` for laminar flow.
/// `re`: Reynolds number (dimensionless), finite and `> 0`; stated `3e3..=1.5e8`.
/// `ed`: roughness / diameter, finite and `>= 0`; stated `0..=0.05`.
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
/// use ricemath_fluid_friction::{colebrook, romeo_2002};
///
/// let fd = romeo_2002(1e5_f64, 1e-4)?;
/// let exact = colebrook(1e5_f64, 1e-4)?;
/// assert!((fd - exact).abs() <= 0.0017 * exact);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::serghides_1()`] is a multi-step formula with an even smaller error. [`crate::manadilli_1997()`] is a single-logarithm formula. [`crate::colebrook()`] is the exact equation.
/// Background: [Darcy friction factor formulae](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`serghides_1`]: a multi-step formula with a smaller band.
/// - [`manadilli_1997`]: a single-logarithm formula.
/// - [`colebrook`](crate::colebrook()): the exact equation this approximates.
///
/// # References
///
/// Method: `docs/methods/explicit_1984_2002.md#romeo_2002`.
///
/// - `romeo2002`: Romeo (2002), DOI `10.1016/s1385-8947(01)00254-6`; formula; locator `missing`; taken from `fluids`, not read.
/// - `winning2013`: Winning (2012), DOI `10.1007/s10494-012-9419-7`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Romeo_2002 (docstring and code)`; read.
pub fn romeo_2002<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let inner = (ed / T::from_f64(7.7918)).powf(T::from_f64(0.9924))
        + (T::from_f64(5.3326) / (T::from_f64(208.815) + re)).powf(T::from_f64(0.9345));
    let middle = ed / T::from_f64(3.827) - T::from_f64(4.567) / re * inner.log10();
    let outer = ed / T::from_f64(3.7065) - T::from_f64(5.0272) / re * middle.log10();
    let inverse_sqrt = -T::from_f64(2.0) * outer.log10();
    value(T::ONE / (inverse_sqrt * inverse_sqrt))
}

use crate::uncertain::{Dual, Seam2, re_ed_uncertain};

type D = Dual<2>;

fn grad_of(f: fn(D, D) -> D, x: &[f64; 2]) -> [f64; 2] {
    f(D::var(x[0], 0), D::var(x[1], 1)).g
}

fn dual_serghides_1(re: D, ed: D) -> D {
    let roughness = ed / D::c(3.7);
    let a = -2.0 * (roughness + D::c(12.0) / re).log10();
    let b = -2.0 * (roughness + 2.51 * a / re).log10();
    let c = -2.0 * (roughness + 2.51 * b / re).log10();
    let difference = b - a;
    let inv = a - difference * difference / (c - 2.0 * b + a);
    D::c(1.0) / (inv * inv)
}

fn dual_serghides_2(re: D, ed: D) -> D {
    let roughness = ed / D::c(3.7);
    let a = -2.0 * (roughness + D::c(12.0) / re).log10();
    let b = -2.0 * (roughness + 2.51 * a / re).log10();
    let initial = D::c(4.781);
    let difference = a - initial;
    let inv = initial - difference * difference / (b - 2.0 * a + initial);
    D::c(1.0) / (inv * inv)
}

fn dual_manadilli(re: D, ed: D) -> D {
    let argument = ed / D::c(3.7) + D::c(95.0) / re.powf(0.983) - D::c(96.82) / re;
    let inv = -2.0 * argument.log10();
    D::c(1.0) / (inv * inv)
}

fn dual_romeo(re: D, ed: D) -> D {
    let inner =
        (ed / D::c(7.7918)).powf(0.9924) + (D::c(5.3326) / (D::c(208.815) + re)).powf(0.9345);
    let middle = ed / D::c(3.827) - D::c(4.567) / re * inner.log10();
    let outer = ed / D::c(3.7065) - D::c(5.0272) / re * middle.log10();
    let inv = -2.0 * outer.log10();
    D::c(1.0) / (inv * inv)
}

/// The gradient of `tsal_1989` and its seam at `A = 0.018`, where the formula changes.
fn deriv_tsal(x: &[f64; 2]) -> ([f64; 2], Option<Seam2>) {
    let (re, ed) = (D::var(x[0], 0), D::var(x[1], 1));
    let a = 0.11 * (D::c(68.0) / re + ed).powf(0.25);
    let low = D::c(0.0028) + 0.85 * a;
    let g = if a.v >= 0.018 { a.g } else { low.g };
    (
        g,
        Some(Seam2 {
            decision: a.v,
            threshold: 0.018,
            grad: a.g,
            sides: [(a.v, a.g), (low.v, low.g)],
        }),
    )
}

re_ed_uncertain!(
    serghides_1,
    serghides_1_u,
    serghides_1_propagate,
    |x| grad_of(dual_serghides_1, x),
    f64::INFINITY,
    "serghides_1"
);

re_ed_uncertain!(
    serghides_2,
    serghides_2_u,
    serghides_2_propagate,
    |x| grad_of(dual_serghides_2, x),
    f64::INFINITY,
    "serghides_2"
);

re_ed_uncertain!(
    manadilli_1997,
    manadilli_1997_u,
    manadilli_1997_propagate,
    |x| grad_of(dual_manadilli, x),
    f64::INFINITY,
    "manadilli_1997"
);

re_ed_uncertain!(
    romeo_2002,
    romeo_2002_u,
    romeo_2002_propagate,
    |x| grad_of(dual_romeo, x),
    f64::INFINITY,
    "romeo_2002"
);

re_ed_uncertain!(
    tsal_1989,
    tsal_1989_u,
    tsal_1989_propagate,
    deriv_tsal,
    f64::INFINITY,
    "tsal_1989",
    false
);

#[rustfmt::skip]
#[path = "generated/explicit_1984_2002.rs"]
mod forms;
pub use forms::*;
