//! The shared `num_core` measured types go into the `_u` functions with no conversion.

use num_core::Fraction;
use num_core::measured::Measured;
use ricemath_fluid_friction::{friction_factor_u, uncertain::UncertainError};

#[test]
fn shared_measured_goes_into_u_function() {
    let re: Measured<f64> = Measured::new(1.0e5, 100.0).unwrap();
    let ed: Measured<f64> = Measured::new(1.0e-4, 1.0e-6).unwrap();
    let r = friction_factor_u(re, ed).unwrap();
    assert!(r.std_dev > 0.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let ed = Measured::<f64>::from_fraction(Fraction::new(1, 10_000).unwrap()).unwrap();
    assert_eq!(ed.std_dev(), 0.0);
    let re = Measured::exact(1.0e5_f64);
    let r = friction_factor_u(re, ed).unwrap();
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn bad_std_dev_error_text_is_unchanged() {
    let shared = Measured::new(1.0_f64, -1.0).unwrap_err();
    let e: UncertainError = shared.into();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
