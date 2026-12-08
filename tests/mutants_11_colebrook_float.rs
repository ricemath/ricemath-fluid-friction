//! Tests for the places of `src/colebrook.rs` that `docs/mutants/11-colebrook-float.md` lists.
//! The reference is exact mathematics only: the Colebrook equation itself.

use ricemath_fluid_friction::colebrook::colebrook;

/// Relative residual of `1/sqrt(fd) = -2 log10(ed/3.7 + 2.51/(re sqrt(fd)))` at `fd`, with
/// `ed / 3.7` written as `1 - t` (the subtraction `3.7 - ed` is exact for `1.85 <= ed <= 7.4`).
fn residual(re: f64, ed: f64, fd: f64) -> f64 {
    let y = 1.0 / fd.sqrt();
    let t = (3.7 - ed) / 3.7;
    let rhs = -2.0 * (-t + 2.51 * y / re).ln_1p() / core::f64::consts::LN_10;
    ((y - rhs) / y).abs()
}

// In the branch `ed > 3.3` the start value of the Newton loop is `d = x s / (x + 1)`, with
// `x = (ln(10) / 2) re / 2.51`. When `x` is just above 1 and `s = (ed - 3.7) / 3.7` is not
// small, a start value with `x - 1` as divisor is below -1, the loop stops at once and the
// result comes from the general path, which cancels near `ed = 3.7`. The real start value is in
// `(s, 0)` for every `x > 0`, so the factor solves the equation to a few rounding errors.
#[test]
fn branch_near_the_limit_solves_the_equation_when_x_is_near_one() {
    // `re` where `x == 1`: `2.51 / (ln(10) / 2)`.
    let re_one = 2.51 / (core::f64::consts::LN_10 / 2.0);
    for ed in [3.4, 3.5, 3.6, 3.69, 3.699, 3.6999] {
        for k in 1..=40 {
            let re = re_one * (1.0 + f64::from(k) * 1e-5);
            let fd = colebrook(re, ed);
            assert!(
                fd.is_ok_and(|v| v.is_finite()
                    && v > 0.0
                    && residual(re, ed, v) <= 64.0 * f64::EPSILON),
                "re {re} ed {ed}: {fd:?}"
            );
        }
    }
}
