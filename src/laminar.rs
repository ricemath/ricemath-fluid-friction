//! The Darcy friction factor of laminar flow in a round pipe: `fd = 64 / Re`.
//!
//! Source: fluids (MIT), fluids/friction.py, `friction_laminar` (formula and the note "valid
//! for Re < 2040" in a round pipe). Written in the seed of the crate.

use crate::float::Float;
use crate::input::{Error, check_re, value};

/// The Darcy friction factor of laminar flow, `fd = 64 / re`.
///
/// # Usage
///
/// Use for laminar flow in a round pipe, with dimensionless Reynolds number
/// `0 < re < 2040`. Any finite `re > 0` is accepted; the flow regime is not checked.
/// Use [`crate::friction_factor`] to select laminar or turbulent flow automatically.
/// The result is the dimensionless Darcy factor, not a Fanning factor.
/// Very small positive `re` can overflow the result.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"re"`): `re` is NaN, infinite or not greater than 0.
/// - [`Error::NoValue`]: `64 / re` is not finite (a sufficiently small subnormal `re`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::laminar;
/// assert_eq!(laminar(128.0_f64)?, 0.5);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # See also
///
/// - [`crate::friction_factor`]: selects the flow regime from Reynolds number.
/// - [`crate::blasius`]: a turbulent-flow approximation.
pub fn laminar<T: Float>(re: T) -> Result<T, Error> {
    check_re(re)?;
    value(T::from_f64(64.0) / re)
}

#[cfg(test)]
mod tests {
    use super::laminar;
    use crate::input::Error;

    #[test]
    fn values_and_errors() {
        assert_eq!(laminar(64.0_f64), Ok(1.0));
        assert_eq!(laminar(128.0_f32), Ok(0.5));
        assert!(matches!(
            laminar(0.0_f64),
            Err(Error::InvalidInput { name: "re", .. })
        ));
        assert!(matches!(laminar(-1.0_f64), Err(Error::InvalidInput { .. })));
        assert!(matches!(
            laminar(f64::from_bits(1)),
            Err(Error::NoValue { .. })
        ));
    }
}
