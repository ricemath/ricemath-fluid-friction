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
fn fresh_result<T: Float>(
    f: &[&str],
    line: &str,
    fixtures: &[common::Row],
) -> (Result<T, Error>, f64) {
    if f[2].contains(',') {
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
        assert!(
            !fixtures.iter().any(|r| r.function == name
                && r.re == (f[2] != "-").then_some(re)
                && r.ed == (f[3] != "-").then_some(ed)),
            "reused input: {line}"
        );
        let k = fixtures.iter().find(|r| r.function == name).unwrap().k;
        (direct(f[0], T::from_f64(re), T::from_f64(ed)), k)
    }
}
// Rows of the section "Scope added since 2026-12-07"; `scope_added` checks them.
const SCOPE_ADDED: [&str; 12] = [
    "rectangular_laminar_product",
    "annular_laminar_product",
    "rectangular_hydraulic_diameter",
    "annular_hydraulic_diameter",
    "rectangular_laminar_product_u",
    "annular_laminar_product_u",
    "rectangular_hydraulic_diameter_u",
    "annular_hydraulic_diameter_u",
    "darcy_weisbach_u",
    "friction_factor_u",
    "friction_factor_with_u",
    "one_phase_dp_u",
];
fn fresh<T: Float>(kind: &str) {
    let fixtures = common::read_friction(common::friction_file::<T>());
    let text = std::fs::read_to_string("tests/sverif/generated/fresh_points.tsv").unwrap();
    let mut inventory = std::collections::BTreeMap::<_, Vec<_>>::new();
    let pinned = text
        .lines()
        .next()
        .unwrap()
        .contains("fluids 7737f7051109d4de62cfccfc38af37a9214c3103");
    let mut x_counts = std::collections::BTreeMap::<&str, usize>::new();
    let mut count = 0;
    for line in text.lines().skip(2).filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] != kind || SCOPE_ADDED.contains(&f[0].split('@').next().unwrap()) {
            continue;
        }
        inventory
            .entry(f[0].to_owned())
            .or_default()
            .push((f[2].to_owned(), f[3].to_owned()));
        let (result, k) = fresh_result::<T>(&f, line, &fixtures);
        if f[4] != "-" && f[5] != "-" {
            *x_counts.entry(f[0]).or_default() += 1;
        }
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
    if pinned {
        assert_eq!(x_counts.len(), 38, "every API needs fresh O and X points");
    }
    assert!(count >= 175);
    assert_eq!(inventory.len(), 38);
    for (name, mut inputs) in inventory {
        assert_eq!(
            inputs.len(),
            if name.ends_with("dp") || name == "darcy_weisbach" {
                5
            } else {
                6
            },
            "{name}"
        );
        inputs.sort();
        inputs.dedup();
        assert_eq!(
            inputs.len(),
            if name.ends_with("dp") || name == "darcy_weisbach" {
                5
            } else {
                6
            },
            "{name}: distinct rounded inputs"
        );
    }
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

fn neighbor<T: Float>(v: f64, side: i64) -> f64 {
    if side == 0 {
        return v;
    }
    if T::MANTISSA_DIGITS == 53 {
        if v == 0.0 && side < 0 {
            -f64::from_bits(1)
        } else {
            f64::from_bits(v.to_bits().checked_add_signed(side).unwrap())
        }
    } else {
        let v = <f32 as Float>::from_f64(v);
        f64::from(if v == 0.0 && side < 0 {
            -f32::from_bits(1)
        } else {
            f32::from_bits(
                v.to_bits()
                    .checked_add_signed(i32::try_from(side).unwrap())
                    .unwrap(),
            )
        })
    }
}
fn boundaries<T: Float>(kind: &str) {
    let rows = common::read_friction(common::friction_file::<T>());
    let text = std::fs::read_to_string("tests/sverif/generated/boundaries.tsv").unwrap();
    let mut counts = std::collections::BTreeMap::new();
    for line in text
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
        .flat_map(|s| s.split(';'))
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] != kind {
            continue;
        }
        let re: f64 = f[2].parse().unwrap();
        let ed: f64 = f[3].parse().unwrap();
        let axis: usize = f[6].parse().unwrap();
        let bound: f64 = f[7].parse().unwrap();
        let side: i64 = f[8].parse().unwrap();
        assert_eq!(if axis < 2 { re } else { ed }, neighbor::<T>(bound, side));
        let result = direct(f[0], T::from_f64(re), T::from_f64(ed));
        let k = rows.iter().find(|r| r.function == f[0]).unwrap().k;
        if f[4] == "invalid" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: "ed", .. })),
                "{line}"
            );
        } else if f[4] == "-" || f[9] == "1" {
            assert!(matches!(result, Err(Error::NoValue { .. })), "{line}");
        } else {
            let o: f64 = f[4].parse().unwrap();
            let y = result.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            assert!(
                (y - o).abs() <= k * T::EPSILON.to_f64() * o.abs(),
                "{line}: {y}, k={k}"
            );
            if f[5] != "-" {
                let x: f64 = f[5].parse().unwrap();
                assert!((y - x).abs() <= k * T::EPSILON.to_f64() * x.abs() + (x - o).abs());
            }
        }
        counts
            .entry((f[0], axis))
            .or_insert_with(std::collections::BTreeSet::new)
            .insert(side);
    }
    assert_eq!(counts.len(), 75);
    assert!(
        counts
            .values()
            .all(|s| *s == std::collections::BTreeSet::from([-1, 0, 1]))
    );
    for side in [-1, 0, 1] {
        let re = T::from_f64(neighbor::<T>(2040.0, side));
        let ed = T::from_f64(0.000_237);
        for method in Method::ALL {
            let want = if side < 0 {
                ff::laminar(re)
            } else {
                direct(method.name(), re, ed)
            };
            assert_eq!(ff::friction_factor_with(method, re, ed), want);
        }
    }
    tsal_equality::<T>();
}
fn tsal_equality<T: Float>() {
    let t = T::from_f64;
    let ed = t(0.000_237);
    let threshold = t(0.018);
    let center = t(68.0 / ((0.018_f64 / 0.11).powi(4) - ed.to_f64())).to_f64();
    let mut branches = [false; 3];
    for offset in -32..=32 {
        let mut re = center;
        for _ in 0..i32::abs(offset) {
            re = neighbor::<T>(re, i64::from(offset.signum()));
        }
        let re = t(re);
        // Evaluate the spec's branch argument independently of the public API.
        let a = t(0.11) * (t(68.0) / re + ed).powf(t(0.25));
        let index = if a < threshold {
            0
        } else if a > threshold {
            2
        } else {
            1
        };
        branches[index] = true;
        let expected = if index == 0 {
            t(0.0028) + t(0.85) * a
        } else {
            a
        };
        assert_eq!(ff::tsal_1989(re, ed).unwrap(), expected);
    }
    assert_eq!(branches, [true; 3]);
}
fn extreme_input<T: Float>(label: &str) -> f64 {
    match (T::MANTISSA_DIGITS, label) {
        (53, "maximum") => f64::MAX,
        (24, "maximum") => f64::from(f32::MAX),
        (53, "subnormal") => f64::from_bits(f64::MIN_POSITIVE.to_bits() - 1),
        (24, "subnormal") => f64::from(f32::from_bits(f32::MIN_POSITIVE.to_bits() - 1)),
        _ => panic!("unknown extreme input {label}"),
    }
}
fn extremes<T: Float>(kind: &str) {
    let text = std::fs::read_to_string("tests/sverif/generated/fresh_points.tsv").unwrap();
    let fixtures = common::read_friction(common::friction_file::<T>());
    let mut counts = std::collections::BTreeMap::new();
    for line in text
        .lines()
        .filter(|s| s.starts_with("# extreme\t"))
        .flat_map(|s| s.split(';'))
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[2] != kind {
            continue;
        }
        let re = f[3].parse::<f64>().unwrap();
        let ed = f[4].parse::<f64>().unwrap();
        assert_eq!(if f[6] == "re" { re } else { ed }, extreme_input::<T>(f[7]));
        let result = direct(f[1], T::from_f64(re), T::from_f64(ed));
        let o = f[5].parse::<f64>().unwrap_or(f64::NAN);
        let k = fixtures
            .iter()
            .find(|r| r.function == f[1])
            .unwrap()
            .k
            .max(f[9].parse::<f64>().unwrap());
        if matches!(result, Err(Error::NoValue { .. })) {
            assert!(
                f[8] == "-" || !T::from_f64(o).is_finite(),
                "{line}: unexpected NoValue"
            );
        } else if f[8] != "-" && o.is_finite() && o > 0.0 && T::from_f64(o).is_finite() {
            let y = result.unwrap_or_else(|e| panic!("{line}: {e}")).to_f64();
            assert!(
                (y - o).abs() <= k * T::EPSILON.to_f64() * o.abs(),
                "{line}: {y}"
            );
        } else {
            // Missing real or floating reference: do not claim route O agreement.
            if let Ok(y) = result {
                assert!(y.is_finite() && y > T::ZERO, "{line}: {y}");
            } else {
                assert!(
                    matches!(result, Err(Error::NoValue { .. })),
                    "{line}: {result:?}"
                );
            }
        }
        *counts.entry(f[1]).or_insert(0) += 1;
    }
    assert_eq!(counts.len(), 35);
    for (name, count) in counts {
        assert_eq!(
            count,
            if matches!(
                name,
                "laminar" | "blasius" | "prandtl_von_karman_nikuradse" | "von_karman"
            ) {
                2
            } else {
                4
            },
            "{name}"
        );
    }
}
#[test]
fn boundary_matrix() {
    extremes::<f64>("f64");
    extremes::<f32>("f32");
    boundaries::<f64>("f64");
    boundaries::<f32>("f32");
}
fn derived<T: Float>(kind: &str) {
    let colebrook_k = common::read_friction(common::friction_file::<T>())
        .into_iter()
        .find(|r| r.function == "colebrook")
        .unwrap()
        .k;
    let text = std::fs::read_to_string("tests/sverif/generated/derivations.tsv").unwrap();
    let mut previous = std::collections::BTreeMap::<_, (f64, f64, f64)>::new();
    let mut counts = std::collections::BTreeMap::new();
    for line in text
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
        .flat_map(|s| s.split(';'))
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] != kind {
            continue;
        }
        let v: Vec<f64> = f[2..].iter().map(|s| s.parse().unwrap()).collect();
        let y = direct(f[0], T::from_f64(v[0]), T::from_f64(v[1]))
            .unwrap()
            .to_f64();
        let c = ff::colebrook(T::from_f64(v[0]), T::from_f64(v[1]))
            .unwrap()
            .to_f64();
        let (o, oracle_c, k, band) = (v[2], v[3], v[4], v[5]);
        let eps = T::EPSILON.to_f64();
        assert!((y - o).abs() <= k * eps * o, "{line}: {y}");
        assert!((c - oracle_c).abs() <= colebrook_k * eps * oracle_c);
        let combined = k * eps * o + colebrook_k * eps * oracle_c;
        assert!((y - c).abs() <= band * oracle_c + combined, "{line}");
        if let Some((old_o, old_y, old_k)) = previous.insert(f[0], (o, y, k)) {
            if o < old_o {
                assert!(
                    y <= old_y + eps * (k * o + old_k * old_o),
                    "{line}: monotonicity"
                );
            }
        }
        *counts.entry(f[0]).or_insert(0) += 1;
    }
    assert_eq!(counts.len(), 31);
    assert!(
        counts
            .iter()
            .all(|(&name, &n)| n == if name == "colebrook" { 2 } else { 3 })
    );
}
#[test]
fn independent_routes() {
    fresh::<f64>("f64");
    fresh::<f32>("f32");
    derived::<f64>("f64");
    derived::<f32>("f32");
}

// Given every spec citation, when checked, direct reads have a locator; unread
// references carry the not-read marker. First-principles duct derivations use missing.
const NOT_READ: &str = "not read: no locator";

#[test]
fn specification_contracts() {
    let mut checked = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yaml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<_> = text.lines().map(str::trim).collect();
        for (i, line) in lines.iter().enumerate() {
            let Some(loc) = line.strip_prefix("locator:") else {
                continue;
            };
            let loc = loc.trim().trim_matches('"');
            let read = lines[i + 1].strip_prefix("read:").map(str::trim);
            assert!(!loc.is_empty(), "{}: empty locator", path.display());
            assert!(
                matches!(read, Some("direct" | "via" | "none")),
                "{}: bad read value",
                path.display()
            );
            assert!(
                !loc.eq_ignore_ascii_case("missing"),
                "{}: bare locator `missing`; write a read locator or `{NOT_READ}`",
                path.display()
            );
            if read == Some("direct") {
                assert_ne!(loc, NOT_READ, "{}: read locator needed", path.display());
            } else {
                assert_eq!(loc, NOT_READ, "{}: not-read marker needed", path.display());
            }
            checked += 1;
        }
    }
    assert!(checked > 0);
}

// F7 (D3.8): given every generated largest-subnormal input, when the direct function runs, then
// NoValue is accepted, and a finite result needs a finite positive O and agrees with it within route
// k, even where the floating reference has no value.
fn strict_extremes<T: Float>(kind: &str) -> Vec<String> {
    let text = std::fs::read_to_string("tests/sverif/generated/fresh_points.tsv").unwrap();
    let fixtures = common::read_friction(common::friction_file::<T>());
    let mut bad = Vec::new();
    for line in text
        .lines()
        .filter(|s| s.starts_with("# extreme\t"))
        .flat_map(|s| s.split(';'))
    {
        let f: Vec<_> = line.split('\t').collect();
        let o = f[5].parse::<f64>().unwrap_or(f64::NAN);
        if f[2] != kind || f[7] != "subnormal" {
            continue;
        }
        let (re, ed) = (f[3].parse::<f64>().unwrap(), f[4].parse::<f64>().unwrap());
        let k = fixtures.iter().find(|r| r.function == f[1]).unwrap().k;
        let k = k.max(f[9].parse::<f64>().unwrap());
        let ok = direct(f[1], T::from_f64(re), T::from_f64(ed)).map_or(true, |y| {
            o.is_finite() && o > 0.0 && (y.to_f64() - o).abs() <= k * T::EPSILON.to_f64() * o
        });
        if !ok {
            bad.push(format!("{kind} {} re={re:e} ed={ed:e}", f[1]));
        }
    }
    bad
}
#[test]
fn strict_extreme_agreement() {
    let mut bad = strict_extremes::<f64>("f64");
    bad.extend(strict_extremes::<f32>("f32"));
    assert!(bad.is_empty(), "{bad:#?}");
}

// ---- Scope added since 2026-12-07 ----
use ricemath_fluid_friction::duct_laminar as dl;
use ricemath_fluid_friction::uncertain::Measured;
fn nums<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
fn close(label: &str, got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs().max(f64::MIN_POSITIVE),
        "{label}: got {got:e}, want {want:e}"
    );
}
fn plain_value<T: Float>(name: &str, x: &[T]) -> Result<T, Error> {
    match name {
        "rectangular_laminar_product" => dl::rectangular_laminar_product(x[0]),
        "annular_laminar_product" => dl::annular_laminar_product(x[0]),
        "rectangular_hydraulic_diameter" => dl::rectangular_hydraulic_diameter(x[0], x[1]),
        _ => dl::annular_hydraulic_diameter(x[0], x[1]),
    }
}
// Returns (value, std_dev, gradient) of the `_u` and `_propagate` forms; the `_u` bits must equal.
fn unc<T: Float>(name: &str, x: &[T], s: &[T]) -> (T, T, Vec<T>) {
    let (name, method) = name.split_once('@').map_or((name, None), |(n, m)| {
        (
            n,
            Some(Method::ALL.into_iter().find(|v| v.name() == m).unwrap()),
        )
    });
    let m = |i: usize| Measured::new(x[i], s[i]).unwrap();
    macro_rules! both {
        ($u:expr, $p:expr) => {{
            let u = $u.unwrap();
            let p = $p.unwrap();
            assert_eq!(
                u.value.to_f64().to_bits(),
                p.output.value.to_f64().to_bits(),
                "{name}"
            );
            assert_eq!(
                u.std_dev.to_f64().to_bits(),
                p.output.std_dev.to_f64().to_bits(),
                "{name}"
            );
            (p.output.value, p.output.std_dev, p.gradient.to_vec())
        }};
    }
    let a1 = |i: usize| [x[i]];
    let s1 = |i: usize| [s[i]];
    match name {
        "rectangular_laminar_product_u" => both!(
            dl::rectangular_laminar_product_u(m(0)),
            dl::rectangular_laminar_product_propagate(a1(0), s1(0), None)
        ),
        "annular_laminar_product_u" => both!(
            dl::annular_laminar_product_u(m(0)),
            dl::annular_laminar_product_propagate(a1(0), s1(0), None)
        ),
        "rectangular_hydraulic_diameter_u" => both!(
            dl::rectangular_hydraulic_diameter_u(m(0), m(1)),
            dl::rectangular_hydraulic_diameter_propagate([x[0], x[1]], [s[0], s[1]], None)
        ),
        "annular_hydraulic_diameter_u" => both!(
            dl::annular_hydraulic_diameter_u(m(0), m(1)),
            dl::annular_hydraulic_diameter_propagate([x[0], x[1]], [s[0], s[1]], None)
        ),
        "darcy_weisbach_u" => both!(
            ff::darcy_weisbach_u(m(0), m(1), m(2), m(3), m(4)),
            ff::darcy_weisbach_propagate(
                [x[0], x[1], x[2], x[3], x[4]],
                [s[0], s[1], s[2], s[3], s[4]],
                None
            )
        ),
        "friction_factor_u" => both!(
            ff::friction_factor_u(m(0), m(1)),
            ff::friction_factor_propagate([x[0], x[1]], [s[0], s[1]], None)
        ),
        "friction_factor_with_u" => both!(
            ff::friction_factor_with_u(method.unwrap(), m(0), m(1)),
            ff::friction_factor_with_propagate(method.unwrap(), [x[0], x[1]], [s[0], s[1]], None)
        ),
        "one_phase_dp_u" => both!(
            ff::one_phase_dp_u(m(0), m(1), m(2), m(3), m(4), m(5)),
            ff::one_phase_dp_propagate(
                [x[0], x[1], x[2], x[3], x[4], x[5]],
                [s[0], s[1], s[2], s[3], s[4], s[5]],
                None
            )
        ),
        _ => panic!("unknown {name}"),
    }
}
fn scope_added<T: Float>(kind: &str) {
    let text = std::fs::read_to_string("tests/sverif/generated/fresh_points.tsv").unwrap();
    let eps = T::EPSILON.to_f64();
    let (vtol, gtol) = if kind == "f32" {
        (4.0 * eps, 1e-5)
    } else {
        (64.0 * eps, 1e-9)
    };
    let rules = common::read_friction(common::friction_file::<T>());
    let pressure_k = common::read_pressure::<T>()[0].k;
    let mut methods = std::collections::BTreeMap::<_, usize>::new();
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] != kind || !SCOPE_ADDED.contains(&f[0].split('@').next().unwrap()) {
            continue;
        }
        seen.insert(f[0].split('@').next().unwrap().to_owned());
        if let Some((_, method)) = f[0].split_once('@') {
            *methods.entry(method.to_owned()).or_default() += 1;
        }
        let x = nums::<T>(f[2]);
        if f[0].split('@').next().unwrap().ends_with("_u") {
            let o: Vec<f64> = f[4].split(',').map(|v| v.parse().unwrap()).collect();
            let (v, sd, g) = unc(f[0], &x, &nums::<T>(f[3]));
            let value_tol = match f[0].split_once('@') {
                Some((_, method)) => rules.iter().find(|r| r.function == method).unwrap().k * eps,
                None if f[0] == "one_phase_dp_u" || f[0] == "darcy_weisbach_u" => pressure_k * eps,
                _ => vtol,
            };
            close(&format!("{line} value"), v.to_f64(), o[0], value_tol);
            close(&format!("{line} std_dev"), sd.to_f64(), o[1], gtol);
            for (i, gi) in g.iter().enumerate() {
                close(&format!("{line} gradient {i}"), gi.to_f64(), o[2 + i], gtol);
            }
        } else {
            let o: f64 = f[4].parse().unwrap();
            close(line, plain_value(f[0], &x).unwrap().to_f64(), o, vtol);
        }
    }
    assert_eq!(methods.len(), Method::ALL.len());
    assert!(methods.values().all(|n| *n >= 2));
    assert_eq!(seen.len(), SCOPE_ADDED.len(), "{seen:?}");
}
#[test]
fn scope_added_fresh_points() {
    scope_added::<f64>("f64");
    scope_added::<f32>("f32");
}
fn eps_of<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}
fn scope_edges<T: Float>() {
    let t = T::from_f64;
    // D3: range ends and invalid inputs of the product and hydraulic-diameter functions.
    assert_eq!(
        dl::rectangular_laminar_product(t(0.0)).unwrap().to_f64(),
        96.0
    );
    close(
        "a=1",
        dl::rectangular_laminar_product(t(1.0)).unwrap().to_f64(),
        56.908,
        1e-4,
    );
    assert_eq!(dl::annular_laminar_product(t(0.0)).unwrap().to_f64(), 64.0);
    for bad in [-1.0, 1.001, f64::NAN, f64::INFINITY] {
        assert!(
            dl::rectangular_laminar_product(t(bad)).is_err(),
            "rect {bad}"
        );
    }
    for bad in [-1.0, 1.0, 2.0, f64::NAN, f64::INFINITY] {
        assert!(
            dl::annular_laminar_product(t(bad)).is_err(),
            "annulus {bad}"
        );
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(
            dl::rectangular_hydraulic_diameter(t(bad), t(1.0)).is_err(),
            "w {bad}"
        );
        assert!(
            dl::rectangular_hydraulic_diameter(t(1.0), t(bad)).is_err(),
            "h {bad}"
        );
        assert!(
            dl::annular_hydraulic_diameter(t(0.5), t(bad)).is_err(),
            "ro {bad}"
        );
    }
    assert!(dl::annular_hydraulic_diameter(t(-1.0), t(1.0)).is_err());
    assert!(dl::annular_hydraulic_diameter(t(1.0), t(1.0)).is_err());
    assert_eq!(
        dl::annular_hydraulic_diameter(t(0.0), t(0.5))
            .unwrap()
            .to_f64(),
        1.0
    );
}
fn scope_props<T: Float>() {
    let t = T::from_f64;
    // D4: symmetry, monotone continuity across the annulus seam (k = 1/3), bounds.
    let (w, h) = (t(0.3137), t(1.7131));
    assert_eq!(
        dl::rectangular_hydraulic_diameter(w, h)
            .unwrap()
            .to_f64()
            .to_bits(),
        dl::rectangular_hydraulic_diameter(h, w)
            .unwrap()
            .to_f64()
            .to_bits()
    );
    let (lo, hi) = (t(0.33329), t(0.33337));
    let (p, q) = (
        dl::annular_laminar_product(lo).unwrap(),
        dl::annular_laminar_product(hi).unwrap(),
    );
    assert!(
        p < q && (q.to_f64() - p.to_f64()) < 1e-3,
        "seam {p:?} {q:?}"
    );
    let mut last = 0.0;
    for i in 0..=20 {
        let r = dl::rectangular_laminar_product(t(f64::from(i) / 20.0))
            .unwrap()
            .to_f64();
        assert!(
            r > 0.0 && r <= 96.0 && (i == 0 || r < last),
            "monotone at {i}"
        );
        last = r;
    }
    // D3: subnormal and largest finite inputs give a finite value or an error, never NaN.
    let big = if eps_of::<T>() > 1e-10 {
        f64::from(f32::MAX)
    } else {
        f64::MAX
    };
    let tiny = if eps_of::<T>() > 1e-10 { 1e-40 } else { 5e-324 };
    for v in [t(tiny), t(1.0), t(big)] {
        for r in [
            dl::rectangular_hydraulic_diameter(v, v),
            dl::annular_hydraulic_diameter(t(0.0), v),
        ] {
            assert!(r.map_or(true, |y| y.to_f64().is_finite()), "{v:?}");
        }
    }
}
fn scope_measured<T: Float>() {
    let t = T::from_f64;
    // D5/D4: Measured accessors and invalid deviations.
    let m = Measured::new(t(2.5), t(0.25)).unwrap();
    assert_eq!((m.value().to_f64(), m.std_dev().to_f64()), (2.5, 0.25));
    assert_eq!(Measured::exact(t(2.5)).std_dev().to_f64(), 0.0);
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(
            matches!(
                Measured::new(t(1.0), t(bad)),
                Err(num_core::measured::UncertainError::BadStdDev { .. })
            ),
            "{bad}"
        );
    }
    // Zero deviations give a zero standard deviation and the plain value bits.
    let x = [t(0.2713), t(0.5)];
    let (v, sd, _) = unc("rectangular_hydraulic_diameter_u", &x, &[t(0.0), t(0.0)]);
    assert_eq!(sd.to_f64(), 0.0);
    assert_eq!(
        v.to_f64().to_bits(),
        dl::rectangular_hydraulic_diameter(x[0], x[1])
            .unwrap()
            .to_f64()
            .to_bits()
    );
    // Invalid nominal input is an error of the uncertain form too.
    assert!(dl::annular_laminar_product_u(Measured::exact(t(1.0))).is_err());
    assert!(
        ff::darcy_weisbach_u(
            Measured::exact(t(0.02)),
            Measured::exact(t(1.0)),
            Measured::exact(t(0.0)),
            Measured::exact(t(1000.0)),
            Measured::exact(t(1.0))
        )
        .is_err()
    );
}
#[test]
fn scope_added_edges_and_properties() {
    scope_edges::<f64>();
    scope_edges::<f32>();
    scope_props::<f64>();
    scope_props::<f32>();
    scope_measured::<f64>();
    scope_measured::<f32>();
}
// F3 / D6.4: each listed public function has an f32 statement in its `///` block.
fn doc_block(src: &str, name: &str) -> String {
    let head = format!("pub fn {name}<");
    let at = src
        .find(&head)
        .unwrap_or_else(|| panic!("{name} not found"));
    let mut lines: Vec<&str> = src[..at].lines().collect();
    lines.pop();
    let mut doc = Vec::new();
    while let Some(l) = lines.pop() {
        if !l.trim_start().starts_with("///") && !l.trim_start().starts_with("#[") {
            break;
        }
        doc.push(l);
    }
    doc.join("\n")
}
fn undocumented_f32() -> Vec<String> {
    let list = [
        ("colebrook", "colebrook"),
        ("dispatch", "friction_factor"),
        ("limits", "moody"),
        ("explicit_1947_1973", "wood_1966"),
        ("explicit_1947_1973", "eck_1973"),
        ("explicit_1976_1980", "jain_1976"),
        ("explicit_1976_1980", "swamee_jain_1976"),
        ("explicit_1976_1980", "churchill_1977"),
        ("explicit_1976_1980", "chen_1979"),
        ("explicit_1976_1980", "round_1980"),
        ("laminar", "laminar"),
        ("limits", "clamond"),
        ("limits", "prandtl_von_karman_nikuradse"),
        ("limits", "von_karman"),
        ("pressure", "darcy_weisbach"),
        ("pressure", "one_phase_dp"),
        ("limits", "blasius"),
    ];
    let mut bad = Vec::new();
    for (module, name) in list {
        let path = format!("src/{module}.rs");
        let src = std::fs::read_to_string(&path).unwrap();
        let doc = if src.contains(&format!("pub fn {name}<")) {
            doc_block(&src, name)
        } else {
            // the function lives in another module; search all of src/
            let mut found = String::new();
            for e in std::fs::read_dir("src").unwrap() {
                let p = e.unwrap().path();
                if p.extension().is_some_and(|x| x == "rs") {
                    let s = std::fs::read_to_string(&p).unwrap();
                    if s.contains(&format!("pub fn {name}<")) {
                        found = doc_block(&s, name);
                    }
                }
            }
            found
        };
        if !doc.contains("f32") {
            bad.push(name.to_owned());
        }
    }
    bad
}
#[test]
fn f32_accuracy_documented() {
    assert_eq!(undocumented_f32(), Vec::<String>::new());
}
// F7: two more subnormal inputs of the same kind as the closed finding.
#[test]
fn brkic_subnormal_other_inputs() {
    for re in [1e-310_f64, 4.9e-324, 1e-315] {
        let r = ff::brkic_2011_1(re, 2.37e-4);
        assert!(
            matches!(r, Err(Error::NoValue { .. })) || r.is_ok_and(f64::is_finite),
            "{re:e}"
        );
    }
    for re in [1e-40_f32, 1.4e-45, 5e-39] {
        let r = ff::brkic_2011_1(re, 2.37e-4);
        assert!(
            matches!(r, Err(Error::NoValue { .. })) || r.is_ok_and(f32::is_finite),
            "{re:e}"
        );
    }
}
// F8 / D6.8: each new duct function documents f32 rounding and accuracy.
#[test]
fn duct_f32_documented() {
    let src = std::fs::read_to_string("src/duct_laminar.rs").unwrap();
    let bad: Vec<_> = [
        "rectangular_laminar_product",
        "annular_laminar_product",
        "rectangular_hydraulic_diameter",
        "annular_hydraulic_diameter",
        "rectangular_hydraulic_diameter_u",
        "rectangular_hydraulic_diameter_propagate",
        "annular_hydraulic_diameter_u",
        "annular_hydraulic_diameter_propagate",
    ]
    .into_iter()
    .filter(|n| !doc_block(&src, n).contains("f32"))
    .collect();
    assert!(bad.is_empty(), "{bad:?}");
}
// F9 / D6.9: no duct spec cites a locator that is the bare word missing.
#[test]
fn duct_spec_locators() {
    let mut bad = Vec::new();
    for e in std::fs::read_dir("spec").unwrap() {
        let p = e.unwrap().path();
        let t = std::fs::read_to_string(&p).unwrap();
        if t.lines().any(|l| l.trim() == "locator: missing") {
            bad.push(p.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
// F10 / D5.13: the crate documentation must not say bindings are deferred while the C header declares them.
#[test]
fn duct_binding_statement_true() {
    let lib = std::fs::read_to_string("src/lib.rs").unwrap();
    // The crate package has no capi folder; then there is no header to check.
    let Ok(header) = std::fs::read_to_string("capi/include/ricemath_fluid_friction.h") else {
        return;
    };
    assert!(
        !(lib.contains("bindings for them are deferred")
            && header.contains("rm_friction_rectangular_laminar_product")),
        "src/lib.rs:10 says deferred; the C header declares the duct functions"
    );
}

// D2.12, D3.7, D3.12 and D4.3-D4.6: independently generated endpoints and limits.
fn fresh_limits<T: Float>(kind: &str) {
    let rules = common::read_friction(common::friction_file::<T>());
    let text = include_str!("sverif/generated/properties.tsv");
    let eps = T::EPSILON.to_f64();
    let k = |name: &str| rules.iter().find(|r| r.function == name).unwrap().k;
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines().skip(2) {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] != kind {
            continue;
        }
        let re = T::from_f64(f[2].parse().unwrap());
        let ed = T::from_f64(f[3].parse().unwrap());
        let result = direct(f[0], re, ed);
        seen.insert(f[0]);
        if f[4] == "-" {
            assert!(
                matches!(result, Err(Error::NoValue { .. })),
                "{line}: {result:?}"
            );
            continue;
        }
        let o: f64 = f[4].parse().unwrap();
        let y = result.unwrap().to_f64();
        assert!((y - o).abs() <= k(f[0]) * eps * o, "{line}: {y}");
        if f[0] != "colebrook" {
            continue;
        }
        let root = 1.0 / libm::sqrt(y);
        let residual = root + 2.0 * libm::log10(ed.to_f64() / 3.7 + 2.51 * root / re.to_f64());
        assert!(
            residual.abs() <= 2.0 * k("colebrook") * eps * root,
            "{line}: residual {residual}"
        );
        let clam = ff::clamond(re, ed).unwrap().to_f64();
        assert!(
            (clam - y).abs() <= eps * (k("clamond") * clam + k("colebrook") * y),
            "{line}: Clamond"
        );
        if ed == T::from_f64(0.0) {
            let smooth = ff::prandtl_von_karman_nikuradse(re).unwrap().to_f64();
            assert!(
                (y - smooth).abs()
                    <= eps * (k("colebrook") * y + k("prandtl_von_karman_nikuradse") * smooth)
            );
        } else if re.to_f64() > 1e12 && ed.to_f64() >= 0.0002 {
            let rough = ff::von_karman(ed).unwrap().to_f64();
            // At these independently checked points the viscous term is below 1e-6 of the rough limit.
            assert!(
                (y - rough).abs()
                    <= 1e-6 * rough + eps * (k("colebrook") * y + k("von_karman") * rough)
            );
        }
    }
    assert_eq!(seen.len(), 32);
    // Same representable Re: f32 division overflows, while f64 has a finite laminar value.
    let re = f64::from(f32::from_bits(1));
    assert!(matches!(
        ff::laminar(f32::from_bits(1)),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(ff::laminar(re).unwrap(), 64.0 / re);
}
#[test]
fn fresh_limit_and_overflow_proofs() {
    fresh_limits::<f64>("f64");
    fresh_limits::<f32>("f32");
}

// D3.24-D3.26 and D4.16: every uncertain family keeps exact gradients and rejects invalid nominals.
fn uncertain_contracts<T: Float>(kind: &str) {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let t = T::from_f64;
    for line in text.lines().skip(2).filter(|s| !s.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] != kind || !f[0].split('@').next().unwrap().ends_with("_u") {
            continue;
        }
        let x = nums::<T>(f[2]);
        let zeros = vec![t(0.0); x.len()];
        let (v, sd, g) = unc(f[0], &x, &zeros);
        assert_eq!(sd, t(0.0), "{line}");
        let oracle: Vec<f64> = f[4].split(',').map(|v| v.parse().unwrap()).collect();
        assert_eq!(g.len(), x.len());
        for (i, gradient) in g.iter().enumerate() {
            close(
                line,
                gradient.to_f64(),
                oracle[i + 2],
                if kind == "f32" { 1e-5 } else { 1e-9 },
            );
        }
        let (family, method) = f[0].split_once('@').unwrap_or((f[0], "clamond"));
        let want = match family {
            "darcy_weisbach_u" => ff::darcy_weisbach(x[0], x[1], x[2], x[3], x[4]),
            "one_phase_dp_u" => ff::one_phase_dp(x[0], x[1], x[2], x[3], x[4], x[5]),
            "friction_factor_u" => ff::friction_factor(x[0], x[1]),
            "friction_factor_with_u" => ff::friction_factor_with(
                Method::ALL
                    .into_iter()
                    .find(|m| m.name() == method)
                    .unwrap(),
                x[0],
                x[1],
            ),
            _ => plain_value(family.trim_end_matches("_u"), &x),
        }
        .unwrap();
        assert_eq!(v.to_f64().to_bits(), want.to_f64().to_bits(), "{line}");
    }
    uncertain_bad_and_near::<T>();
}
fn uncertain_bad_and_near<T: Float>() {
    let t = T::from_f64;
    let m = |x| Measured::exact(t(x));
    macro_rules! fails {
        ($u:expr, $p:expr) => {
            assert!($u.is_err());
            assert!($p.is_err());
        };
    }
    fails!(
        dl::rectangular_laminar_product_u(m(-1.0)),
        dl::rectangular_laminar_product_propagate([t(-1.0)], [t(0.0)], None)
    );
    fails!(
        dl::annular_laminar_product_u(m(1.0)),
        dl::annular_laminar_product_propagate([t(1.0)], [t(0.0)], None)
    );
    fails!(
        dl::rectangular_hydraulic_diameter_u(m(0.0), m(1.0)),
        dl::rectangular_hydraulic_diameter_propagate([t(0.0), t(1.0)], [t(0.0); 2], None)
    );
    fails!(
        dl::annular_hydraulic_diameter_u(m(1.0), m(0.5)),
        dl::annular_hydraulic_diameter_propagate([t(1.0), t(0.5)], [t(0.0); 2], None)
    );
    fails!(
        ff::friction_factor_u(m(0.0), m(0.0)),
        ff::friction_factor_propagate([t(0.0); 2], [t(0.0); 2], None)
    );
    for method in Method::ALL {
        fails!(
            ff::friction_factor_with_u(method, m(0.0), m(0.0)),
            ff::friction_factor_with_propagate(method, [t(0.0); 2], [t(0.0); 2], None)
        );
    }
    fails!(
        ff::darcy_weisbach_u(m(0.02), m(1.0), m(0.0), m(1000.0), m(1.0)),
        ff::darcy_weisbach_propagate([t(0.0); 5], [t(0.0); 5], None)
    );
    fails!(
        ff::one_phase_dp_u(m(0.01), m(1000.0), m(0.001), m(0.0), m(0.0), m(1.0)),
        ff::one_phase_dp_propagate([t(0.0); 6], [t(0.0); 6], None)
    );
    uncertain_near::<T>();
}
fn uncertain_near<T: Float>() {
    let t = T::from_f64;
    let near = |x, sd| Measured::new(t(x), t(sd)).unwrap();
    let r = dl::rectangular_laminar_product_u(near(0.99, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "aspect_ratio");
    assert_eq!(r.value, dl::rectangular_laminar_product(t(0.99)).unwrap());
    let r = dl::annular_laminar_product_u(near(0.99, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "radius_ratio");
    let r = dl::rectangular_hydraulic_diameter_u(near(0.5, 0.01), near(0.5, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "width");
    let r = dl::annular_hydraulic_diameter_u(near(0.499, 0.001), near(0.5, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "inner_radius");
}
#[test]
fn fresh_uncertain_contracts() {
    uncertain_contracts::<f64>("f64");
    uncertain_contracts::<f32>("f32");
}
