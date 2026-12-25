//! Python bindings for the scalar fluid-friction API.
mod batch;
mod errors;
mod functions;
mod keep;
use pyo3::prelude::*;
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn ricemath_fluid_friction_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_fluid_friction::VERSION)?;
    errors::register(m)?;
    functions::register(m)?;
    batch::register(m)
}
