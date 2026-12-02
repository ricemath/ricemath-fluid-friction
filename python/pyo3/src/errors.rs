//! Structured Python exceptions preserving native reasons.
use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use ricemath_fluid_friction::Error;

pyo3::create_exception!(ricemath_fluid_friction_pyo3, FrictionError, PyException);
pyo3::create_exception!(
    ricemath_fluid_friction_pyo3,
    InvalidInputError,
    FrictionError
);
pyo3::create_exception!(ricemath_fluid_friction_pyo3, NoValueError, FrictionError);
pyo3::create_exception!(
    ricemath_fluid_friction_pyo3,
    UnknownMethodError,
    FrictionError
);

fn attributes(error: PyErr, status: usize, code: &str, input: Option<&str>, reason: &str) -> PyErr {
    Python::attach(|py| {
        let value = error.value(py);
        value.setattr("status", status)?;
        value.setattr("code", code)?;
        value.setattr("input", input)?;
        value.setattr("reason", reason)?;
        Ok::<_, PyErr>(())
    })
    .err()
    .unwrap_or(error)
}

pub(crate) fn map(error: Error, parameters: &[&str]) -> PyErr {
    match error {
        Error::InvalidInput { name, reason } => {
            let position = parameters
                .iter()
                .position(|p| *p == name)
                .map_or(0, |k| k + 1);
            attributes(
                InvalidInputError::new_err(reason),
                1 + 256 * position,
                "invalid_input",
                Some(name),
                reason,
            )
        }
        Error::NoValue { reason } => {
            attributes(NoValueError::new_err(reason), 2, "no_value", None, reason)
        }
        _ => attributes(
            FrictionError::new_err(error.to_string()),
            2,
            "no_value",
            None,
            &error.to_string(),
        ),
    }
}

pub(crate) fn unknown() -> PyErr {
    attributes(
        UnknownMethodError::new_err("unknown method"),
        6,
        "unknown_method",
        None,
        "unknown method",
    )
}

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = py.get_type::<FrictionError>();
    for (name, class, builtin) in [
        (
            "InvalidInputError",
            py.get_type::<InvalidInputError>(),
            py.get_type::<PyValueError>(),
        ),
        (
            "NoValueError",
            py.get_type::<NoValueError>(),
            py.get_type::<PyArithmeticError>(),
        ),
        (
            "UnknownMethodError",
            py.get_type::<UnknownMethodError>(),
            py.get_type::<PyValueError>(),
        ),
    ] {
        class.setattr("__bases__", (base.clone(), builtin))?;
        m.add(name, class)?;
    }
    m.add("FrictionError", base)
}
