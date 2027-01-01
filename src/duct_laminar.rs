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

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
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
///
/// # References
///
/// Method: `docs/methods/duct_laminar.md#rectangular_laminar_product`.
///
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

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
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
///
/// # References
///
/// Method: `docs/methods/duct_laminar.md#annular_laminar_product`.
///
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

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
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
///
/// # References
///
/// Method: `docs/methods/duct_laminar.md#rectangular_hydraulic_diameter`.
///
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

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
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
///
/// # References
///
/// Method: `docs/methods/duct_laminar.md#annular_hydraulic_diameter`.
///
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
use crate::uncertain::{
    Dual, Measured, Propagated, Range, Side, Spec, Uncertain, UncertainError, check_corr, check_sd,
    finish,
};

fn dual_rectangular(a: Dual<1>) -> Dual<1> {
    let pi = core::f64::consts::PI;
    let mut sum = Dual::<1>::c(0.0);
    for j in 0..128 {
        let n = f64::from(2 * j + 1);
        // exp(-n pi / a) is flat at a = 0: the series has the limit 1.
        let e = if a.v == 0.0 {
            Dual::c(0.0)
        } else {
            (Dual::c(-n * pi) / a).exp()
        };
        sum = sum + (Dual::c(1.0) - e) / ((Dual::c(1.0) + e) * Dual::c(n * n * n * n * n));
    }
    let x = 256.0_f64;
    let tail = (1.0 / 8.0 - 5.0 / (12.0 * x * x)) / (x * x * x * x);
    let bracket =
        Dual::c(1.0) - 192.0 * a * (sum + Dual::c(tail)) / Dual::c(pi * pi * pi * pi * pi);
    let one_a = Dual::c(1.0) + a;
    Dual::c(96.0) / (one_a * one_a * bracket)
}

/// The annulus product on the side of the series (`q <= 1/2`).
fn dual_annular_series(k: Dual<1>) -> Dual<1> {
    let q = (Dual::c(1.0) - k) / (Dual::c(1.0) + k);
    let (mut a, mut b) = (Dual::<1>::c(0.0), Dual::<1>::c(0.0));
    let mut power = Dual::<1>::c(1.0);
    for j in 0..40 {
        let n = f64::from(2 * j + 1);
        a = a + power / Dual::c(n);
        b = b + power * Dual::c(1.0 / n + 1.0 / (n + 2.0));
        power = power * q * q;
    }
    128.0 * a / b
}

/// The annulus product on the side of the closed form (`q > 1/2`).
fn dual_annular_closed(k: Dual<1>) -> Dual<1> {
    let one = Dual::<1>::c(1.0);
    64.0 * (one - k) * (one - k) / (one + k * k + (one - k * k) / k.ln())
}

fn one_input<T: Float>(
    plain: fn(T) -> Result<T, Error>,
    (name, range): (&'static str, Range),
    sides: fn(f64) -> ([Side<1>; 2], f64),
    x: [T; 1],
    sd: [T; 1],
    corr: Option<&[[T; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = [name];
    check_sd(&sd, &names)?;
    check_corr(corr)?;
    let value = plain(x[0])?;
    let (pair, half_width) = sides(x[0].to_f64());
    let near = half_width >= 0.0 && half_width <= 2.0 * sd[0].to_f64();
    let ranges = [range];
    let spec = Spec {
        names: &names,
        ranges: &ranges,
        seam: if near { Some((name, &pair[..])) } else { None },
        strict,
    };
    finish(value, &x, &sd, corr, pair[0].1, &spec)
}

fn rectangular_sides(a: f64) -> ([Side<1>; 2], f64) {
    let d = dual_rectangular(Dual::var(a, 0));
    ([(d.v, d.g), (d.v, d.g)], -1.0)
}

fn annular_sides(k: f64) -> ([Side<1>; 2], f64) {
    let v = Dual::var(k, 0);
    let (s, c) = (dual_annular_series(v), dual_annular_closed(v));
    let primary = if (1.0 - k) / (1.0 + k) <= 0.5 { s } else { c };
    let other = if (1.0 - k) / (1.0 + k) <= 0.5 { c } else { s };
    // The seam is at q = 1/2, that is k = 1/3; dq/dk = -2/(1+k)^2 turns a width of q into one of k.
    let dq = 2.0 / ((1.0 + k) * (1.0 + k));
    (
        [(primary.v, primary.g), (other.v, other.g)],
        (k - 1.0 / 3.0).abs() * dq,
    )
}

macro_rules! one_real_uncertain {
    ($plain:ident, $u:ident, $prop:ident, $name:literal, $range:expr, $sides:ident, $arg:ident) => {
        #[doc = concat!("Like [`", stringify!($plain), "`], with a standard deviation for `", $name, "`.")]
        ///
        /// The value has the same bits as the plain result. A warning `near_limit` names the
        /// input when it is within 2 standard deviations of its range or of a corner. A jump
        /// within 2 standard deviations gives an error: the only output is unavailable.
        ///
        /// # Errors
        ///
        /// [`UncertainError`] for a bad standard deviation, for an error of the plain call, or when
        /// the slope is not finite.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_friction::{uncertain::Measured, duct_laminar::", stringify!($u), "};")]
        /// let x = Measured::new(0.5_f64, 0.01).unwrap();
        #[doc = concat!("let r = ", stringify!($u), "(x).unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        pub fn $u<T: Float>($arg: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
            one_input($plain::<T>, ($name, $range), $sides, [$arg.value()], [$arg.std_dev()], None, false)
                .map(|p| p.output)
        }

        #[doc = concat!("Like [`", stringify!($plain), "`], with arrays of one value and one standard deviation, an optional correlation matrix, and the gradient.")]
        ///
        /// # Errors
        ///
        /// [`UncertainError`], also for a matrix that is not valid.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_fluid_friction::duct_laminar::", stringify!($prop), ";")]
        #[doc = concat!("let p = ", stringify!($prop), "([0.5_f64], [0.01], None).unwrap();")]
        /// assert!(p.gradient[0].is_finite());
        /// ```
        pub fn $prop<T: Float>(
            x: [T; 1],
            std_dev: [T; 1],
            correlation: Option<&[[T; 1]; 1]>,
        ) -> Result<Propagated<T, 1>, UncertainError> {
            one_input($plain::<T>, ($name, $range), $sides, x, std_dev, correlation, true)
        }
    };
}

one_real_uncertain!(
    rectangular_laminar_product,
    rectangular_laminar_product_u,
    rectangular_laminar_product_propagate,
    "aspect_ratio",
    Range::new("aspect_ratio", 0.0, false, 1.0, false),
    rectangular_sides,
    aspect_ratio
);
one_real_uncertain!(
    annular_laminar_product,
    annular_laminar_product_u,
    annular_laminar_product_propagate,
    "radius_ratio",
    Range::new("radius_ratio", 0.0, false, 1.0, true),
    annular_sides,
    radius_ratio
);

type Grad2 = fn(f64, f64) -> [f64; 2];

fn two_inputs<T: Float>(
    plain: fn(T, T) -> Result<T, Error>,
    (names, ranges): ([&'static str; 2], &[Range; 2]),
    (grad, seam): (Grad2, bool),
    x: [T; 2],
    sd: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    check_sd(&sd, &names)?;
    check_corr(corr)?;
    let value = plain(x[0], x[1])?;
    let (a, b) = (x[0].to_f64(), x[1].to_f64());
    let g = grad(a, b);
    // Width = height: both orders of the min/max branch have the same value and slope.
    let swapped = grad(b, a);
    let sides = [
        (value.to_f64(), g),
        (value.to_f64(), [swapped[1], swapped[0]]),
    ];
    let (s0, s1) = (sd[0].to_f64(), sd[1].to_f64());
    let r01 = corr.map_or(0.0, |c| c[0][1].to_f64());
    let var_diff = s0 * s0 + s1 * s1 - 2.0 * r01 * s0 * s1;
    let near = seam && (a - b).abs() <= 2.0 * if var_diff > 0.0 { var_diff.sqrt() } else { 0.0 };
    let spec = Spec {
        names: &names,
        ranges,
        seam: if near {
            Some((names[0], &sides[..]))
        } else {
            None
        },
        strict,
    };
    finish(value, &x, &sd, corr, g, &spec)
}

fn grad_rectangular(w: f64, h: f64) -> [f64; 2] {
    let (small, large) = if w <= h { (w, h) } else { (h, w) };
    let s = Dual::<2>::var(small, 0);
    let l = Dual::<2>::var(large, 1);
    let d = s * (Dual::c(2.0) / (Dual::c(1.0) + s / l));
    if w <= h { d.g } else { [d.g[1], d.g[0]] }
}

fn grad_annular(inner: f64, outer: f64) -> [f64; 2] {
    let _ = (inner, outer);
    [-2.0, 2.0]
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// Like [`rectangular_hydraulic_diameter`], with a standard deviation for `width` and `height`.
///
/// The value has the same bits as the plain result. Near `width = height` (the min/max branch) the result has the warning `near_limit`; both sides have the same slope.
///
/// # Errors
///
/// [`UncertainError`] for a bad standard deviation or an error of the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{duct_laminar::rectangular_hydraulic_diameter_u, uncertain::Measured};
/// let w = Measured::new(0.2_f64, 0.01).unwrap();
/// let h = Measured::new(0.1_f64, 0.01).unwrap();
/// assert!(rectangular_hydraulic_diameter_u(w, h).unwrap().std_dev > 0.0);
/// ```
///
/// # Usage
///
/// Inputs follow the order and length units of the plain call.
///
/// # See also
/// [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `rectangular_hydraulic_diameter`; see its references.
pub fn rectangular_hydraulic_diameter_u<T: Float>(
    width: Measured<T>,
    height: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    rectangular_hydraulic_diameter_propagate(
        [width.value(), height.value()],
        [width.std_dev(), height.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// Like [`rectangular_hydraulic_diameter`], with arrays of values and standard deviations, an optional correlation matrix, and the gradient.
///
/// # Errors
///
/// [`UncertainError`], also for a matrix that is not valid.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::duct_laminar::rectangular_hydraulic_diameter_propagate;
/// let p = rectangular_hydraulic_diameter_propagate([0.2_f64, 0.1], [0.0, 0.0], None).unwrap();
/// assert!(p.gradient[0] > 0.0);
/// ```
///
/// # Usage
///
/// Inputs follow the order and length units of the plain call.
///
/// # See also
/// [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `rectangular_hydraulic_diameter`; see its references.
pub fn rectangular_hydraulic_diameter_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    two_inputs(
        rectangular_hydraulic_diameter::<T>,
        (
            ["width", "height"],
            &[
                Range::new("width", 0.0, true, f64::INFINITY, true),
                Range::new("height", 0.0, true, f64::INFINITY, true),
            ],
        ),
        (grad_rectangular, true),
        x,
        std_dev,
        correlation,
        true,
    )
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// Like [`annular_hydraulic_diameter`], with a standard deviation for `inner_radius` and `outer_radius`.
///
/// The value has the same bits as the plain result. The warning `near_limit` names an input within 2 standard deviations of its range, or `inner_radius` when it may reach `outer_radius`.
///
/// # Errors
///
/// [`UncertainError`] for a bad standard deviation or an error of the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::{duct_laminar::annular_hydraulic_diameter_u, uncertain::Measured};
/// let i = Measured::new(0.05_f64, 0.001).unwrap();
/// let o = Measured::new(0.1_f64, 0.001).unwrap();
/// assert!(annular_hydraulic_diameter_u(i, o).unwrap().std_dev > 0.0);
/// ```
///
/// # Usage
///
/// Inputs follow the order and length units of the plain call.
///
/// # See also
/// [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `annular_hydraulic_diameter`; see its references.
pub fn annular_hydraulic_diameter_u<T: Float>(
    inner_radius: Measured<T>,
    outer_radius: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    annular_hydraulic_diameter_propagate(
        [inner_radius.value(), outer_radius.value()],
        [inner_radius.std_dev(), outer_radius.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// For `f32` every step rounds to `f32` (unit roundoff 2^-24), so the result carries that rounding; the accuracy is the route-k bound that the spec file of this function states.
/// Like [`annular_hydraulic_diameter`], with arrays of values and standard deviations, an optional correlation matrix, and the gradient.
///
/// # Errors
///
/// [`UncertainError`], also for a matrix that is not valid.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_friction::duct_laminar::annular_hydraulic_diameter_propagate;
/// let p = annular_hydraulic_diameter_propagate([0.05_f64, 0.1], [0.0, 0.0], None).unwrap();
/// assert_eq!(p.gradient, [-2.0, 2.0]);
/// ```
///
/// # Usage
///
/// Inputs follow the order and length units of the plain call.
///
/// # See also
/// [`crate::uncertain::Measured`].
///
/// # References
///
/// Same method as `annular_hydraulic_diameter`; see its references.
pub fn annular_hydraulic_diameter_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    // The inner radius must stay below the outer one: that is a limit of the difference.
    let mut r = two_inputs(
        annular_hydraulic_diameter::<T>,
        (
            ["inner_radius", "outer_radius"],
            &[
                Range::new("inner_radius", 0.0, false, f64::INFINITY, true),
                Range::new("outer_radius", 0.0, true, f64::INFINITY, true),
            ],
        ),
        (grad_annular, false),
        x,
        std_dev,
        correlation,
        true,
    )?;
    if r.output.warning.is_none() {
        let (s0, s1) = (std_dev[0].to_f64(), std_dev[1].to_f64());
        let r01 = correlation.map_or(0.0, |c| c[0][1].to_f64());
        let var = s0 * s0 + s1 * s1 - 2.0 * r01 * s0 * s1;
        let gap = x[1].to_f64() - x[0].to_f64();
        if var > 0.0 && gap - 2.0 * var.sqrt() <= 0.0 {
            r.output.warning = Some(crate::uncertain::Warning {
                kind: crate::uncertain::WarningKind::NearLimit,
                input: "inner_radius",
            });
        }
    }
    Ok(r)
}

#[rustfmt::skip]
#[path = "generated/duct_laminar.rs"]
mod forms;
pub use forms::*;
