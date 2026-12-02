//! Typed buffer batches with validation before output writes.
use crate::{errors, functions};
use pyo3::buffer::{Element, PyBuffer, PyUntypedBuffer};
use pyo3::exceptions::PyBufferError;
use pyo3::prelude::*;
use ricemath_fluid_friction::{Error, Float, batch as api};
fn buffer<T: Element>(
    object: &Bound<'_, PyAny>,
    name: &str,
    output: bool,
) -> PyResult<PyUntypedBuffer> {
    // Validate empty arrays without imposing alignment on their null data pointer.
    let raw =
        PyUntypedBuffer::get(object).map_err(|e| PyBufferError::new_err(format!("{name}: {e}")))?;
    if !T::is_compatible_format(raw.format())
        || !raw.is_c_contiguous()
        || (output && raw.readonly())
    {
        return Err(PyBufferError::new_err(format!(
            "{name}: incompatible buffer"
        )));
    }
    Ok(raw)
}
fn run<T: Element + Float + Send + Sync>(
    py: Python<'_>,
    inputs: &[(&str, &Bound<'_, PyAny>)],
    out_value: &Bound<'_, PyAny>,
    out_status: &Bound<'_, PyAny>,
    compute: impl FnOnce(&[Vec<T>], &mut [Result<T, Error>]) -> Result<(), api::BatchError> + Send,
    args: &[&str],
) -> PyResult<()> {
    let buffers = inputs
        .iter()
        .map(|(name, obj)| buffer::<T>(obj, name, false))
        .collect::<PyResult<Vec<_>>>()?;
    let values = buffer::<T>(out_value, "out_value", true)?;
    let statuses = buffer::<i32>(out_status, "out_status", true)?;
    let expected = buffers.first().map_or(0, PyUntypedBuffer::item_count);
    for found in buffers
        .iter()
        .map(PyUntypedBuffer::item_count)
        .chain([values.item_count(), statuses.item_count()])
    {
        if found != expected {
            return Err(errors::length(expected, found));
        }
    }
    if expected == 0 {
        return Ok(());
    }
    let inputs = inputs
        .iter()
        .map(|(_, obj)| PyBuffer::<T>::get(obj)?.to_vec(py))
        .collect::<PyResult<Vec<_>>>()?;
    let values = PyBuffer::<T>::get(out_value)?;
    let statuses = PyBuffer::<i32>::get(out_status)?;
    let mut results = vec![Ok(T::ZERO); expected];
    py.detach(|| compute(&inputs, &mut results))
        .map_err(|error| match error {
            api::BatchError::LengthMismatch { expected, found } => errors::length(expected, found),
            _ => errors::FrictionError::new_err(error.to_string()),
        })?;
    let (values_out, status_out): (Vec<_>, Vec<_>) = results
        .into_iter()
        .map(|result| match result {
            Ok(value) => (value, 0),
            Err(error) => (T::from_f64(f64::NAN), errors::status(error, args)),
        })
        .unzip();
    values.copy_from_slice(py, &values_out)?;
    statuses.copy_from_slice(py, &status_out)
}
macro_rules! bind {
    ($ty:ident; $name:ident($($arg:ident),+); $($method:ident)?) => {
        /// Writes scalar-equivalent values and C statuses to contiguous output buffers.
        #[pyfunction]
        pub(super) fn $name($($method: &Bound<'_, PyAny>,)? $($arg: &Bound<'_, PyAny>,)+ out_value: &Bound<'_, PyAny>, out_status: &Bound<'_, PyAny>) -> PyResult<()> {
            $(let $method = functions::method($method)?;)?
            run::<$ty>(out_value.py(), &[$((stringify!($arg), $arg)),+], out_value, out_status, move |inputs, out| {
                let [$($arg),+] = inputs else { return Ok(()); };
                api::$name($($method,)? $($arg,)+ out)
            }, &[$(stringify!($method),)? $(stringify!($arg)),+])
        }
    };
}
macro_rules! batches {
    ($ty:ident) => {
        mod $ty {
            use super::*;
            bind!($ty; friction_factor_batch(re, ed););
            bind!($ty; friction_factor_with_batch(re, ed); method);
            bind!($ty; darcy_weisbach_batch(fd, l, d, rho, v););
            pub(super) fn register(m: &Bound<'_, PyModule>, suffix: &str) -> PyResult<()> {
                m.add("friction_factor_batch".to_owned() + suffix, wrap_pyfunction!(friction_factor_batch, m)?)?;
                m.add("friction_factor_with_batch".to_owned() + suffix, wrap_pyfunction!(friction_factor_with_batch, m)?)?;
                m.add("darcy_weisbach_batch".to_owned() + suffix, wrap_pyfunction!(darcy_weisbach_batch, m)?)
            }
        }
    };
}
batches!(f64);
batches!(f32);
/// Returns the selected native batch kernel name.
#[pyfunction]
fn batch_kernel() -> &'static str {
    api::batch_kernel()
}
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    f64::register(m, "")?;
    f32::register(m, "_f32")?;
    m.add_function(wrap_pyfunction!(batch_kernel, m)?)
}
