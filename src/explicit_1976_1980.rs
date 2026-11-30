//! Explicit correlations of 1976 to 1980.
//!
//! Status: planned. Row `EXPLICIT-CORRELATIONS-1976-TO-1980` writes this module and its test file
//! `tests/explicit_1976_1980.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! range, the citations and the routes):
//!
//! ```text
//! pub fn jain_1976<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn swamee_jain_1976<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn churchill_1977<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn chen_1979<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn round_1980<T: Float>(re: T, ed: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | fluids function |
//! |---|---|---|
//! | `jain_1976` | `spec/jain_1976.yaml` | `Jain_1976` |
//! | `swamee_jain_1976` | `spec/swamee_jain_1976.yaml` | `Swamee_Jain_1976` |
//! | `churchill_1977` | `spec/churchill_1977.yaml` | `Churchill_1977` |
//! | `chen_1979` | `spec/chen_1979.yaml` | `Chen_1979` |
//! | `round_1980` | `spec/round_1980.yaml` | `Round_1980` |
//!
//! Each function checks its inputs first with `crate::input::check_re` and
//! `crate::input::check_ed`, computes the formula of its spec with the operations of
//! `crate::Float` (libm), and returns `crate::input::value(fd)` (design point F3).
//! Source: fluids (MIT), fluids/friction.py, the function named in the table; the papers
//! were not read (`read: via fluids`).
