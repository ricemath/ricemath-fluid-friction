//! `laminar` against every fixture row (routes O, X and P; see `tests/common/mod.rs`), and the
//! identity `fd * re = 64`.

mod common;

use ricemath_fluid_friction::laminar::laminar;

#[test]
fn laminar_replays_the_f64_fixtures() {
    let report = common::replay::<f64, _>("laminar", |re, _| laminar(re));
    assert_eq!(report.rows, 12);
    eprintln!("laminar f64: {report:?}");
}

#[test]
fn laminar_replays_the_f32_fixtures() {
    let report = common::replay::<f32, _>("laminar", |re, _| laminar(re));
    assert_eq!(report.rows, 12);
    eprintln!("laminar f32: {report:?}");
}

#[test]
fn product_with_re_is_64() {
    let mut re = 1e-3_f64;
    while re < 1e8 {
        let fd = laminar(re).unwrap();
        assert!(
            (fd * re - 64.0).abs() <= 2.0 * f64::EPSILON * 64.0,
            "re = {re}"
        );
        re *= 1.37;
    }
}
