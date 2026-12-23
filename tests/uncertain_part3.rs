//! Tests of the `_u` and `_propagate` forms of part 3: value bits, the seam of the dispatcher,
//! near limits, jumps, a fixed-seed Monte Carlo run and the pressure functions.

use ricemath_fluid_friction::uncertain::{Measured, Uncertain, UncertainError, WarningKind};
use ricemath_fluid_friction::{
    Error, Method, avci_karagoz_2009, avci_karagoz_2009_propagate, avci_karagoz_2009_u, blasius,
    blasius_u, brkic_2011_1, brkic_2011_1_u, brkic_2011_2, brkic_2011_2_u, clamond, clamond_u,
    darcy_weisbach, darcy_weisbach_propagate, darcy_weisbach_u, fang_2011, fang_2011_u,
    friction_factor, friction_factor_u, friction_factor_with, friction_factor_with_propagate,
    friction_factor_with_u, laminar, laminar_propagate, laminar_u, one_phase_dp,
    one_phase_dp_propagate, one_phase_dp_u, papaevangelo_2010, papaevangelo_2010_u,
    prandtl_von_karman_nikuradse, prandtl_von_karman_nikuradse_u, von_karman, von_karman_u,
};

type Plain = fn(f64, f64) -> Result<f64, Error>;
type U = fn(Measured<f64>, Measured<f64>) -> Result<Uncertain<f64>, UncertainError>;

fn two_inputs() -> Vec<(&'static str, Plain, U)> {
    vec![
        ("avci", avci_karagoz_2009, avci_karagoz_2009_u),
        ("papaevangelo", papaevangelo_2010, papaevangelo_2010_u),
        ("brkic_1", brkic_2011_1, brkic_2011_1_u),
        ("brkic_2", brkic_2011_2, brkic_2011_2_u),
        ("fang", fang_2011, fang_2011_u),
        ("clamond", clamond, clamond_u),
        ("friction_factor", friction_factor, friction_factor_u),
    ]
}

const POINTS: [(f64, f64); 4] = [(1e5, 1e-4), (4e3, 1e-2), (1e7, 1e-6), (3e4, 0.05)];

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    for (name, plain, u) in two_inputs() {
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
    for re in [1e5_f64, 3e3] {
        let r = laminar_u(Measured::new(re, 1.0).unwrap()).unwrap();
        assert_eq!(r.value.to_bits(), laminar(re).unwrap().to_bits());
        assert!((r.std_dev - 64.0 / (re * re)).abs() < 1e-15);
    }
    for re in [1e4_f64, 1e6] {
        let m = Measured::new(re, re * 1e-3).unwrap();
        assert_eq!(
            blasius_u(m).unwrap().value.to_bits(),
            blasius(re).unwrap().to_bits()
        );
        assert_eq!(
            prandtl_von_karman_nikuradse_u(m).unwrap().value.to_bits(),
            prandtl_von_karman_nikuradse(re).unwrap().to_bits()
        );
    }
    let ed = Measured::new(1e-3_f64, 1e-5).unwrap();
    assert_eq!(
        von_karman_u(ed).unwrap().value.to_bits(),
        von_karman(1e-3_f64).unwrap().to_bits()
    );
    assert_eq!(von_karman_u(Measured::exact(1e-3)).unwrap().std_dev, 0.0);
}

#[test]
fn near_limit_names_the_input() {
    for (name, _, u) in two_inputs() {
        let r = u(
            Measured::new(1e5, 1e3).unwrap(),
            Measured::new(1e-4, 1e-4).unwrap(),
        )
        .unwrap();
        let w = r.warning.unwrap_or_else(|| panic!("{name}: no warning"));
        assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "ed"), "{name}");
        // The dispatcher has its own seam at Re = 2040, tested apart.
        if name != "friction_factor" {
            let r = u(
                Measured::new(1e5, 6e4).unwrap(),
                Measured::new(1e-4, 1e-6).unwrap(),
            )
            .unwrap();
            assert_eq!(r.warning.map(|w| w.input), Some("re"), "{name}");
        }
        let r = u(
            Measured::new(1e5, 1e3).unwrap(),
            Measured::new(1e-4, 1e-6).unwrap(),
        )
        .unwrap();
        assert!(r.warning.is_none(), "{name}");
    }
    let r = laminar_u(Measured::new(100.0, 60.0).unwrap()).unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("re"));
    let r = von_karman_u(Measured::new(1e-3, 1e-3).unwrap()).unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("ed"));
}

#[test]
fn no_slope_and_bad_inputs() {
    let p = avci_karagoz_2009_propagate([1e5_f64, 0.0], [0.0, 0.0], None).unwrap();
    assert!(p.gradient[1].is_finite() && p.gradient[1] > 0.0);
    assert_eq!(
        avci_karagoz_2009_propagate([1e5, 1e-4], [-1.0, 0.0], None),
        Err(UncertainError::BadStdDev { input: "re" })
    );
    assert!(matches!(
        laminar_propagate([1e3], [1.0], Some(&[[2.0]])),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        laminar_u(Measured::new(-1.0, 0.1).unwrap()),
        Err(UncertainError::Plain(Error::InvalidInput {
            name: "re",
            ..
        }))
    ));
    assert!(matches!(
        von_karman_u(Measured::new(0.0, 0.0).unwrap()),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn dispatcher_seam_is_a_jump_or_a_corner() {
    // Clamond and the laminar formula differ at Re = 2040: a jump.
    let r = friction_factor_u(Measured::new(2040.0, 20.0).unwrap(), Measured::exact(1e-4));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
    let r = friction_factor_with_u(
        Method::Colebrook,
        Measured::new(2030.0, 20.0).unwrap(),
        Measured::new(1e-4, 1e-5).unwrap(),
    );
    assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
    // The laminar method has no step at the seam: a corner with the warning on re.
    let r = friction_factor_with_u(
        Method::Laminar,
        Measured::new(2030.0_f64, 20.0).unwrap(),
        Measured::exact(1e-4),
    )
    .unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("re"));
    let plain = friction_factor_with(Method::Laminar, 2030.0_f64, 1e-4).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    // Away from the seam on each side: no warning and the plain value.
    for re in [1000.0_f64, 5000.0] {
        let r = friction_factor_u(Measured::new(re, 10.0).unwrap(), Measured::exact(1e-4)).unwrap();
        assert!(r.warning.is_none());
        assert_eq!(
            r.value.to_bits(),
            friction_factor(re, 1e-4).unwrap().to_bits()
        );
    }
    let p =
        friction_factor_with_propagate(Method::Colebrook, [1e5, 1e-4], [0.0, 0.0], None).unwrap();
    assert!(p.gradient[0] < 0.0 && p.gradient[1] > 0.0);
    let p = friction_factor_with_propagate(Method::Moody, [1e3, 1e-4], [0.0, 0.0], None).unwrap();
    assert_eq!(p.gradient[1], 0.0);
}

#[test]
fn every_method_gives_its_plain_value() {
    for m in Method::ALL {
        for (re, ed) in [(1e5_f64, 1e-4_f64), (500.0, 1e-4)] {
            let Ok(plain) = friction_factor_with(m, re, ed) else {
                continue;
            };
            let r = friction_factor_with_u(
                m,
                Measured::new(re, re * 1e-4).unwrap(),
                Measured::new(ed, ed * 1e-3).unwrap(),
            )
            .unwrap_or_else(|e| panic!("{m:?}: {e}"));
            assert_eq!(r.value.to_bits(), plain.to_bits(), "{m:?}");
            assert!(r.std_dev > 0.0, "{m:?}");
        }
    }
}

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
    use ricemath_fluid_friction as r;
    let rho = 0.8;
    let corr = [[1.0, rho], [rho, 1.0]];
    let (re, ed, sre, sed) = (1e5, 1e-3, 2e3, 5e-5);
    let names = ["avci", "papaevangelo", "brkic_1", "fang", "clamond"];
    let list: [(&str, Plain); 5] = [
        (names[0], avci_karagoz_2009),
        (names[1], papaevangelo_2010),
        (names[2], brkic_2011_1),
        (names[3], fang_2011),
        (names[4], clamond),
    ];
    for (name, plain) in list {
        let prop = |c: Option<&[[f64; 2]; 2]>| match name {
            "avci" => avci_karagoz_2009_propagate([re, ed], [sre, sed], c),
            "papaevangelo" => r::papaevangelo_2010_propagate([re, ed], [sre, sed], c),
            "brkic_1" => r::brkic_2011_1_propagate([re, ed], [sre, sed], c),
            "fang" => r::fang_2011_propagate([re, ed], [sre, sed], c),
            _ => r::clamond_propagate([re, ed], [sre, sed], c),
        };
        let p = prop(Some(&corr)).unwrap();
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let n = 20000;
        let (mut s, mut s2) = (0.0, 0.0);
        for _ in 0..n {
            let (z1, z2) = (rng.normal(), rng.normal());
            let b = rho * z1 + (1.0 - rho * rho).sqrt() * z2;
            let v = plain(re + sre * z1, ed + sed * b).unwrap();
            s += v;
            s2 += v * v;
        }
        let m = s / f64::from(n);
        let sd = (s2 / f64::from(n) - m * m).sqrt();
        let ratio = p.output.std_dev / sd;
        assert!((0.97..1.03).contains(&ratio), "{name}: {ratio}");
        let q = prop(None).unwrap();
        assert!(
            q.output.std_dev.to_bits() != p.output.std_dev.to_bits(),
            "{name}"
        );
    }
}

#[test]
fn pressure_functions() {
    let m = |a: f64, s: f64| Measured::new(a, s).unwrap();
    let r = darcy_weisbach_u(
        m(0.02, 0.0),
        m(100.0, 0.0),
        m(0.1, 1e-3),
        m(1000.0, 0.0),
        m(2.0, 0.0),
    )
    .unwrap();
    let plain: f64 = darcy_weisbach(0.02_f64, 100.0, 0.1, 1000.0, 2.0).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    // dp is proportional to 1/d, so the relative std_dev equals that of d.
    assert!((r.std_dev / plain - 1e-2).abs() < 1e-12);
    let p = darcy_weisbach_propagate([0.02, 100.0, 0.1, 1000.0, 2.0], [0.0; 5], None).unwrap();
    assert!((p.gradient[4] - 2.0 * plain / 2.0).abs() < 1e-9 * plain);
    assert!(matches!(
        darcy_weisbach_u(
            m(0.02, 0.0),
            m(100.0, 0.0),
            m(0.1, 0.0),
            m(1000.0, 0.0),
            m(0.0, 0.0)
        ),
        Err(UncertainError::Plain(Error::NoValue { .. }))
    ));

    let x = [5.0_f64, 1000.0, 1e-3, 0.1, 1e-5, 10.0];
    let f = |y: [f64; 6]| -> f64 { one_phase_dp(y[0], y[1], y[2], y[3], y[4], y[5]).unwrap() };
    let g = one_phase_dp_propagate(x, [0.0; 6], None).unwrap();
    assert_eq!(g.output.value.to_bits(), f(x).to_bits());
    for i in 0..6 {
        let h = x[i] * 1e-6;
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let d = (f(a) - f(b)) / (2.0 * h);
        assert!(
            (g.gradient[i] - d).abs() <= 1e-5 * d.abs(),
            "input {i}: {} vs {d}",
            g.gradient[i]
        );
    }
    let all = |mm: f64, l: f64, sl: f64| {
        one_phase_dp_u(
            m(mm, mm * 1e-3),
            m(1000.0, 1.0),
            m(1e-3, 1e-5),
            m(0.1, 1e-3),
            m(1e-5, 1e-6),
            m(l, sl),
        )
    };
    let r = all(5.0, 10.0, 0.1).unwrap();
    assert!(r.std_dev > 0.0 && r.warning.is_none());
    // Laminar flow (derived Re about 127 at m = 0.01): far from the seam.
    let l = all(0.01, 10.0, 0.1).unwrap();
    assert!(l.std_dev > 0.0 && l.warning.is_none());
    // Derived Re = 2040 at m = 0.16022: the seam is a jump.
    let j = all(0.160_221_225_333_08, 1.0, 0.01);
    assert!(matches!(j, Err(UncertainError::Unavailable(_))), "{j:?}");
}
