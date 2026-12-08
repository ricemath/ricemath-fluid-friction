//! Guard tests for the places of `src/colebrook.rs` that `docs/mutants/9-colebrook-float.md` lists
//! as not caught. They check the facts that the reasons in that file depend on, with exact
//! mathematics only: the Colebrook equation itself and the IEEE 754 neighbours of a value.

use ricemath_fluid_friction::colebrook::colebrook;

/// Relative residual of `1/sqrt(fd) = -2 log10(ed/3.7 + 2.51/(re sqrt(fd)))` at `fd`, with
/// `ed / 3.7` written as `1 - t` (the subtraction `3.7 - ed` is exact for `1.85 <= ed <= 7.4`).
fn residual(re: f64, ed: f64, fd: f64) -> f64 {
    let y = 1.0 / fd.sqrt();
    let t = (3.7 - ed) / 3.7;
    let rhs = -2.0 * (-t + 2.51 * y / re).ln_1p() / core::f64::consts::LN_10;
    ((y - rhs) / y).abs()
}

const RES: [f64; 8] = [10.0, 100.0, 1e3, 4e3, 1e5, 1e9, 1e15, 1e100];

// At `ed = 3.3` (the branch limit, line 74) and at its upper neighbour, both branches solve the
// equation to a few rounding errors. The two factors differ by up to about 1e-14 relative (at
// `re = 1000`), because `fd = C / den^2` with a small `den` enlarges the rounding of `den`.
#[test]
fn both_sides_of_the_branch_limit_solve_the_equation() {
    let limit = 3.3_f64;
    let above = f64::from_bits(limit.to_bits() + 1);
    for re in RES {
        let at = colebrook(re, limit).unwrap();
        let next = colebrook(re, above).unwrap();
        let (r_at, r_next) = (residual(re, limit, at), residual(re, above, next));
        assert!(
            r_at <= 1e-12 && r_next <= 64.0 * f64::EPSILON,
            "re {re}: {r_at} {r_next}"
        );
        assert!((at - next).abs() <= 1e-12 * at, "re {re}: {at} {next}");
    }
}

// The Newton loop of the branch near the limit (line 90) never meets a NaN or a value at or
// below -1, also for the largest finite `re`: the result is finite and solves the equation.
#[test]
fn newton_loop_near_the_limit_stays_finite_for_extreme_re() {
    // Each pair is an `f64` value and the same literal read as `f32` (round to nearest).
    for (ed, ed32) in [
        (3.300_000_000_000_001, 3.300_000_000_000_001_f32),
        (3.5, 3.5_f32),
        (3.69, 3.69_f32),
        (3.699_999_999_999_999_6, 3.699_999_999_999_999_6_f32),
    ] {
        for re in [f64::MIN_POSITIVE, 1e-300, 1e300, f64::MAX / 4.0] {
            match colebrook(re, ed) {
                Ok(fd) => assert!(
                    fd.is_finite() && fd > 0.0 && residual(re, ed, fd) <= 64.0 * f64::EPSILON,
                    "re {re} ed {ed} fd {fd}"
                ),
                Err(e) => assert!(re < 1e-200, "re {re} ed {ed}: {e:?}"),
            }
        }
        // In f32 `3.300_000_000_000_001` rounds to the limit 3.3 itself, which is not this branch.
        if ed32 <= 3.3 || ed32 >= 3.7 {
            continue;
        }
        for re in [1e-30_f32, 1.0, 1e30, f32::MAX / 4.0] {
            let fd = colebrook(re, ed32);
            assert!(
                fd.is_ok_and(|v| v.is_finite() && v > 0.0) || re < 1e-20,
                "re {re} ed {ed32}: {fd:?}"
            );
        }
    }
}

// `ed` at or above 3.7 has no solution (lines 78 and 106), and the value just below has one.
#[test]
fn the_limit_3_7_is_exact() {
    let limit = 3.7_f64;
    let below = f64::from_bits(limit.to_bits() - 1);
    for re in [1e3, 1e5, 1e9] {
        assert!(colebrook(re, limit).is_err());
        assert!(colebrook(re, f64::from_bits(limit.to_bits() + 1)).is_err());
        assert!(colebrook(re, below).is_ok_and(|fd| fd.is_finite() && fd > 0.0));
    }
}

/// Relative residual of the Colebrook equation, written directly when `ed / 3.7` is far from 1
/// and through [`residual`] (exact `3.7 - ed`) for `ed >= 1.85`.
fn plain_residual(re: f64, ed: f64, fd: f64) -> f64 {
    if ed >= 1.85 {
        return residual(re, ed, fd);
    }
    let y = 1.0 / fd.sqrt();
    ((y + 2.0 * (ed / 3.7 + 2.51 * y / re).log10()) / y).abs()
}

// Every `Ok` value solves the equation (line 106): a `den` that is not negative must give an
// error, never a factor. Large `re` is included because there `den` is close to 0. At large `re`
// `den = ln(W) - ln(x)` subtracts two numbers near `ln(re)`, so the bound is 1e-12, not a few ulp.
#[test]
fn every_ok_value_solves_the_equation() {
    for (ed, ed32) in [
        (0.0, 0.0_f32),
        (1e-4, 1e-4_f32),
        (0.1, 0.1_f32),
        (1.0, 1.0_f32),
        (2.0, 2.0_f32),
        (3.0, 3.0_f32),
        (3.29, 3.29_f32),
        (3.3, 3.3_f32),
    ] {
        for re in [1e7, 1e20, 1e100, 1e200, 1e300, f64::MAX / 4.0] {
            if let Ok(fd) = colebrook(re, ed) {
                let r = plain_residual(re, ed, fd);
                assert!(r <= 1e-12, "re {re} ed {ed} fd {fd} residual {r}");
            }
        }
        for re in [1e7_f32, 1e12, 1e20, 1e30, f32::MAX / 4.0] {
            if let Ok(fd) = colebrook(re, ed32) {
                let r = plain_residual(f64::from(re), f64::from(ed32), f64::from(fd));
                assert!(
                    r <= 256.0 * f64::from(f32::EPSILON),
                    "re {re} ed {ed32} residual {r}"
                );
            }
        }
    }
}
