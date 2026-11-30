//! Replay all five correlations for both float types through routes O, X and P.

mod common;

use ricemath_fluid_friction::explicit_1984_2002::{
    manadilli_1997, romeo_2002, serghides_1, serghides_2, tsal_1989,
};

#[test]
fn serghides_1_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("serghides_1", serghides_1);
    assert_eq!(report.rows, 140);
}

#[test]
fn serghides_1_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("serghides_1", serghides_1);
    assert_eq!(report.rows, 140);
}

#[test]
fn serghides_2_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("serghides_2", serghides_2);
    assert_eq!(report.rows, 140);
}

#[test]
fn serghides_2_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("serghides_2", serghides_2);
    assert_eq!(report.rows, 140);
}

#[test]
fn tsal_1989_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("tsal_1989", tsal_1989);
    assert_eq!(report.rows, 140);
}

#[test]
fn tsal_1989_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("tsal_1989", tsal_1989);
    assert_eq!(report.rows, 140);
}

#[test]
fn manadilli_1997_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("manadilli_1997", manadilli_1997);
    assert_eq!(report.rows, 140);
}

#[test]
fn manadilli_1997_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("manadilli_1997", manadilli_1997);
    assert_eq!(report.rows, 140);
}

#[test]
fn romeo_2002_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("romeo_2002", romeo_2002);
    assert_eq!(report.rows, 140);
}

#[test]
fn romeo_2002_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("romeo_2002", romeo_2002);
    assert_eq!(report.rows, 140);
}
