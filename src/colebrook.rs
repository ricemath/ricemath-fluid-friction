//! The Colebrook equation, solved exactly with the Lambert W function.
//!
//! The equation (Colebrook 1939, as fluids/friction.py `Colebrook` gives it):
//!
//! ```text
//! 1/sqrt(fd) = -2 log10( eD/3.7 + 2.51 / (Re sqrt(fd)) )
//! ```
//!
//! Design point F5 (`PLAN.md`). With `c = ln(10)/2`, `x = c Re / 2.51` and
//! `a = ln(10) eD Re / 18.574`, the solution is `fd = c^2 / (a - W)^2`, where `W` is the
//! principal Lambert W of `x exp(a)`. This is the closed form of fluids, rearranged: fluids
//! computes `fd = 457.28... / (ln(10) eD Re - 18.574 W)^2` with the argument
//! `1.1513 sqrt(10^(eD Re / 9.287) Re^2 / 6.3001)`, which overflows for large `eD Re`.
//! Here `W` comes from its logarithm `l = ln(x) + a` (`lambert::w0_exp`), so it does not
//! overflow, and `a - W` is computed as `ln(W) - ln(x)` (the same value, because
//! `W + ln(W) = l`) when `a` is near `W`, to avoid the cancellation.
//! Written in the seed of the crate.

use crate::float::Float;
use crate::input::{Error, check_ed, check_re, value};
use crate::lambert::w0_exp;

/// `ln(ln(10) / 2 / 2.51)` (mpmath, rounded to f64).
const LN_C_OVER_2_51: f64 = -0.779_397_488_455_682;
/// `ln(10) / 18.574` (mpmath, rounded to f64).
const LN10_OVER_18_574: f64 = 0.123_968_186_335_417_56;
/// `(ln(10) / 2)^2` (mpmath, rounded to f64).
const C_SQUARED: f64 = 1.325_474_527_619_599_6;

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for swirling flow in a pipe with a rough wall, from the standard Colebrook equation. Use it when you want the exact answer and not an estimate.
///
/// The Darcy friction factor from the Colebrook equation, solved exactly.
///
/// `re` is the Reynolds number, `ed` the relative roughness (roughness / diameter). The
/// equation has a solution for every `re > 0` and `0 <= ed < 3.7`; the function gives it for
/// all those inputs (the equation itself is a turbulent-flow law: use it for `re` above about
/// 4000).
///
/// # Usage
///
/// Use the exact turbulent-flow equation; use [`crate::friction_factor()`] for automatic regime selection.
/// `re` is dimensionless, finite and > 0; `ed` is dimensionless roughness / diameter,
/// finite and `0 <= ed < 3.7`. Turbulent use is above about `re = 4000`.
/// Do not pass absolute roughness or use this turbulent law for laminar flow.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `re` is NaN, infinite or not greater than 0 (name `"re"`), or
///   `ed` is NaN, infinite or less than 0 (name `"ed"`).
/// - [`Error::NoValue`]: the equation has no solution (`ed >= 3.7`), or `ed * re` overflows.
///   Also returned when the computed factor is not positive and finite, including tiny `re`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::colebrook;
/// let fd = colebrook(1e5_f64, 1e-4).unwrap();
/// assert!((fd - 0.018513866077471648).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`crate::clamond()`] solves the same equation with another method. [`crate::friction_factor()`] also handles slow flow. The explicit formulas, for example [`crate::haaland()`] and [`crate::swamee_jain_1976()`], approximate this result in one step.
/// Background: [Colebrook-White equation](https://en.wikipedia.org/wiki/Colebrook%E2%80%93White_equation).
///
/// # See also
///
/// [`crate::clamond()`] solves the same equation by a different algorithm.
/// [`crate::friction_factor()`] also handles laminar flow.
///
/// # References
///
/// Method: `docs/methods/colebrook.md#colebrook`.
///
/// - `colebrook1939`: Colebrook (1939), DOI `10.1680/ijoti.1939.13150`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function Colebrook (docstring and code)`; read.
/// - `fritsch1973`: Fritsch (1973); algorithm; locator `missing`; not read.
/// - `winitzki2003`: Winitzki (2003); algorithm; locator `missing`; not read.
pub fn colebrook<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let ln_x = re.ln() + T::from_f64(LN_C_OVER_2_51);
    let a = T::from_f64(LN10_OVER_18_574) * ed * re;
    if !a.is_finite() {
        return Err(Error::NoValue {
            reason: "ed * re overflows",
        });
    }
    let limit = T::from_f64(3.7);
    if ed > T::from_f64(3.3) {
        // Near the limit `a - W` cancels. With `W = x (1 + d)` and `s = (ed - 3.7) / 3.7`,
        // `d` solves `x (d - s) + ln(1 + d) = 0` and `a - W = ln(1 + d)`.
        let s = (ed - limit) / limit;
        if s >= T::ZERO {
            return Err(Error::NoValue {
                reason: "the Colebrook equation has no solution (ed >= 3.7)",
            });
        }
        let x = ln_x.exp();
        let one = T::from_f64(1.0);
        let mut d = x * s / (x + one);
        for _ in 0..12 {
            let g = x * (d - s) + d.ln_1p();
            let step = g / (x + one / (one + d));
            let next = d - step;
            if next.is_nan() || next <= -one {
                break;
            }
            d = next;
            if step.abs() <= T::EPSILON * d.abs() {
                break;
            }
        }
        let den = d.ln_1p();
        if den < T::ZERO && den.is_finite() {
            return value(T::from_f64(C_SQUARED) / (den * den));
        }
    }
    let w = w0_exp(ln_x + a);
    let half = T::from_f64(0.5);
    let den = if a < half * w { a - w } else { w.ln() - ln_x };
    if den >= T::ZERO || den.is_nan() {
        return Err(Error::NoValue {
            reason: "the Colebrook equation has no solution (ed >= 3.7)",
        });
    }
    value(T::from_f64(C_SQUARED) / (den * den))
}

use crate::uncertain::re_ed_uncertain;

/// The gradient of the Colebrook equation by the implicit derivative. With `x = 1 / sqrt(fd)`
/// the equation is `F = x + 2 log10(u) = 0`, `u = ed / 3.7 + 2.51 x / re`; `dx/dp = -F_p / F_x`.
/// The two branches of the plain function (`ed = 3.3`, `a = W / 2`, the Lambert start) solve the
/// same equation, so they share this derivative.
pub(crate) fn colebrook_gradient(x: &[f64; 2]) -> [f64; 2] {
    let (re, ed) = (x[0], x[1]);
    let Ok(fd) = colebrook::<f64>(re, ed) else {
        return [f64::NAN; 2];
    };
    let root = 1.0 / Float::sqrt(fd);
    let u = ed / 3.7 + 2.51 * root / re;
    let k = 2.0 / core::f64::consts::LN_10 / u;
    let f_x = 1.0 + k * 2.51 / re;
    let f_re = -k * 2.51 * root / (re * re);
    let f_ed = k / 3.7;
    let df = |f_p: f64| -2.0 / (root * root * root) * (-f_p / f_x);
    [df(f_re), df(f_ed)]
}

re_ed_uncertain!(
    colebrook,
    colebrook_u,
    colebrook_propagate,
    colebrook_gradient,
    3.7,
    "colebrook"
);

#[rustfmt::skip]
#[path = "generated/colebrook.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::colebrook;
    use crate::input::Error;

    #[test]
    fn docstring_example_of_fluids() {
        assert!(
            colebrook(1e5_f64, 1e-4)
                .is_ok_and(|fd| (fd - 0.018_513_866_077_471_648).abs() <= 4.0 * f64::EPSILON * fd)
        );
        assert!(
            colebrook(1e5_f32, 1e-4)
                .is_ok_and(|fd| (fd - 0.018_513_866).abs() <= 16.0 * f32::EPSILON * fd)
        );
    }

    #[test]
    fn errors() {
        assert!(matches!(
            colebrook(0.0_f64, 1e-4),
            Err(Error::InvalidInput { name: "re", .. })
        ));
        assert!(matches!(
            colebrook(1e5_f64, -1e-4),
            Err(Error::InvalidInput { name: "ed", .. })
        ));
        assert!(matches!(
            colebrook(1e5_f64, f64::NAN),
            Err(Error::InvalidInput { name: "ed", .. })
        ));
        assert!(matches!(
            colebrook(1e5_f64, 4.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            colebrook(f64::MAX, 30.0),
            Err(Error::NoValue { .. })
        ));
    }
}
