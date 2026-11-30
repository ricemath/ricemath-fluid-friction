//! Explicit Darcy friction correlations of 1980 to 1983.
//!
//! Inputs are checked for finiteness and sign; stated validity ranges are advisory.
//! Transcendental operations use [`Float`] and therefore libm.

use crate::input::{check_ed, check_re, value};
use crate::{Error, Float};

/// Darcy friction factor from Shacham (1980).
///
/// With `a = ed/3.7`, `t = -4 log10(a - (5.02/re) log10(a + 14.5/re))`,
/// the Darcy factor is `4/t²`. Stated range: `4e3 <= re <= 4e8`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Shacham_1980`,
/// as recorded in `spec/shacham_1980.yaml`. Shacham's paper: read via fluids.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] when the formula gives no positive finite value.
///
/// # Example
/// ```
/// use ricemath_fluid_friction::explicit_1980_1983::shacham_1980;
/// let fd = shacham_1980(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0 && fd.is_finite());
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn shacham_1980<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = ed / T::from_f64(3.7);
    let inner = a + T::from_f64(14.5) / re;
    let term = -T::from_f64(4.0) * (a - T::from_f64(5.02) / re * inner.log10()).log10();
    value(T::from_f64(4.0) / (term * term))
}

/// Darcy friction factor from Barr (1981).
///
/// With `a = ed/3.7 + 4.518 log10(re/7)/(re (1 + re^0.52 ed^0.7/29))`,
/// the factor is `1/(-2 log10(a))²`. No validity range is specified.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Barr_1981`,
/// as recorded in `spec/barr_1981.yaml`. Barr's paper: read via fluids.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] when the formula gives no positive finite value.
///
/// # Example
/// ```
/// use ricemath_fluid_friction::explicit_1980_1983::barr_1981;
/// let fd = barr_1981(1e5_f32, 1e-4)?;
/// assert!(fd > 0.0 && fd.is_finite());
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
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
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] when the formula gives no positive finite value.
///
/// # Example
/// ```
/// use ricemath_fluid_friction::explicit_1980_1983::zigrang_sylvester_1;
/// let fd = zigrang_sylvester_1(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0 && fd.is_finite());
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn zigrang_sylvester_1<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = ed / T::from_f64(3.7);
    let a5 = a + T::from_f64(13.0) / re;
    let term = -T::from_f64(4.0) * (a - T::from_f64(5.02) / re * a5.log10()).log10();
    value(T::from_f64(4.0) / (term * term))
}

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
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] when the formula gives no positive finite value.
///
/// # Example
/// ```
/// use ricemath_fluid_friction::explicit_1980_1983::zigrang_sylvester_2;
/// let fd = zigrang_sylvester_2(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0 && fd.is_finite());
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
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

/// Darcy friction factor from Haaland (1983).
///
/// With `a = (ed/3.7)^1.11 + 6.9/re`, the Darcy factor is
/// `1/(-1.8 log10(a))²`, evaluated as `4/(-3.6 log10(a))²` as in fluids.
/// Stated range: `4e3 <= re <= 1e8`, `1e-6 <= ed <= 5e-2`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `Haaland`,
/// as recorded in `spec/haaland.yaml`. Haaland's paper: read via fluids.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] when the formula gives no positive finite value.
///
/// # Example
/// ```
/// use ricemath_fluid_friction::explicit_1980_1983::haaland;
/// let fd = haaland(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0 && fd.is_finite());
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn haaland<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let a = (ed / T::from_f64(3.7)).powf(T::from_f64(1.11)) + T::from_f64(6.9) / re;
    let term = -T::from_f64(3.6) * a.log10();
    value(T::from_f64(4.0) / (term * term))
}
