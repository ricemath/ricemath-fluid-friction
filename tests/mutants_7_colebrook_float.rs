//! Tests that kill mutants which the other tests of `src/colebrook.rs` do not catch.
//!
//! The fixture files have no row with `ed > 3.3`, so the branch of `colebrook` near the limit
//! `ed = 3.7` is checked against the Colebrook equation itself (exact mathematics): the
//! returned factor must make the two sides of the equation equal. The mutants that no test can
//! tell from the real code are listed in `docs/mutants/7-colebrook-float.md` with the reason.

use ricemath_fluid_friction::Error;
use ricemath_fluid_friction::colebrook::colebrook;

/// Relative residual of the Colebrook equation `1/sqrt(fd) = -2 log10(ed/3.7 + 2.51/(re sqrt(fd)))`
/// at `fd`, with `y = 1/sqrt(fd)`. `ed / 3.7` is written as `1 - t` with `t = (3.7 - ed) / 3.7`
/// (the subtraction is exact for `1.85 <= ed <= 7.4`), so the logarithm keeps its precision
/// when its argument is near 1.
fn residual(re: f64, ed: f64, fd: f64) -> f64 {
    let y = 1.0 / fd.sqrt();
    let t = (3.7 - ed) / 3.7;
    let rhs = -2.0 * (-t + 2.51 * y / re).ln_1p() / std::f64::consts::LN_10;
    ((y - rhs) / y).abs()
}

/// The same equation in the form `2.51 y / re = t + (10^(-y/2) - 1)`, relative to its left side.
/// This form is well conditioned for a small `re`, where the form of [`residual`] is not.
fn residual_small_re(re: f64, ed: f64, fd: f64) -> f64 {
    let y = 1.0 / fd.sqrt();
    let t = (3.7 - ed) / 3.7;
    let lhs = 2.51 * y / re;
    let rhs = t + (-y * std::f64::consts::LN_10 / 2.0).exp_m1();
    ((lhs - rhs) / lhs).abs()
}

const RES: [f64; 9] = [10.0, 100.0, 1e3, 4e3, 1e5, 1e7, 1e9, 1e12, 1e15];

// The branch near the limit solves the equation: the residual is a few rounding errors.
#[test]
fn near_the_limit_the_factor_solves_the_equation() {
    for ed in [3.300_000_000_000_001, 3.31, 3.4, 3.5, 3.6, 3.65, 3.69, 3.699] {
        for re in RES {
            let fd = colebrook(re, ed).unwrap();
            let r = residual(re, ed, fd);
            assert!(r <= 64.0 * f64::EPSILON, "re {re} ed {ed} fd {fd} residual {r}");
        }
    }
}

// For a tiny `re` the main branch loses digits (`ln(w) - ln(x)` cancels), so the bound here is
// loose. The function may give an error there, but a value that it gives must be near the
// solution: a `den` that rounding made zero or positive must not become a factor.
#[test]
fn a_returned_factor_always_solves_the_equation() {
    for ed in [1.9, 2.0, 2.2, 2.5, 2.8, 3.0, 3.1, 3.2, 3.29, 3.3, 3.31, 3.5, 3.69] {
        for k in 0..=120 {
            let re = 10.0_f64.powf(-f64::from(k) / 4.0);
            match colebrook(re, ed) {
                Ok(fd) => {
                    let r = residual_small_re(re, ed, fd);
                    assert!(r <= 0.25, "re {re} ed {ed} fd {fd} residual {r}");
                }
                Err(e) => assert!(matches!(e, Error::NoValue { .. }), "re {re} ed {ed}: {e:?}"),
            }
        }
    }
}
