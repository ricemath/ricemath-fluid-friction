//! Explicit correlations of 2010 and 2011.
//!
//! Status: planned. Row `EXPLICIT-CORRELATIONS-2010-TO-2011` writes this module and its test file
//! `tests/explicit_2010_2011.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! range, the citations and the routes):
//!
//! ```text
//! pub fn papaevangelo_2010<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn brkic_2011_1<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn brkic_2011_2<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn fang_2011<T: Float>(re: T, ed: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | fluids function |
//! |---|---|---|
//! | `papaevangelo_2010` | `spec/papaevangelo_2010.yaml` | `Papaevangelo_2010` |
//! | `brkic_2011_1` | `spec/brkic_2011_1.yaml` | `Brkic_2011_1` |
//! | `brkic_2011_2` | `spec/brkic_2011_2.yaml` | `Brkic_2011_2` |
//! | `fang_2011` | `spec/fang_2011.yaml` | `Fang_2011` |
//!
//! Each function checks its inputs first with `crate::input::check_re` and
//! `crate::input::check_ed`, computes the formula of its spec with the operations of
//! `crate::Float` (libm), and returns `crate::input::value(fd)` (design point F3).
//! Source: fluids (MIT), fluids/friction.py, the function named in the table; the papers
//! were not read (`read: via fluids`).
