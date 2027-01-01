//! Shared fresh-input parsing and native results for binding replay tests.
use ff::duct_laminar as dl;
use ff::uncertain::Measured;
use ricemath_fluid_friction::{self as ff, Error, Float, Method};

pub(crate) fn numbers<T: Float>(s: &str) -> Result<Vec<T>, core::num::ParseFloatError> {
    s.split(',').map(|v| v.parse().map(T::from_f64)).collect()
}
pub(crate) fn method(name: &str) -> Result<Method, Error> {
    Method::ALL
        .into_iter()
        .find(|m| m.name() == name)
        .ok_or(Error::InvalidInput {
            name: "method",
            reason: "unknown fresh method",
        })
}
pub(crate) fn scalar<T: Float>(name: &str, x: &[T]) -> Result<T, Error> {
    let a = |i| x.get(i).copied().unwrap_or(T::from_f64(f64::NAN));
    match name {
        "rectangular_laminar_product" => dl::rectangular_laminar_product(a(0)),
        "annular_laminar_product" => dl::annular_laminar_product(a(0)),
        "rectangular_hydraulic_diameter" => dl::rectangular_hydraulic_diameter(a(0), a(1)),
        "annular_hydraulic_diameter" => dl::annular_hydraulic_diameter(a(0), a(1)),
        "darcy_weisbach" => ff::darcy_weisbach(a(0), a(1), a(2), a(3), a(4)),
        "one_phase_dp" => ff::one_phase_dp(a(0), a(1), a(2), a(3), a(4), a(5)),
        "friction_factor" | "friction_factor_with" => ff::friction_factor(a(0), a(1)),
        "laminar" => ff::laminar(a(0)),
        "blasius" => ff::blasius(a(0)),
        "prandtl_von_karman_nikuradse" => ff::prandtl_von_karman_nikuradse(a(0)),
        "von_karman" => ff::von_karman(a(0)),
        _ => correlation(name, a(0), a(1)),
    }
}
pub(crate) fn uncertain<T: Float>(
    name: &str,
    x: &[T],
    s: &[T],
) -> Result<(T, T, Vec<T>), ff::uncertain::UncertainError> {
    let (name, choice) = name.split_once('@').unwrap_or((name, "clamond"));
    let a = |i| x.get(i).copied().unwrap_or(T::from_f64(f64::NAN));
    let b = |i| s.get(i).copied().unwrap_or(T::from_f64(f64::NAN));
    let m = |i: usize| Measured::new(a(i), b(i));
    macro_rules! result {
        ($p:expr) => {{
            let p = $p?;
            (p.output.value, p.output.std_dev, p.gradient.to_vec())
        }};
    }
    Ok(match name {
        "rectangular_laminar_product_u" => result!(dl::rectangular_laminar_product_propagate(
            [a(0)],
            [b(0)],
            None
        )),
        "annular_laminar_product_u" => {
            result!(dl::annular_laminar_product_propagate([a(0)], [b(0)], None))
        }
        "rectangular_hydraulic_diameter_u" => result!(
            dl::rectangular_hydraulic_diameter_propagate([a(0), a(1)], [b(0), b(1)], None)
        ),
        "annular_hydraulic_diameter_u" => result!(dl::annular_hydraulic_diameter_propagate(
            [a(0), a(1)],
            [b(0), b(1)],
            None
        )),
        "friction_factor_u" | "friction_factor_with_u" => result!(
            ff::friction_factor_with_propagate(method(choice)?, [a(0), a(1)], [b(0), b(1)], None)
        ),
        "darcy_weisbach_u" => result!(ff::darcy_weisbach_propagate(
            [a(0), a(1), a(2), a(3), a(4)],
            [b(0), b(1), b(2), b(3), b(4)],
            None
        )),
        "one_phase_dp_u" => {
            // Exercise the measured-input boundary as well as the array form.
            let u = ff::one_phase_dp_u(m(0)?, m(1)?, m(2)?, m(3)?, m(4)?, m(5)?)?;
            let p = result!(ff::one_phase_dp_propagate(
                [a(0), a(1), a(2), a(3), a(4), a(5)],
                [b(0), b(1), b(2), b(3), b(4), b(5)],
                None
            ));
            assert_eq!(u.value, p.0);
            assert_eq!(u.std_dev, p.1);
            p
        }
        _ => {
            return Err(Error::InvalidInput {
                name: "function",
                reason: "unknown fresh uncertain function",
            }
            .into());
        }
    })
}

fn correlation<T: Float>(name: &str, re: T, ed: T) -> Result<T, Error> {
    macro_rules! direct {
        ($($f:ident;)*) => { match name {
            $(stringify!($f) => ff::$f(re, ed),)*
            _ => Err(Error::InvalidInput { name: "function", reason: "unknown fresh function" }),
        } };
    }
    direct! {
        colebrook; clamond; moody; alshul_1952; wood_1966; churchill_1973; eck_1973;
        jain_1976; swamee_jain_1976; churchill_1977; chen_1979; round_1980;
        shacham_1980; barr_1981; zigrang_sylvester_1; zigrang_sylvester_2; haaland;
        serghides_1; serghides_2; tsal_1989; manadilli_1997; romeo_2002;
        sonnad_goudar_2006; rao_kumar_2007; buzzelli_2008; avci_karagoz_2009;
        papaevangelo_2010; brkic_2011_1; brkic_2011_2; fang_2011;
    }
}
