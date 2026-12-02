//! Typed buffer batches with validation before output writes.
use crate::{errors, functions};
use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyBufferError;
use pyo3::prelude::*;
use pyo3::types::PyMemoryView;
use ricemath_fluid_friction::{Error, Float, batch as api};
use std::ffi::CString;

fn buffer<T: Element>(
    object: &Bound<'_, PyAny>,
    name: &str,
    output: bool,
) -> PyResult<Option<PyBuffer<T>>> {
    // Empty array buffers may have a null pointer that PyBuffer rejects as unaligned.
    let view =
        PyMemoryView::from(object).map_err(|e| PyBufferError::new_err(format!("{name}: {e}")))?;
    if view.getattr("nbytes")?.extract::<usize>()? == 0 {
        let format = CString::new(view.getattr("format")?.extract::<String>()?)
            .map_err(|_| PyBufferError::new_err(format!("{name}: invalid format")))?;
        if !T::is_compatible_format(&format)
            || !view.getattr("c_contiguous")?.extract::<bool>()?
            || (output && view.getattr("readonly")?.extract::<bool>()?)
        {
            return Err(PyBufferError::new_err(format!(
                "{name}: invalid empty buffer"
            )));
        }
        return Ok(None);
    }
    let buf = PyBuffer::get(object).map_err(|e| PyBufferError::new_err(format!("{name}: {e}")))?;
    if !buf.is_c_contiguous() || (output && buf.readonly()) {
        return Err(PyBufferError::new_err(format!(
            "{name}: expected a C-contiguous buffer{}",
            if output { " that is writable" } else { "" }
        )));
    }
    Ok(Some(buf))
}

fn run<T: Element + Float + Send + Sync>(
    py: Python<'_>,
    inputs: &[(&str, &Bound<'_, PyAny>)],
    out_value: &Bound<'_, PyAny>,
    out_status: &Bound<'_, PyAny>,
    compute: impl FnOnce(&[Vec<T>], &mut [Result<T, Error>]) -> Result<(), api::BatchError> + Send,
    args: &[&str],
) -> PyResult<()> {
    let inputs = inputs
        .iter()
        .map(|(name, obj)| {
            buffer::<T>(obj, name, false)?.map_or_else(|| Ok(Vec::new()), |buf| buf.to_vec(py))
        })
        .collect::<PyResult<Vec<_>>>()?;
    let values = buffer::<T>(out_value, "out_value", true)?;
    let statuses = buffer::<i32>(out_status, "out_status", true)?;
    let expected = inputs.first().map_or(0, Vec::len);
    for found in inputs.iter().map(Vec::len).chain([
        values.as_ref().map_or(0, |buf| buf.item_count()),
        statuses.as_ref().map_or(0, |buf| buf.item_count()),
    ]) {
        if found != expected {
            return Err(errors::length(expected, found));
        }
    }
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
    if let Some(values) = values {
        values.copy_from_slice(py, &values_out)?;
    }
    if let Some(statuses) = statuses {
        statuses.copy_from_slice(py, &status_out)?;
    }
    Ok(())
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
