//! Tests that kill the mutants of row 12 (colebrook, float, simd, batch, explicit 1976-1983).
//! The list of the equivalent mutants is in `docs/mutants/12-colebrook-float.md`.

use ricemath_fluid_friction::{Error, colebrook};

/// The reason of `NoValue` when the Colebrook path finds no negative denominator.
const NO_SOLUTION: Error = Error::NoValue {
    reason: "the Colebrook equation has no solution (ed >= 3.7)",
};
/// The reason of `NoValue` when the final value is not positive and finite.
const NOT_FINITE: Error = Error::NoValue {
    reason: "the formula gives no positive finite value for these inputs",
};

/// The relative residual of the Colebrook equation itself (not the Lambert W form of the code):
/// `y = 1/sqrt(fd)` and `y = -2 log10(1 + u)` with `u = (ed - 3.7)/3.7 + 2.51 y / re`.
/// `ed - 3.7` is exact for `ed` in `[1.85, 7.4]` (Sterbenz), and `ln_1p` keeps `u` exact for small `u`.
fn residual(re: f64, ed: f64, fd: f64) -> f64 {
    let y = 1.0 / fd.sqrt();
    let u = (ed - 3.7) / 3.7 + 2.51 * y / re;
    let rhs = -2.0 / core::f64::consts::LN_10 * u.ln_1p();
    ((y - rhs) / y).abs()
}

#[test]
fn near_limit_branch_solves_the_equation() {
    // `ed > 3.3` takes the Newton branch; small `re` makes `x` small, so a wrong Newton step
    // does not converge in 12 iterations, and `ed` very near 3.7 makes `d` tiny, so a wrong
    // stop test leaves a large relative error.
    let gap = [1e-1, 1e-3, 1e-6, 1e-9, 1e-12];
    for re in [1e-3_f64, 0.1, 1.0, 10.0, 1e3, 1e5, 1e8] {
        for ed in [3.300_000_000_000_001, 3.31, 3.5, 3.69]
            .into_iter()
            .chain(gap.iter().map(|g| 3.7 * (1.0 - g)))
        {
            let fd = colebrook(re, ed);
            assert!(fd.is_ok(), "re {re} ed {ed}: {fd:?}");
            let fd = fd.unwrap_or(f64::NAN);
            let r = residual(re, ed, fd);
            assert!(r <= 1e-12, "re {re} ed {ed} fd {fd} residual {r}");
        }
    }
}

#[test]
fn general_branch_solves_the_equation() {
    for re in [1.0_f64, 1e3, 4e3, 1e5, 1e7] {
        for ed in [0.0, 1e-6, 1e-3, 0.05, 1.0, 3.0, 3.3] {
            let fd = colebrook(re, ed).unwrap_or(f64::NAN);
            let r = residual(re, ed, fd);
            assert!(r <= 1e-12, "re {re} ed {ed} fd {fd} residual {r}");
        }
    }
}

#[test]
fn tiny_re_errors_keep_their_reason() {
    // At `ed = 3.3` exactly the general path runs; at tiny `re` it finds `den >= 0`.
    assert_eq!(colebrook(1e-300_f64, 3.3), Err(NO_SOLUTION));
    assert_eq!(colebrook(1e-300_f64, 3.0), Err(NO_SOLUTION));
    assert_eq!(colebrook(1e-200_f64, 3.0), Err(NO_SOLUTION));
    // Just above 3.3 the Newton branch runs and the factor overflows.
    assert_eq!(colebrook(1e-300_f64, 3.31), Err(NOT_FINITE));
    assert_eq!(colebrook(1e-300_f64, 0.0), Err(NOT_FINITE));
}

#[test]
fn subnormal_re_near_the_limit() {
    // `x s` underflows, so `d = -0` and `ln_1p(d) = -0`: the Newton branch must not divide by
    // `den = -0`; the general path then reports the error.
    assert_eq!(colebrook(1e-315_f64, 3.699_999_999), Err(NO_SOLUTION));
    assert_eq!(colebrook(5e-324_f64, 3.6999), Err(NOT_FINITE));
    assert_eq!(colebrook(1e-315_f64, 3.6999), Err(NOT_FINITE));
}
