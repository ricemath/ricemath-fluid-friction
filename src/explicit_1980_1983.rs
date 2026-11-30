//! Explicit correlations of 1980 to 1983.
//!
//! Status: planned. Row `EXPLICIT-CORRELATIONS-1980-TO-1983` writes this module and its test file
//! `tests/explicit_1980_1983.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! range, the citations and the routes):
//!
//! ```text
//! pub fn shacham_1980<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn barr_1981<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn zigrang_sylvester_1<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn zigrang_sylvester_2<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn haaland<T: Float>(re: T, ed: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | fluids function |
//! |---|---|---|
//! | `shacham_1980` | `spec/shacham_1980.yaml` | `Shacham_1980` |
//! | `barr_1981` | `spec/barr_1981.yaml` | `Barr_1981` |
//! | `zigrang_sylvester_1` | `spec/zigrang_sylvester_1.yaml` | `Zigrang_Sylvester_1` |
//! | `zigrang_sylvester_2` | `spec/zigrang_sylvester_2.yaml` | `Zigrang_Sylvester_2` |
//! | `haaland` | `spec/haaland.yaml` | `Haaland` |
//!
//! Each function checks its inputs first with `crate::input::check_re` and
//! `crate::input::check_ed`, computes the formula of its spec with the operations of
//! `crate::Float` (libm), and returns `crate::input::value(fd)` (design point F3).
//! Source: fluids (MIT), fluids/friction.py, the function named in the table; the papers
//! were not read (`read: via fluids`).
