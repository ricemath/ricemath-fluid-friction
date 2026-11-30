//! Explicit correlations of 2006 to 2009.
//!
//! Status: planned. Row `EXPLICIT-CORRELATIONS-2006-TO-2009` writes this module and its test file
//! `tests/explicit_2006_2009.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! range, the citations and the routes):
//!
//! ```text
//! pub fn sonnad_goudar_2006<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn rao_kumar_2007<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn buzzelli_2008<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn avci_karagoz_2009<T: Float>(re: T, ed: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | fluids function |
//! |---|---|---|
//! | `sonnad_goudar_2006` | `spec/sonnad_goudar_2006.yaml` | `Sonnad_Goudar_2006` |
//! | `rao_kumar_2007` | `spec/rao_kumar_2007.yaml` | `Rao_Kumar_2007` |
//! | `buzzelli_2008` | `spec/buzzelli_2008.yaml` | `Buzzelli_2008` |
//! | `avci_karagoz_2009` | `spec/avci_karagoz_2009.yaml` | `Avci_Karagoz_2009` |
//!
//! Each function checks its inputs first with `crate::input::check_re` and
//! `crate::input::check_ed`, computes the formula of its spec with the operations of
//! `crate::Float` (libm), and returns `crate::input::value(fd)` (design point F3).
//! Source: fluids (MIT), fluids/friction.py, the function named in the table; the papers
//! were not read (`read: via fluids`).
