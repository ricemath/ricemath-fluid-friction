//! The replay helpers reject wrong results: each test gives them a broken function and expects
//! the panic with the list of failed rows.

mod common;

use ricemath_fluid_friction::Error;
use ricemath_fluid_friction::colebrook::colebrook;
use ricemath_fluid_friction::laminar::laminar;

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_by_a_small_factor_fails() {
    common::replay::<f64, _>("colebrook", |re, ed| {
        colebrook(re, ed).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_in_f32_fails() {
    common::replay::<f32, _>("laminar", |re, _| laminar(re).map(|v| v * (1.0 + 1e-5)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_missing_input_check_fails() {
    common::replay::<f64, _>("laminar", |re: f64, _| Ok(64.0 / re));
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_where_the_formula_has_none_fails() {
    // von_karman has rows with o = "-" (ed = 0); a function that gives a value there fails.
    common::replay::<f64, _>("von_karman", |_, ed: f64| {
        if ed.is_nan() || ed < 0.0 || ed.is_infinite() {
            return Err(Error::InvalidInput {
                name: "ed",
                reason: "bad",
            });
        }
        Ok(0.02)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_rise_with_re_fails_the_monotone_check() {
    // Laminar falls with re; 1 / laminar rises. The O check also fails, the P check is listed.
    common::replay::<f64, _>("laminar", |re, _| laminar(re).map(|v| 1.0 / v));
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_outside_the_band_fails() {
    // Blasius rows with a band, replayed with twice the Colebrook value.
    common::replay::<f64, _>("blasius", |re, _| colebrook(re, 0.0).map(|v| 2.0 * v));
}

#[test]
fn the_pressure_helper_accepts_a_correct_chain() {
    // Colebrook is within 7.8e-17 of Clamond (the band of clamond in the fixture), so the chain
    // with colebrook passes the dp checks of the Clamond rows.
    let n = common::replay_pressure::<f64, _>(|m, rho, mu, d, rough, l| {
        let v = m / (0.25 * core::f64::consts::PI * d * d * rho);
        let re = rho * v * d / mu;
        let fd = if re < 2040.0 {
            laminar(re)?
        } else {
            colebrook(re, rough / d)?
        };
        Ok(fd * l / d * (0.5 * rho * v * v))
    });
    assert_eq!(n, 129);
    let n = common::replay_darcy_weisbach::<f32, _>(|fd, l, d, rho, v| {
        Ok(fd * l / d * (0.5 * rho * v * v))
    });
    assert_eq!(n, 129);
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_pressure_drop_fails() {
    common::replay_darcy_weisbach::<f64, _>(|fd, l, d, rho, v| Ok(fd * l / d * rho * v * v));
}
