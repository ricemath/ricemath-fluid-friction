//! The Darcy-Weisbach pressure drop of single-phase flow in a round pipe.
//!
//! Inputs and outputs use SI units. Source: fluids (MIT), `fluids/friction.py`,
//! function `one_phase_dP`, as recorded in the pressure specs.

use crate::float::Float;
use crate::input::{Error, check_non_negative, check_positive, value};

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you how much pressure the fluid loses along a pipe, when you already know the friction factor and the speed.
///
/// Calculates the Darcy-Weisbach pressure drop in Pa.
///
/// The formula is `fd * l / d * rho * v * v / 2`.
/// Source: fluids (MIT), `fluids/friction.py`, function `one_phase_dP`.
///
/// # Usage
///
/// Use when the Darcy friction factor `fd` and mean velocity `v` are known;
/// use [`one_phase_dp`] to compute them from mass flow and fluid properties.
/// `fd` is dimensionless, `l` and `d` are pipe length and diameter in m,
/// `rho` is density in kg/m³, and `v` is mean velocity in m/s.
/// All inputs must be finite; `fd`, `l`, `d`, `rho` must be positive and `v >= 0`.
/// Supply a Darcy factor, not a Fanning factor. Zero velocity gives an error.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `fd`, `l`, `d`, or `rho` is not finite and
/// positive, or if `v` is not finite and nonnegative. Returns [`Error::NoValue`]
/// when the result is not positive and finite, including when `v = 0`, or
/// intermediate products overflow or underflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::darcy_weisbach;
/// let dp = darcy_weisbach(0.02_f64, 1.0, 0.1, 1000.0, 1.0)?;
/// let expected = 0.02 * 1.0 / 0.1 * 1000.0 / 2.0;
/// assert_eq!(dp, expected);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// Get the friction factor first with [`crate::friction_factor()`] or [`crate::friction_factor_with()`]. If you only know the mass flow and the fluid, use [`crate::one_phase_dp()`], which does all the steps.
/// Background: [Darcy-Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation).
///
/// # See also
///
/// - [`one_phase_dp`]: computes pressure drop from mass flow and fluid properties.
/// - [`crate::friction_factor`]: supplies the Darcy factor from Reynolds number and roughness.
///
/// # References
///
/// Method: `docs/methods/pressure.md#darcy_weisbach`.
///
/// - `crane2009`: Crane Co. (2009); formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function one_phase_dP (docstring and code)`; read.
pub fn darcy_weisbach<T: Float>(fd: T, l: T, d: T, rho: T, v: T) -> Result<T, Error> {
    check_positive("fd", fd)?;
    check_positive("l", l)?;
    check_positive("d", d)?;
    check_positive("rho", rho)?;
    check_non_negative("v", v)?;
    value(fd * l / d * rho * v * v / T::from_f64(2.0))
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// This function tells you how much pressure a single liquid or gas loses along a round pipe, when you know how much flows and what the fluid is.
///
/// Calculates single-phase pipe pressure drop in Pa using the default friction factor.
///
/// # Usage
///
/// Use for a round pipe when mass flow and fluid properties are known;
/// use [`darcy_weisbach`] when the Darcy factor and mean velocity are already known.
/// Mass flow `m` is in kg/s, density `rho` in kg/m³, dynamic viscosity `mu` in Pa s,
/// diameter `d`, absolute `roughness`, and length `l` in m. All must be finite;
/// `m`, `rho`, `mu`, `d`, `l` must be positive, and `roughness >= 0`.
/// Supply absolute roughness, not roughness/diameter, and dynamic, not kinematic, viscosity.
/// Zero mass flow is rejected; smooth pipes use `roughness = 0`.
///
/// Source: fluids (MIT), `fluids/friction.py`, function `one_phase_dP`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if `m`, `rho`, `mu`, `d`, or `l` is not finite
/// and positive, or if `roughness` is not finite and nonnegative. Also propagates
/// [`Error::InvalidInput`] if derived velocity, Reynolds number or relative
/// roughness becomes nonfinite or leaves its domain through overflow or underflow.
/// Returns [`Error::NoValue`] if the friction factor or pressure calculation has
/// no positive finite result, including after intermediate overflow or underflow.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::one_phase_dp;
/// let dp = one_phase_dp(10.0_f64, 1000.0, 1e-5, 0.1, 0.0, 1.0)?;
/// let expected = 63.43447321097365; // The pressure spec's example, in Pa.
/// assert!((dp - expected).abs() <= 32.0 * f64::EPSILON * expected);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// It calls [`crate::friction_factor()`] and [`crate::darcy_weisbach()`] for you. Call those two yourself when you already know the friction factor or the speed. Note that `roughness` is in metres here, not divided by the diameter.
/// Background: [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop).
///
/// # See also
///
/// - [`darcy_weisbach`]: takes a Darcy factor and velocity directly.
/// - [`crate::friction_factor`]: selects the laminar or turbulent friction factor used here.
///
/// # References
///
/// Method: `docs/methods/pressure.md#one_phase_dp`.
///
/// - `crane2009`: Crane Co. (2009); formula; locator `missing`; taken from `fluids`, not read.
/// - `fluids`: Bell (code); formula; locator `function one_phase_dP (docstring and code)`; read.
pub fn one_phase_dp<T: Float>(m: T, rho: T, mu: T, d: T, roughness: T, l: T) -> Result<T, Error> {
    check_positive("m", m)?;
    check_positive("rho", rho)?;
    check_positive("mu", mu)?;
    check_positive("d", d)?;
    check_non_negative("roughness", roughness)?;
    check_positive("l", l)?;
    let pi = T::from_f64(core::f64::consts::PI);
    let v = m / (pi / T::from_f64(4.0) * d * d * rho);
    let re = rho * v * d / mu;
    let fd = crate::dispatch::friction_factor(re, roughness / d)?;
    darcy_weisbach(fd, l, d, rho, v)
}

use crate::uncertain::{
    Dual, Measured, Propagated, Range, Spec, Unavailable, Uncertain, UncertainError, check_corr,
    check_sd, finish, std_of,
};

fn run_darcy<T: Float>(
    x: [T; 5],
    sd: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
    strict: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let names = ["fd", "l", "d", "rho", "v"];
    check_sd(&sd, &names)?;
    check_corr(corr)?;
    let value = darcy_weisbach(x[0], x[1], x[2], x[3], x[4])?;
    let v: [Dual<5>; 5] =
        core::array::from_fn(|i| Dual::var(x.get(i).map_or(0.0, |a| a.to_f64()), i));
    let dp = v[0] * v[1] / v[2] * v[3] * v[4] * v[4] / Dual::c(2.0);
    let ranges = [
        Range::new("fd", 0.0, true, f64::INFINITY, true),
        Range::new("l", 0.0, true, f64::INFINITY, true),
        Range::new("d", 0.0, true, f64::INFINITY, true),
        Range::new("rho", 0.0, true, f64::INFINITY, true),
        Range::new("v", 0.0, false, f64::INFINITY, true),
    ];
    let spec = Spec {
        names: &names,
        ranges: &ranges,
        seam: None,
        strict,
    };
    finish(value, &x, &sd, corr, dp.g, &spec)
}

/// Like [`darcy_weisbach`], with a standard deviation for each input.
///
/// The value has the same bits as the plain result. A warning `near_limit` names the input
/// that is within 2 standard deviations of its range.
///
/// # Usage
///
/// You have measured `fd`, `l`, `d`, `rho` and `v`, and you want the pressure drop with its uncertainty. The value is the same as the plain call; every `std_dev` is at least 0.
///
/// # Errors
///
/// [`UncertainError`] for a bad standard deviation or an error of the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{darcy_weisbach_u, uncertain::Measured};
/// let m = |a: f64| Measured::new(a, a * 0.01).unwrap();
/// let r = darcy_weisbach_u(m(0.02), m(100.0), m(0.1), m(1000.0), m(2.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`darcy_weisbach`]: the plain call.
/// - [`Measured`]: one measured number.
///
/// # References
///
/// Same method as `darcy_weisbach`; see its references.
pub fn darcy_weisbach_u<T: Float>(
    fd: Measured<T>,
    l: Measured<T>,
    d: Measured<T>,
    rho: Measured<T>,
    v: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_darcy(
        [fd.value(), l.value(), d.value(), rho.value(), v.value()],
        [
            fd.std_dev(),
            l.std_dev(),
            d.std_dev(),
            rho.std_dev(),
            v.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// Like [`darcy_weisbach`], with arrays of values and standard deviations, an optional
/// correlation matrix, and the gradient. The inputs are in the order `fd, l, d, rho, v`.
///
/// # Usage
///
/// You want the gradient, or a correlation between the inputs. The value is the same as the plain call; every `std_dev` is at least 0.
///
/// # Errors
///
/// [`UncertainError`], also for a matrix that is not valid.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::darcy_weisbach_propagate;
/// let p = darcy_weisbach_propagate([0.02_f64, 100.0, 0.1, 1000.0, 2.0], [0.0; 5], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
/// ```
///
/// # See also
///
/// - [`darcy_weisbach`]: the plain call.
/// - [`Measured`]: one measured number.
///
/// # References
///
/// Same method as `darcy_weisbach`; see its references.
pub fn darcy_weisbach_propagate<T: Float>(
    x: [T; 5],
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    run_darcy(x, std_dev, correlation, true)
}

type D6 = Dual<6>;

/// The pressure drop as a function of the friction factor, with its slopes.
fn dp_dual(fd: D6, l: D6, d: D6, rho: D6, v: D6) -> D6 {
    fd * l / d * rho * v * v / D6::c(2.0)
}

fn run_one_phase<T: Float>(
    x: [T; 6],
    sd: [T; 6],
    corr: Option<&[[T; 6]; 6]>,
    strict: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let names = ["m", "rho", "mu", "d", "roughness", "l"];
    check_sd(&sd, &names)?;
    check_corr(corr)?;
    let value = one_phase_dp(x[0], x[1], x[2], x[3], x[4], x[5])?;
    let v: [D6; 6] = core::array::from_fn(|i| Dual::var(x.get(i).map_or(0.0, |a| a.to_f64()), i));
    let [m, rho, mu, d, rough, l] = v;
    let pi = core::f64::consts::PI;
    let vel = m / (pi / 4.0 * d * d * rho);
    let re = rho * vel * d / mu;
    let ed = rough / d;
    let lam = dp_dual(D6::c(64.0) / re, l, d, rho, vel);
    // The turbulent side: the friction factor of the default method, with its slopes by the
    // chain rule from the slopes with respect to `re` and `ed`.
    let turb = crate::limits::clamond::<f64>(re.v, ed.v).ok().map(|fd_v| {
        let [d_re, d_ed] = crate::colebrook::colebrook_gradient(&[re.v, ed.v]);
        let g = core::array::from_fn(|i| {
            d_re * re.g.get(i).copied().unwrap_or(0.0) + d_ed * ed.g.get(i).copied().unwrap_or(0.0)
        });
        dp_dual(Dual { v: fd_v, g }, l, d, rho, vel)
    });
    let u: [f64; 6] = core::array::from_fn(|i| sd.get(i).map_or(0.0, |s| s.to_f64()));
    let r: [[f64; 6]; 6] = core::array::from_fn(|i| {
        core::array::from_fn(|j| match corr {
            Some(c) => c
                .get(i)
                .and_then(|row| row.get(j))
                .map_or(0.0, |a| a.to_f64()),
            None => f64::from(u8::from(i == j)),
        })
    });
    let near =
        (re.v - crate::dispatch::LAMINAR_TRANSITION_PIPE).abs() <= 2.0 * std_of(&re.g, &u, &r);
    let laminar_side = re.v < crate::dispatch::LAMINAR_TRANSITION_PIPE;
    let ranges = [
        Range::new("m", 0.0, true, f64::INFINITY, true),
        Range::new("rho", 0.0, true, f64::INFINITY, true),
        Range::new("mu", 0.0, true, f64::INFINITY, true),
        Range::new("d", 0.0, true, f64::INFINITY, true),
        Range::new("roughness", 0.0, false, f64::INFINITY, true),
        Range::new("l", 0.0, true, f64::INFINITY, true),
    ];
    let jump = || {
        UncertainError::Unavailable(Unavailable {
            reason: "the method has no value on the other side of Re = 2040",
        })
    };
    let active = if laminar_side { Some(lam) } else { turb };
    let Some(active) = active else {
        return Err(jump());
    };
    let sides;
    let seam = if near {
        let Some(t) = turb else { return Err(jump()) };
        sides = [(t.v, t.g), (lam.v, lam.g)];
        Some(("m", &sides[..]))
    } else {
        None
    };
    let spec = Spec {
        names: &names,
        ranges: &ranges,
        seam,
        strict,
    };
    finish(value, &x, &sd, corr, active.g, &spec)
}

/// Like [`one_phase_dp`], with a standard deviation for each input.
///
/// The value has the same bits as the plain result. Where the derived Reynolds number is
/// within 2 standard deviations of 2040 the formula changes: at a corner the result has the
/// warning `near_limit` (naming `m`), at a jump the output is unavailable and the function
/// gives an error.
///
/// # Usage
///
/// You have measured flow data and you want the pressure drop with its uncertainty. The value is the same as the plain call; every `std_dev` is at least 0.
///
/// # Errors
///
/// [`UncertainError`] for a bad standard deviation, an error of the plain call, or a jump.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{one_phase_dp_u, uncertain::Measured};
/// let m = |a: f64| Measured::new(a, a * 0.01).unwrap();
/// let r = one_phase_dp_u(m(5.0), m(1000.0), m(0.001), m(0.1), m(1e-5), m(10.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`one_phase_dp`]: the plain call.
/// - [`Measured`]: one measured number.
///
/// # References
///
/// Same method as `one_phase_dp`; see its references.
pub fn one_phase_dp_u<T: Float>(
    m: Measured<T>,
    rho: Measured<T>,
    mu: Measured<T>,
    d: Measured<T>,
    roughness: Measured<T>,
    l: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_one_phase(
        [
            m.value(),
            rho.value(),
            mu.value(),
            d.value(),
            roughness.value(),
            l.value(),
        ],
        [
            m.std_dev(),
            rho.std_dev(),
            mu.std_dev(),
            d.std_dev(),
            roughness.std_dev(),
            l.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// Like [`one_phase_dp`], with arrays of values and standard deviations, an optional
/// correlation matrix, and the gradient. The inputs are in the order
/// `m, rho, mu, d, roughness, l`.
///
/// # Usage
///
/// You want the gradient, or a correlation between the inputs. The value is the same as the plain call; every `std_dev` is at least 0.
///
/// # Errors
///
/// [`UncertainError`], also for a matrix that is not valid.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::one_phase_dp_propagate;
/// let x = [5.0_f64, 1000.0, 0.001, 0.1, 1e-5, 10.0];
/// let p = one_phase_dp_propagate(x, [0.0; 6], None).unwrap();
/// assert!(p.gradient[5] > 0.0);
/// ```
///
/// # See also
///
/// - [`one_phase_dp`]: the plain call.
/// - [`Measured`]: one measured number.
///
/// # References
///
/// Same method as `one_phase_dp`; see its references.
pub fn one_phase_dp_propagate<T: Float>(
    x: [T; 6],
    std_dev: [T; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    run_one_phase(x, std_dev, correlation, true)
}

#[rustfmt::skip]
#[path = "generated/pressure.rs"]
mod forms;
pub use forms::*;
