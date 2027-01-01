//! The whole pressure drop of a straight round pipe in one call.
//!
//! [`pipe_pressure_drop`] gives the velocity, the Reynolds number, the friction factor, the
//! pressure drop, the head loss and the pumping power in one record. It calls the public
//! functions of the crate and writes no formula a second time.

use crate::float::Float;
use crate::input::{Error, check_non_negative, check_positive, value};
use crate::uncertain::{
    Dual, Measured, Range, Spec, Unavailable, Uncertain, UncertainError, check_sd, finish, std_of,
};

/// The flow regime that the friction factor used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowRegime {
    /// Reynolds number below [`crate::LAMINAR_TRANSITION_PIPE`].
    Laminar,
    /// Reynolds number at or above [`crate::LAMINAR_TRANSITION_PIPE`].
    Turbulent,
}

/// The result of [`pipe_pressure_drop`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PipePressureDrop<T> {
    /// Mean velocity in m/s.
    pub velocity: T,
    /// Reynolds number.
    pub reynolds: T,
    /// Roughness / diameter.
    pub relative_roughness: T,
    /// The regime of the friction factor.
    pub regime: FlowRegime,
    /// Darcy friction factor.
    pub friction_factor: T,
    /// Pressure drop in Pa.
    pub pressure_drop: T,
    /// Head loss in m of the fluid.
    pub head_loss: T,
    /// Pressure drop per metre in Pa/m.
    pub pressure_gradient: T,
    /// Hydraulic power in W (pressure drop x volume flow, no pump efficiency).
    pub pumping_power: T,
}

/// The result of [`pipe_pressure_drop_u`]: each number with its uncertainty.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PipePressureDropU<T> {
    /// Mean velocity in m/s.
    pub velocity: Uncertain<T>,
    /// Reynolds number.
    pub reynolds: Uncertain<T>,
    /// Roughness / diameter.
    pub relative_roughness: Uncertain<T>,
    /// The regime of the nominal values.
    pub regime: FlowRegime,
    /// Darcy friction factor.
    pub friction_factor: Uncertain<T>,
    /// Pressure drop in Pa.
    pub pressure_drop: Uncertain<T>,
    /// Head loss in m of the fluid.
    pub head_loss: Uncertain<T>,
    /// Pressure drop per metre in Pa/m.
    pub pressure_gradient: Uncertain<T>,
    /// Hydraulic power in W.
    pub pumping_power: Uncertain<T>,
}

/// This function gives you the whole answer for a straight round pipe in one call: speed, Reynolds number, friction factor, pressure drop, head loss and pumping power.
///
/// Calculates all results of a full straight round pipe from the flow and the fluid.
///
/// # Usage
///
/// Units: `volume_flow` m³/s, `density` kg/m³, `viscosity` Pa s (dynamic), `diameter` m,
/// `roughness` m (absolute), `length` m, `gravity` m/s². The library has no built-in gravity:
/// give it (for example 9.80665). Results: `velocity` m/s, `reynolds`, `relative_roughness`,
/// `regime`, `friction_factor` (Darcy), `pressure_drop` Pa, `head_loss` m, `pressure_gradient`
/// Pa/m, `pumping_power` W (hydraulic, without pump efficiency).
/// Range: all inputs finite and above 0, except `roughness`: at least 0 and less than `diameter`.
/// The pipe is straight and has no fittings; the density is constant. Near the transition
/// (Reynolds number 2040) the real flow can be either regime.
/// Common mistakes: `roughness/diameter` for `roughness`, kinematic for dynamic viscosity,
/// mm for m.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first bad argument in argument order.
/// [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::whole_task::{pipe_pressure_drop, FlowRegime};
/// let r = pipe_pressure_drop(0.005_f64, 998.2, 1.002e-3, 0.08, 4.5e-5, 100.0, 9.80665)?;
/// assert_eq!(r.regime, FlowRegime::Turbulent);
/// assert!((r.pressure_drop - 13098.2034843).abs() < 1e-4);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # See also
///
/// - [`crate::one_phase_dp`]: pressure drop from mass flow.
/// - [`pipe_pressure_drop_u`]: with uncertainty.
///
/// # References
///
/// Method: `docs/methods/whole_task.md#pipe_pressure_drop`.
///
pub fn pipe_pressure_drop<T: Float>(
    volume_flow: T,
    density: T,
    viscosity: T,
    diameter: T,
    roughness: T,
    length: T,
    gravity: T,
) -> Result<PipePressureDrop<T>, Error> {
    check_positive("volume_flow", volume_flow)?;
    check_positive("density", density)?;
    check_positive("viscosity", viscosity)?;
    check_positive("diameter", diameter)?;
    check_non_negative("roughness", roughness)?;
    if roughness >= diameter {
        return Err(Error::InvalidInput {
            name: "roughness",
            reason: "must be less than the diameter",
        });
    }
    check_positive("length", length)?;
    check_positive("gravity", gravity)?;
    let pi = T::from_f64(core::f64::consts::PI);
    let velocity = value(volume_flow / (pi * diameter * diameter / T::from_f64(4.0)))?;
    let reynolds = value(density * velocity * diameter / viscosity)?;
    let relative_roughness = roughness / diameter;
    let regime = if reynolds < T::from_f64(crate::dispatch::LAMINAR_TRANSITION_PIPE) {
        FlowRegime::Laminar
    } else {
        FlowRegime::Turbulent
    };
    let fd = crate::dispatch::friction_factor(reynolds, relative_roughness)?;
    let pressure_drop = crate::pressure::darcy_weisbach(fd, length, diameter, density, velocity)?;
    Ok(PipePressureDrop {
        velocity,
        reynolds,
        relative_roughness,
        regime,
        friction_factor: fd,
        pressure_drop,
        head_loss: value(pressure_drop / (density * gravity))?,
        pressure_gradient: value(pressure_drop / length)?,
        pumping_power: value(pressure_drop * volume_flow)?,
    })
}

type D7 = Dual<7>;
type Side7 = (f64, [f64; 7]);

/// The five outputs that depend on the friction factor, from the friction factor.
fn from_fd(fd: D7, rho: D7, d: D7, l: D7, g: D7, q: D7, v: D7) -> [D7; 5] {
    let dp = fd * l / d * rho * v * v / D7::c(2.0);
    [fd, dp, dp / (rho * g), dp / l, dp * q]
}

/// Like [`pipe_pressure_drop`], with a measured value for each input.
///
/// Each output is a function of the original inputs: the slopes go through the whole chain.
/// The values have the same bits as the plain result. Where the Reynolds number is within 2
/// standard deviations of 2040 the formula changes: at a corner the friction factor outputs
/// have the warning `near_limit` (naming `volume_flow`); at a jump the function gives an error.
///
/// # Usage
///
/// You have measured inputs and you want every result with its uncertainty. Each `std_dev` is at least 0.
///
/// # Errors
///
/// [`UncertainError`] for a bad standard deviation, an error of the plain call, or a jump.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{uncertain::Measured, whole_task::pipe_pressure_drop_u};
/// let m = |a: f64| Measured::new(a, a * 0.01).unwrap();
/// let r = pipe_pressure_drop_u(
///     m(0.005), m(998.2), m(1.002e-3), m(0.08), m(4.5e-5), m(100.0), m(9.80665),
/// ).unwrap();
/// assert!(r.pressure_drop.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pipe_pressure_drop`]: the plain call.
///
/// # References
///
/// Same method as `pipe_pressure_drop`; see its references.
pub fn pipe_pressure_drop_u<T: Float>(
    volume_flow: Measured<T>,
    density: Measured<T>,
    viscosity: Measured<T>,
    diameter: Measured<T>,
    roughness: Measured<T>,
    length: Measured<T>,
    gravity: Measured<T>,
) -> Result<PipePressureDropU<T>, UncertainError> {
    let ms = [
        volume_flow,
        density,
        viscosity,
        diameter,
        roughness,
        length,
        gravity,
    ];
    let x: [T; 7] = ms.each_ref().map(Measured::value);
    let sd: [T; 7] = ms.each_ref().map(Measured::std_dev);
    check_sd(&sd, &NAMES)?;
    let plain = pipe_pressure_drop(x[0], x[1], x[2], x[3], x[4], x[5], x[6])?;
    let var: [D7; 7] = core::array::from_fn(|i| Dual::var(x.get(i).map_or(0.0, |a| a.to_f64()), i));
    let [q, rho, mu, d, rough, l, g] = var;
    let pi = core::f64::consts::PI;
    let v = q / (D7::c(pi) * d * d / D7::c(4.0));
    let re = rho * v * d / mu;
    let ed = rough / d;
    let lam = from_fd(D7::c(64.0) / re, rho, d, l, g, q, v);
    let turb = crate::limits::clamond::<f64>(re.v, ed.v).ok().map(|fd_v| {
        let [d_re, d_ed] = crate::colebrook::colebrook_gradient(&[re.v, ed.v]);
        let gr = core::array::from_fn(|i| {
            d_re * re.g.get(i).copied().unwrap_or(0.0) + d_ed * ed.g.get(i).copied().unwrap_or(0.0)
        });
        from_fd(Dual { v: fd_v, g: gr }, rho, d, l, g, q, v)
    });
    let u: [f64; 7] = sd.map(Float::to_f64);
    let ident: [[f64; 7]; 7] =
        core::array::from_fn(|i| core::array::from_fn(|j| f64::from(u8::from(i == j))));
    let transition = crate::dispatch::LAMINAR_TRANSITION_PIPE;
    let near = (re.v - transition).abs() <= 2.0 * std_of(&re.g, &u, &ident);
    let jump = || {
        UncertainError::Unavailable(Unavailable {
            reason: "the method has no value on the other side of Re = 2040",
        })
    };
    let active = if re.v < transition { Some(lam) } else { turb };
    let active = active.ok_or_else(jump)?;
    if near && turb.is_none() {
        return Err(jump());
    }
    let plain_vals = [
        plain.friction_factor,
        plain.pressure_drop,
        plain.head_loss,
        plain.pressure_gradient,
        plain.pumping_power,
    ];
    let seam_turb = if near { turb } else { None };
    let mut outs = [None; 5];
    for (k, slot) in outs.iter_mut().enumerate() {
        let (Some(p), Some(a), Some(l_k)) = (plain_vals.get(k), active.get(k), lam.get(k)) else {
            return Err(jump());
        };
        let sides = seam_turb
            .and_then(|t| t.get(k).copied())
            .map(|t_k| [(t_k.v, t_k.g), (l_k.v, l_k.g)]);
        *slot = Some(spread(*p, &x, &sd, a.g, sides.as_ref().map(|a| &a[..]))?);
    }
    let [Some(ff), Some(dp), Some(hl), Some(gr), Some(pw)] = outs else {
        return Err(jump());
    };
    Ok(PipePressureDropU {
        velocity: spread(plain.velocity, &x, &sd, v.g, None)?,
        reynolds: spread(plain.reynolds, &x, &sd, re.g, None)?,
        relative_roughness: spread(plain.relative_roughness, &x, &sd, ed.g, None)?,
        regime: plain.regime,
        friction_factor: ff,
        pressure_drop: dp,
        head_loss: hl,
        pressure_gradient: gr,
        pumping_power: pw,
    })
}

const NAMES: [&str; 7] = [
    "volume_flow",
    "density",
    "viscosity",
    "diameter",
    "roughness",
    "length",
    "gravity",
];

const RANGES: [Range; 7] = [
    Range::new("volume_flow", 0.0, true, f64::INFINITY, true),
    Range::new("density", 0.0, true, f64::INFINITY, true),
    Range::new("viscosity", 0.0, true, f64::INFINITY, true),
    Range::new("diameter", 0.0, true, f64::INFINITY, true),
    Range::new("roughness", 0.0, false, f64::INFINITY, true),
    Range::new("length", 0.0, true, f64::INFINITY, true),
    Range::new("gravity", 0.0, true, f64::INFINITY, true),
];

/// One output: the plain value, with the spread from the gradient `grad` and the seam sides.
fn spread<T: Float>(
    plain: T,
    x: &[T; 7],
    sd: &[T; 7],
    grad: [f64; 7],
    sides: Option<&[Side7]>,
) -> Result<Uncertain<T>, UncertainError> {
    let spec = Spec {
        names: &NAMES,
        ranges: &RANGES,
        seam: sides.map(|s| ("volume_flow", s)),
        strict: false,
    };
    finish(plain, x, sd, None, grad, &spec).map(|r| r.output)
}

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;
