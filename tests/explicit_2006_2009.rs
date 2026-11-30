mod common;

use ricemath_fluid_friction::explicit_2006_2009::{
    sonnad_goudar_2006, rao_kumar_2007, buzzelli_2008, avci_karagoz_2009,
};

#[test]
fn sonnad_goudar_2006_replays_f64() {
    let report = common::replay::<f64, _>("sonnad_goudar_2006", |re, ed| sonnad_goudar_2006(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn sonnad_goudar_2006_replays_f32() {
    let report = common::replay::<f32, _>("sonnad_goudar_2006", |re, ed| sonnad_goudar_2006(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn rao_kumar_2007_replays_f64() {
    let report = common::replay::<f64, _>("rao_kumar_2007", |re, ed| rao_kumar_2007(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn rao_kumar_2007_replays_f32() {
    let report = common::replay::<f32, _>("rao_kumar_2007", |re, ed| rao_kumar_2007(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn buzzelli_2008_replays_f64() {
    let report = common::replay::<f64, _>("buzzelli_2008", |re, ed| buzzelli_2008(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn buzzelli_2008_replays_f32() {
    let report = common::replay::<f32, _>("buzzelli_2008", |re, ed| buzzelli_2008(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn avci_karagoz_2009_replays_f64() {
    let report = common::replay::<f64, _>("avci_karagoz_2009", |re, ed| avci_karagoz_2009(re, ed));
    assert_eq!(report.rows, 140);
}

#[test]
fn avci_karagoz_2009_replays_f32() {
    let report = common::replay::<f32, _>("avci_karagoz_2009", |re, ed| avci_karagoz_2009(re, ed));
    assert_eq!(report.rows, 140);
}
