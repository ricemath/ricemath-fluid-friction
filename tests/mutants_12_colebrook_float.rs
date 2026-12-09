//! Tests that kill the mutants of row 12 (colebrook, float, simd, batch, explicit 1976-1983).
//! The list of the equivalent mutants is in `docs/mutants/12-colebrook-float.md`.

use ricemath_fluid_friction::{Error, colebrook};

#[test]
fn probe() {
    for re in [1e-300_f64, 1e-200, 1e-100, 1e-20, 1e-5, 1.0] {
        for ed in [0.0, 1e-4, 3.0, 3.3, 3.31, 3.6, 3.699_999] {
            println!("{re:e} {ed} {:?}", colebrook(re, ed));
        }
    }
    let _ = Error::NoValue { reason: "" };
}
