//! Fully developed, incompressible Newtonian laminar flow in straight ducts.
//!
//! Derivation (no external source read): write `G = -dp/dz > 0`. No-slip velocity
//! solves `-laplacian(u) = G/mu`. With mean speed `U`, `Re = rho U Dh/mu` and
//! `G = fd rho U²/(2 Dh)`, hence `fd Re = 2 G Dh²/(mu U)`.
//!
//! Rectangle: let height `h <= w`, `a = h/w`, and expand the constant forcing in
//! odd sine modes across `h`. Solving each transverse mode with zero wall speed
//! gives `u = 4 G h²/(mu pi³) sum_odd sin(n pi y/h)/n³ *
//! [1 - cosh(n pi (x-w/2)/h)/cosh(n pi w/(2h))]`.
//! Integrating both coordinates gives `U = G h²/(12 mu) *
//! [1 - 192 a/pi⁵ sum_odd tanh(n pi/(2a))/n⁵]`, using
//! `sum_odd n^-4 = pi⁴/96`. Area and wetted perimeter give
//! `Dh = 4 wh/(2(w+h))`, so the returned product is
//! `96 / ((1+a)² [1 - 192 a/pi⁵ sum_odd tanh(n pi/(2a))/n⁵])`.
//! At `a = 0` this is the parallel-plate limit 96.
//!
//! The first 128 odd terms use `tanh(z) = (1-exp(-2z))/(1+exp(-2z))`.
//! The remaining tanh factors differ from 1 by less than `2 exp(-257 pi)`.
//! Midpoint Euler-Maclaurin integration of the remaining `n^-5`, with
//! `x = 256`, gives `1/(8x⁴) - 5/(12x⁶)`, with omitted term
//! `49/(24x⁸) < 2e-19`. These are derived coefficients, not fitted constants.
//!
//! Annulus: integrate `(r u')' = -G r/mu` twice, imposing zero speed at
//! inner radius `Ri` and outer radius `Ro`. For `k = Ri/Ro > 0`,
//! `u(r) = G/(4mu) [Ro²-r² - (Ro²-Ri²) ln(Ro/r)/ln(Ro/Ri)]`.
//! Its area mean is `G Ro²/(8mu) [1+k² - (1-k²)/ln(1/k)]`.
//! With `Dh = 2(Ro-Ri)`, the product is `64(1-k)²` divided by that bracket.
//! At `k=0`, the regular circular solution gives 64.
//! To avoid cancellation near `k=1`, put `q=(1-k)/(1+k)` and
//! `A=atanh(q)/q=sum_j q^(2j)/(2j+1)`. The same product is
//! `128 A / sum_j q^(2j) [1/(2j+1)+1/(2j+3)]`, tending to 96.
//! For `q <= 1/2`, 40 terms leave a geometric remainder below `2e-24`.
//! Internal f64 evaluation preserves accuracy for both public float types.

use crate::input::{check_non_negative, check_positive, value};
use crate::{Error, Float};

/// This function gives the Darcy friction factor times Reynolds number for smooth layers of flow in a rectangular duct.
///
/// Darcy friction factor times Reynolds number for a rectangular duct.
///
/// # Usage
///
/// `aspect_ratio` is dimensionless height/width, with height <= width; finite
/// values in `[0, 1]` are accepted. Zero denotes the parallel-plate limit.
/// The result is dimensionless; Reynolds number uses the hydraulic diameter.
/// This assumes fully developed laminar flow and does not select a flow regime.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite ratio or one outside `[0, 1]`.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::duct_laminar::rectangular_laminar_product;
/// let product = rectangular_laminar_product(0.5_f64)?;
/// let darcy_factor = product / 100.0; // Re = 100
/// assert!(darcy_factor > 0.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// Get that diameter with [`crate::duct_laminar::rectangular_hydraulic_diameter()`]. For a round pipe, use [`crate::laminar()`] instead.
/// Background: [Hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter).
///
/// # See also
/// [`rectangular_hydraulic_diameter`].
pub fn rectangular_laminar_product<T: Float>(aspect_ratio: T) -> Result<T, Error> {
    check_ratio("aspect_ratio", aspect_ratio, true)?;
    let a = aspect_ratio.to_f64();
    if a == 0.0 {
        return Ok(T::from_f64(96.0));
    }
    let pi = core::f64::consts::PI;
    let mut sum = 0.0;
    let mut correction = 0.0;
    for j in 0..128 {
        let n = f64::from(2 * j + 1);
        let e = Float::exp(-n * pi / a);
        let term = (1.0 - e) / ((1.0 + e) * n * n * n * n * n);
        let adjusted = term - correction;
        let next = sum + adjusted;
        correction = (next - sum) - adjusted;
        sum = next;
    }
    let x = 256.0_f64;
    let tail = (1.0 / 8.0 - 5.0 / (12.0 * x * x)) / (x * x * x * x);
    let bracket = 1.0 - 192.0 * a * (sum + tail) / (pi * pi * pi * pi * pi);
    value(T::from_f64(96.0 / ((1.0 + a) * (1.0 + a) * bracket)))
}

/// This function gives the Darcy friction factor times Reynolds number for smooth layers of flow between concentric round walls.
///
/// Darcy friction factor times Reynolds number for a concentric annulus.
///
/// # Usage
///
/// `radius_ratio` is dimensionless inner/outer radius, finite in `[0, 1)`.
/// Zero denotes a round pipe. The result is dimensionless; Reynolds number
/// uses `Dh = 2 (outer_radius - inner_radius)`. The limit as the ratio tends
/// to 1 is 96. This assumes fully developed laminar flow.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite ratio or one outside `[0, 1)`.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::duct_laminar::annular_laminar_product;
/// assert_eq!(annular_laminar_product(0.0_f64)?, 64.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// Get that diameter with [`crate::duct_laminar::annular_hydraulic_diameter()`]. For a round pipe, use [`crate::laminar()`] instead.
/// Background: [Hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter).
///
/// # See also
/// [`annular_hydraulic_diameter`].
pub fn annular_laminar_product<T: Float>(radius_ratio: T) -> Result<T, Error> {
    check_ratio("radius_ratio", radius_ratio, false)?;
    let k = radius_ratio.to_f64();
    if k == 0.0 {
        return Ok(T::from_f64(64.0));
    }
    let q = (1.0 - k) / (1.0 + k);
    let product = if q <= 0.5 {
        let mut a = 0.0;
        let mut b = 0.0;
        let mut power = 1.0;
        for j in 0..40 {
            let n = f64::from(2 * j + 1);
            a += power / n;
            b += power * (1.0 / n + 1.0 / (n + 2.0));
            power *= q * q;
        }
        128.0 * a / b
    } else {
        64.0 * (1.0 - k) * (1.0 - k) / (1.0 + k * k + (1.0 - k * k) / Float::ln(k))
    };
    value(T::from_f64(product))
}

/// This function turns the width and height of a rectangular duct into its hydraulic diameter.
///
/// Hydraulic diameter `4 area / wetted_perimeter` of a rectangular duct.
///
/// # Usage
///
/// `width` and `height` must be finite and positive, in the same length unit
/// (metres for SI). The result uses that unit. The order of the sides is free.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite or nonpositive side;
/// [`Error::NoValue`] if the positive result cannot be represented.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::duct_laminar::rectangular_hydraulic_diameter;
/// assert_eq!(rectangular_hydraulic_diameter(2.0_f64, 2.0)?, 2.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// Use the result as the diameter when you work out the Reynolds number for [`crate::duct_laminar::rectangular_laminar_product()`].
/// Background: [Hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter).
///
/// # See also
/// [`rectangular_laminar_product`].
pub fn rectangular_hydraulic_diameter<T: Float>(width: T, height: T) -> Result<T, Error> {
    check_positive("width", width)?;
    check_positive("height", height)?;
    let (small, large) = if width <= height {
        (width, height)
    } else {
        (height, width)
    };
    value(small * (T::from_f64(2.0) / (T::ONE + small / large)))
}

/// This function gives the hydraulic diameter of the space between concentric round walls.
///
/// Hydraulic diameter of a concentric annulus, `2 (outer_radius-inner_radius)`.
///
/// # Usage
///
/// Radii use the same length unit (metres for SI); the result uses that unit.
/// Inputs must be finite, `outer_radius > 0` and `0 <= inner_radius < outer_radius`.
/// Zero inner radius denotes a round pipe.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for radii outside the stated range;
/// [`Error::NoValue`] if the positive result cannot be represented.
///
/// # Examples
/// ```
/// use ricemath_fluid_friction::duct_laminar::annular_hydraulic_diameter;
/// assert_eq!(annular_hydraulic_diameter(1.0_f64, 2.0)?, 2.0);
/// # Ok::<(), ricemath_fluid_friction::Error>(())
/// ```
///
/// # How it fits
///
/// Use the result as the diameter when you work out the Reynolds number for [`crate::duct_laminar::annular_laminar_product()`].
/// Background: [Hydraulic diameter](https://en.wikipedia.org/wiki/Hydraulic_diameter).
///
/// # See also
/// [`annular_laminar_product`].
pub fn annular_hydraulic_diameter<T: Float>(inner_radius: T, outer_radius: T) -> Result<T, Error> {
    check_non_negative("inner_radius", inner_radius)?;
    check_positive("outer_radius", outer_radius)?;
    if inner_radius >= outer_radius {
        return Err(Error::InvalidInput {
            name: "inner_radius",
            reason: "must be less than outer_radius",
        });
    }
    value(T::from_f64(2.0) * (outer_radius - inner_radius))
}

fn check_ratio<T: Float>(name: &'static str, ratio: T, closed: bool) -> Result<(), Error> {
    check_non_negative(name, ratio)?;
    if ratio > T::ONE || (!closed && ratio == T::ONE) {
        return Err(Error::InvalidInput {
            name,
            reason: "must be at most 1 for a rectangle, and less than 1 for an annulus",
        });
    }
    Ok(())
}
