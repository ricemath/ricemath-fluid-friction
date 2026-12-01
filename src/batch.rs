//! Batch versions of the friction factor and the Darcy-Weisbach pressure drop.
//!
//! Each function takes slices in and writes `out[k]` for lane `k`. The result of every lane is
//! the same bits (or the same [`Error`]) as the scalar function on that lane.
//!
//! A kernel computes only operations that IEEE 754 rounds correctly, so a vector unit gives the
//! libm bits: compare, `+ - * /` and `sqrt`. The kernels cover the input checks, the laminar
//! branch (`64 / re`), `Method::Blasius` and `darcy_weisbach`. The correlations that call `ln`,
//! `log10`, `exp`, `powf` or `cbrt` through `libm`, and every error lane, stay scalar.

mod kernel;

use core::fmt;

use crate::dispatch::{Method, friction_factor_with};
use crate::float::Float;
use crate::input::Error;
use crate::pressure::darcy_weisbach;

const CHUNK: usize = 64;

/// Why a batch call did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The slices have different lengths.
    LengthMismatch {
        /// The length of the first input slice.
        expected: usize,
        /// The length of the first other slice (inputs in order, then `out`) that differs.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, found } => {
                write!(f, "length mismatch: expected {expected}, found {found}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

fn check_lengths(lens: &[usize]) -> Result<(), BatchError> {
    let expected = lens.first().copied().unwrap_or(0);
    match lens.iter().find(|&&n| n != expected) {
        Some(&found) => Err(BatchError::LengthMismatch { expected, found }),
        None => Ok(()),
    }
}

/// Returns the name of the kernel in use: `"scalar"`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

fn friction_driver<T: Float>(
    method: Method,
    mode: u8,
    re: &[T],
    ed: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_lengths(&[re.len(), ed.len(), out.len()])?;
    let mut value = [T::ZERO; CHUNK];
    let mut code = [kernel::SCALAR; CHUNK];
    let chunks = re
        .chunks(CHUNK)
        .zip(ed.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK));
    for ((re, ed), out) in chunks {
        let n = re.len();
        if let (Some(v), Some(c)) = (value.get_mut(..n), code.get_mut(..n)) {
            kernel::friction_lanes(re, ed, mode, v, c);
        }
        let lanes = re.iter().zip(ed).zip(out.iter_mut());
        for (((&re, &ed), slot), (&v, &c)) in lanes.zip(value.iter().zip(code.iter())) {
            *slot = if c == kernel::OK {
                Ok(v)
            } else {
                friction_factor_with(method, re, ed)
            };
        }
    }
    Ok(())
}

/// Calculates the friction factor of every lane with `method`: `out[k]` is
/// [`friction_factor_with`] of `re[k]` and `ed[k]`.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] if the slice lengths differ; no lane is written.
///
/// # Example
/// ```
/// use ricemath_fluid_friction::Method;
/// use ricemath_fluid_friction::batch::friction_factor_with_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// friction_factor_with_batch(Method::Blasius, &[1000.0, 1e5], &[0.0, 0.0], &mut out)?;
/// assert_eq!(out[0], Ok(0.064));
/// # Ok::<(), ricemath_fluid_friction::batch::BatchError>(())
/// ```
pub fn friction_factor_with_batch<T: Float>(
    method: Method,
    re: &[T],
    ed: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let mode = match method {
        Method::Laminar => kernel::MODE_LAMINAR,
        Method::Blasius => kernel::MODE_BLASIUS,
        _ => kernel::MODE_OTHER,
    };
    friction_driver(method, mode, re, ed, out)
}

/// Calculates the friction factor of every lane as `friction_factor` does (Clamond above the
/// laminar transition).
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] if the slice lengths differ; no lane is written.
///
/// # Example
/// ```
/// use ricemath_fluid_friction::batch::friction_factor_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// friction_factor_batch(&[1000.0], &[0.0], &mut out)?;
/// assert_eq!(out[0], Ok(0.064));
/// # Ok::<(), ricemath_fluid_friction::batch::BatchError>(())
/// ```
pub fn friction_factor_batch<T: Float>(
    re: &[T],
    ed: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    friction_driver(Method::Clamond, kernel::MODE_OTHER, re, ed, out)
}

/// Calculates the Darcy-Weisbach pressure drop of every lane: `out[k]` is [`darcy_weisbach`] of
/// the `k`-th values.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] if the slice lengths differ; no lane is written.
///
/// # Example
/// ```
/// use ricemath_fluid_friction::batch::darcy_weisbach_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// darcy_weisbach_batch(&[0.02], &[10.0], &[0.1], &[1000.0], &[2.0], &mut out)?;
/// assert_eq!(out[0], Ok(4000.0));
/// # Ok::<(), ricemath_fluid_friction::batch::BatchError>(())
/// ```
pub fn darcy_weisbach_batch<T: Float>(
    fd: &[T],
    l: &[T],
    d: &[T],
    rho: &[T],
    v: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_lengths(&[fd.len(), l.len(), d.len(), rho.len(), v.len(), out.len()])?;
    let mut value = [T::ZERO; CHUNK];
    let mut code = [kernel::SCALAR; CHUNK];
    let chunks = fd
        .chunks(CHUNK)
        .zip(l.chunks(CHUNK))
        .zip(d.chunks(CHUNK))
        .zip(rho.chunks(CHUNK))
        .zip(v.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK));
    for (((((fd, l), d), rho), v), out) in chunks {
        let n = fd.len();
        if let (Some(val), Some(c)) = (value.get_mut(..n), code.get_mut(..n)) {
            kernel::darcy_weisbach_lanes(fd, l, d, rho, v, val, c);
        }
        let a = fd.iter().zip(l).zip(d).zip(rho).zip(v);
        let lanes = a.zip(out.iter_mut()).zip(value.iter().zip(code.iter()));
        for ((((((&fd, &l), &d), &rho), &v), slot), (&r, &c)) in lanes {
            *slot = if c == kernel::OK {
                Ok(r)
            } else {
                darcy_weisbach(fd, l, d, rho, v)
            };
        }
    }
    Ok(())
}
