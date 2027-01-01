//! The Darcy friction factor of single-phase flow in a round pipe, for `f32` and `f64`.
//!
//! Friction functions take the Reynolds number `re`, the relative roughness `ed` (roughness /
//! diameter), or both, and return the Darcy friction factor or an [`Error`]. Pressure functions
//! return the pipe pressure drop in Pa. Functions are generic over the sealed trait [`Float`].
//!
//! The crate provides laminar flow, the exact Colebrook solution, explicit correlations,
//! method selection, and Darcy-Weisbach pressure drop. Functions are available at the crate
//! root and through their public modules. Laminar duct functions are in
//! [`duct_laminar`]; the C, wasm, Go and Python bindings declare them.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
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
#![forbid(unsafe_code)]

mod float;
mod input;
mod lambert;
mod number;
#[cfg(feature = "simd")]
mod simd;

pub mod batch;
pub mod colebrook;
pub mod dispatch;
pub mod duct_laminar;
pub mod explicit_1947_1973;
pub mod explicit_1976_1980;
pub mod explicit_1980_1983;
pub mod explicit_1984_2002;
pub mod explicit_2006_2009;
pub mod explicit_2010_2011;
pub mod laminar;
pub mod limits;
pub mod pressure;
pub mod uncertain;
pub mod whole_task;

pub use float::Float;
pub use input::Error;
pub use number::{ExactNumber, Fraction};

pub use colebrook::{colebrook, colebrook_propagate, colebrook_u};
pub use dispatch::{
    LAMINAR_TRANSITION_PIPE, Method, friction_factor, friction_factor_propagate, friction_factor_u,
    friction_factor_with, friction_factor_with_propagate, friction_factor_with_u,
};
pub use explicit_1947_1973::{
    alshul_1952, alshul_1952_propagate, alshul_1952_u, churchill_1973, churchill_1973_propagate,
    churchill_1973_u, eck_1973, eck_1973_propagate, eck_1973_u, moody, moody_propagate, moody_u,
    wood_1966, wood_1966_propagate, wood_1966_u,
};
pub use explicit_1976_1980::{
    chen_1979, chen_1979_propagate, chen_1979_u, churchill_1977, churchill_1977_propagate,
    churchill_1977_u, jain_1976, jain_1976_propagate, jain_1976_u, round_1980, swamee_jain_1976,
    swamee_jain_1976_propagate, swamee_jain_1976_u,
};
pub use explicit_1980_1983::{
    barr_1981, haaland, shacham_1980, zigrang_sylvester_1, zigrang_sylvester_2,
};
pub use explicit_1984_2002::{manadilli_1997, romeo_2002, serghides_1, serghides_2, tsal_1989};
pub use explicit_2006_2009::{
    avci_karagoz_2009, avci_karagoz_2009_propagate, avci_karagoz_2009_u, buzzelli_2008,
    rao_kumar_2007, sonnad_goudar_2006,
};
pub use explicit_2010_2011::{
    brkic_2011_1, brkic_2011_1_propagate, brkic_2011_1_u, brkic_2011_2, brkic_2011_2_propagate,
    brkic_2011_2_u, fang_2011, fang_2011_propagate, fang_2011_u, papaevangelo_2010,
    papaevangelo_2010_propagate, papaevangelo_2010_u,
};
pub use laminar::{laminar, laminar_propagate, laminar_u};
pub use limits::{
    blasius, blasius_propagate, blasius_u, clamond, clamond_propagate, clamond_u,
    prandtl_von_karman_nikuradse, prandtl_von_karman_nikuradse_propagate,
    prandtl_von_karman_nikuradse_u, von_karman, von_karman_propagate, von_karman_u,
};
pub use pressure::{
    darcy_weisbach, darcy_weisbach_propagate, darcy_weisbach_u, one_phase_dp,
    one_phase_dp_propagate, one_phase_dp_u,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use explicit_1976_1980::{round_1980_propagate, round_1980_u};
pub use explicit_1980_1983::{
    barr_1981_propagate, barr_1981_u, haaland_propagate, haaland_u, shacham_1980_propagate,
    shacham_1980_u, zigrang_sylvester_1_propagate, zigrang_sylvester_1_u,
    zigrang_sylvester_2_propagate, zigrang_sylvester_2_u,
};
pub use explicit_1984_2002::{
    manadilli_1997_propagate, manadilli_1997_u, romeo_2002_propagate, romeo_2002_u,
    serghides_1_propagate, serghides_1_u, serghides_2_propagate, serghides_2_u,
    tsal_1989_propagate, tsal_1989_u,
};
pub use explicit_2006_2009::{
    buzzelli_2008_propagate, buzzelli_2008_u, rao_kumar_2007_propagate, rao_kumar_2007_u,
    sonnad_goudar_2006_propagate, sonnad_goudar_2006_u,
};

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
