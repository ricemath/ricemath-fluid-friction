//! Explicit correlations of 1947 to 1973.
//!
//! Status: planned. Row `EXPLICIT-CORRELATIONS-1947-TO-1973` writes this module and its test file
//! `tests/explicit_1947_1973.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! range, the citations and the routes):
//!
//! ```text
//! pub fn moody<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn alshul_1952<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn wood_1966<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn churchill_1973<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn eck_1973<T: Float>(re: T, ed: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | fluids function |
//! |---|---|---|
//! | `moody` | `spec/moody.yaml` | `Moody` |
//! | `alshul_1952` | `spec/alshul_1952.yaml` | `Alshul_1952` |
//! | `wood_1966` | `spec/wood_1966.yaml` | `Wood_1966` |
//! | `churchill_1973` | `spec/churchill_1973.yaml` | `Churchill_1973` |
//! | `eck_1973` | `spec/eck_1973.yaml` | `Eck_1973` |
//!
//! Each function checks its inputs first with `crate::input::check_re` and
//! `crate::input::check_ed`, computes the formula of its spec with the operations of
//! `crate::Float` (libm), and returns `crate::input::value(fd)` (design point F3).
//! Source: fluids (MIT), fluids/friction.py, the function named in the table; the papers
//! were not read (`read: via fluids`).
