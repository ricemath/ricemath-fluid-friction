//! Checked number conversion shared by generated C forms.
use ricemath_fluid_friction::{Error, ExactNumber, Fraction};

/// An exact input ratio. A zero denominator is an invalid input.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator, which may be negative but must not be zero.
    pub den: i64,
}

pub(super) trait Real {
    fn checked(self) -> Option<f64>;
}

impl Real for i64 {
    fn checked(self) -> Option<f64> {
        self.to_f64()
    }
}

impl Real for RmRatio {
    fn checked(self) -> Option<f64> {
        let fraction = Fraction::new(i128::from(self.num), i128::from(self.den))?;
        let integer = fraction.numer();
        let size = integer.unsigned_abs();
        let bits = 128 - size.leading_zeros();
        if fraction.denom() == 1 && bits > 53 + size.trailing_zeros() {
            return None;
        }
        fraction.to_f64()
    }
}

pub(super) fn real(value: impl Real, name: &'static str) -> Result<f64, Error> {
    value.checked().ok_or(Error::InvalidInput {
        name,
        reason: "zero denominator or integer not exactly representable in f64",
    })
}
