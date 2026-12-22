//! Independent laminar duct references, limits, geometry and invalid arguments.

use ricemath_fluid_friction::duct_laminar::{
    annular_hydraulic_diameter, annular_laminar_product, rectangular_hydraulic_diameter,
    rectangular_laminar_product,
};
use ricemath_fluid_friction::{Error, Float};

#[test]
// Given independently generated velocities, when both float APIs run, then products and
// diameters agree with the declared oracle tolerances (criterion 1).
fn reference_velocity_solutions() {
    let data = include_str!("data/duct_laminar.tsv");
    let rules = data
        .lines()
        .find_map(|line| line.strip_prefix("# O: "))
        .unwrap();
    let (f64_rule, f32_rule) = rules.split_once("; ").unwrap();
    let tolerance64 = coefficient(f64_rule) * f64::EPSILON;
    let tolerance32 = coefficient(f32_rule) * f64::from(f32::EPSILON);
    let tolerance_x = coefficient(
        data.lines()
            .find_map(|line| line.strip_prefix("# X: velocity quadrature, "))
            .unwrap(),
    );
    let mut count = 0;
    for line in data.lines() {
        if line.starts_with('#') || line.starts_with("function") {
            continue;
        }
        count += 1;
        let mut fields = line.split('\t');
        let name = fields.next().unwrap();
        let a: f64 = fields.next().unwrap().parse().unwrap();
        let b: f64 = fields.next().unwrap().parse().unwrap();
        let expected: f64 = fields.next().unwrap().parse().unwrap();
        let x: f64 = fields.next().unwrap().parse().unwrap();
        assert!(
            (x - expected).abs() <= tolerance_x * expected,
            "velocity cross-check {name}({a})"
        );
        let actual = evaluate(name, a, b);
        assert!(
            (actual - expected).abs() <= tolerance64 * expected,
            "{name}({a}, {b}): {actual} != {expected}"
        );
        let a32 = <f32 as Float>::from_f64(a);
        let b32 = <f32 as Float>::from_f64(b);
        // The generator includes exact f32 inputs, so this also exercises their oracle rows.
        if f64::from(a32).to_bits() == a.to_bits() && f64::from(b32).to_bits() == b.to_bits() {
            let actual32 = f64::from(evaluate(name, a32, b32));
            assert!((actual32 - expected).abs() <= tolerance32 * expected);
        }
    }
    assert!(count > 50, "oracle table must contain all four functions");
}

fn coefficient(rule: &str) -> f64 {
    rule.split_whitespace().next().unwrap().parse().unwrap()
}

fn evaluate<T: Float>(name: &str, a: T, b: T) -> T {
    match name {
        "rectangular_laminar_product" => rectangular_laminar_product(a),
        "annular_laminar_product" => annular_laminar_product(a),
        "rectangular_hydraulic_diameter" => rectangular_hydraulic_diameter(a, b),
        "annular_hydraulic_diameter" => annular_hydraulic_diameter(a, b),
        _ => panic!("unknown fixture function"),
    }
    .unwrap()
}

#[test]
fn parallel_plate_and_circular_limits() {
    assert_eq!(rectangular_laminar_product(0.0_f64), Ok(96.0));
    assert_eq!(annular_laminar_product(0.0_f64), Ok(64.0));
    let narrow = annular_laminar_product(f64::from_bits(1.0_f64.to_bits() - 1)).unwrap();
    assert!((narrow - 96.0).abs() <= f64::EPSILON * 96.0);
}

#[test]
fn invalid_inputs() {
    for bad in [-1.0, f64::NAN, f64::INFINITY, 1.01] {
        assert!(matches!(
            rectangular_laminar_product(bad),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            annular_laminar_product(bad),
            Err(Error::InvalidInput { .. })
        ));
    }
    assert!(annular_laminar_product(1.0_f64).is_err());
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(rectangular_hydraulic_diameter(bad, 1.0).is_err());
        assert!(rectangular_hydraulic_diameter(1.0, bad).is_err());
        assert!(annular_hydraulic_diameter(0.0, bad).is_err());
    }
    for bad in [-1.0, 1.0, 2.0, f64::NAN, f64::INFINITY] {
        assert!(annular_hydraulic_diameter(bad, 1.0).is_err());
    }
}

#[test]
fn geometry_properties() {
    assert_eq!(
        rectangular_hydraulic_diameter(f64::MAX, f64::MAX),
        Ok(f64::MAX)
    );
    assert!(annular_hydraulic_diameter(0.0, f64::MAX).is_err());
    for (a, b) in [(1.0, 2.0), (1e-200, 1e200), (3.0, 7.0)] {
        assert_eq!(
            rectangular_hydraulic_diameter(a, b),
            rectangular_hydraulic_diameter(b, a)
        );
        assert_eq!(
            annular_hydraulic_diameter(a, b),
            annular_hydraulic_diameter(a * 2.0, b * 2.0).map(|d| d / 2.0)
        );
    }
}
