//! The C record of `pipe_pressure_drop`: worked examples, same bits as Rust, errors, null pointer.
use ricemath_fluid_friction::whole_task::pipe_pressure_drop;
use ricemath_fluid_friction_capi::*;

fn call(a: [f64; 7]) -> (i32, RmPipePressureDrop) {
    let mut out = RmPipePressureDrop {
        velocity: -1.0,
        reynolds: -1.0,
        relative_roughness: -1.0,
        friction_factor: -1.0,
        pressure_drop: -1.0,
        head_loss: -1.0,
        pressure_gradient: -1.0,
        pumping_power: -1.0,
        regime: -1,
    };
    // SAFETY: `out` is a valid, aligned, writable local record.
    let st = unsafe {
        rm_friction_pipe_pressure_drop(a[0], a[1], a[2], a[3], a[4], a[5], a[6], &raw mut out)
    };
    (st, out)
}

const TURB: [f64; 7] = [0.005, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, 9.80665];
const LAM: [f64; 7] = [2e-5, 870.0, 0.05, 0.02, 0.0, 10.0, 9.80665];

#[test]
fn examples_have_the_bits_of_the_rust_result() {
    for (a, regime) in [
        (TURB, RM_FRICTION_REGIME_TURBULENT),
        (LAM, RM_FRICTION_REGIME_LAMINAR),
    ] {
        let (st, c) = call(a);
        let r = pipe_pressure_drop(a[0], a[1], a[2], a[3], a[4], a[5], a[6]).unwrap();
        assert_eq!(st, RM_FRICTION_OK);
        assert_eq!(c.regime, regime);
        assert_eq!(c.velocity.to_bits(), r.velocity.to_bits());
        assert_eq!(c.reynolds.to_bits(), r.reynolds.to_bits());
        assert_eq!(
            c.relative_roughness.to_bits(),
            r.relative_roughness.to_bits()
        );
        assert_eq!(c.friction_factor.to_bits(), r.friction_factor.to_bits());
        assert_eq!(c.pressure_drop.to_bits(), r.pressure_drop.to_bits());
        assert_eq!(c.head_loss.to_bits(), r.head_loss.to_bits());
        assert_eq!(c.pressure_gradient.to_bits(), r.pressure_gradient.to_bits());
        assert_eq!(c.pumping_power.to_bits(), r.pumping_power.to_bits());
    }
}

#[test]
fn examples_agree_with_the_worked_numbers() {
    let (_, c) = call(TURB);
    assert!((c.pressure_drop / 13_098.203_484_3 - 1.0).abs() < 1e-9);
    assert!((c.friction_factor / 0.021_218_459_6 - 1.0).abs() < 1e-8);
    let (_, l) = call(LAM);
    assert!((l.pressure_drop / 2_546.479_089_47 - 1.0).abs() < 1e-8);
}

#[test]
fn invalid_input_names_the_argument_and_leaves_out_untouched() {
    let mut a = TURB;
    a[3] = f64::NAN;
    let (st, c) = call(a);
    assert_eq!(rm_friction_status_kind(st), RM_FRICTION_INVALID_INPUT);
    assert_eq!(rm_friction_status_input(st), 3);
    assert_eq!(c.regime, -1);
    let mut b = TURB;
    b[4] = 0.08;
    assert_eq!(rm_friction_status_input(call(b).0), 4);
}

#[test]
fn null_out_returns_status_3() {
    // SAFETY: a null `out` is the documented case.
    let st = unsafe {
        rm_friction_pipe_pressure_drop(
            0.005,
            998.2,
            1e-3,
            0.08,
            0.0,
            100.0,
            9.8,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(st, RM_FRICTION_NULL_POINTER);
}

#[test]
fn f32_twin_gives_the_f32_result() {
    let mut out = RmPipePressureDropF32 {
        velocity: 0.0,
        reynolds: 0.0,
        relative_roughness: 0.0,
        friction_factor: 0.0,
        pressure_drop: 0.0,
        head_loss: 0.0,
        pressure_gradient: 0.0,
        pumping_power: 0.0,
        regime: -1,
    };
    // SAFETY: `out` is a valid, aligned, writable local record.
    let st = unsafe {
        rm_friction_pipe_pressure_drop_f32(
            0.005,
            998.2,
            1.002e-3,
            0.08,
            4.5e-5,
            100.0,
            9.80665,
            &raw mut out,
        )
    };
    let r = pipe_pressure_drop(0.005_f32, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, 9.80665).unwrap();
    assert_eq!(st, RM_FRICTION_OK);
    assert_eq!(out.pressure_drop.to_bits(), r.pressure_drop.to_bits());
}
