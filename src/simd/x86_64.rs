//! Safe lane implementation for the AVX2 dispatch path.
//!
//! Both scalar types use the reference operation order, including libm square roots.
//! No target-specific instruction is required; vectorization is left to the compiler.

pub(super) use crate::batch::kernel::{
    darcy_weisbach_lanes as darcy_weisbach_lanes_f32,
    darcy_weisbach_lanes as darcy_weisbach_lanes_f64, friction_lanes as friction_lanes_f32,
    friction_lanes as friction_lanes_f64,
};
