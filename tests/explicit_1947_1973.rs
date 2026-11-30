//! Replay all five correlations for f64 and f32 through routes O, X and P.

mod common;

use ricemath_fluid_friction::explicit_1947_1973::{
    alshul_1952, churchill_1973, eck_1973, moody, wood_1966,
};

#[test]
fn moody_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("moody", moody);
    assert_eq!(report.rows, 140);
}

#[test]
fn moody_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("moody", moody);
    assert_eq!(report.rows, 140);
}

#[test]
fn alshul_1952_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("alshul_1952", alshul_1952);
    assert_eq!(report.rows, 140);
}

#[test]
fn alshul_1952_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("alshul_1952", alshul_1952);
    assert_eq!(report.rows, 140);
}

#[test]
fn wood_1966_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("wood_1966", wood_1966);
    assert_eq!(report.rows, 140);
    assert_eq!(report.no_value, 14);
}

#[test]
fn wood_1966_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("wood_1966", wood_1966);
    assert_eq!(report.rows, 140);
    assert_eq!(report.no_value, 14);
}

#[test]
fn churchill_1973_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("churchill_1973", churchill_1973);
    assert_eq!(report.rows, 140);
}

#[test]
fn churchill_1973_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("churchill_1973", churchill_1973);
    assert_eq!(report.rows, 140);
}

#[test]
fn eck_1973_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("eck_1973", eck_1973);
    assert_eq!(report.rows, 140);
}

#[test]
fn eck_1973_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("eck_1973", eck_1973);
    assert_eq!(report.rows, 140);
}
