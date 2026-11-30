//! Explicit correlations of 1984 to 2002.
//!
//! Status: planned. Row `EXPLICIT-CORRELATIONS-1984-TO-2002` writes this module and its test file
//! `tests/explicit_1984_2002.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! range, the citations and the routes):
//!
//! ```text
//! pub fn serghides_1<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn serghides_2<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn tsal_1989<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn manadilli_1997<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn romeo_2002<T: Float>(re: T, ed: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | fluids function |
//! |---|---|---|
//! | `serghides_1` | `spec/serghides_1.yaml` | `Serghides_1` |
//! | `serghides_2` | `spec/serghides_2.yaml` | `Serghides_2` |
//! | `tsal_1989` | `spec/tsal_1989.yaml` | `Tsal_1989` |
//! | `manadilli_1997` | `spec/manadilli_1997.yaml` | `Manadilli_1997` |
//! | `romeo_2002` | `spec/romeo_2002.yaml` | `Romeo_2002` |
//!
//! Each function checks its inputs first with `crate::input::check_re` and
//! `crate::input::check_ed`, computes the formula of its spec with the operations of
//! `crate::Float` (libm), and returns `crate::input::value(fd)` (design point F3).
//! Source: fluids (MIT), fluids/friction.py, the function named in the table; the papers
//! were not read (`read: via fluids`).
