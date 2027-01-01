//! Shared fresh-input parsing and native results for binding replay tests.
use ff::duct_laminar as dl;
use ff::uncertain::Measured;
use ricemath_fluid_friction::{self as ff, Error, Float, Method};

pub(crate) fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
pub(crate) fn method(name: &str) -> Method {
    Method::ALL.into_iter().find(|m| m.name() == name).unwrap()
}
pub(crate) fn scalar<T: Float>(name: &str, x: &[T]) -> Result<T, Error> {
    match name {
        "rectangular_laminar_product" => dl::rectangular_laminar_product(x[0]),
        "annular_laminar_product" => dl::annular_laminar_product(x[0]),
        "rectangular_hydraulic_diameter" => dl::rectangular_hydraulic_diameter(x[0], x[1]),
        "annular_hydraulic_diameter" => dl::annular_hydraulic_diameter(x[0], x[1]),
        "darcy_weisbach" => ff::darcy_weisbach(x[0], x[1], x[2], x[3], x[4]),
        "one_phase_dp" => ff::one_phase_dp(x[0], x[1], x[2], x[3], x[4], x[5]),
        "friction_factor" | "friction_factor_with" => ff::friction_factor(x[0], x[1]),
        "laminar" => ff::laminar(x[0]),
        "blasius" => ff::blasius(x[0]),
        "prandtl_von_karman_nikuradse" => ff::prandtl_von_karman_nikuradse(x[0]),
        "von_karman" => ff::von_karman(x[0]),
        _ => ff::friction_factor_with(method(name), x[0], x[1]),
    }
}
pub(crate) fn uncertain<T: Float>(name: &str, x: &[T], s: &[T]) -> (T, T, Vec<T>) {
    let (name, choice) = name.split_once('@').unwrap_or((name, "clamond"));
    let m = |i: usize| Measured::new(x[i], s[i]).unwrap();
    macro_rules! result {
        ($p:expr) => {{
            let p = $p.unwrap();
            (p.output.value, p.output.std_dev, p.gradient.to_vec())
        }};
    }
    match name {
        "rectangular_laminar_product_u" => result!(dl::rectangular_laminar_product_propagate(
            [x[0]],
            [s[0]],
            None
        )),
        "annular_laminar_product_u" => {
            result!(dl::annular_laminar_product_propagate([x[0]], [s[0]], None))
        }
        "rectangular_hydraulic_diameter_u" => result!(
            dl::rectangular_hydraulic_diameter_propagate([x[0], x[1]], [s[0], s[1]], None)
        ),
        "annular_hydraulic_diameter_u" => result!(dl::annular_hydraulic_diameter_propagate(
            [x[0], x[1]],
            [s[0], s[1]],
            None
        )),
        "friction_factor_u" | "friction_factor_with_u" => result!(
            ff::friction_factor_with_propagate(method(choice), [x[0], x[1]], [s[0], s[1]], None)
        ),
        "darcy_weisbach_u" => result!(ff::darcy_weisbach_propagate(
            [x[0], x[1], x[2], x[3], x[4]],
            [s[0], s[1], s[2], s[3], s[4]],
            None
        )),
        "one_phase_dp_u" => {
            // Exercise the measured-input boundary as well as the array form.
            let u = ff::one_phase_dp_u(m(0), m(1), m(2), m(3), m(4), m(5)).unwrap();
            let p = result!(ff::one_phase_dp_propagate(
                [x[0], x[1], x[2], x[3], x[4], x[5]],
                [s[0], s[1], s[2], s[3], s[4], s[5]],
                None
            ));
            assert_eq!(u.value, p.0);
            assert_eq!(u.std_dev, p.1);
            p
        }
        _ => panic!("unknown uncertain family {name}"),
    }
}
