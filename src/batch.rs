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
/// # Usage
///
/// Use this to identify the batch kernel; use [`friction_factor_batch`] to calculate values.
/// There are no inputs or units. The label does not change with the scalar type or lane values.
/// Without `simd`, the kernel is always `scalar`. With `simd` and `std`,
/// `RICEMATH_FLUID_FRICTION_BATCH_KERNEL=scalar` selects the scalar kernel.
/// With `simd`, dispatch otherwise selects AVX2 on `x86_64` with AVX2 and FMA; without `std`, it
/// selects AVX2 only when that target feature is enabled at compile time.
/// On `aarch64`, dispatch selects NEON when enabled at compile time (also without `std`).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::batch::batch_kernel;
/// #[cfg(all(feature = "std", target_arch = "x86_64"))]
/// let vector = std::env::var("RICEMATH_FLUID_FRICTION_BATCH_KERNEL").as_deref() != Ok("scalar")
///     && std::is_x86_feature_detected!("avx2")
///     && std::is_x86_feature_detected!("fma");
/// #[cfg(all(feature = "std", target_arch = "aarch64"))]
/// let vector = std::env::var("RICEMATH_FLUID_FRICTION_BATCH_KERNEL").as_deref() != Ok("scalar")
///     && cfg!(target_feature = "neon");
/// #[cfg(not(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64"))))]
/// let vector = cfg!(any(
///     all(target_arch = "x86_64", target_feature = "avx2"),
///     all(target_arch = "aarch64", target_feature = "neon")
/// ));
/// let vector = cfg!(feature = "simd") && vector;
/// let expected = if !vector { "scalar" } else if cfg!(target_arch = "aarch64") {
///     "aarch64 neon"
/// } else { "x86-64-v3 avx2" };
/// assert_eq!(batch_kernel(), expected);
/// ```
///
/// # See also
///
/// [`friction_factor_batch`] calculates default friction factors.
/// [`darcy_weisbach_batch`] calculates pressure drops.
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_kernel`.
///
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    {
        crate::simd::kernel_name()
    }
    #[cfg(not(feature = "simd"))]
    {
        "scalar"
    }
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
/// # Usage
///
/// Use one [`Method`] for many lanes; use [`friction_factor_with`] for one pair.
/// Each `re` is finite and > 0; each `ed` is finite and >= 0. Both are dimensionless;
/// `ed` is roughness / diameter, not absolute roughness. All slices must have equal lengths.
/// Empty slices are valid. Below `re = 2040` every method uses laminar flow.
/// Use the selected function's empirical range and precision guidance for turbulent lanes.
/// Inspect each output: a successful batch call can contain failed lanes.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] if the slice lengths differ; no lane is written.
///
/// Each `out` lane holds [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// or [`Error::NoValue`] when the selected formula gives no positive finite value.
/// These lane errors do not make the batch call return an error.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::Method;
/// use ricemath_fluid_friction::batch::friction_factor_with_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// friction_factor_with_batch(Method::Blasius, &[1000.0, 1e5], &[0.0, 0.0], &mut out)?;
/// assert_eq!(out[0], Ok(0.064));
/// # Ok::<(), ricemath_fluid_friction::batch::BatchError>(())
/// ```
///
/// # See also
///
/// [`friction_factor_with`] is the scalar form.
/// [`friction_factor_batch`] chooses the default method.
///
/// # References
///
/// Same method as `friction_factor_with`; see its references.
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
/// # Usage
///
/// Use the default method for many lanes; use [`crate::friction_factor()`] for one pair.
/// Each `re` is finite and > 0; each `ed` is finite and >= 0. Both are dimensionless;
/// `ed` is roughness / diameter, not absolute roughness. All slices must have equal lengths.
/// Empty slices are valid. Laminar flow applies below `re = 2040`, else Clamond.
/// Inspect each output: a successful batch call can contain failed lanes.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] if the slice lengths differ; no lane is written.
///
/// Each `out` lane holds [`Error::InvalidInput`] for nonfinite inputs, `re <= 0` or `ed < 0`,
/// or [`Error::NoValue`] when the selected formula gives no positive finite value.
/// These lane errors do not make the batch call return an error.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::batch::friction_factor_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// friction_factor_batch(&[1000.0], &[0.0], &mut out)?;
/// assert_eq!(out[0], Ok(0.064));
/// # Ok::<(), ricemath_fluid_friction::batch::BatchError>(())
/// ```
///
/// # See also
///
/// [`crate::friction_factor()`] is the scalar form.
/// [`friction_factor_with_batch`] lets you choose the method.
///
/// # References
///
/// Same method as `friction_factor`; see its references.
pub fn friction_factor_batch<T: Float>(
    re: &[T],
    ed: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    friction_driver(Method::Clamond, kernel::MODE_OTHER, re, ed, out)
}

/// Calculates the Darcy-Weisbach pressure drop of every lane with [`darcy_weisbach`].
///
/// # Usage
///
/// Use known Darcy factors for many lanes; use [`darcy_weisbach`] for one lane.
/// `fd` is dimensionless; `l` and `d` are in m, `rho` in kg/m³, and `v` in m/s.
/// All inputs must be finite; `fd`, `l`, `d`, `rho` must be > 0 and `v` >= 0.
/// All slices must have equal lengths; empty slices are valid. Results are in Pa.
/// Use Darcy factors, not Fanning factors, and convert lengths to m.
/// Inspect each output: zero velocity gives a lane error, not a zero pressure drop.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] if the slice lengths differ; no lane is written.
///
/// Each `out` lane holds [`Error::InvalidInput`] for nonfinite inputs, nonpositive
/// `fd`, `l`, `d`, `rho`, or negative `v`. [`Error::NoValue`] means no positive finite result,
/// including `v = 0`, overflow or underflow. These errors do not fail the batch call.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::batch::darcy_weisbach_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// darcy_weisbach_batch(&[0.02], &[10.0], &[0.1], &[1000.0], &[2.0], &mut out)?;
/// assert_eq!(out[0], Ok(4000.0));
/// # Ok::<(), ricemath_fluid_friction::batch::BatchError>(())
/// ```
///
/// # See also
///
/// [`darcy_weisbach`] is the scalar form.
/// [`friction_factor_batch`] supplies Darcy factors from Reynolds numbers and roughness.
///
/// # References
///
/// Same method as `darcy_weisbach`; see its references.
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

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
