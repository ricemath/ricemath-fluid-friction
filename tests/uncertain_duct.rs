//! Tests of the uncertain forms of `duct_laminar`: gradients, seams, limits and errors.

use ricemath_fluid_friction::duct_laminar::{
    annular_hydraulic_diameter, annular_hydraulic_diameter_propagate, annular_hydraulic_diameter_u,
    annular_laminar_product, annular_laminar_product_propagate, annular_laminar_product_u,
    rectangular_hydraulic_diameter, rectangular_hydraulic_diameter_propagate,
    rectangular_hydraulic_diameter_u, rectangular_laminar_product,
    rectangular_laminar_product_propagate, rectangular_laminar_product_u,
};
use ricemath_fluid_friction::uncertain::{Measured, UncertainError};

fn central(f: impl Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-6;
    (f(x + h) - f(x - h)) / (2.0 * h)
}

#[test]
fn one_input_gradients_and_bits() {
    for a in [0.1_f64, 0.5, 0.9] {
        let p = rectangular_laminar_product_propagate([a], [0.0], None).unwrap();
        let d = central(|x| rectangular_laminar_product(x).unwrap(), a);
        assert!(
            (p.gradient[0] - d).abs() <= 1e-6 * d.abs().max(1.0),
            "rect {a}"
        );
        let u = rectangular_laminar_product_u(Measured::new(a, 0.01).unwrap()).unwrap();
        assert_eq!(
            u.value.to_bits(),
            rectangular_laminar_product(a).unwrap().to_bits()
        );
        assert!((u.std_dev - 0.01 * d.abs()).abs() <= 1e-6 * u.std_dev);
    }
    for k in [0.1_f64, 0.2, 0.5, 0.8] {
        let p = annular_laminar_product_propagate([k], [0.0], None).unwrap();
        let d = central(|x| annular_laminar_product(x).unwrap(), k);
        assert!(
            (p.gradient[0] - d).abs() <= 1e-5 * d.abs().max(1.0),
            "ann {k}"
        );
        let u = annular_laminar_product_u(Measured::exact(k)).unwrap();
        assert_eq!(u.std_dev, 0.0);
        assert_eq!(
            u.value.to_bits(),
            annular_laminar_product(k).unwrap().to_bits()
        );
    }
}

#[test]
fn edges_and_limits() {
    // The endpoint a = 0: the slope is finite, and the warning says the input is near its limit.
    let r = rectangular_laminar_product_u(Measured::new(0.0, 0.01).unwrap()).unwrap();
    assert_eq!(r.value, 96.0);
    assert_eq!(r.warning.map(|w| w.input), Some("aspect_ratio"));
    // k = 0: the slope is infinite, so with std_dev > 0 the only output is unavailable.
    assert!(matches!(
        annular_laminar_product_u(Measured::new(0.0, 0.01).unwrap()),
        Err(UncertainError::Unavailable(_))
    ));
    assert_eq!(
        annular_laminar_product_u(Measured::exact(0.0))
            .unwrap()
            .value,
        64.0
    );
    assert!(annular_laminar_product_propagate([0.0], [0.0], None).is_err());
    // Outside the range: an error as in the plain call.
    assert!(matches!(
        annular_laminar_product_u(Measured::new(1.0, 0.01).unwrap()),
        Err(UncertainError::Plain(_))
    ));
    assert_eq!(
        rectangular_laminar_product_propagate([0.5], [-1.0], None),
        Err(UncertainError::BadStdDev {
            input: "aspect_ratio"
        })
    );
}

#[test]
fn annular_seam_is_a_corner() {
    let k = 1.0_f64 / 3.0;
    let r = annular_laminar_product_u(Measured::new(k, 0.01).unwrap()).unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("radius_ratio"));
    let d = central(|x| annular_laminar_product(x).unwrap(), k);
    assert!(r.std_dev >= 0.99 * 0.01 * d.abs());
    assert!(r.std_dev <= 1.01 * 0.01 * d.abs());
    let far = annular_laminar_product_u(Measured::new(0.6, 0.01).unwrap()).unwrap();
    assert!(far.warning.is_none());
}

#[test]
fn hydraulic_diameters() {
    let (w, h) = (0.2_f64, 0.1_f64);
    let p = rectangular_hydraulic_diameter_propagate([w, h], [0.0; 2], None).unwrap();
    assert!((p.gradient[0] - 2.0 * h * h / ((w + h) * (w + h))).abs() < 1e-12);
    assert!((p.gradient[1] - 2.0 * w * w / ((w + h) * (w + h))).abs() < 1e-12);
    let u = rectangular_hydraulic_diameter_u(
        Measured::new(w, 0.01).unwrap(),
        Measured::new(h, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(
        u.value.to_bits(),
        rectangular_hydraulic_diameter(w, h).unwrap().to_bits()
    );
    assert!(u.warning.is_none());
    // A square duct: the branch changes, both sides have the same slope: a corner.
    let c = rectangular_hydraulic_diameter_u(
        Measured::new(0.1, 0.01).unwrap(),
        Measured::new(0.1, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(c.warning.map(|x| x.input), Some("width"));
    let expected = (0.25_f64 * 0.01 * 0.01 * 2.0).sqrt();
    assert!((c.std_dev - expected).abs() <= 1e-9 * expected);

    let a = annular_hydraulic_diameter_propagate([0.05, 0.1], [0.0; 2], None).unwrap();
    assert_eq!(a.gradient, [-2.0, 2.0]);
    let u = annular_hydraulic_diameter_u(
        Measured::new(0.05_f64, 0.001).unwrap(),
        Measured::new(0.1, 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(
        u.value.to_bits(),
        annular_hydraulic_diameter(0.05_f64, 0.1).unwrap().to_bits()
    );
    assert!((u.std_dev - 2.0 * (2.0_f64).sqrt() * 0.001).abs() < 1e-12);
    assert!(u.warning.is_none());
    let near = annular_hydraulic_diameter_u(
        Measured::new(0.099, 0.001).unwrap(),
        Measured::new(0.1, 0.0).unwrap(),
    )
    .unwrap();
    assert_eq!(near.warning.map(|x| x.input), Some("inner_radius"));
    // A correlation of 1 between the two radii makes the difference exact.
    let corr = [[1.0, 1.0], [1.0, 1.0]];
    let z = annular_hydraulic_diameter_propagate([0.05, 0.1], [0.001, 0.001], Some(&corr)).unwrap();
    assert!(z.output.std_dev <= 1e-12);
}
