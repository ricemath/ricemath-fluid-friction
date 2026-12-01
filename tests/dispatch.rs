//! Dispatcher replay, method coverage, and input boundary checks for both float types.

#![expect(
    clippy::float_cmp_const,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_fluid_friction::dispatch::{
    LAMINAR_TRANSITION_PIPE, Method, friction_factor, friction_factor_with,
};
use ricemath_fluid_friction::{Error, Float, laminar, limits::clamond};

const SPECIAL: [Method; 6] = [
    Method::Laminar,
    Method::Colebrook,
    Method::Clamond,
    Method::Blasius,
    Method::PrandtlVonKarmanNikuradse,
    Method::VonKarman,
];

fn replay<T: Float>() {
    assert_eq!(
        common::replay::<T, _>("friction_factor", friction_factor).rows,
        27
    );
    for method in Method::ALL {
        if !SPECIAL.contains(&method) {
            let report = common::replay::<T, _>(method.name(), |re, ed| {
                friction_factor_with(method, re, ed)
            });
            assert_eq!(report.rows, 140, "{method:?}");
        }
    }
    let rows = common::read_friction(common::friction_file::<T>());
    for method in SPECIAL {
        let mut checked = 0;
        for row in rows.iter().filter(|r| r.function == method.name()) {
            let re = row.re.unwrap_or(1e5);
            if let Some(o) = row.o.filter(|_| re >= LAMINAR_TRANSITION_PIPE) {
                let y = friction_factor_with(
                    method,
                    T::from_f64(re),
                    T::from_f64(row.ed.unwrap_or(0.0)),
                )
                .unwrap()
                .to_f64();
                assert!(
                    (y - o).abs() <= row.k * T::EPSILON.to_f64() * o.abs(),
                    "{method:?}: {row:?}, got {y}"
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "{method:?}");
    }
}

#[test]
fn replays_f64() {
    replay::<f64>();
}

#[test]
fn replays_f32() {
    replay::<f32>();
}

#[test]
fn all_methods_have_distinct_fixture_names() {
    let rows = common::read_friction("friction.tsv");
    let names: std::collections::HashSet<_> = Method::ALL.map(Method::name).into_iter().collect();
    let methods: std::collections::HashSet<_> = Method::ALL.into_iter().collect();
    assert_eq!(names.len(), 34);
    assert_eq!(methods.len(), 34);
    for name in names {
        assert!(rows.iter().any(|r| r.function == name), "{name}");
    }
}

fn inputs_and_transition<T: Float>() {
    let t = T::from_f64;
    for method in Method::ALL {
        for re in [1000.0, LAMINAR_TRANSITION_PIPE - 1.0] {
            assert_eq!(friction_factor_with(method, t(re), t(1e-4)), laminar(t(re)));
            assert_eq!(friction_factor(t(re), t(1e-4)), laminar(t(re)));
        }
        for re in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                friction_factor_with(method, t(re), t(1e-4)),
                Err(Error::InvalidInput { name: "re", .. })
            ));
        }
        for re in [1000.0, LAMINAR_TRANSITION_PIPE] {
            for ed in [-1.0, f64::NAN, f64::INFINITY] {
                assert!(matches!(
                    friction_factor_with(method, t(re), t(ed)),
                    Err(Error::InvalidInput { name: "ed", .. })
                ));
                assert!(matches!(
                    friction_factor(t(re), t(ed)),
                    Err(Error::InvalidInput { name: "ed", .. })
                ));
            }
        }
    }
    for re in [LAMINAR_TRANSITION_PIPE, LAMINAR_TRANSITION_PIPE + 1.0, 1e5] {
        assert_eq!(friction_factor(t(re), t(1e-4)), clamond(t(re), t(1e-4)));
        assert_eq!(
            friction_factor_with(Method::Clamond, t(re), t(1e-4)),
            clamond(t(re), t(1e-4))
        );
        assert_eq!(
            friction_factor_with(Method::Laminar, t(re), t(1e-4)),
            laminar(t(re))
        );
    }
}

#[test]
fn validates_inputs_and_transition_for_both_types() {
    assert_eq!(LAMINAR_TRANSITION_PIPE, 2040.0);
    inputs_and_transition::<f64>();
    inputs_and_transition::<f32>();
}
