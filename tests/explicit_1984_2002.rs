//! Replay all five correlations for both float types through routes O, X and P.

mod common;

use ricemath_fluid_friction::explicit_1984_2002::{
    manadilli_1997, romeo_2002, serghides_1, serghides_2, tsal_1989,
};

#[test]
fn serghides_1_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("serghides_1", |re, ed| serghides_1(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn serghides_1_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("serghides_1", |re, ed| serghides_1(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn serghides_2_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("serghides_2", |re, ed| serghides_2(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn serghides_2_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("serghides_2", |re, ed| serghides_2(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn tsal_1989_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("tsal_1989", |re, ed| tsal_1989(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn tsal_1989_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("tsal_1989", |re, ed| tsal_1989(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn manadilli_1997_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("manadilli_1997", |re, ed| manadilli_1997(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn manadilli_1997_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("manadilli_1997", |re, ed| manadilli_1997(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn romeo_2002_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("romeo_2002", |re, ed| romeo_2002(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn romeo_2002_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("romeo_2002", |re, ed| romeo_2002(re, ed));
    assert_eq!(report.rows, 140);
}
