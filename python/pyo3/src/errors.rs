//! Structured Python exceptions preserving native reasons.
use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use ricemath_fluid_friction::Error;

macro_rules! exceptions {
    ($($name:ident: $base:ty);+ $(;)?) => {
        pyo3::create_exception!(ricemath_fluid_friction_pyo3, FrictionError, PyException);
        $(pyo3::create_exception!(ricemath_fluid_friction_pyo3, $name, FrictionError);)+
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            let py = m.py();
            let base = py.get_type::<FrictionError>();
            $(let class = py.get_type::<$name>();
            class.setattr("__bases__", (base.clone(), py.get_type::<$base>()))?;
            m.add(stringify!($name), class)?;)+
            m.add("FrictionError", base)
        }
    };
}
exceptions!(InvalidInputError: PyValueError; NoValueError: PyArithmeticError;
    UnknownMethodError: PyValueError);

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
    let (exception, status, code, input, reason) = match error {
        Error::InvalidInput { name, reason } => (
            InvalidInputError::new_err(reason),
            1 + 256
                * parameters
                    .iter()
                    .position(|p| *p == name)
                    .map_or(0, |k| k + 1),
            "invalid_input",
            Some(name),
            reason,
        ),
        Error::NoValue { reason } => (NoValueError::new_err(reason), 2, "no_value", None, reason),
        _ => return FrictionError::new_err(error.to_string()),
    };
    attributes(exception, status, code, input, reason)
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
