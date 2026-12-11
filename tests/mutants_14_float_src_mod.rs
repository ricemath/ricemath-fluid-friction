//! Tests for the mutants of `src/batch.rs` and `src/colebrook.rs` listed in
//! `docs/mutants/14-float-src-mod.md`.

use ricemath_fluid_friction::batch::{darcy_weisbach_batch, friction_factor_with_batch};
use ricemath_fluid_friction::{Error, Method, darcy_weisbach, friction_factor_with};

// Every lane of a batch call has the same bits as the scalar call, for the methods that the
// kernel handles itself (laminar, Blasius) and for one that it hands to the scalar path.
#[test]
fn batch_lanes_have_the_bits_of_the_scalar_call() {
    let re = [500.0_f64, 2039.0, 2040.0, 5e3, 1e5, 1e7, 0.0, f64::NAN];
    let ed = [0.0_f64, 1e-4, 1e-3, 0.0, 1e-5, 0.01, 1e-3, 1e-3];
    for method in [Method::Laminar, Method::Blasius, Method::Clamond] {
        let mut out = [Ok(0.0_f64); 8];
        assert!(friction_factor_with_batch(method, &re, &ed, &mut out).is_ok());
        for (i, lane) in out.iter().enumerate() {
            let scalar: Result<f64, Error> = friction_factor_with(method, re[i], ed[i]);
            assert_eq!(
                lane.map(f64::to_bits),
                scalar.map(f64::to_bits),
                "{method:?} lane {i}"
            );
        }
    }
}

// The pressure drop of a lane has the bits of the scalar call; invalid lanes keep their error.
#[test]
fn darcy_weisbach_batch_lanes_have_the_bits_of_the_scalar_call() {
    let fd = [0.02_f64, 0.03, 0.02, -1.0];
    let l = [10.0_f64, 7.5, 10.0, 1.0];
    let d = [0.1_f64, 0.05, 0.1, 1.0];
    let rho = [1000.0_f64, 998.2, 1000.0, 1.0];
    let v = [2.0_f64, 1.3, 0.0, 1.0];
    let mut out = [Ok(0.0_f64); 4];
    assert!(darcy_weisbach_batch(&fd, &l, &d, &rho, &v, &mut out).is_ok());
    for (i, lane) in out.iter().enumerate() {
        let scalar = darcy_weisbach(fd[i], l[i], d[i], rho[i], v[i]);
        assert_eq!(lane.map(f64::to_bits), scalar.map(f64::to_bits), "lane {i}");
    }
}
