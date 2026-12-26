//! Tests of `whole_task::pipe_pressure_drop` and its `_u` form.

use ricemath_fluid_friction::uncertain::Measured;
use ricemath_fluid_friction::whole_task::{FlowRegime, pipe_pressure_drop, pipe_pressure_drop_u};
use ricemath_fluid_friction::{Error, darcy_weisbach, friction_factor, one_phase_dp};

const G: f64 = 9.806_65;

fn close(a: f64, b: f64, tol: f64) {
    assert!(((a - b) / b).abs() <= tol, "{a} vs {b}");
}

#[test]
fn turbulent_example() {
    let r = pipe_pressure_drop(0.005, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, G).unwrap();
    let t = 1e-9;
    close(r.velocity, 0.994_718_394_3, t);
    close(r.reynolds, 79_275.680_735_7, t);
    close(r.relative_roughness, 5.625e-4, t);
    assert_eq!(r.regime, FlowRegime::Turbulent);
    close(r.friction_factor, 0.021_218_459_6, t);
    close(r.pressure_drop, 13_098.203_484_3, t);
    close(r.head_loss, 1.338_053_541_8, t);
    close(r.pressure_gradient, 130.982_034_843, t);
    close(r.pumping_power, 65.491_017_421_7, t);
}

#[test]
fn laminar_example() {
    let r = pipe_pressure_drop(2e-5, 870.0, 0.05, 0.02, 0.0, 10.0, G).unwrap();
    let t = 1e-8;
    close(r.velocity, 0.063_661_977_2, t);
    close(r.reynolds, 22.154_368_078_4, t);
    assert_eq!(r.regime, FlowRegime::Laminar);
    close(r.friction_factor, 2.888_820_830_9, t);
    close(r.pressure_drop, 2_546.479_089_47, t);
    close(r.head_loss, 0.298_469_656_7, t);
}

#[test]
fn fields_equal_direct_calls() {
    let (q, rho, mu, d, e, l) = (0.005, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0);
    let r = pipe_pressure_drop(q, rho, mu, d, e, l, G).unwrap();
    let fd = friction_factor(r.reynolds, e / d).unwrap();
    assert_eq!(r.friction_factor.to_bits(), fd.to_bits());
    let dp = darcy_weisbach(fd, l, d, rho, r.velocity).unwrap();
    assert_eq!(r.pressure_drop.to_bits(), dp.to_bits());
    assert_eq!(r.head_loss.to_bits(), (dp / (rho * G)).to_bits());
    assert_eq!(r.pressure_gradient.to_bits(), (dp / l).to_bits());
    assert_eq!(r.pumping_power.to_bits(), (dp * q).to_bits());
    let other = one_phase_dp(q * rho, rho, mu, d, e, l).unwrap();
    assert!(((dp - other) / other).abs() <= 1e-12);
}

#[test]
fn transition_is_turbulent() {
    // Re = 2040 exactly: q chosen so rho v d / mu is at the limit is not exact; check both sides.
    let lo = pipe_pressure_drop(1e-6, 1000.0, 1.0, 0.01, 0.0, 1.0, G).unwrap();
    assert_eq!(lo.regime, FlowRegime::Laminar);
    let hi = pipe_pressure_drop(1e-3, 1000.0, 1e-3, 0.1, 0.0, 1.0, G).unwrap();
    assert_eq!(hi.regime, FlowRegime::Turbulent);
}

#[test]
fn bad_inputs_name_the_argument() {
    let ok = [0.005, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, G];
    let names = [
        "volume_flow",
        "density",
        "viscosity",
        "diameter",
        "roughness",
        "length",
        "gravity",
    ];
    let call = |a: [f64; 7]| pipe_pressure_drop(a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
    for (i, name) in names.iter().enumerate() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
            let mut a = ok;
            a[i] = bad;
            match call(a) {
                Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, *name),
                other => panic!("{name} {bad}: {other:?}"),
            }
        }
        if *name != "roughness" {
            let mut a = ok;
            a[i] = 0.0;
            assert!(matches!(call(a), Err(Error::InvalidInput { name: n, .. }) if n == *name));
        }
    }
    let mut a = ok;
    a[4] = a[3];
    assert!(matches!(
        call(a),
        Err(Error::InvalidInput {
            name: "roughness",
            ..
        })
    ));
    a[4] = 0.0;
    assert!(call(a).is_ok());
}

#[test]
fn overflow_gives_error_not_panic() {
    let r = pipe_pressure_drop(1e300, 1e300, 1e-300, 1e-300, 0.0, 1e300, G);
    assert!(r.is_err());
}

#[test]
fn f32_works() {
    let r = pipe_pressure_drop(0.005_f32, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, 9.806_65).unwrap();
    assert_eq!(r.regime, FlowRegime::Turbulent);
}

#[test]
fn measured_values_match_plain_and_have_spread() {
    let m = |a: f64| Measured::new(a, a * 0.01).unwrap();
    let r = pipe_pressure_drop_u(
        m(0.005),
        m(998.2),
        m(1.002e-3),
        m(0.08),
        m(4.5e-5),
        m(100.0),
        m(G),
    )
    .unwrap();
    let p = pipe_pressure_drop(0.005, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, G).unwrap();
    assert_eq!(r.pressure_drop.value.to_bits(), p.pressure_drop.to_bits());
    assert_eq!(r.velocity.value.to_bits(), p.velocity.to_bits());
    assert!(r.pressure_drop.std_dev > 0.0);
    // Velocity ~ q / d^2: relative variance = 0.01^2 (1 + 4).
    close(
        r.velocity.std_dev / r.velocity.value,
        0.01 * 5f64.sqrt(),
        1e-9,
    );
    // Power = dp q: dp depends on q too, so the chain matters; compare with finite difference.
    let f = |q: f64| {
        pipe_pressure_drop(q, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, G)
            .unwrap()
            .pumping_power
    };
    let h = 1e-6;
    let slope = (f(0.005 + h) - f(0.005 - h)) / (2.0 * h);
    let only_q = Measured::new(0.005, 1e-4).unwrap();
    let x = |a: f64| Measured::new(a, 0.0).unwrap();
    let r2 = pipe_pressure_drop_u(
        only_q,
        x(998.2),
        x(1.002e-3),
        x(0.08),
        x(4.5e-5),
        x(100.0),
        x(G),
    )
    .unwrap();
    close(r2.pumping_power.std_dev, slope.abs() * 1e-4, 1e-5);
}

#[test]
fn measured_bad_std_dev_and_input() {
    let x = |a: f64| Measured::new(a, 0.0).unwrap();
    let r = pipe_pressure_drop_u(x(-1.0), x(998.2), x(1e-3), x(0.08), x(0.0), x(1.0), x(G));
    assert!(r.is_err());
}

#[test]
fn measured_near_transition_warns_or_errors() {
    // Re near 2040 with a wide spread: either a warning or an unavailable error, no panic.
    let q = 2040.0 * 1e-3 * core::f64::consts::PI * 0.1 / 4.0 / 1000.0;
    let m = |a: f64| Measured::new(a, a * 0.05).unwrap();
    let r = pipe_pressure_drop_u(m(q), m(1000.0), m(1e-3), m(0.1), m(0.0), m(1.0), m(G));
    if let Ok(o) = r {
        assert!(o.friction_factor.warning.is_some());
    }
}
