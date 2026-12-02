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
    UnknownMethodError: PyValueError; LengthMismatchError: PyValueError);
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
pub(crate) fn map(error: Error, args: &[&str]) -> PyErr {
    let position = |n| args.iter().position(|p| *p == n).map_or(0, |k| k + 1);
    match error {
        Error::InvalidInput { name, reason } => {
            let status = 1 + 256 * position(name);
            let error = InvalidInputError::new_err(reason);
            tagged(error, (status, "invalid_input", Some(name), reason))
        }
        Error::NoValue { reason } => {
            tagged(NoValueError::new_err(reason), (2, "no_value", None, reason))
        }
        _ => FrictionError::new_err(error.to_string()),
    }
}
pub(crate) fn unknown() -> PyErr {
    let reason = "unknown method";
    let error = UnknownMethodError::new_err(reason);
    tagged(error, (6, "unknown_method", None, reason))
}
pub(crate) fn length(expected: usize, found: usize) -> PyErr {
    let error = LengthMismatchError::new_err(format!(
        "length mismatch: expected {expected}, found {found}"
    ));
    Python::attach(|py| {
        error.value(py).setattr("expected", expected)?;
        error.value(py).setattr("found", found)
    })
    .err()
    .unwrap_or(error)
}
pub(crate) fn status(error: Error, args: &[&str]) -> i32 {
    match error {
        Error::InvalidInput { name, .. } => {
            1 + 256
                * args
                    .iter()
                    .zip(1..)
                    .find_map(|(arg, pos)| (*arg == name).then_some(pos))
                    .unwrap_or(0)
        }
        _ => 2,
    }
}
