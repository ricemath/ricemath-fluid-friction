//! The Darcy friction factor of single-phase flow in a round pipe, for `f32` and `f64`.
//!
//! Every function takes the Reynolds number `re` and the relative roughness `ed` (roughness /
//! diameter) and returns the Darcy friction factor, or an [`Error`]. The functions are
//! generic over the sealed trait [`Float`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today [`laminar()`] and [`colebrook()`] (the Colebrook equation solved exactly with the
//! Lambert W function) are written. Each other module holds the description of the functions
//! that a row writes; the functions are called by their module path, for example
//! `ricemath_fluid_friction::colebrook::colebrook`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_fluid_friction::{
//!     clamond, colebrook, fang_2011, friction_factor, friction_factor_with, haaland,
//!     laminar, moody, one_phase_dp, Method,
//! };
//! for f in [clamond, moody, haaland, fang_2011, friction_factor] {
//!     assert!(f(1e5_f64, 1e-4).unwrap() > 0.0);
//! }
//! assert!(friction_factor_with(Method::Clamond, 1e5_f64, 1e-4).unwrap() > 0.0);
//! assert!(one_phase_dp(10.0_f64, 1000.0, 1e-5, 0.1, 0.0, 1.0).unwrap() > 0.0);
//! assert_eq!(laminar(128.0_f64), Ok(0.5));
//! let fd = colebrook(1e5_f64, 1e-4).unwrap();
//! assert!((fd - 0.018513866077471648).abs() < 1e-15);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod float;
mod input;
mod lambert;

pub mod colebrook;
pub mod dispatch;
pub mod explicit_1947_1973;
pub mod explicit_1976_1980;
pub mod explicit_1980_1983;
pub mod explicit_1984_2002;
pub mod explicit_2006_2009;
pub mod explicit_2010_2011;
pub mod laminar;
pub mod limits;
pub mod pressure;

pub use float::Float;
pub use input::Error;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use colebrook::colebrook;
pub use laminar::laminar;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
