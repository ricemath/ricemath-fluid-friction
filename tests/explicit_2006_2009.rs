//! Replay the 2006–2009 correlations in both precisions through routes O, X and P.

mod common;

use ricemath_fluid_friction::explicit_2006_2009::{
    avci_karagoz_2009, buzzelli_2008, rao_kumar_2007, sonnad_goudar_2006,
};

#[test]
fn sonnad_goudar_2006_replays_f64() {
    let report = common::replay::<f64, _>("sonnad_goudar_2006", sonnad_goudar_2006);
    assert_eq!(report.rows, 140);
}

#[test]
fn sonnad_goudar_2006_replays_f32() {
    let report = common::replay::<f32, _>("sonnad_goudar_2006", sonnad_goudar_2006);
    assert_eq!(report.rows, 140);
}

#[test]
fn rao_kumar_2007_replays_f64() {
    let report = common::replay::<f64, _>("rao_kumar_2007", rao_kumar_2007);
    assert_eq!(report.rows, 140);
}

#[test]
fn rao_kumar_2007_replays_f32() {
    let report = common::replay::<f32, _>("rao_kumar_2007", rao_kumar_2007);
    assert_eq!(report.rows, 140);
}

#[test]
fn buzzelli_2008_replays_f64() {
    let report = common::replay::<f64, _>("buzzelli_2008", buzzelli_2008);
    assert_eq!(report.rows, 140);
}

#[test]
fn buzzelli_2008_replays_f32() {
    let report = common::replay::<f32, _>("buzzelli_2008", buzzelli_2008);
    assert_eq!(report.rows, 140);
}

#[test]
fn avci_karagoz_2009_replays_f64() {
    let report = common::replay::<f64, _>("avci_karagoz_2009", avci_karagoz_2009);
    assert_eq!(report.rows, 140);
}

#[test]
fn avci_karagoz_2009_replays_f32() {
    let report = common::replay::<f32, _>("avci_karagoz_2009", avci_karagoz_2009);
    assert_eq!(report.rows, 140);
}
