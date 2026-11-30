//! Clamond's solution of Colebrook, Blasius, and the smooth-pipe and rough-pipe limit laws.
//!
//! Status: planned. Row `LIMITS-CLAMOND-BLASIUS-SMOOTH-AND-ROUGH-PIPE` writes this module and its test file
//! `tests/limits.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! range, the citations and the routes):
//!
//! ```text
//! pub fn clamond<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn blasius<T: Float>(re: T) -> Result<T, Error>
//! pub fn prandtl_von_karman_nikuradse<T: Float>(re: T) -> Result<T, Error>
//! pub fn von_karman<T: Float>(ed: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec | fluids function |
//! |---|---|---|
//! | `clamond` | `spec/clamond.yaml` | `Clamond` |
//! | `blasius` | `spec/blasius.yaml` | `Blasius` |
//! | `prandtl_von_karman_nikuradse` | `spec/prandtl_von_karman_nikuradse.yaml` | `Prandtl_von_Karman_Nikuradse` |
//! | `von_karman` | `spec/von_karman.yaml` | `von_Karman` |
//!
//! Each function checks its inputs first with `crate::input::check_re` and
//! `crate::input::check_ed`, computes the formula of its spec with the operations of
//! `crate::Float` (libm), and returns `crate::input::value(fd)` (design point F3).
//! Source: fluids (MIT), fluids/friction.py, the function named in the table; the papers
//! were not read (`read: via fluids`).
