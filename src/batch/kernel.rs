//! Scalar lane kernels: the reference that vector kernels copy lane for lane.
//! Every operation is separate and in the order of the scalar code.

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
