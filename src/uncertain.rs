//! Numbers with an uncertainty: the types and the shared propagation code.
//!
//! A [`Measured`] number holds a value and a standard deviation. The `_u` functions take
//! `Measured` inputs and give an [`Uncertain`] result; the `_propagate` functions take arrays and
//! give the gradient too. The value of a result has the same bits as the plain result.
//! The plain calls do not use this module.

use core::fmt;

use crate::float::Float;
use crate::input::Error;

/// A value with a standard deviation (0 means an exact input).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number. `new` does not check the value: the function that receives it does.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Usage
    ///
    /// Use a standard deviation in the same unit as the value.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fluid_friction::uncertain::Measured;
    /// let x = Measured::new(1.0_f64, 0.1).unwrap();
    /// ```
    ///
    /// # See also
    /// [`Measured`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measurednew`.
    ///
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number: `std_dev` is 0.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Use a standard deviation in the same unit as the value.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fluid_friction::uncertain::Measured;
    /// let x = Measured::exact(1.0_f64);
    /// ```
    ///
    /// # See also
    /// [`Measured`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredexact`.
    ///
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
}

impl<T: Copy> Measured<T> {
    /// The value.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Use a standard deviation in the same unit as the value.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fluid_friction::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).value(), 1.0);
    /// ```
    ///
    /// # See also
    /// [`Measured`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredvalue`.
    ///
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Use a standard deviation in the same unit as the value.
    ///
    /// # Examples
    /// ```
    /// use ricemath_fluid_friction::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// [`Measured`].
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md#measuredstd_dev`.
    ///
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// Why a result has a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value +/- 2 standard deviations leaves the range of an input, or crosses a corner.
    NearLimit,
}

/// A warning that names an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The input that is near a limit.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation and an optional warning.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN (`input` is empty when unknown).
    BadStdDev {
        /// The input.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave an error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The value, the standard deviation and the warning.
    pub output: Uncertain<T>,
    /// The full partial derivatives, also of an exact input.
    pub gradient: [T; N],
}

/// The range of one input, for the `near_limit` warning.
pub(crate) struct Range {
    pub name: &'static str,
    pub lo: f64,
    pub lo_open: bool,
    pub hi: f64,
    pub hi_open: bool,
}

impl Range {
    pub(crate) const fn new(
        name: &'static str,
        lo: f64,
        lo_open: bool,
        hi: f64,
        hi_open: bool,
    ) -> Self {
        Self {
            name,
            lo,
            lo_open,
            hi,
            hi_open,
        }
    }
}

/// A value with the partial derivatives for `N` inputs (forward mode, private).
#[derive(Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub v: f64,
    pub g: [f64; N],
}

/// Combine two gradients element by element.
fn zip_with<const N: usize>(a: &[f64; N], b: &[f64; N], f: impl Fn(f64, f64) -> f64) -> [f64; N] {
    let mut o = [0.0; N];
    for (o, (x, y)) in o.iter_mut().zip(a.iter().zip(b)) {
        *o = f(*x, *y);
    }
    o
}

/// The element of a slice, or zero when the index is out of range.
fn at(a: &[f64], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(0.0)
}

/// The element of a square matrix, or zero when an index is out of range.
fn at2<const N: usize>(a: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    a.get(i).map_or(0.0, |row| at(row, j))
}

/// Set the element of a square matrix.
fn set2<const N: usize>(a: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(x) = a.get_mut(i).and_then(|row| row.get_mut(j)) {
        *x = v;
    }
}

impl<const N: usize> Dual<N> {
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let mut g = [0.0; N];
        if let Some(x) = g.get_mut(i) {
            *x = 1.0;
        }
        Self { v, g }
    }
    pub(crate) fn c(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }
    fn product(self, b: Self) -> Self {
        let g = zip_with(&self.g, &b.g, |x, y| x * b.v + self.v * y);
        Self { v: self.v * b.v, g }
    }
    fn quotient(self, b: Self) -> Self {
        let q = self.v / b.v;
        let g = zip_with(&self.g, &b.g, |x, y| (x - q * y) / b.v);
        Self { v: q, g }
    }
    fn map(self, v: f64, d: f64) -> Self {
        let mut g = self.g;
        for x in &mut g {
            *x *= d;
        }
        Self { v, g }
    }
    pub(crate) fn ln(self) -> Self {
        self.map(Float::ln(self.v), 1.0 / self.v)
    }
    pub(crate) fn log10(self) -> Self {
        self.map(
            Float::log10(self.v),
            1.0 / (self.v * core::f64::consts::LN_10),
        )
    }
    pub(crate) fn exp(self) -> Self {
        let e = Float::exp(self.v);
        self.map(e, e)
    }
    pub(crate) fn cbrt(self) -> Self {
        let r = Float::cbrt(self.v);
        self.map(r, 1.0 / (3.0 * r * r))
    }
    pub(crate) fn sqrt(self) -> Self {
        let r = Float::sqrt(self.v);
        let d = 0.5 / r;
        let mut g = self.g;
        for x in &mut g {
            if *x != 0.0 {
                *x *= d;
            }
        }
        Self { v: r, g }
    }
    pub(crate) fn powf(self, p: f64) -> Self {
        let r = Float::powf(self.v, p);
        self.map(r, p * Float::powf(self.v, p - 1.0))
    }
}

impl<const N: usize> core::ops::Add for Dual<N> {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        let g = zip_with(&self.g, &b.g, |x, y| x + y);
        Self { v: self.v + b.v, g }
    }
}

impl<const N: usize> core::ops::Sub for Dual<N> {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        let g = zip_with(&self.g, &b.g, |x, y| x - y);
        Self { v: self.v - b.v, g }
    }
}

impl<const N: usize> core::ops::Mul for Dual<N> {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        self.product(b)
    }
}

impl<const N: usize> core::ops::Div for Dual<N> {
    type Output = Self;
    fn div(self, b: Self) -> Self {
        self.quotient(b)
    }
}

impl<const N: usize> core::ops::Mul<Dual<N>> for f64 {
    type Output = Dual<N>;
    fn mul(self, rhs: Dual<N>) -> Dual<N> {
        Dual::c(self) * rhs
    }
}

/// Checks the standard deviations.
pub(crate) fn check_sd<T: Float, const N: usize>(
    sd: &[T; N],
    names: &[&'static str; N],
) -> Result<(), UncertainError> {
    for (s, name) in sd.iter().zip(names) {
        if !(s.is_finite() && *s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    Ok(())
}

/// Checks the correlation matrix: symmetric, diagonal 1, positive semidefinite.
pub(crate) fn check_corr<T: Float, const N: usize>(
    r: Option<&[[T; N]; N]>,
) -> Result<(), UncertainError> {
    let Some(r) = r else { return Ok(()) };
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    let mut a = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..N {
            let x = r
                .get(i)
                .and_then(|row| row.get(j))
                .map_or(0.0, |v| v.to_f64());
            if !x.is_finite() {
                return bad("has a value that is not finite");
            }
            set2(&mut a, i, j, x);
        }
    }
    for i in 0..N {
        if at2(&a, i, i).total_cmp(&1.0).is_ne() {
            return bad("has a diagonal value other than 1");
        }
        for j in 0..i {
            if at2(&a, i, j).total_cmp(&at2(&a, j, i)).is_ne() {
                return bad("is not symmetric");
            }
        }
    }
    let tol = 1e-12;
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut s = at2(&a, j, j);
        for k in 0..j {
            s -= at2(&l, j, k) * at2(&l, j, k);
        }
        if s < -tol {
            return bad("is not positive semidefinite");
        }
        let d = if s > 0.0 { s.sqrt() } else { 0.0 };
        for i in (j + 1)..N {
            let mut t = at2(&a, i, j);
            for k in 0..j {
                t -= at2(&l, i, k) * at2(&l, j, k);
            }
            if d > tol {
                set2(&mut l, i, j, t / d);
            } else if t.abs() > tol {
                return bad("is not positive semidefinite");
            }
        }
        set2(&mut l, j, j, d);
    }
    Ok(())
}

/// `sqrt(sum g_i g_j u_i u_j r_ij)`.
pub(crate) fn std_of<const N: usize>(g: &[f64; N], u: &[f64; N], r: &[[f64; N]; N]) -> f64 {
    let mut var = 0.0;
    for i in 0..N {
        for j in 0..N {
            var += at(g, i) * at(g, j) * at(u, i) * at(u, j) * at2(r, i, j);
        }
    }
    if var > 0.0 { var.sqrt() } else { 0.0 }
}

/// One side of a seam: its value and full gradient.
pub(crate) type Side<const N: usize> = (f64, [f64; N]);

/// What a function tells `finish` about its inputs.
pub(crate) struct Spec<'a, const N: usize> {
    pub names: &'a [&'static str; N],
    pub ranges: &'a [Range; N],
    /// The sides of a seam that is near, with the input to name in the warning.
    pub seam: Option<(&'static str, &'a [Side<N>])>,
    /// True for `_propagate`: a gradient that is not finite makes the output unavailable even for
    /// an exact input.
    pub strict: bool,
}

/// The `near_limit` warning for the first input whose nominal value is within 2 standard
/// deviations of its range.
fn range_warning<T: Float, const N: usize>(
    x: &[T; N],
    u: &[f64; N],
    ranges: &[Range; N],
) -> Option<Warning> {
    for (i, (xv, rg)) in x.iter().zip(ranges).enumerate() {
        let xi = xv.to_f64();
        let ui = at(u, i);
        let lo_hit = if rg.lo_open {
            xi - 2.0 * ui <= rg.lo
        } else {
            xi - 2.0 * ui < rg.lo
        };
        let hi_hit = if rg.hi_open {
            xi + 2.0 * ui >= rg.hi
        } else {
            xi + 2.0 * ui > rg.hi
        };
        if ui > 0.0 && (lo_hit || hi_hit) {
            return Some(Warning {
                kind: WarningKind::NearLimit,
                input: rg.name,
            });
        }
    }
    None
}

/// The correlation matrix as f64 (the identity when none is given).
fn corr_f64<T: Float, const N: usize>(corr: Option<&[[T; N]; N]>) -> [[f64; N]; N] {
    let mut r = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..N {
            let v = match corr {
                Some(c) => c
                    .get(i)
                    .and_then(|row| row.get(j))
                    .map_or(0.0, |v| v.to_f64()),
                None => f64::from(u8::from(i == j)),
            };
            set2(&mut r, i, j, v);
        }
    }
    r
}

/// Corner or jump at a seam: the `std_dev` of `u + s` and the scaled gradient, or the jump error.
fn seam_result<const N: usize>(
    std: f64,
    gz: [f64; N],
    sides: &[(f64, [f64; N])],
    u: &[f64; N],
    r: &[[f64; N]; N],
) -> Result<(f64, [f64; N]), UncertainError> {
    let mut best = std;
    let mut best_g = gz;
    let (mut vmin, mut vmax) = (f64::INFINITY, f64::NEG_INFINITY);
    for (v, sg) in sides {
        let s = std_of(sg, u, r);
        if s > best {
            best = s;
            best_g = *sg;
        }
        vmin = vmin.min(*v);
        vmax = vmax.max(*v);
    }
    let step = vmax - vmin;
    if step > 0.01 * best {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the formula has a jump within 2 standard deviations",
        }));
    }
    let mut grad = gz;
    if best > 0.0 {
        let k = (best + step) / best;
        for (o, b) in grad.iter_mut().zip(best_g) {
            *o = b * k;
        }
    }
    Ok((best + step, grad))
}

/// The common end of every `_propagate` function. `plain` is the plain result; `x` the nominal
/// values; `g` the gradient.
pub(crate) fn finish<T: Float, const N: usize>(
    plain: T,
    x: &[T; N],
    sd: &[T; N],
    corr: Option<&[[T; N]; N]>,
    g: [f64; N],
    spec: &Spec<'_, N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let u: [f64; N] = core::array::from_fn(|i| sd.get(i).map_or(0.0, |s| s.to_f64()));
    let r = corr_f64(corr);
    let all_exact = u.iter().all(|&s| s == 0.0);
    let unavailable = |i: usize| {
        UncertainError::Unavailable(Unavailable {
            reason: match spec.names.get(i).copied().unwrap_or("") {
                "re" => "the slope with respect to re is not finite",
                "ed" => "the slope with respect to ed is not finite",
                _ => "the slope with respect to an input is not finite",
            },
        })
    };
    let mut warning = range_warning(x, &u, spec.ranges);
    let mut std = 0.0;
    let mut grad = g;
    if spec.strict {
        for (i, gi) in g.iter().enumerate() {
            if !gi.is_finite() {
                return Err(unavailable(i));
            }
        }
    }
    if !all_exact {
        for (i, gi) in g.iter().enumerate() {
            if at(&u, i) > 0.0 && !gi.is_finite() {
                return Err(unavailable(i));
            }
        }
        let mut gz = g;
        for gi in &mut gz {
            if !gi.is_finite() {
                *gi = 0.0;
            }
        }
        std = std_of(&gz, &u, &r);
        if let Some((name, sides)) = spec.seam {
            let (s2, g2) = seam_result(std, gz, sides, &u, &r)?;
            std = s2;
            grad = g2;
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
    }
    if !std.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    Ok(Propagated {
        output: Uncertain {
            value: plain,
            std_dev: T::from_f64(std),
            warning,
        },
        gradient: core::array::from_fn(|i| T::from_f64(at(&grad, i))),
    })
}

/// A seam of a `(re, ed)` formula: the quantity that decides the branch, its threshold and its
/// gradient, and the value and full gradient of each side at the nominal point.
pub(crate) struct Seam2 {
    pub decision: f64,
    pub threshold: f64,
    pub grad: [f64; 2],
    pub sides: [Side<2>; 2],
}

/// The gradient of a `(re, ed)` formula and its seam, if it has one.
pub(crate) type Deriv2 = fn(&[f64; 2]) -> ([f64; 2], Option<Seam2>);

/// The shared body of the `_propagate` functions of a `(re, ed)` correlation.
/// `deriv` gives the gradient from the inputs in f64.
pub(crate) fn run_re_ed<T: Float>(
    plain: fn(T, T) -> Result<T, Error>,
    deriv: Deriv2,
    ed_range: (f64, bool),
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let (ed_hi, ed_lo_open) = ed_range;
    let names = ["re", "ed"];
    check_sd(&sd, &names)?;
    check_corr(corr)?;
    let value = plain(x[0], x[1])?;
    let (g, seam) = deriv(&[x[0].to_f64(), x[1].to_f64()]);
    let ranges = [
        Range::new("re", 0.0, true, f64::INFINITY, true),
        Range::new("ed", 0.0, ed_lo_open, ed_hi, true),
    ];
    let u: [f64; 2] = [sd[0].to_f64(), sd[1].to_f64()];
    let r = corr_f64(corr);
    let near = seam
        .as_ref()
        .is_some_and(|s| (s.decision - s.threshold).abs() <= 2.0 * std_of(&s.grad, &u, &r));
    let sides = seam.as_ref().map(|s| s.sides);
    let spec = Spec {
        names: &names,
        ranges: &ranges,
        seam: match (&sides, near) {
            (Some(sd), true) => Some(("re", &sd[..])),
            _ => None,
        },
        strict,
    };
    finish(value, &x, &sd, corr, g, &spec)
}

/// Writes `NAME_u` and `NAME_propagate` for a plain function of `(re, ed)`.
/// `$d` is a function from `Dual<2>` inputs to the `Dual<2>` result (the formula of the plain
/// function), or, with `implicit`, a function from the f64 inputs to the gradient.
macro_rules! re_ed_uncertain {
    ($plain:ident, $u:ident, $prop:ident, $deriv:expr, $hi:expr, $what:literal) => {
        $crate::uncertain::re_ed_uncertain!(
            $plain,
            $u,
            $prop,
            |x: &[f64; 2]| (($deriv)(x), None),
            $hi,
            $what,
            false
        );
    };
    ($plain:ident, $u:ident, $prop:ident, $deriv:expr, $hi:expr, $what:literal, $lo_open:expr) => {
        #[doc = concat!("Like [`", stringify!($plain), "`], with a standard deviation for `re` and `ed`.")]
        ///
        /// The value has the same bits as the plain result. A warning `near_limit` names the
        /// input that is within 2 standard deviations of its range.
        ///
        /// # Errors
        ///
        /// [`UncertainError`](crate::uncertain::UncertainError) for a bad standard deviation, for an error of the plain call, or when
        /// the slope is not finite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_friction::{uncertain::Measured, ", stringify!($u), "};")]
        /// let re = Measured::new(1e5_f64, 1e3).unwrap();
        /// let ed = Measured::new(1e-4_f64, 1e-5).unwrap();
        #[doc = concat!("let r = ", stringify!($u), "(re, ed).unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        pub fn $u<T: $crate::Float>(
            re: $crate::uncertain::Measured<T>,
            ed: $crate::uncertain::Measured<T>,
        ) -> Result<$crate::uncertain::Uncertain<T>, $crate::uncertain::UncertainError> {
            $crate::uncertain::run_re_ed(
                $plain::<T>,
                $deriv,
                ($hi, $lo_open),
                [re.value(), ed.value()],
                [re.std_dev(), ed.std_dev()],
                None,
                false,
            )
            .map(|p| p.output)
        }

        #[doc = concat!("Like [`", $what, "`], with arrays of values and standard deviations, an optional correlation matrix, and the gradient.")]
        ///
        /// The gradient holds the partial derivative of each input, also of an exact input.
        /// The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.
        ///
        /// # Errors
        ///
        /// [`UncertainError`](crate::uncertain::UncertainError), also for a matrix that is not valid.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_friction::", stringify!($prop), ";")]
        #[doc = concat!("let p = ", stringify!($prop), "([1e5_f64, 1e-4], [1e3, 1e-5], None).unwrap();")]
        /// assert!(p.gradient[0] < 0.0);
        /// ```
        pub fn $prop<T: $crate::Float>(
            x: [T; 2],
            std_dev: [T; 2],
            correlation: Option<&[[T; 2]; 2]>,
        ) -> Result<$crate::uncertain::Propagated<T, 2>, $crate::uncertain::UncertainError> {
            $crate::uncertain::run_re_ed($plain::<T>, $deriv, ($hi, $lo_open), x, std_dev, correlation, true)
        }
    };
}
pub(crate) use re_ed_uncertain;

/// The shared body of the `_propagate` functions of a function of one real input.
/// `deriv` gives the slope from the input in f64.
pub(crate) fn run_one<T: Float>(
    plain: fn(T) -> Result<T, Error>,
    deriv: fn(f64) -> f64,
    range: Range,
    x: [T; 1],
    sd: [T; 1],
    corr: Option<&[[T; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = [range.name];
    check_sd(&sd, &names)?;
    check_corr(corr)?;
    let value = plain(x[0])?;
    let g = [deriv(x[0].to_f64())];
    let ranges = [range];
    let spec = Spec {
        names: &names,
        ranges: &ranges,
        seam: None,
        strict,
    };
    finish(value, &x, &sd, corr, g, &spec)
}

/// Writes `NAME_u` and `NAME_propagate` for a plain function of one real input.
macro_rules! one_input_uncertain {
    ($plain:ident, $u:ident, $prop:ident, $deriv:expr, $range:expr, $arg:ident, $ex:literal) => {
        #[doc = concat!("Like [`", stringify!($plain), "`], with a standard deviation for `", stringify!($arg), "`.")]
        ///
        /// The value has the same bits as the plain result. A warning `near_limit` names the
        /// input when it is within 2 standard deviations of its range.
        ///
        /// # Errors
        ///
        /// [`UncertainError`](crate::uncertain::UncertainError) for a bad standard deviation, for an error of the plain call, or when
        /// the slope is not finite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_friction::{uncertain::Measured, ", stringify!($u), "};")]
        #[doc = concat!("let x = Measured::new(", $ex, "_f64, ", $ex, " * 0.01).unwrap();")]
        #[doc = concat!("let r = ", stringify!($u), "(x).unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        pub fn $u<T: $crate::Float>(
            $arg: $crate::uncertain::Measured<T>,
        ) -> Result<$crate::uncertain::Uncertain<T>, $crate::uncertain::UncertainError> {
            $crate::uncertain::run_one(
                $plain::<T>,
                $deriv,
                $range,
                [$arg.value()],
                [$arg.std_dev()],
                None,
                false,
            )
            .map(|p| p.output)
        }

        #[doc = concat!("Like [`", stringify!($plain), "`], with arrays of one value and one standard deviation, an optional correlation matrix, and the gradient.")]
        ///
        /// The gradient holds the partial derivative of the input, also when it is exact.
        ///
        /// # Errors
        ///
        /// [`UncertainError`](crate::uncertain::UncertainError), also for a matrix that is not valid.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_friction::", stringify!($prop), ";")]
        #[doc = concat!("let p = ", stringify!($prop), "([", $ex, "_f64], [", $ex, " * 0.01], None).unwrap();")]
        /// assert!(p.gradient[0].is_finite());
        /// ```
        pub fn $prop<T: $crate::Float>(
            x: [T; 1],
            std_dev: [T; 1],
            correlation: Option<&[[T; 1]; 1]>,
        ) -> Result<$crate::uncertain::Propagated<T, 1>, $crate::uncertain::UncertainError> {
            $crate::uncertain::run_one($plain::<T>, $deriv, $range, x, std_dev, correlation, true)
        }
    };
}
pub(crate) use one_input_uncertain;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_checks() {
        assert!(Measured::new(1.0_f64, 0.1).is_ok());
        assert_eq!(
            Measured::new(1.0_f64, -1.0),
            Err(UncertainError::BadStdDev { input: "" })
        );
        assert!(Measured::new(1.0_f32, f32::NAN).is_err());
        assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
        assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    }

    #[test]
    fn corr_checks() {
        assert!(check_corr(Some(&[[1.0_f64, 0.5], [0.5, 1.0]])).is_ok());
        assert!(check_corr(Some(&[[1.0_f64, 0.5], [0.4, 1.0]])).is_err());
        assert!(check_corr(Some(&[[2.0_f64, 0.0], [0.0, 1.0]])).is_err());
        assert!(check_corr(Some(&[[1.0_f64, 1.5], [1.5, 1.0]])).is_err());
        assert!(check_corr(Some(&[[1.0_f64, 1.0], [1.0, 1.0]])).is_ok());
    }
}
