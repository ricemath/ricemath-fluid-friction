//! Replay all 1980–1983 correlation fixtures for both float types through routes O, X and P.

mod common;

use ricemath_fluid_friction::explicit_1980_1983::{
    barr_1981, haaland, shacham_1980, zigrang_sylvester_1, zigrang_sylvester_2,
};

#[test]
fn shacham_1980_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("shacham_1980", |re, ed| shacham_1980(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn shacham_1980_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("shacham_1980", |re, ed| shacham_1980(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn barr_1981_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("barr_1981", |re, ed| barr_1981(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn barr_1981_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("barr_1981", |re, ed| barr_1981(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn zigrang_sylvester_1_replays_the_f64_fixtures() {
    let report =
        common::replay::<f64, _>("zigrang_sylvester_1", |re, ed| zigrang_sylvester_1(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn zigrang_sylvester_1_replays_the_f32_fixtures() {
    let report =
        common::replay::<f32, _>("zigrang_sylvester_1", |re, ed| zigrang_sylvester_1(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn zigrang_sylvester_2_replays_the_f64_fixtures() {
    let report =
        common::replay::<f64, _>("zigrang_sylvester_2", |re, ed| zigrang_sylvester_2(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn zigrang_sylvester_2_replays_the_f32_fixtures() {
    let report =
        common::replay::<f32, _>("zigrang_sylvester_2", |re, ed| zigrang_sylvester_2(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn haaland_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("haaland", |re, ed| haaland(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn haaland_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("haaland", |re, ed| haaland(re, ed));
    assert_eq!(report.rows, 140);
}
