mod common;

use ricemath_fluid_friction::explicit_1947_1973::{
    moody, alshul_1952, wood_1966, churchill_1973, eck_1973
};

#[test]
fn moody_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("moody", |re, ed| moody(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn moody_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("moody", |re, ed| moody(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn alshul_1952_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("alshul_1952", |re, ed| alshul_1952(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn alshul_1952_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("alshul_1952", |re, ed| alshul_1952(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn wood_1966_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("wood_1966", |re, ed| wood_1966(re, ed));
    assert_eq!(report.rows, 140);
    assert_eq!(report.no_value, 14);
}

#[test]
fn wood_1966_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("wood_1966", |re, ed| wood_1966(re, ed));
    assert_eq!(report.rows, 140);
    assert_eq!(report.no_value, 14);
}

#[test]
fn churchill_1973_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("churchill_1973", |re, ed| churchill_1973(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn churchill_1973_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("churchill_1973", |re, ed| churchill_1973(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn eck_1973_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("eck_1973", |re, ed| eck_1973(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn eck_1973_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("eck_1973", |re, ed| eck_1973(re, ed));
    assert_eq!(report.rows, 140);
}
