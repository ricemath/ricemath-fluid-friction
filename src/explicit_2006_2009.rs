//! Explicit Darcy friction correlations of 2006 to 2009.
//!
//! Inputs are Reynolds number `re` and relative roughness `ed = epsilon / D`.
//! The stated ranges describe the correlations; valid inputs outside them are evaluated.

use crate::input::{check_ed, check_re, value};
use crate::{Error, Float};

/// Sonnad–Goudar (2006) Darcy friction factor.
///
/// With `S = 0.1240 ed Re + ln(0.4587 Re)`, the formula is
/// `1/sqrt(fd) = 0.8686 ln(0.4587 Re / S^(S/(S+1)))`.
/// Stated range: `4e3 <= Re <= 1e8`, `1e-6 <= ed <= 5e-2`.
///
/// Source: fluids (MIT), `fluids/friction.py`, `Sonnad_Goudar_2006`;
/// paper citation `read: via fluids` (see `spec/sonnad_goudar_2006.yaml`).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::explicit_2006_2009::sonnad_goudar_2006;
/// let fd = sonnad_goudar_2006(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn sonnad_goudar_2006<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let scaled_re = T::from_f64(0.4587) * re;
    let s = T::from_f64(0.1240) * ed * re + scaled_re.ln();
    let inverse_sqrt = T::from_f64(0.8686) * (scaled_re / s.powf(s / (s + T::ONE))).ln();
    value(T::ONE / (inverse_sqrt * inverse_sqrt))
}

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
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::explicit_2006_2009::rao_kumar_2007;
/// let fd = rao_kumar_2007(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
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
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::explicit_2006_2009::buzzelli_2008;
/// let fd = buzzelli_2008(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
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

/// Avci–Karagoz (2009) Darcy friction factor.
///
/// `fd = 6.4 / (ln(Re) - ln(1 + 0.01 Re ed (1 + 10 sqrt(ed))))^2.4`.
/// No validity range is specified.
///
/// Source: fluids (MIT), `fluids/friction.py`, `Avci_Karagoz_2009`;
/// paper citation `read: via fluids` (see `spec/avci_karagoz_2009.yaml`).
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// and [`Error::NoValue`] if the formula gives no positive finite value.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::explicit_2006_2009::avci_karagoz_2009;
/// let fd = avci_karagoz_2009(1e5_f64, 1e-4)?;
/// assert!(fd > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
pub fn avci_karagoz_2009<T: Float>(re: T, ed: T) -> Result<T, Error> {
    check_re(re)?;
    check_ed(ed)?;
    let roughness = T::ONE + T::from_f64(0.01) * re * ed * (T::ONE + T::from_f64(10.0) * ed.sqrt());
    let fd = T::from_f64(6.4) / (re.ln() - roughness.ln()).powf(T::from_f64(2.4));
    value(fd)
}
