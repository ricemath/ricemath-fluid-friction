//! Python exceptions: the classes of `pyrmathfluidfriction._errors`, shared with the ctypes layer.
use pyo3::prelude::*;
use ricemath_fluid_friction::Error;
/// The pure-Python module that defines the exception classes of both layers.
const ERRORS: &str = "pyrmathfluidfriction._errors";
/// The exception classes the module re-exports.
const CLASSES: [&str; 5] = [
    "FrictionError",
    "InvalidInputError",
    "NoValueError",
    "UnknownMethodError",
    "LengthMismatchError",
];
fn class<'py>(py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
    py.import(ERRORS)?.getattr(name)
}
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    for name in CLASSES {
        m.add(name, class(m.py(), name)?)?;
    }
    Ok(())
}
fn raise(name: &str, status: i32, code: &str, input: Option<&str>) -> PyErr {
    Python::attach(
        |py| match class(py, name).and_then(|c| c.call1((status, code, input))) {
            Ok(value) => PyErr::from_value(value),
            Err(error) => error,
        },
    )
}
pub(crate) fn map(error: Error, args: &[&str]) -> PyErr {
    let status = status(error, args);
    match error {
        Error::InvalidInput { name, .. } => {
            raise("InvalidInputError", status, "invalid_input", Some(name))
        }
        Error::NoValue { .. } => raise("NoValueError", 2, "no_value", None),
        _ => other(error),
    }
}
pub(crate) fn other(error: impl core::fmt::Display) -> PyErr {
    raise("FrictionError", 2, &error.to_string(), None)
}
pub(crate) fn unknown() -> PyErr {
    raise("UnknownMethodError", 6, "unknown_method", None)
}
pub(crate) fn length(expected: usize, found: usize) -> PyErr {
    Python::attach(|py| {
        match class(py, "LengthMismatchError").and_then(|c| c.call1((expected, found))) {
            Ok(value) => PyErr::from_value(value),
            Err(error) => error,
        }
    })
}
pub(crate) fn status(error: Error, args: &[&str]) -> i32 {
    match error {
        Error::InvalidInput { name, .. } => args
            .iter()
            .zip(1..)
            .find_map(|(arg, pos)| (*arg == name).then_some(1 + 256 * pos))
            .unwrap_or(1),
        _ => 2,
    }
}
