//! Checks the numbers that the page on numbers with an uncertainty relies on.

use ricemath_fluid_friction::uncertain::Measured;

// Given a negative std_dev, when a measured number is made, then it is an error.
#[test]
fn negative_std_dev_is_an_error() {
    assert!(Measured::new(1e5_f64, -1.0).is_err());
    assert!(Measured::new(1e5_f64, f64::NAN).is_err());
    assert!(Measured::new(1e5_f64, f64::INFINITY).is_err());
    assert!(Measured::new(1e5_f64, 0.0).is_ok());
}
