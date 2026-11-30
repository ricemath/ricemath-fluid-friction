//! Replays the 2010–2011 correlations for both float types through routes O, X and P.

mod common;

use ricemath_fluid_friction::explicit_2010_2011::{
    brkic_2011_1, brkic_2011_2, fang_2011, papaevangelo_2010,
};

#[test]
fn papaevangelo_2010_replays_f64() {
    let report = common::replay::<f64, _>("papaevangelo_2010", |re, ed| papaevangelo_2010(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn papaevangelo_2010_replays_f32() {
    let report = common::replay::<f32, _>("papaevangelo_2010", |re, ed| papaevangelo_2010(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn brkic_2011_1_replays_f64() {
    let report = common::replay::<f64, _>("brkic_2011_1", |re, ed| brkic_2011_1(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn brkic_2011_1_replays_f32() {
    let report = common::replay::<f32, _>("brkic_2011_1", |re, ed| brkic_2011_1(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn brkic_2011_2_replays_f64() {
    let report = common::replay::<f64, _>("brkic_2011_2", |re, ed| brkic_2011_2(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn brkic_2011_2_replays_f32() {
    let report = common::replay::<f32, _>("brkic_2011_2", |re, ed| brkic_2011_2(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn fang_2011_replays_f64() {
    let report = common::replay::<f64, _>("fang_2011", |re, ed| fang_2011(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn fang_2011_replays_f32() {
    let report = common::replay::<f32, _>("fang_2011", |re, ed| fang_2011(re, ed));
    assert_eq!(report.rows, 140);
}
