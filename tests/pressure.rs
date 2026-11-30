//! Pressure fixture replay and input validation for both float types.

mod common;

use ricemath_fluid_friction::pressure::{darcy_weisbach, one_phase_dp};
use ricemath_fluid_friction::{Error, Float};

#[test]
fn one_phase_dp_replays_f64() {
    assert_eq!(common::replay_pressure::<f64, _>(one_phase_dp), 129);
}

#[test]
fn one_phase_dp_replays_f32() {
    assert_eq!(common::replay_pressure::<f32, _>(one_phase_dp), 129);
}

#[test]
fn darcy_weisbach_replays_f64() {
    assert_eq!(common::replay_darcy_weisbach::<f64, _>(darcy_weisbach), 129);
}

#[test]
fn darcy_weisbach_replays_f32() {
    assert_eq!(common::replay_darcy_weisbach::<f32, _>(darcy_weisbach), 129);
}

fn darcy_bad_inputs<T: Float>() {
    for (index, name) in ["fd", "l", "d", "rho", "v"].into_iter().enumerate() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            if name == "v" && bad == 0.0 {
                continue;
            }
            let mut args = [T::from_f64(1.0); 5];
            args[index] = T::from_f64(bad);
            assert!(
                matches!(
                    darcy_weisbach(args[0], args[1], args[2], args[3], args[4]),
                    Err(Error::InvalidInput { name: actual, .. }) if actual == name
                ),
                "argument {name}: {bad}"
            );
        }
    }
}

fn one_phase_bad_inputs<T: Float>() {
    for (index, name) in ["m", "rho", "mu", "d", "roughness", "l"]
        .into_iter()
        .enumerate()
    {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            if name == "roughness" && bad == 0.0 {
                continue;
            }
            let mut args = [T::from_f64(1.0); 6];
            args[index] = T::from_f64(bad);
            assert!(
                matches!(
                    one_phase_dp(args[0], args[1], args[2], args[3], args[4], args[5]),
                    Err(Error::InvalidInput { name: actual, .. }) if actual == name
                ),
                "argument {name}: {bad}"
            );
        }
    }
}

#[test]
fn darcy_weisbach_rejects_bad_inputs() {
    darcy_bad_inputs::<f64>();
    darcy_bad_inputs::<f32>();
}

#[test]
fn one_phase_dp_rejects_bad_inputs() {
    one_phase_bad_inputs::<f64>();
    one_phase_bad_inputs::<f32>();
}

fn zero_velocity<T: Float>() {
    let one = T::from_f64(1.0);
    assert!(matches!(
        darcy_weisbach(one, one, one, one, T::ZERO),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn zero_velocity_has_no_positive_value() {
    zero_velocity::<f64>();
    zero_velocity::<f32>();
}
