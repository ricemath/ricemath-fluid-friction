//! The Darcy friction factor of single-phase flow in a round pipe, for `f32` and `f64`.
//!
//! Friction functions take the Reynolds number `re`, the relative roughness `ed` (roughness /
//! diameter), or both, and return the Darcy friction factor or an [`Error`]. Pressure functions
//! return the pipe pressure drop in Pa. Functions are generic over the sealed trait [`Float`].
//!
//! The crate provides laminar flow, the exact Colebrook solution, explicit correlations,
//! method selection, and Darcy-Weisbach pressure drop. Functions are available at the crate
//! root and through their public modules.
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod float;
mod input;
mod lambert;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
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

pub use colebrook::colebrook;
pub use dispatch::{LAMINAR_TRANSITION_PIPE, Method, friction_factor, friction_factor_with};
pub use explicit_1947_1973::{alshul_1952, churchill_1973, eck_1973, moody, wood_1966};
pub use explicit_1976_1980::{chen_1979, churchill_1977, jain_1976, round_1980, swamee_jain_1976};
pub use explicit_1980_1983::{
    barr_1981, haaland, shacham_1980, zigrang_sylvester_1, zigrang_sylvester_2,
};
pub use explicit_1984_2002::{manadilli_1997, romeo_2002, serghides_1, serghides_2, tsal_1989};
pub use explicit_2006_2009::{
    avci_karagoz_2009, buzzelli_2008, rao_kumar_2007, sonnad_goudar_2006,
};
pub use explicit_2010_2011::{brkic_2011_1, brkic_2011_2, fang_2011, papaevangelo_2010};
pub use laminar::laminar;
pub use limits::{blasius, clamond, prandtl_von_karman_nikuradse, von_karman};
pub use pressure::{darcy_weisbach, one_phase_dp};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
