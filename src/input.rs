//! The error type of every function, and the shared input and result checks.
//!
//! Design point F3 (`PLAN.md`). The checks are crate-internal: a correlation row calls
//! [`check_re`], [`check_ed`] (or [`check_positive`] and [`check_non_negative`] for other
//! inputs) first and [`value`] last.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example `re <= 0` or
    /// `ed < 0`).
    InvalidInput {
        /// The name of the input (`"re"`, `"ed"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the formula has no positive finite value there (for example a
    /// logarithm of 0, or no solution of an implicit equation).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and greater than 0",
        })
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and at least 0",
        })
    }
}

/// Checks the Reynolds number: finite and greater than 0 (name `"re"`).
pub(crate) fn check_re<T: Float>(re: T) -> Result<(), Error> {
    check_positive("re", re)
}

/// Checks the relative roughness: finite and at least 0 (name `"ed"`).
pub(crate) fn check_ed<T: Float>(ed: T) -> Result<(), Error> {
    check_non_negative("ed", ed)
}

/// Returns `v` when it is finite and greater than 0, else [`Error::NoValue`].
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the formula gives no positive finite value for these inputs",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_ed, check_re, value};

    #[test]
    fn checks() {
        assert_eq!(check_re(1.0_f64), Ok(()));
        assert!(matches!(
            check_re(0.0_f64),
            Err(Error::InvalidInput { name: "re", .. })
        ));
        assert!(check_re(f32::NAN).is_err());
        assert!(check_re(f64::INFINITY).is_err());
        assert_eq!(check_ed(0.0_f32), Ok(()));
        assert!(matches!(
            check_ed(-1e-9_f64),
            Err(Error::InvalidInput { name: "ed", .. })
        ));
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(0.0_f64), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        extern crate std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "re",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input re: x");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
