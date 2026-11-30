//! Replay all limits fixtures for both float types through routes O, X and P.

mod common;

use ricemath_fluid_friction::limits::{blasius, clamond, prandtl_von_karman_nikuradse, von_karman};

#[test]
fn clamond_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("clamond", clamond);
    assert_eq!(report.rows, 190);
}

#[test]
fn clamond_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("clamond", clamond);
    assert_eq!(report.rows, 190);
}

#[test]
fn blasius_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("blasius", |re, _| blasius(re));
    assert_eq!(report.rows, 9);
}

#[test]
fn blasius_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("blasius", |re, _| blasius(re));
    assert_eq!(report.rows, 9);
}

#[test]
fn prandtl_von_karman_nikuradse_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("prandtl_von_karman_nikuradse", |re, _| {
        prandtl_von_karman_nikuradse(re)
    });
    assert_eq!(report.rows, 25);
}

#[test]
fn prandtl_von_karman_nikuradse_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("prandtl_von_karman_nikuradse", |re, _| {
        prandtl_von_karman_nikuradse(re)
    });
    assert_eq!(report.rows, 25);
}

#[test]
fn von_karman_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("von_karman", |_, ed| von_karman(ed));
    assert_eq!(report.rows, 11);
}

#[test]
fn von_karman_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("von_karman", |_, ed| von_karman(ed));
    assert_eq!(report.rows, 11);
}
