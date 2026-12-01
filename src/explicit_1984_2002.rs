//! Explicit Darcy friction correlations of 1984 to 2002.
//!
//! Formulas and stated ranges: fluids (MIT), `fluids/friction.py`, the functions
//! named below. The papers were not read (`read: via fluids`).

use crate::Float;
use crate::input::{Error, check_ed, check_re, value};

/// Serghides' first correlation: `f = [A - (B-A)^2/(C-2B+A)]^-2`, where
/// `A = -2 log10(ed/3.7 + 12/re)`, `B = -2 log10(ed/3.7 + 2.51 A/re)`,
/// and `C = -2 log10(ed/3.7 + 2.51 B/re)`.
///
/// No validity range is specified. Source: `fluids/friction.py`, `Serghides_1`;
/// Serghides (1984), paper `read: via fluids`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0`, or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Example
///
/// ```
/// use ricemath_fluid_friction::explicit_1984_2002::serghides_1;
/// assert!(serghides_1(1e5_f64, 1e-4).unwrap() > 0.0);
/// ```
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

/// Serghides' second correlation: `f = [4.781 - (A-4.781)^2/(B-2A+4.781)]^-2`,
/// where `A = -2 log10(ed/3.7 + 12/re)` and
/// `B = -2 log10(ed/3.7 + 2.51 A/re)`.
///
/// No validity range is specified. Source: `fluids/friction.py`, `Serghides_2`;
/// Serghides (1984), paper `read: via fluids`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0`, or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Example
///
/// ```
/// use ricemath_fluid_friction::explicit_1984_2002::serghides_2;
/// assert!(serghides_2(1e5_f32, 1e-4).unwrap() > 0.0);
/// ```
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

/// Tsal's correlation: `A = 0.11 (68/re + ed)^0.25`; `f = A` for `A >= 0.018`,
/// otherwise `f = 0.0028 + 0.85 A`.
///
/// Stated range: `4e3 <= re <= 1e8`, `0 <= ed <= 0.05` (not enforced).
/// Source: `fluids/friction.py`, `Tsal_1989`; Tsal (1989), paper `read: via fluids`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0`, or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Example
///
/// ```
/// use ricemath_fluid_friction::explicit_1984_2002::tsal_1989;
/// assert!(tsal_1989(1e5_f64, 1e-4).unwrap() > 0.0);
/// ```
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

/// Manadilli's correlation: `1/sqrt(f) = -2 log10(ed/3.7 + 95/re^0.983 - 96.82/re)`.
///
/// Stated range: `5.245e3 <= re <= 1e8`, `0 <= ed <= 0.05` (not enforced).
/// Source: `fluids/friction.py`, `Manadilli_1997`; Manadilli (1997),
/// paper `read: via fluids`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0`, or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Example
///
/// ```
/// use ricemath_fluid_friction::explicit_1984_2002::manadilli_1997;
/// assert!(manadilli_1997(1e5_f64, 1e-4).unwrap() > 0.0);
/// ```
pub fn manadilli_1997<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let argument = ed / T::from_f64(3.7) + T::from_f64(95.0) / re.powf(T::from_f64(0.983))
        - T::from_f64(96.82) / re;
    let inverse_sqrt = -T::from_f64(2.0) * argument.log10();
    value(T::ONE / (inverse_sqrt * inverse_sqrt))
}

/// Romeo's correlation: `I = (ed/7.7918)^0.9924 + (5.3326/(208.815+re))^0.9345`,
/// `M = ed/3.827 - (4.567/re) log10(I)`, and
/// `1/sqrt(f) = -2 log10(ed/3.7065 - (5.0272/re) log10(M))`.
///
/// Stated range: `3e3 <= re <= 1.5e8`, `0 <= ed <= 0.05` (not enforced).
/// Source: `fluids/friction.py`, `Romeo_2002`; Romeo, Royo and Monzon (2002),
/// paper `read: via fluids`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0`, or `ed < 0`.
/// Returns [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Example
///
/// ```
/// use ricemath_fluid_friction::explicit_1984_2002::romeo_2002;
/// assert!(romeo_2002(1e5_f64, 1e-4).unwrap() > 0.0);
/// ```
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
