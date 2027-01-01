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

// Convert the core record without changing the values of any field.
pub(super) fn record(
    r: ricemath_fluid_friction::whole_task::PipePressureDrop<f64>,
) -> crate::RmPipePressureDrop {
    crate::RmPipePressureDrop {
        velocity: r.velocity,
        reynolds: r.reynolds,
        relative_roughness: r.relative_roughness,
        friction_factor: r.friction_factor,
        pressure_drop: r.pressure_drop,
        head_loss: r.head_loss,
        pressure_gradient: r.pressure_gradient,
        pumping_power: r.pumping_power,
        regime: match r.regime {
            ricemath_fluid_friction::whole_task::FlowRegime::Laminar => {
                crate::RM_FRICTION_REGIME_LAMINAR
            }
            ricemath_fluid_friction::whole_task::FlowRegime::Turbulent => {
                crate::RM_FRICTION_REGIME_TURBULENT
            }
        },
    }
}
