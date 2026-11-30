mod common;

use ricemath_fluid_friction::explicit_1976_1980::{
    jain_1976, swamee_jain_1976, churchill_1977, chen_1979, round_1980,
};

#[test]
fn jain_1976_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("jain_1976", |re, ed| jain_1976(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn jain_1976_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("jain_1976", |re, ed| jain_1976(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn swamee_jain_1976_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("swamee_jain_1976", |re, ed| swamee_jain_1976(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn swamee_jain_1976_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("swamee_jain_1976", |re, ed| swamee_jain_1976(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn churchill_1977_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("churchill_1977", |re, ed| churchill_1977(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn churchill_1977_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("churchill_1977", |re, ed| churchill_1977(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn chen_1979_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("chen_1979", |re, ed| chen_1979(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn chen_1979_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("chen_1979", |re, ed| chen_1979(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn round_1980_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("round_1980", |re, ed| round_1980(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn round_1980_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("round_1980", |re, ed| round_1980(re, ed));
    assert_eq!(report.rows, 140);
}
