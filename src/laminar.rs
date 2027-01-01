//! The Darcy friction factor of laminar flow in a round pipe: `fd = 64 / Re`.
//!
//! Source: fluids (MIT), fluids/friction.py, `friction_laminar` (formula and the note "valid
//! for Re < 2040" in a round pipe). Written in the seed of the crate.

use crate::float::Float;
use crate::input::{Error, check_re, value};

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you the friction factor for slow, smooth flow. You need it when the Reynolds number is below about 2040.
///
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
/// # How it fits
///
/// [`crate::friction_factor()`] uses this formula below Reynolds number 2040 and switches to [`crate::clamond()`] above. For fast flow, see [`crate::blasius()`] or [`crate::colebrook()`]. To get a pressure drop next, pass the result to [`crate::darcy_weisbach()`].
/// Background: [Laminar flow](https://en.wikipedia.org/wiki/Laminar_flow).
///
/// # See also
///
/// - [`crate::friction_factor`]: selects the flow regime from Reynolds number.
/// - [`crate::blasius`]: a turbulent-flow approximation.
///
/// # References
///
/// Method: `docs/methods/laminar.md#laminar`.
///
/// - `cengel2006`: Cengel (2006); formula; locator `missing`; taken from `fluids`, not read.
/// - `mckeon2004`: `McKEON` (2004), DOI `10.1017/s0022112004009796`; formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function friction_laminar (docstring and code)`; read.
pub fn laminar<T: Float>(re: T) -> Result<T, Error> {
    check_re(re)?;
    value(T::from_f64(64.0) / re)
}

use crate::uncertain::{Range, one_input_uncertain};

one_input_uncertain!(
    laminar,
    laminar_u,
    laminar_propagate,
    |re| -64.0 / (re * re),
    Range::new("re", 0.0, true, f64::INFINITY, true),
    re,
    "1000.0"
);

#[rustfmt::skip]
#[path = "generated/laminar.rs"]
mod forms;
pub use forms::*;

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
