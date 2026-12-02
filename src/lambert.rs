//! The principal branch of the Lambert W function, in the log-argument form. Crate-internal.
//!
//! Design point F5 (`PLAN.md`). `w0_exp(l)` returns the `w > 0` with `w * exp(w) = exp(l)`,
//! that is `w + ln(w) = l`. The argument is given as its logarithm `l`, so no `exp` of a large
//! value is computed and no overflow occurs for large arguments (the Colebrook form of fluids
//! computes `10^(eD Re / 9.287)` and falls back to a numerical solution when it overflows).
//!
//! Method: a start value (for `l <= 1` the approximation of Winitzki, written from the formula
//! `W(y) ~ ln(1 + y) (1 - ln(1 + ln(1 + y)) / (2 + ln(1 + y)))`; for `l > 1` the asymptotic
//! form `l - ln(l) + ln(l) / l`), then the iteration of Fritsch, Shafer and Crowley (1973) on
//! `w + ln(w) = l`. No source code was read for it; the citations are in `spec/colebrook.yaml`.

use crate::float::Float;

/// `W0(exp(l))`: the `w > 0` with `w + ln(w) = l`. For `l` below about -700 (f64) or -87
/// (f32) the result can be 0 or not finite; the callers check their results.
pub(crate) fn w0_exp<T: Float>(l: T) -> T {
    let one = T::ONE;
    let two = T::from_f64(2.0);
    let mut w = if l <= one {
        let y = l.exp();
        let ly = y.ln_1p();
        ly * (one - ly.ln_1p() / (two + ly))
    } else {
        let ll = l.ln();
        l - ll + ll / l
    };
    let two_thirds = T::from_f64(2.0 / 3.0);
    for _ in 0..8 {
        if w <= T::ZERO || !w.is_finite() {
            break;
        }
        let z = l - w - w.ln();
        let q = two * (one + w) * (one + w + two_thirds * z);
        let next = w * (one + z / (one + w) * (q - z) / (q - two * z));
        let done = (next - w).abs() <= T::EPSILON * next.abs();
        w = next;
        if done {
            break;
        }
    }
    w
}

#[cfg(test)]
mod tests {
    use super::w0_exp;
    use crate::float::Float;

    fn close(a: f64, b: f64, ulps: f64) -> bool {
        (a - b).abs() <= ulps * f64::EPSILON * b.abs()
    }

    // Reference values: mpmath 1.3.0 lambertw at 40 digits, rounded to f64.
    #[test]
    fn known_values_f64() {
        assert!(close(w0_exp(0.0_f64), 0.567_143_290_409_783_8, 4.0));
        assert!(close(w0_exp(1.0_f64), 1.0, 4.0));
        assert!(close(
            w0_exp(libm::log(10.0_f64)),
            1.745_528_002_740_699,
            4.0
        ));
        assert!(close(
            w0_exp(libm::log(1e-3_f64)),
            0.000_999_001_497_338_530_9,
            4.0
        ));
        assert!(close(w0_exp(1000.0_f64), 993.099_169_472_389_1, 4.0));
    }

    #[test]
    fn identity_holds_over_a_wide_range() {
        let mut l = -600.0_f64;
        while l < 1e12 {
            let w = w0_exp(l);
            let r = w + libm::log(w) - l;
            assert!(r.abs() <= 8.0 * f64::EPSILON * l.abs().max(1.0), "l = {l}");
            l = if l < 1.0 { l + 0.37 } else { l * 1.7 };
        }
    }

    #[test]
    fn f32_values() {
        assert!((w0_exp(0.0_f32) - 0.567_143_3).abs() <= 4.0 * f32::EPSILON);
        assert!((w0_exp(1.0_f32) - 1.0).abs() <= 4.0 * f32::EPSILON);
    }

    #[test]
    fn defining_equation_at_branch_neighbors_f64() {
        for l in [
            -700.0,
            -100.0,
            -10.0,
            -1.0,
            0.0,
            f64::from_bits(1.0_f64.to_bits() - 1),
            1.0,
            f64::from_bits(1.0_f64.to_bits() + 1),
            2.0,
            10.0,
            1e3,
            1e12,
            1e100,
        ] {
            let w = w0_exp(l);
            assert!(w.is_finite() && w > 0.0, "l={l}, w={w}");
            let residual = w + libm::log(w) - l;
            assert!(
                residual.abs() <= 4.0 * f64::EPSILON * l.abs().max(1.0),
                "l={l}, w={w}, residual={residual}"
            );
        }
    }

    #[test]
    fn defining_equation_at_branch_neighbors_f32() {
        for l in [
            -80.0,
            -50.0,
            -10.0,
            -1.0,
            0.0,
            f32::from_bits(1.0_f32.to_bits() - 1),
            1.0,
            f32::from_bits(1.0_f32.to_bits() + 1),
            2.0,
            10.0,
            1e3,
            1e6,
            1e15,
        ] {
            let w = w0_exp(l);
            assert!(w.is_finite() && w > 0.0, "l={l}, w={w}");
            let residual = w + libm::logf(w) - l;
            assert!(
                residual.abs() <= 4.0 * f32::EPSILON * l.abs().max(1.0),
                "l={l}, w={w}, residual={residual}"
            );
        }
    }
    // Bisection uses the defining equation in f64, independently of the
    // Fritsch iteration. Both bracket ends must round to the same f32.
    fn bisected_f32(l: f32) -> f32 {
        let l = f64::from(l);
        let mut lo = 0.0;
        let mut hi = if l > 1.0 { l } else { libm::exp(l) };
        for _ in 0..100 {
            // Keep the original addition then scaling, including its rounding.
            let sum = lo + hi;
            let mid = sum * 0.5;
            if mid + libm::log(mid) > l {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let lo = <f32 as Float>::from_f64(lo);
        let hi = <f32 as Float>::from_f64(hi);
        assert_eq!(lo.to_bits(), hi.to_bits());
        lo
    }

    #[test]
    fn rounded_roots_f32_include_subnormals_and_iteration_boundaries() {
        for l in [
            -103.125,
            -102.953_125,
            -102.859_375,
            -16.625,
            -13.468_75,
            -2.906_25,
            -1.484_375,
            -1.265_625,
            -0.906_25,
            -94.343_75,
            1.015_625,
            2.140_625,
            2.484_375,
        ] {
            assert_eq!(
                w0_exp::<f32>(l).to_bits(),
                bisected_f32(l).to_bits(),
                "l={l}"
            );
        }
    }

    #[test]
    fn underflow_returns_positive_zero() {
        assert_eq!(w0_exp(-1000.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(w0_exp(-200.0_f32).to_bits(), 0.0_f32.to_bits());
    }
}
