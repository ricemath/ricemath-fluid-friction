//! The dispatcher: the friction factor for any Reynolds number, and the choice of a method.
//!
//! Status: planned. Row `FRICTION-FACTOR-DISPATCHER-AND-METHOD-CHOICE` writes this module and
//! its test file `tests/dispatch.rs`, and sets `status: implemented` in `spec/friction_factor.yaml`
//! and `spec/friction_factor_with.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly):
//!
//! ```text
//! pub const LAMINAR_TRANSITION_PIPE: f64 = 2040.0;
//! #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
//! #[non_exhaustive]
//! pub enum Method { Laminar, Colebrook, Clamond, Blasius, PrandtlVonKarmanNikuradse, VonKarman,
//!     Moody, Alshul1952, Wood1966, Churchill1973, Eck1973, Jain1976, SwameeJain1976,
//!     Churchill1977, Chen1979, Round1980, Shacham1980, Barr1981, ZigrangSylvester1,
//!     ZigrangSylvester2, Haaland, Serghides1, Serghides2, Tsal1989, Manadilli1997, Romeo2002,
//!     SonnadGoudar2006, RaoKumar2007, Buzzelli2008, AvciKaragoz2009, Papaevangelo2010,
//!     Brkic2011One, Brkic2011Two, Fang2011 }
//! impl Method { pub const ALL: [Method; 34]; pub fn name(self) -> &'static str; }
//! pub fn friction_factor<T: Float>(re: T, ed: T) -> Result<T, Error>
//! pub fn friction_factor_with<T: Float>(method: Method, re: T, ed: T) -> Result<T, Error>
//! ```
//!
//! `friction_factor`: `laminar(re)` for `re < LAMINAR_TRANSITION_PIPE`, else `clamond(re, ed)`
//! (the default of fluids `friction_factor`). `friction_factor_with`: `laminar(re)` for
//! `re < LAMINAR_TRANSITION_PIPE` and every method (as fluids does), else the function of
//! `method`. `Method::name` gives the fixture name of the function (for example `"moody"`).
//! Both functions check `re` and `ed` first (also for a method that uses only one of them).
//! Source: fluids (MIT), fluids/friction.py, `friction_factor` and `LAMINAR_TRANSITION_PIPE`.
