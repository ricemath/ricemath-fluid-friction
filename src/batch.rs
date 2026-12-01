//! Batch versions of the friction factor and the Darcy-Weisbach pressure drop.
//!
//! Each function writes `out[k]` for lane `k`: the same bits (or [`Error`]) as the scalar function.
//! A kernel computes only correctly rounded IEEE 754 operations (compare, `+ - * /`, `sqrt`), so
//! a vector unit gives the libm bits. The kernels cover the input checks, the laminar branch
//! (`64 / re`), `Method::Blasius` and `darcy_weisbach`. The correlations that call `ln`, `log10`,
//! `exp`, `powf` or `cbrt` through `libm`, and every error lane, stay scalar.

pub(crate) mod kernel;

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
        let Self::LengthMismatch { expected, found } = self;
        write!(f, "length mismatch: expected {expected}, found {found}")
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

/// Returns the selected batch kernel name.
///
/// ```
/// let name = ricemath_fluid_friction::batch::batch_kernel();
/// assert!(["scalar", "x86-64-v3 avx2", "aarch64 neon"].contains(&name));
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    crate::simd::kernel_name()
}

fn part<T>(x: &[T], chunk: usize, n: usize) -> &[T] {
    x.get(chunk * CHUNK..chunk * CHUNK + n).unwrap_or_default()
}

fn friction_driver<T: Float>(
    method: Method,
    mode: u8,
    re: &[T],
    ed: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check_lengths(&[re.len(), ed.len(), out.len()])?;
    let (mut value, mut code) = ([T::ZERO; CHUNK], [kernel::SCALAR; CHUNK]);
    for (c, out) in out.chunks_mut(CHUNK).enumerate() {
        let part = |x| part(x, c, out.len());
        let (re, ed) = (part(re), part(ed));
        if let (Some(v), Some(k)) = (value.get_mut(..out.len()), code.get_mut(..out.len())) {
            T::friction_lanes([re, ed], mode, v, k);
        }
        for (j, slot) in out.iter_mut().enumerate() {
            let at = |x: &[T]| x.get(j).copied().unwrap_or(T::ZERO);
            *slot = match (code.get(j), value.get(j)) {
                (Some(&kernel::OK), Some(&x)) => Ok(x),
                _ => friction_factor_with(method, at(re), at(ed)),
            };
        }
    }
    Ok(())
}

/// Calculates the friction factor of every lane with `method` ([`friction_factor_with`]).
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

/// Calculates the friction factor of every lane as `friction_factor` does.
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

/// Calculates the Darcy-Weisbach pressure drop of every lane with [`darcy_weisbach`].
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
    let (mut value, mut code) = ([T::ZERO; CHUNK], [kernel::SCALAR; CHUNK]);
    for (c, out) in out.chunks_mut(CHUNK).enumerate() {
        let part = |x| part(x, c, out.len());
        let (fd, l, d, rho, v) = (part(fd), part(l), part(d), part(rho), part(v));
        if let (Some(r), Some(k)) = (value.get_mut(..out.len()), code.get_mut(..out.len())) {
            T::darcy_weisbach_lanes([fd, l, d, rho, v], r, k);
        }
        for (j, slot) in out.iter_mut().enumerate() {
            let at = |x: &[T]| x.get(j).copied().unwrap_or(T::ZERO);
            *slot = match (code.get(j), value.get(j)) {
                (Some(&kernel::OK), Some(&x)) => Ok(x),
                _ => darcy_weisbach(at(fd), at(l), at(d), at(rho), at(v)),
            };
        }
    }
    Ok(())
}
