#![expect(
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#![doc = "Edge-input contracts for every public friction and pressure function, in both float types."]

use core::panic::{RefUnwindSafe, UnwindSafe};
use ricemath_fluid_friction::*;
use std::panic::catch_unwind;

type Binary<T> = fn(T, T) -> Result<T, Error>;
type Unary<T> = fn(T) -> Result<T, Error>;

fn no_panic<R>(name: &str, f: impl FnOnce() -> R + UnwindSafe) -> R {
    catch_unwind(f).unwrap_or_else(|_| panic!("{name}: call panicked"))
}

fn binary<T: Float>() -> Vec<(&'static str, Binary<T>)> {
    macro_rules! functions {
        ($($f:ident),+ $(,)?) => { vec![$((stringify!($f), $f::<T>)),+] };
    }
    functions![
        colebrook,
        clamond,
        moody,
        alshul_1952,
        wood_1966,
        churchill_1973,
        eck_1973,
        jain_1976,
        swamee_jain_1976,
        churchill_1977,
        chen_1979,
        round_1980,
        shacham_1980,
        barr_1981,
        zigrang_sylvester_1,
        zigrang_sylvester_2,
        haaland,
        serghides_1,
        serghides_2,
        tsal_1989,
        manadilli_1997,
        romeo_2002,
        sonnad_goudar_2006,
        rao_kumar_2007,
        buzzelli_2008,
        avci_karagoz_2009,
        papaevangelo_2010,
        brkic_2011_1,
        brkic_2011_2,
        fang_2011,
        friction_factor,
    ]
}

fn unary<T: Float>() -> [(&'static str, Unary<T>); 3] {
    [
        ("laminar", laminar::<T>),
        ("blasius", blasius::<T>),
        (
            "prandtl_von_karman_nikuradse",
            prandtl_von_karman_nikuradse::<T>,
        ),
    ]
}

fn invalid<T: Float>(context: &str, result: Result<T, Error>, expected: &str) {
    assert!(
        matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected),
        "{context}: expected InvalidInput({expected}), got {result:?}"
    );
}

fn finite_or_no_value<T: Float>(context: &str, result: Result<T, Error>) {
    match result {
        Ok(v) => assert!(v.is_finite() && v > T::ZERO, "{context}: invalid Ok({v})"),
        Err(Error::NoValue { .. }) => {}
        other => panic!("{context}: expected positive finite Ok or NoValue, got {other:?}"),
    }
}

// These are input categories, not reference fixture values.
macro_rules! both {
    ($body:ident) => {{
        $body::<f64>([
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::from_bits(1),
            f64::MAX,
            -f64::MAX,
        ]);
        $body::<f32>([
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::from_bits(1),
            f32::MAX,
            -f32::MAX,
        ]);
    }};
}

fn re_cases<T: Float + RefUnwindSafe>(special: [T; 7]) {
    let ed = T::from_f64(1e-4);
    for re in special.into_iter().chain([T::from_f64(-1.0)]) {
        let check = |context: &str, result| {
            if !re.is_finite() || re <= T::ZERO {
                invalid(context, result, "re");
            } else {
                finite_or_no_value(context, result);
            }
        };
        for (name, f) in binary::<T>() {
            let context = format!("{name}(re={re:?}, ed={ed:?})");
            check(&context, no_panic(&context, || f(re, ed)));
        }
        for (name, f) in unary::<T>() {
            let context = format!("{name}(re={re:?})");
            check(&context, no_panic(&context, || f(re)));
        }
        for method in Method::ALL {
            let context = format!("friction_factor_with({method:?}, re={re:?}, ed={ed:?})");
            check(
                &context,
                no_panic(&context, || friction_factor_with(method, re, ed)),
            );
        }
    }
    assert!(matches!(
        no_panic("laminar(smallest subnormal)", || laminar(special[4])),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        no_panic("colebrook(re=smallest subnormal, ed=1e-4)", || colebrook(
            special[4], ed
        )),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn re_special_values() {
    both!(re_cases);
}

fn ed_cases<T: Float + RefUnwindSafe>(special: [T; 7]) {
    let re = T::from_f64(1e5);
    for ed in special.into_iter().chain([T::from_f64(-1.0), T::ZERO]) {
        let check = |context: &str, result, at_zero| {
            if !ed.is_finite() || ed < T::ZERO {
                invalid(context, result, "ed");
            } else {
                finite_or_no_value(context, result);
                if ed == T::ZERO {
                    assert_eq!(result, at_zero, "{context}: signed zero differs");
                }
            }
        };
        for (name, f) in binary::<T>() {
            let context = format!("{name}(re={re:?}, ed={ed:?})");
            check(
                &context,
                no_panic(&context, || f(re, ed)),
                no_panic(&format!("{name}(re={re:?}, ed=0)"), || f(re, T::ZERO)),
            );
        }
        for method in Method::ALL {
            let context = format!("friction_factor_with({method:?}, re={re:?}, ed={ed:?})");
            check(
                &context,
                no_panic(&context, || friction_factor_with(method, re, ed)),
                no_panic(&format!("{method:?}(re={re:?}, ed=0)"), || {
                    friction_factor_with(method, re, T::ZERO)
                }),
            );
        }
        let context = format!("von_karman(ed={ed:?})");
        check(
            &context,
            no_panic(&context, || von_karman(ed)),
            no_panic("von_karman(ed=0)", || von_karman(T::ZERO)),
        );
    }
    assert!(matches!(
        no_panic("von_karman(ed=0)", || von_karman(T::ZERO)),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn ed_special_values() {
    both!(ed_cases);
}

fn boundaries<T: Float + RefUnwindSafe>(neighbors: [T; 3]) {
    let ed = T::from_f64(1e-4);
    let direct = binary::<T>();
    for (i, re) in neighbors.into_iter().enumerate() {
        for method in Method::ALL {
            let context = format!("{method:?}, re={re:?}, ed={ed:?}");
            let expected = no_panic(&format!("direct {context}"), || {
                if i == 0 {
                    return laminar(re);
                }
                match method {
                    Method::Laminar => laminar(re),
                    Method::Blasius => blasius(re),
                    Method::PrandtlVonKarmanNikuradse => prandtl_von_karman_nikuradse(re),
                    Method::VonKarman => von_karman(ed),
                    _ => direct
                        .iter()
                        .find(|(name, _)| *name == method.name())
                        .unwrap()
                        .1(re, ed),
                }
            });
            let actual = no_panic(&context, || friction_factor_with(method, re, ed));
            assert_eq!(actual, expected, "{context}");
        }
        assert_eq!(
            no_panic(&format!("friction_factor re={re:?}"), || friction_factor(
                re, ed
            )),
            no_panic(&format!("default Clamond re={re:?}"), || {
                friction_factor_with(Method::Clamond, re, ed)
            })
        );
    }
    for re in [T::ONE, T::from_f64(1e15)] {
        for (name, f) in &direct {
            let context = format!("{name}(re={re:?}, ed={ed:?})");
            finite_or_no_value(&context, no_panic(&context, || f(re, ed)));
        }
        for (name, f) in unary::<T>() {
            let context = format!("{name}(re={re:?})");
            finite_or_no_value(&context, no_panic(&context, || f(re)));
        }
    }
    finite_or_no_value(
        "von_karman boundary",
        no_panic("von_karman(ed=1e-4)", || von_karman(ed)),
    );
}

#[test]
fn reynolds_boundaries() {
    let b = LAMINAR_TRANSITION_PIPE;
    boundaries([
        f64::from_bits(b.to_bits() - 1),
        b,
        f64::from_bits(b.to_bits() + 1),
    ]);
    let b = LAMINAR_TRANSITION_PIPE as f32;
    boundaries([
        f32::from_bits(b.to_bits() - 1),
        b,
        f32::from_bits(b.to_bits() + 1),
    ]);
}

fn pressure_cases<T: Float + RefUnwindSafe>(special: [T; 7]) {
    let dw = [0.02, 1.0, 0.1, 1000.0, 2.0].map(T::from_f64);
    let op = [10.0, 1000.0, 1e-5, 0.1, 1e-4, 1.0].map(T::from_f64);
    for (one_phase, names) in [
        (false, &["fd", "l", "d", "rho", "v"][..]),
        (true, &["m", "rho", "mu", "d", "roughness", "l"][..]),
    ] {
        for (index, name) in names.iter().enumerate() {
            for x in special.into_iter().chain([T::ZERO, T::from_f64(-1.0)]) {
                let mut args = if one_phase { op.to_vec() } else { dw.to_vec() };
                args[index] = x;
                let context = format!(
                    "{}({args:?}), {name}={x:?}",
                    if one_phase {
                        "one_phase_dp"
                    } else {
                        "darcy_weisbach"
                    }
                );
                let result = no_panic(&context, || {
                    if one_phase {
                        one_phase_dp(args[0], args[1], args[2], args[3], args[4], args[5])
                    } else {
                        darcy_weisbach(args[0], args[1], args[2], args[3], args[4])
                    }
                });
                let nonnegative = *name == "v" || *name == "roughness";
                if !x.is_finite() || x < T::ZERO || (!nonnegative && x == T::ZERO) {
                    invalid(&context, result, name);
                } else if one_phase && matches!(result, Err(Error::InvalidInput { .. })) {
                    // Finite outer inputs can produce an invalid derived re or ed.
                    if *name == "roughness" && x == special[5] {
                        invalid(&context, result, "ed");
                    } else {
                        assert!(
                            (x == special[4] && matches!(*name, "m" | "rho" | "mu" | "d"))
                                || (x == special[5] && matches!(*name, "m" | "d")),
                            "{context}: unexpected propagation {result:?}"
                        );
                        invalid(&context, result, "re");
                    }
                } else {
                    finite_or_no_value(&context, result);
                }
                if !one_phase && *name == "v" && x == T::ZERO {
                    assert!(matches!(result, Err(Error::NoValue { .. })), "{context}");
                }
            }
        }
    }
    let context = "one_phase_dp(roughness > d)";
    finite_or_no_value(
        context,
        no_panic(context, || {
            one_phase_dp(op[0], op[1], op[2], op[3], T::ONE, op[5])
        }),
    );
}

#[test]
fn pressure_special_values() {
    both!(pressure_cases);
}

fn extreme_grid<T: Float + RefUnwindSafe>(smallest: T, max: T) {
    // Logarithmic spacing stays representable in each type; include MAX explicitly.
    let low = if T::MANTISSA_DIGITS == 53 {
        -300.0
    } else {
        -44.0
    };
    let high = max.to_f64().log10();
    for i in 0..=128 {
        let re = if i == 128 {
            max
        } else {
            T::from_f64(10.0_f64.powf(low + (high - low) * f64::from(i) / 128.0))
        };
        assert!(re.is_finite() && re > T::ZERO);
        for j in 0..=64 {
            let ed = match j {
                0 => T::ZERO,
                1 => smallest,
                _ => T::from_f64(10.0_f64.powf(-12.0 + 15.0 * f64::from(j - 2) / 62.0)),
            };
            let context = format!("colebrook(re={re:?}, ed={ed:?})");
            finite_or_no_value(&context, no_panic(&context, || colebrook(re, ed)));
        }
    }
}

#[test]
fn colebrook_extremes() {
    extreme_grid(f64::from_bits(1), f64::MAX);
    extreme_grid(f32::from_bits(1), f32::MAX);
}
