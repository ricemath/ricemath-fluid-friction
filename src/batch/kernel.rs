//! Scalar lane kernels, in the operation order of the scalar code (the vector reference).

use crate::dispatch::LAMINAR_TRANSITION_PIPE;
use crate::float::Float;

pub(crate) const OK: u8 = 0;
pub(crate) const SCALAR: u8 = 1;
pub(crate) const MODE_LAMINAR: u8 = 0;
pub(crate) const MODE_BLASIUS: u8 = 1;
pub(crate) const MODE_OTHER: u8 = 2;

fn finite_positive<T: Float>(x: T) -> bool {
    x.is_finite() && x > T::ZERO
}

pub(crate) fn friction_lanes<T: Float>(
    re: &[T],
    ed: &[T],
    mode: u8,
    value: &mut [T],
    code: &mut [u8],
) {
    let transition = T::from_f64(LAMINAR_TRANSITION_PIPE);
    let lanes = re.iter().zip(ed).zip(value.iter_mut().zip(code.iter_mut()));
    for ((&re, &ed), (value, code)) in lanes {
        *code = SCALAR;
        if !finite_positive(re) || !ed.is_finite() || ed < T::ZERO {
            continue;
        }
        let v = if re < transition || mode == MODE_LAMINAR {
            T::from_f64(64.0) / re
        } else if mode == MODE_BLASIUS {
            T::from_f64(0.3164) / re.sqrt().sqrt()
        } else {
            continue;
        };
        if finite_positive(v) {
            *code = OK;
            *value = v;
        }
    }
}

pub(crate) fn darcy_weisbach_lanes<T: Float>(
    fd: &[T],
    l: &[T],
    d: &[T],
    rho: &[T],
    v: &[T],
    value: &mut [T],
    code: &mut [u8],
) {
    let a = fd.iter().zip(l).zip(d).zip(rho).zip(v);
    let lanes = a.zip(value.iter_mut().zip(code.iter_mut()));
    for (((((&fd, &l), &d), &rho), &v), (value, code)) in lanes {
        *code = SCALAR;
        let valid = finite_positive(fd)
            && finite_positive(l)
            && finite_positive(d)
            && finite_positive(rho)
            && v.is_finite()
            && v >= T::ZERO;
        if !valid {
            continue;
        }
        let r = fd * l / d * rho * v * v / T::from_f64(2.0);
        if finite_positive(r) {
            *code = OK;
            *value = r;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_requires_finite_and_strictly_above_zero() {
        for x in [1.0, f64::MIN_POSITIVE, f64::from_bits(1)] {
            assert!(finite_positive(x));
        }
        for x in [0.0, -0.0, -1.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert!(!finite_positive(x));
        }
    }

    #[test]
    fn friction_status_marks_computed_and_fallback_lanes() {
        for mode in [MODE_LAMINAR, MODE_BLASIUS, MODE_OTHER] {
            let re = [1024.0, 4096.0, 0.0, 1024.0, 1024.0];
            let ed = [0.0, 0.0, 0.0, -1.0, f64::NAN];
            let (mut value, mut code) = ([-1.0; 5], [255; 5]);
            friction_lanes(&re, &ed, mode, &mut value, &mut code);
            assert_eq!(
                code,
                [
                    OK,
                    if mode == MODE_OTHER { SCALAR } else { OK },
                    SCALAR,
                    SCALAR,
                    SCALAR
                ]
            );
            assert_eq!(value[0].to_bits(), 0.0625_f64.to_bits());
            assert_eq!(&value[2..], &[-1.0; 3]);
        }
    }

    #[test]
    fn pressure_rejects_each_invalid_input_even_when_result_would_be_positive() {
        for column in 0..5 {
            for invalid in [-1.0, 0.0, f64::INFINITY, f64::NAN] {
                let mut input = [2.0; 5];
                if let Some(slot) = input.get_mut(column) {
                    *slot = invalid;
                }
                let [fd, l, d, rho, v] = input;
                let (mut value, mut code) = ([-1.0], [255]);
                darcy_weisbach_lanes(&[fd], &[l], &[d], &[rho], &[v], &mut value, &mut code);
                assert_eq!(code, [SCALAR], "column {column}, value {invalid}");
                assert_eq!(value, [-1.0]);
            }
        }
        // Invalid signs can cancel in the product, yielding a positive result.
        for first in 0..4 {
            for second in first + 1..4 {
                let mut input = [2.0; 5];
                for (index, slot) in input.iter_mut().enumerate() {
                    if index == first || index == second {
                        *slot = -2.0;
                    }
                }
                let [fd, l, d, rho, v] = input;
                let (mut value, mut code) = ([-1.0], [255]);
                darcy_weisbach_lanes(&[fd], &[l], &[d], &[rho], &[v], &mut value, &mut code);
                assert_eq!(code, [SCALAR]);
                assert_eq!(value, [-1.0]);
            }
        }
        let (mut value, mut code) = ([-1.0], [255]);
        darcy_weisbach_lanes(
            &[2.0],
            &[2.0],
            &[2.0],
            &[2.0],
            &[2.0],
            &mut value,
            &mut code,
        );
        assert_eq!(code, [OK]);
        assert_eq!(value, [8.0]);
    }
}
