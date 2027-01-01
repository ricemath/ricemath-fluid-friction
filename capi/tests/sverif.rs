//! Fresh independent inputs replayed through the C boundary with native core bits.
#[path = "../../tests/sverif/support.rs"]
mod support;
use ricemath_fluid_friction_capi::*;

macro_rules! replay {
    ($test:ident, $t:ty, $kind:literal, $index:tt, $with:ident, $propwith:ident,
     [$($name:literal => $plain:ident, $prop:ident, $arity:tt;)*]) => {
        #[test]
        fn $test() {
            let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
            let mut count = 0;
            for line in text.lines().skip(2).filter(|s| !s.starts_with('#')) {
                let f: Vec<_> = line.split('\t').collect();
                if f[1] != $kind { continue; }
                let (family, method) = f[0].split_once('@').unwrap_or((f[0], "clamond"));
                let uncertain = family.ends_with("_u");
                let name = family.strip_suffix("_u").unwrap_or(family);
                let x: Vec<$t> = if uncertain || name.contains("hydraulic") || name.contains("laminar_product") || name == "one_phase_dp" || name == "darcy_weisbach" {
                    support::numbers(f[2]).unwrap()
                } else {
                    [if name == "von_karman" { f[3] } else { f[2] }, f[3]].iter().map(|s| if *s == "-" { 1.0 } else { s.parse().unwrap() }).collect()
                };
                let (mut value, mut sd, mut note) = (-1.0, -1.0, -1);
                let mut gradient = vec![-1.0; x.len()];
                let status;
                if uncertain {
                    let deviations = support::numbers::<$t>(f[3]).unwrap();
                    // SAFETY: vectors and output slots have the count required by each selected function; optional correlation/detail are NULL.
                    status = unsafe {
                        macro_rules! call {
                            ($func:ident) => { $func(x.as_ptr(), deviations.as_ptr(), core::ptr::null(), &raw mut value, &raw mut sd, &raw mut note, gradient.as_mut_ptr(), core::ptr::null_mut()) };
                        }
                        match name {
                            "friction_factor_with" => $propwith(support::method(method).unwrap() as i32, x.as_ptr(), deviations.as_ptr(), core::ptr::null(), &raw mut value, &raw mut sd, &raw mut note, gradient.as_mut_ptr(), core::ptr::null_mut()),
                            $($name => call!($prop),)*
                            _ => panic!("missing C uncertain {name}"),
                        }
                    };
                    assert_eq!(status, 0, "{line}");
                    let (v, u, g) = support::uncertain(f[0], &x, &deviations).unwrap();
                    assert_eq!(value.to_bits(), v.to_bits(), "{line}");
                    assert_eq!(sd.to_bits(), u.to_bits(), "{line}");
                    assert_eq!(gradient.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), g.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "{line}");
                } else {
                    // Plain C exports must retain the native scalar bits.
                    let core = support::scalar(name, &x);
                    // SAFETY: inputs, deviations and all outputs have their documented lengths.
                    status = unsafe {
                        macro_rules! call {
                            ($func:ident, 1) => { $func(x[0], &raw mut value) };
                            ($func:ident, 2) => { $func(x[0], x[1], &raw mut value) };
                            ($func:ident, 5) => { $func(x[0], x[1], x[2], x[3], x[4], &raw mut value) };
                            ($func:ident, 6) => { $func(x[0], x[1], x[2], x[3], x[4], x[5], &raw mut value) };
                        }
                        match name {
                            "friction_factor_with" => $with(support::method(method).unwrap() as i32, x[0], x[1], &raw mut value),
                            $($name => call!($plain, $arity),)*
                            _ => {
                                if let Some(entry) = RE_ED_FUNCTIONS.iter().find(|v| v.0 == name) {
                                    (entry.$index)(x[0], x[1], &raw mut value)
                                } else if let Some(entry) = RE_FUNCTIONS.iter().find(|v| v.0 == name) {
                                    (entry.$index)(x[0], &raw mut value)
                                } else if let Some(entry) = ED_FUNCTIONS.iter().find(|v| v.0 == name) {
                                    (entry.$index)(x[0], &raw mut value)
                                } else { panic!("missing C scalar {name}") }
                            }
                        }
                    };
                    match core {
                        Ok(v) => { assert_eq!(status, 0, "{line}"); assert_eq!(value.to_bits(), v.to_bits(), "{line}"); }
                        Err(_) => assert_ne!(status, 0, "{line}"),
                    }
                }
                count += 1;
            }
            assert!(count > 300, "fresh replay count {count}");
        }
    };
}
replay!(fresh_f64, f64, "f64", 1, rm_friction_friction_factor_with, rm_friction_friction_factor_with_propagate, [
    "rectangular_laminar_product" => rm_friction_rectangular_laminar_product, rm_friction_rectangular_laminar_product_propagate, 1;
    "annular_laminar_product" => rm_friction_annular_laminar_product, rm_friction_annular_laminar_product_propagate, 1;
    "rectangular_hydraulic_diameter" => rm_friction_rectangular_hydraulic_diameter, rm_friction_rectangular_hydraulic_diameter_propagate, 2;
    "annular_hydraulic_diameter" => rm_friction_annular_hydraulic_diameter, rm_friction_annular_hydraulic_diameter_propagate, 2;
    "friction_factor" => rm_friction_friction_factor, rm_friction_friction_factor_propagate, 2;
    "darcy_weisbach" => rm_friction_darcy_weisbach, rm_friction_darcy_weisbach_propagate, 5;
    "one_phase_dp" => rm_friction_one_phase_dp, rm_friction_one_phase_dp_propagate, 6;
]);
replay!(fresh_f32, f32, "f32", 2, rm_friction_friction_factor_with_f32, rm_friction_friction_factor_with_propagate_f32, [
    "rectangular_laminar_product" => rm_friction_rectangular_laminar_product_f32, rm_friction_rectangular_laminar_product_propagate_f32, 1;
    "annular_laminar_product" => rm_friction_annular_laminar_product_f32, rm_friction_annular_laminar_product_propagate_f32, 1;
    "rectangular_hydraulic_diameter" => rm_friction_rectangular_hydraulic_diameter_f32, rm_friction_rectangular_hydraulic_diameter_propagate_f32, 2;
    "annular_hydraulic_diameter" => rm_friction_annular_hydraulic_diameter_f32, rm_friction_annular_hydraulic_diameter_propagate_f32, 2;
    "friction_factor" => rm_friction_friction_factor_f32, rm_friction_friction_factor_propagate_f32, 2;
    "darcy_weisbach" => rm_friction_darcy_weisbach_f32, rm_friction_darcy_weisbach_propagate_f32, 5;
    "one_phase_dp" => rm_friction_one_phase_dp_f32, rm_friction_one_phase_dp_propagate_f32, 6;
]);
