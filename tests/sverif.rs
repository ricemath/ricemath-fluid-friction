//! Independent release verification and targeted public-contract checks.
mod common;
use ricemath_fluid_friction::{self as ff, Error, Float, Method};
fn direct<T: Float>(name: &str, re: T, ed: T) -> Result<T, Error> {
    macro_rules! pairs {
        ($($f:ident;)*) => { match name {
            $(stringify!($f) => ff::$f(re, ed),)*
            "friction_factor_with" => ff::friction_factor_with(Method::Clamond, re, ed),
            "laminar" => ff::laminar(re), "blasius" => ff::blasius(re),
            "prandtl_von_karman_nikuradse" => ff::prandtl_von_karman_nikuradse(re),
            "von_karman" => ff::von_karman(ed),
            _ => panic!("unknown fresh function {name}"),
        } };
    }
    pairs! {
        alshul_1952; avci_karagoz_2009; barr_1981; brkic_2011_1; brkic_2011_2;
        buzzelli_2008; chen_1979; churchill_1973; churchill_1977; clamond;
        colebrook; eck_1973; fang_2011; friction_factor; haaland;
        jain_1976; manadilli_1997; moody; papaevangelo_2010; rao_kumar_2007;
        romeo_2002; round_1980; serghides_1; serghides_2; shacham_1980;
        sonnad_goudar_2006; swamee_jain_1976; tsal_1989; wood_1966; zigrang_sylvester_1;
        zigrang_sylvester_2;
    }
}
fn contracts<T: Float>() {
    let t = T::from_f64;
    for method in Method::ALL {
        for re in [
            127.25, 2039.75, 2040.0, 2040.25, 2500.0, 3000.0, 3999.0, 4000.0, 73123.25,
        ] {
            let want = if re < 2040.0 {
                ff::laminar(t(re))
            } else {
                direct(method.name(), t(re), t(0.000_237))
            };
            assert_eq!(ff::friction_factor_with(method, t(re), t(0.000_237)), want);
        }
        for re in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            if method != Method::VonKarman {
                assert!(matches!(
                    direct(method.name(), t(re), t(0.000_237)),
                    Err(Error::InvalidInput { name: "re", .. })
                ));
            }
        }
        for ed in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for re in [127.25, 2040.0, 73123.25] {
                assert!(matches!(
                    ff::friction_factor_with(method, t(re), t(ed)),
                    Err(Error::InvalidInput { name: "ed", .. })
                ));
            }
        }
    }
    for re in [2040.0, 2500.0, 3000.0, 3999.0, 4000.0] {
        assert_eq!(
            ff::friction_factor(t(re), t(0.000_237)),
            ff::clamond(t(re), t(0.000_237))
        );
    }
    for re in [127.25, 73123.25, 987_654.5] {
        let y = ff::laminar(t(re)).unwrap().to_f64();
        assert!((y * t(re).to_f64() - 64.0).abs() <= 2.0 * T::EPSILON.to_f64() * 64.0);
    }
}
#[test]
fn public_contracts_both_types() {
    contracts::<f64>();
    contracts::<f32>();
}
fn fresh<T: Float>(kind: &str) {
    let fixtures = common::read_friction(common::friction_file::<T>());
    let text = std::fs::read_to_string("tests/sverif/generated/fresh_points.tsv").unwrap();
    let mut count = 0;
    for line in text.lines().skip(2) {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] != kind {
            continue;
        }
        let (result, k) = if f[2].contains(',') {
            let v: Vec<_> = f[2]
                .split(',')
                .map(|s| T::from_f64(s.parse().unwrap()))
                .collect();
            let y = if f[0] == "darcy_weisbach" {
                ff::darcy_weisbach(v[0], v[1], v[2], v[3], v[4])
            } else {
                ff::one_phase_dp(v[0], v[1], v[2], v[3], v[4], v[5])
            };
            (y, common::read_pressure::<T>()[0].k)
        } else {
            let re = f[2].parse::<f64>().unwrap_or(1.0);
            let ed = f[3].parse::<f64>().unwrap_or(0.0);
            let name = if f[0] == "friction_factor_with" {
                "friction_factor"
            } else {
                f[0]
            };
            let k = fixtures.iter().find(|r| r.function == name).unwrap().k;
            (direct(f[0], T::from_f64(re), T::from_f64(ed)), k)
        };
        if f[4] == "-" {
            assert!(
                matches!(result, Err(Error::NoValue { .. })),
                "{line}: {result:?}"
            );
            continue;
        }
        let o: f64 = f[4].parse().unwrap();
        let y = result.unwrap().to_f64();
        assert!(
            (y - o).abs() <= k * T::EPSILON.to_f64() * o.abs(),
            "{line}: actual={y:.17e}, k={k}"
        );
        if f[5] != "-" {
            let x: f64 = f[5].parse().unwrap();
            assert!((y - x).abs() <= k * T::EPSILON.to_f64() * x.abs() + (x - o).abs());
        }
        count += 1;
    }
    assert!(count >= 175);
}
#[test]
fn fresh_f64() {
    fresh::<f64>("f64");
}
#[test]
fn fresh_f32() {
    fresh::<f32>("f32");
}
fn below_limit<T: Float>(ed: T) {
    // Independent check: the residual of the Colebrook equation, in f64.
    let re = 1e5_f64;
    let result = ff::colebrook(T::from_f64(re), ed);
    let y = result.expect("finite root below the limit").to_f64();
    assert!(y.is_finite() && y > 0.0, "ed={:e}: {y}", ed.to_f64());
    let e = ed.to_f64();
    let lhs = 1.0 / y.sqrt();
    let limit = T::from_f64(3.7).to_f64();
    let u = (e - limit) / limit + 2.51 * lhs / re;
    let rhs = -2.0 * u.ln_1p() / core::f64::consts::LN_10;
    assert!((lhs - rhs).abs() <= 1e-2 * lhs, "ed={e:e}: {lhs} vs {rhs}");
}
#[test]
fn colebrook_below_domain_limit() {
    below_limit(f64::from_bits(3.7_f64.to_bits() - 1));
    below_limit(f64::from_bits(3.7_f64.to_bits() - 1000));
}
#[test]
fn colebrook_below_domain_limit_f32() {
    below_limit(f32::from_bits(3.7_f32.to_bits() - 1));
    below_limit(f32::from_bits(3.7_f32.to_bits() - 100));
}
fn pressure_properties<T: Float>() {
    let t = T::from_f64;
    let dp = |fd, l, d, rho, v| {
        ff::darcy_weisbach(t(fd), t(l), t(d), t(rho), t(v))
            .unwrap()
            .to_f64()
    };
    let base = dp(0.03125, 7.5, 0.125, 992.0, 1.25);
    for (got, ratio) in [
        (dp(0.03125, 15.0, 0.125, 992.0, 1.25), 2.0),
        (dp(0.03125, 7.5, 0.125, 992.0, 2.5), 4.0),
        (dp(0.0625, 7.5, 0.125, 992.0, 1.25), 2.0),
        (dp(0.03125, 7.5, 0.125, 1984.0, 1.25), 2.0),
        (dp(0.03125, 7.5, 0.25, 992.0, 1.25), 0.5),
    ] {
        assert!((got - base * ratio).abs() <= 2.0 * T::EPSILON.to_f64() * base * ratio);
    }
}
#[test]
fn pressure_scaling_both_types() {
    pressure_properties::<f64>();
    pressure_properties::<f32>();
}

#[test]
fn core_safety_contract() {
    // Given every core source, when inspected, then the prohibition is unconditional
    // and neither unsafe code nor a scoped exception can bypass it.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = std::fs::read_to_string(root.join("src/lib.rs")).unwrap();
    assert!(lib.lines().any(|line| line == "#![forbid(unsafe_code)]"));
    let mut pending = vec![root.join("src")];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let source = std::fs::read_to_string(&path).unwrap();
                let tokens: Vec<_> = source
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .collect();
                assert!(!tokens.contains(&"unsafe"), "{}", path.display());
                assert_eq!(
                    tokens.iter().filter(|&&t| t == "unsafe_code").count(),
                    usize::from(path == root.join("src/lib.rs")),
                    "scoped safety exception in {}",
                    path.display()
                );
            }
        }
    }
}
