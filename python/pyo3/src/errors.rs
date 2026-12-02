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

fn tagged(error: PyErr, (status, code, input, reason): (usize, &str, Option<&str>, &str)) -> PyErr {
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
    let position = |name| {
        parameters
            .iter()
            .position(|p| *p == name)
            .map_or(0, |k| k + 1)
    };
    match error {
        Error::InvalidInput { name, reason } => {
            let status = 1 + 256 * position(name);
            tagged(
                InvalidInputError::new_err(reason),
                (status, "invalid_input", Some(name), reason),
            )
        }
        Error::NoValue { reason } => {
            tagged(NoValueError::new_err(reason), (2, "no_value", None, reason))
        }
        _ => FrictionError::new_err(error.to_string()),
    }
}

pub(crate) fn unknown() -> PyErr {
    let reason = "unknown method";
    tagged(
        UnknownMethodError::new_err(reason),
        (6, "unknown_method", None, reason),
    )
}
