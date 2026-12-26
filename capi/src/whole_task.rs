//! C boundary for the whole-pipe record `pipe_pressure_drop` (f64 and f32).
//!
//! The function writes one record through `out`. Status codes and the position of an invalid
//! input follow the neighbouring functions. The regime is an `int32_t` with named constants.
use crate::{
    RM_FRICTION_INVALID_INPUT, RM_FRICTION_NO_VALUE, RM_FRICTION_NULL_POINTER, RM_FRICTION_OK,
    RM_FRICTION_PANIC, RM_FRICTION_UNKNOWN_ERROR,
};
use ricemath_fluid_friction::Error;
use ricemath_fluid_friction::whole_task::{FlowRegime, PipePressureDrop};

/// The flow regime is laminar.
pub const RM_FRICTION_REGIME_LAMINAR: i32 = 0;
/// The flow regime is turbulent.
pub const RM_FRICTION_REGIME_TURBULENT: i32 = 1;

macro_rules! record {
    ($name:ident, $ty:ty, $func:ident, $doc:literal) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name {
            /// Mean velocity in m/s.
            pub velocity: $ty,
            /// Reynolds number.
            pub reynolds: $ty,
            /// Roughness / diameter.
            pub relative_roughness: $ty,
            /// Darcy friction factor.
            pub friction_factor: $ty,
            /// Pressure drop in Pa.
            pub pressure_drop: $ty,
            /// Head loss in m of the fluid.
            pub head_loss: $ty,
            /// Pressure drop per metre in Pa/m.
            pub pressure_gradient: $ty,
            /// Hydraulic power in W.
            pub pumping_power: $ty,
            /// `RM_FRICTION_REGIME_LAMINAR` or `RM_FRICTION_REGIME_TURBULENT`.
            pub regime: i32,
        }
        /// C boundary for `ricemath_fluid_friction::whole_task::pipe_pressure_drop`.
        ///
        /// # Safety
        /// `out` must be null, or aligned and writable for one record.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $func(
            volume_flow: $ty,
            density: $ty,
            viscosity: $ty,
            diameter: $ty,
            roughness: $ty,
            length: $ty,
            gravity: $ty,
            out: *mut $name,
        ) -> i32 {
            if out.is_null() {
                return RM_FRICTION_NULL_POINTER;
            }
            let names = [
                "volume_flow",
                "density",
                "viscosity",
                "diameter",
                "roughness",
                "length",
                "gravity",
            ];
            let call = || {
                ricemath_fluid_friction::whole_task::pipe_pressure_drop(
                    volume_flow,
                    density,
                    viscosity,
                    diameter,
                    roughness,
                    length,
                    gravity,
                )
            };
            match std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) {
                Ok(Ok(r)) => {
                    // SAFETY: the caller guarantees alignment and writability; null was checked above.
                    unsafe { out.write(convert(r)) };
                    RM_FRICTION_OK
                }
                Ok(Err(e)) => status_of(&names, e),
                Err(_) => RM_FRICTION_PANIC,
            }
        }
        fn convert(r: PipePressureDrop<$ty>) -> $name {
            $name {
                velocity: r.velocity,
                reynolds: r.reynolds,
                relative_roughness: r.relative_roughness,
                friction_factor: r.friction_factor,
                pressure_drop: r.pressure_drop,
                head_loss: r.head_loss,
                pressure_gradient: r.pressure_gradient,
                pumping_power: r.pumping_power,
                regime: match r.regime {
                    FlowRegime::Laminar => RM_FRICTION_REGIME_LAMINAR,
                    FlowRegime::Turbulent => RM_FRICTION_REGIME_TURBULENT,
                },
            }
        }
    };
}

fn status_of(names: &[&str], e: Error) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            RM_FRICTION_INVALID_INPUT
                + names
                    .iter()
                    .position(|&n| n == name)
                    .and_then(|k| i32::try_from(k).ok())
                    .and_then(|k| k.checked_add(1))
                    .and_then(|k| k.checked_mul(256))
                    .unwrap_or(0)
        }
        Error::NoValue { .. } => RM_FRICTION_NO_VALUE,
        _ => RM_FRICTION_UNKNOWN_ERROR,
    }
}

mod f64_record {
    use super::{
        FlowRegime, PipePressureDrop, RM_FRICTION_NULL_POINTER, RM_FRICTION_OK, RM_FRICTION_PANIC,
        RM_FRICTION_REGIME_LAMINAR, RM_FRICTION_REGIME_TURBULENT, status_of,
    };
    record!(
        RmPipePressureDrop,
        f64,
        rm_friction_pipe_pressure_drop,
        "The record of `rm_friction_pipe_pressure_drop` (f64)."
    );
}
mod f32_record {
    use super::{
        FlowRegime, PipePressureDrop, RM_FRICTION_NULL_POINTER, RM_FRICTION_OK, RM_FRICTION_PANIC,
        RM_FRICTION_REGIME_LAMINAR, RM_FRICTION_REGIME_TURBULENT, status_of,
    };
    record!(
        RmPipePressureDropF32,
        f32,
        rm_friction_pipe_pressure_drop_f32,
        "The record of `rm_friction_pipe_pressure_drop_f32` (f32)."
    );
}
pub use f32_record::*;
pub use f64_record::*;
