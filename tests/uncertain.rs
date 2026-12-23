//! Tests of the `_u` and `_propagate` forms (part 1): value bits, gradients, the warning,
//! errors, and a fixed-seed Monte Carlo run with correlated inputs.

use ricemath_fluid_friction::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_fluid_friction::{
    Error, alshul_1952, alshul_1952_propagate, alshul_1952_u, chen_1979, chen_1979_propagate,
    chen_1979_u, churchill_1973, churchill_1973_propagate, churchill_1973_u, churchill_1977,
    churchill_1977_propagate, churchill_1977_u, colebrook, colebrook_propagate, colebrook_u,
    eck_1973, eck_1973_propagate, eck_1973_u, jain_1976, jain_1976_propagate, jain_1976_u, moody,
    moody_propagate, moody_u, swamee_jain_1976, swamee_jain_1976_propagate, swamee_jain_1976_u,
    wood_1966, wood_1966_propagate, wood_1966_u,
};

type Plain = fn(f64, f64) -> Result<f64, Error>;
type Prop = fn(
    [f64; 2],
    [f64; 2],
    Option<&[[f64; 2]; 2]>,
) -> Result<ricemath_fluid_friction::uncertain::Propagated<f64, 2>, UncertainError>;
type U = fn(
    Measured<f64>,
    Measured<f64>,
) -> Result<ricemath_fluid_friction::uncertain::Uncertain<f64>, UncertainError>;

fn all() -> Vec<(&'static str, Plain, Prop, U)> {
    vec![
        ("colebrook", colebrook, colebrook_propagate, colebrook_u),
        ("moody", moody, moody_propagate, moody_u),
        (
            "alshul_1952",
            alshul_1952,
            alshul_1952_propagate,
            alshul_1952_u,
        ),
        ("wood_1966", wood_1966, wood_1966_propagate, wood_1966_u),
        (
            "churchill_1973",
            churchill_1973,
            churchill_1973_propagate,
            churchill_1973_u,
        ),
        ("eck_1973", eck_1973, eck_1973_propagate, eck_1973_u),
        ("jain_1976", jain_1976, jain_1976_propagate, jain_1976_u),
        (
            "swamee_jain_1976",
            swamee_jain_1976,
            swamee_jain_1976_propagate,
            swamee_jain_1976_u,
        ),
        (
            "churchill_1977",
            churchill_1977,
            churchill_1977_propagate,
            churchill_1977_u,
        ),
        ("chen_1979", chen_1979, chen_1979_propagate, chen_1979_u),
    ]
}

const POINTS: [(f64, f64); 4] = [(1e5, 1e-4), (4e3, 1e-2), (1e7, 1e-6), (3e4, 0.05)];

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    for (name, plain, _, u) in all() {
        for (re, ed) in POINTS {
            let r = u(
                Measured::new(re, re * 1e-3).unwrap(),
                Measured::new(ed, ed * 1e-2).unwrap(),
            )
            .unwrap();
            assert_eq!(
                r.value.to_bits(),
                plain(re, ed).unwrap().to_bits(),
                "{name}"
            );
            assert!(r.std_dev > 0.0, "{name}");
            let z = u(Measured::exact(re), Measured::exact(ed)).unwrap();
            assert_eq!(z.std_dev, 0.0, "{name}");
            assert_eq!(z.value.to_bits(), r.value.to_bits(), "{name}");
        }
    }
}

#[test]
fn gradient_matches_central_difference() {
    for (name, plain, prop, _) in all() {
        for (re, ed) in POINTS {
            let p = prop([re, ed], [0.0, 0.0], None).unwrap();
            let h_re = re * 1e-5;
            let h_ed = ed * 1e-5;
            let d_re =
                (plain(re + h_re, ed).unwrap() - plain(re - h_re, ed).unwrap()) / (2.0 * h_re);
            let d_ed =
                (plain(re, ed + h_ed).unwrap() - plain(re, ed - h_ed).unwrap()) / (2.0 * h_ed);
            assert!(
                (p.gradient[0] - d_re).abs() <= 1e-5 * d_re.abs(),
                "{name} re {re} {ed}"
            );
            assert!(
                (p.gradient[1] - d_ed).abs() <= 1e-5 * d_ed.abs(),
                "{name} ed {re} {ed}"
            );
        }
    }
}

#[test]
fn near_limit_names_the_input() {
    for (name, _, _, u) in all() {
        let r = u(
            Measured::new(1e5, 1e-3).unwrap(),
            Measured::new(1e-4, 1e-4).unwrap(),
        )
        .unwrap();
        let w = r.warning.unwrap_or_else(|| panic!("{name}: no warning"));
        assert_eq!(w.kind, WarningKind::NearLimit);
        assert_eq!(w.input, "ed");
        let r = u(
            Measured::new(1e5, 6e4).unwrap(),
            Measured::new(1e-4, 1e-6).unwrap(),
        )
        .unwrap();
        assert_eq!(r.warning.map(|w| w.input), Some("re"), "{name}");
        let r = u(
            Measured::new(1e5, 1e3).unwrap(),
            Measured::new(1e-4, 1e-6).unwrap(),
        )
        .unwrap();
        assert!(r.warning.is_none(), "{name}");
    }
}

#[test]
fn bad_inputs_are_errors() {
    for (name, _, prop, u) in all() {
        assert_eq!(
            prop([1e5, 1e-4], [-1.0, 0.0], None),
            Err(UncertainError::BadStdDev { input: "re" }),
            "{name}"
        );
        assert_eq!(
            prop([1e5, 1e-4], [0.0, f64::NAN], None),
            Err(UncertainError::BadStdDev { input: "ed" }),
            "{name}"
        );
        for bad in [
            [[1.0, 0.5], [0.4, 1.0]],
            [[2.0, 0.0], [0.0, 1.0]],
            [[1.0, 1.5], [1.5, 1.0]],
        ] {
            assert!(
                matches!(
                    prop([1e5, 1e-4], [1.0, 1e-6], Some(&bad)),
                    Err(UncertainError::BadCorrelation { .. })
                ),
                "{name}"
            );
        }
        // A value outside the range is an error, as in the plain call.
        let r = u(Measured::new(-1.0, 0.1).unwrap(), Measured::exact(1e-4));
        assert!(matches!(
            r,
            Err(UncertainError::Plain(Error::InvalidInput {
                name: "re",
                ..
            }))
        ));
    }
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
}

/// A small fixed-seed generator (xorshift) with Box-Muller normals.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let high = u32::try_from(self.0 >> 32).expect("32 bits");
        (f64::from(high) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

#[test]
fn monte_carlo_with_correlated_inputs() {
    let r = 0.8;
    let corr = [[1.0, r], [r, 1.0]];
    for (name, plain, prop, _) in all().into_iter().take(5) {
        let (re, ed, sre, sed) = (1e5, 1e-3, 2e3, 5e-5);
        let p = prop([re, ed], [sre, sed], Some(&corr)).unwrap();
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let n = 20000;
        let (mut s, mut s2) = (0.0, 0.0);
        for _ in 0..n {
            let (z1, z2) = (rng.normal(), rng.normal());
            let (a, b) = (z1, r * z1 + (1.0 - r * r).sqrt() * z2);
            let v = plain(re + sre * a, ed + sed * b).unwrap();
            s += v;
            s2 += v * v;
        }
        let m = s / f64::from(n);
        let sd = (s2 / f64::from(n) - m * m).sqrt();
        let ratio = p.output.std_dev / sd;
        assert!((0.97..1.03).contains(&ratio), "{name}: {ratio}");
        // The linked run is not the same as the run without the link.
        let q = prop([re, ed], [sre, sed], None).unwrap();
        assert!(
            q.output.std_dev.to_bits() != p.output.std_dev.to_bits(),
            "{name}"
        );
    }
}

#[test]
fn display_forms() {
    let r = colebrook_u(
        Measured::new(1e5, 1e3).unwrap(),
        Measured::new(1e-4, 1e-4).unwrap(),
    )
    .unwrap();
    let t = format!("{r}");
    assert!(
        t.contains(" +/- ") && t.ends_with("(warning: near_limit: ed)"),
        "{t}"
    );
}

/// Gradient and value of a row of `tests/data/uncertain_reference.tsv`, from the crate.
fn crate_row(name: &str, x1: f64, x2: f64) -> Option<(f64, Vec<f64>)> {
    use ricemath_fluid_friction as r;
    let two = |p: Result<r::uncertain::Propagated<f64, 2>, UncertainError>| {
        let p = p.unwrap_or_else(|e| panic!("{name} {x1} {x2}: {e}"));
        Some((p.output.value, p.gradient.to_vec()))
    };
    let one = |p: Result<r::uncertain::Propagated<f64, 1>, UncertainError>| {
        let p = p.unwrap_or_else(|e| panic!("{name} {x1} {x2}: {e}"));
        Some((p.output.value, p.gradient.to_vec()))
    };
    let x = [x1, x2];
    let z = [0.0; 2];
    match name {
        "papaevangelo_2010" => two(r::papaevangelo_2010_propagate(x, z, None)),
        "brkic_2011_1" => two(r::brkic_2011_1_propagate(x, z, None)),
        "brkic_2011_2" => two(r::brkic_2011_2_propagate(x, z, None)),
        "fang_2011" => two(r::fang_2011_propagate(x, z, None)),
        "avci_karagoz_2009" => two(r::avci_karagoz_2009_propagate(x, z, None)),
        "clamond" => two(r::clamond_propagate(x, z, None)),
        "friction_factor" => two(r::friction_factor_propagate(x, z, None)),
        "laminar" => one(r::laminar_propagate([x1], [0.0], None)),
        "blasius" => one(r::blasius_propagate([x1], [0.0], None)),
        "prandtl_von_karman_nikuradse" => {
            one(r::prandtl_von_karman_nikuradse_propagate([x1], [0.0], None))
        }
        "von_karman" => one(r::von_karman_propagate([x2], [0.0], None)),
        _ => None,
    }
}

#[test]
fn replay_reference_table_of_part_3() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut replayed = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let num = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        let (name, x1, x2) = (f[0], num(f[1]), num(f[2]));
        let Some((value, grad)) = crate_row(name, x1, x2) else {
            continue;
        };
        replayed += 1;
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs() + 1e-30;
        assert!(
            close(value, num(f[3])),
            "{name} {x1} {x2}: value {value} vs {}",
            f[3]
        );
        let want: Vec<f64> = if name == "von_karman" {
            vec![num(f[5])]
        } else if f[2] == "-" {
            vec![num(f[4])]
        } else {
            vec![num(f[4]), num(f[5])]
        };
        for (g, w) in grad.iter().zip(&want) {
            assert!(close(*g, *w), "{name} {x1} {x2}: slope {g} vs {w}");
        }
    }
    assert!(replayed >= 40, "{replayed}");
}
