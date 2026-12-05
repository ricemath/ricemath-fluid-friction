#![doc = "Fixed-seed identity, limit, monotonicity, band and pressure properties for both float types."]

use ricemath_fluid_friction::*;
mod common;

const CASES: usize = 2000;
// Build the exact binary64 encoding of an integer with at most 53 significant bits.
fn exact_u53(value: u64) -> f64 {
    if value == 0 {
        return 0.0;
    }
    let shift = value.leading_zeros() - 11;
    let significand = value << shift;
    let exponent = u64::from(1023 + 52 - shift);
    f64::from_bits((exponent << 52) | (significand & ((1_u64 << 52) - 1)))
}

#[test]
fn exact_u53_preserves_integer_boundaries() {
    for (integer, expected) in [
        (0, 0.0_f64),
        (1, 1.0),
        (u64::from(u32::MAX), f64::from(u32::MAX)),
        ((1_u64 << 52) - 1, 4_503_599_627_370_495.0),
        (1_u64 << 52, 4_503_599_627_370_496.0),
        ((1_u64 << 53) - 1, 9_007_199_254_740_991.0),
    ] {
        assert_eq!(exact_u53(integer).to_bits(), expected.to_bits());
    }
    for bit in 0..53 {
        assert_eq!(exact_u53(1_u64 << bit).to_bits(), (1023 + bit) << 52);
    }
}

struct XorShift64(u64);
impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        exact_u53(self.next_u64() >> 11) / 9_007_199_254_740_992.0
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn log_range(&mut self, lo: f64, hi: f64) -> f64 {
        libm::exp(self.range(libm::log(lo), libm::log(hi)))
    }
    fn roughness(&mut self) -> f64 {
        if self.next_u64().trailing_zeros() >= 2 {
            0.0
        } else {
            self.log_range(1e-6, 0.05)
        }
    }
    fn pair<T: Float>(&mut self) -> (T, T) {
        (
            T::from_f64(self.log_range(4e3, 1e8)),
            T::from_f64(self.roughness()),
        )
    }
}

struct Metadata {
    method: Method,
    k: f64,
    band: Option<f64>,
    mono: bool,
}
fn metadata<T: Float>() -> Vec<Metadata> {
    let rows = common::read_friction(common::friction_file::<T>());
    Method::ALL
        .into_iter()
        .map(|method| {
            let matching: Vec<_> = rows
                .iter()
                .filter(|r| r.function == method.name())
                .collect();
            assert!(!matching.is_empty(), "missing metadata for {method:?}");
            Metadata {
                method,
                k: matching.iter().map(|r| r.k).fold(0.0, f64::max),
                band: matching.iter().find_map(|r| r.band),
                mono: matching.iter().any(|r| r.mono == Some(true)),
            }
        })
        .collect()
}
fn k<T: Float>(method: Method) -> f64 {
    metadata::<T>()
        .iter()
        .find(|m| m.method == method)
        .unwrap()
        .k
}
fn close<T: Float>(y: T, expected: T, relative: f64) {
    let (y, expected) = (y.to_f64(), expected.to_f64());
    assert!(
        y.is_finite() && expected.is_finite() && (y - expected).abs() <= relative * expected.abs(),
        "{}: {y:e} != {expected:e}, relative bound {relative:e}",
        core::any::type_name::<T>()
    );
}
fn same_bits<T: Float>(a: Result<T, Error>, b: Result<T, Error>) {
    match (a, b) {
        (Ok(a), Ok(b)) => assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits()),
        (Err(Error::NoValue { .. }), Err(Error::NoValue { .. })) => {}
        other => panic!("dispatch results differ: {other:?}"),
    }
}
fn direct<T: Float>(m: Method, re: T, ed: T) -> Result<T, Error> {
    match m {
        Method::Laminar => laminar(re),
        Method::Colebrook => colebrook(re, ed),
        Method::Clamond => clamond(re, ed),
        Method::Blasius => blasius(re),
        Method::PrandtlVonKarmanNikuradse => prandtl_von_karman_nikuradse(re),
        Method::VonKarman => von_karman(ed),
        Method::Moody => moody(re, ed),
        Method::Alshul1952 => alshul_1952(re, ed),
        Method::Wood1966 => wood_1966(re, ed),
        Method::Churchill1973 => churchill_1973(re, ed),
        Method::Eck1973 => eck_1973(re, ed),
        Method::Jain1976 => jain_1976(re, ed),
        Method::SwameeJain1976 => swamee_jain_1976(re, ed),
        Method::Churchill1977 => churchill_1977(re, ed),
        Method::Chen1979 => chen_1979(re, ed),
        Method::Round1980 => round_1980(re, ed),
        Method::Shacham1980 => shacham_1980(re, ed),
        Method::Barr1981 => barr_1981(re, ed),
        Method::ZigrangSylvester1 => zigrang_sylvester_1(re, ed),
        Method::ZigrangSylvester2 => zigrang_sylvester_2(re, ed),
        Method::Haaland => haaland(re, ed),
        Method::Serghides1 => serghides_1(re, ed),
        Method::Serghides2 => serghides_2(re, ed),
        Method::Tsal1989 => tsal_1989(re, ed),
        Method::Manadilli1997 => manadilli_1997(re, ed),
        Method::Romeo2002 => romeo_2002(re, ed),
        Method::SonnadGoudar2006 => sonnad_goudar_2006(re, ed),
        Method::RaoKumar2007 => rao_kumar_2007(re, ed),
        Method::Buzzelli2008 => buzzelli_2008(re, ed),
        Method::AvciKaragoz2009 => avci_karagoz_2009(re, ed),
        Method::Papaevangelo2010 => papaevangelo_2010(re, ed),
        Method::Brkic2011One => brkic_2011_1(re, ed),
        Method::Brkic2011Two => brkic_2011_2(re, ed),
        Method::Fang2011 => fang_2011(re, ed),
        _ => panic!("new method needs a direct-call property"),
    }
}

macro_rules! property {
    ($name:ident, $seed:expr, $body:ident) => {
        #[test]
        fn $name() {
            $body::<f64>(&mut XorShift64($seed));
            $body::<f32>(&mut XorShift64($seed));
        }
    };
}

// Colebrook solves the implicit equation; spec/colebrook.yaml gives the 2 k eps residual bound.
fn residual<T: Float>(rng: &mut XorShift64) {
    let bound = 2.0 * k::<T>(Method::Colebrook) * T::EPSILON.to_f64();
    for _ in 0..CASES {
        let (re, ed) = rng.pair::<T>();
        let inverse = T::ONE / colebrook(re, ed).unwrap().sqrt();
        let rhs =
            T::from_f64(-2.0) * (ed / T::from_f64(3.7) + T::from_f64(2.51) * inverse / re).log10();
        close(inverse, rhs, bound * inverse.to_f64() / rhs.to_f64());
    }
}
property!(colebrook_residual, 0x8d26_30a1_746b_952f, residual);

// At zero roughness both solvers solve the same equation; factor 2 covers both rounding errors.
fn smooth<T: Float>(rng: &mut XorShift64) {
    let bound = 2.0
        * k::<T>(Method::Colebrook).max(k::<T>(Method::PrandtlVonKarmanNikuradse))
        * T::EPSILON.to_f64();
    for _ in 0..CASES {
        let re = T::from_f64(rng.log_range(4e3, 1e8));
        close(
            colebrook(re, T::ZERO).unwrap(),
            prandtl_von_karman_nikuradse(re).unwrap(),
            bound,
        );
    }
}
property!(smooth_limit, 0x9f37_41b2_857c_a630, smooth);

// For Re >= 1e12/ed the viscous term is below 1e-3 of ed/3.7, giving the fully rough limit.
fn rough<T: Float>(rng: &mut XorShift64) {
    assert!(matches!(von_karman(T::ZERO), Err(Error::NoValue { .. })));
    for _ in 0..CASES {
        let ed = T::from_f64(rng.log_range(1e-6, 0.05));
        let re = T::from_f64(rng.log_range(1.0, 100.0) * 1e12 / ed.to_f64());
        let f = colebrook(re, ed).unwrap();
        let ratio = 2.51 / (re.to_f64() * libm::sqrt(f.to_f64())) / (ed.to_f64() / 3.7);
        assert!(ratio < 1e-3);
        close(f, von_karman(ed).unwrap(), 1e-3);
    }
}
property!(rough_limit, 0xa048_52c3_968d_b741, rough);

// Laminar flow obeys f Re = 64 (4 eps for division and multiplication); all methods dispatch here.
fn laminar_property<T: Float>(rng: &mut XorShift64) {
    for i in 0..CASES {
        let re = T::from_f64(if i == 0 {
            LAMINAR_TRANSITION_PIPE - 0.001
        } else {
            rng.log_range(1e-6, 2039.0)
        });
        let ed = T::from_f64(rng.roughness());
        let f = laminar(re).unwrap();
        close(f * re, T::from_f64(64.0), 4.0 * T::EPSILON.to_f64());
        same_bits(friction_factor(re, ed), Ok(f));
        for m in Method::ALL {
            same_bits(friction_factor_with(m, re, ed), Ok(f));
        }
    }
}
property!(laminar_law, 0xb159_63d4_a79e_c852, laminar_property);

// At/above transition dispatch calls the chosen function directly; default selects Clamond.
fn dispatch<T: Float>(rng: &mut XorShift64) {
    assert_eq!(Method::ALL.len(), 34);
    for i in 0..CASES {
        let (mut re, ed) = rng.pair::<T>();
        if i == 0 {
            re = T::from_f64(LAMINAR_TRANSITION_PIPE);
        }
        for m in Method::ALL {
            same_bits(friction_factor_with(m, re, ed), direct(m, re, ed));
        }
        same_bits(friction_factor(re, ed), clamond(re, ed));
    }
}
property!(dispatch_identity, 0xc26a_74e5_b8af_d963, dispatch);

// NoValue is permitted for a nonfinite formula result (PLAN F3). Check the
// Serghides denominator itself instead of relying on a sample's loop index.
fn property_value<T: Float>(m: Method, re: T, ed: T) -> Option<T> {
    match direct(m, re, ed) {
        Ok(y) => Some(y),
        Err(Error::NoValue { .. }) if T::MANTISSA_DIGITS == 24 && m == Method::Serghides1 => {
            let two = T::from_f64(2.0);
            let roughness = ed / T::from_f64(3.7);
            let a = -two * (roughness + T::from_f64(12.0) / re).log10();
            let b = -two * (roughness + T::from_f64(2.51) * a / re).log10();
            let c = -two * (roughness + T::from_f64(2.51) * b / re).log10();
            assert_eq!(c - two * b + a, T::ZERO);
            None
        }
        other => panic!("{m:?} re={re} ed={ed}: {other:?}"),
    }
}

fn assert_re_decreases<T: Float>(meta: &Metadata, lo: T, hi: T, ed: T, f1: T, f2: T) {
    // spec/tsal_1989.yaml defines A. The documented piecewise correction
    // jumps from 0.018 to 0.0028 + 0.85*0.018 = 0.0181 as Re rises.
    let jump = if meta.method == Method::Tsal1989 {
        let a = |re| T::from_f64(0.11) * (T::from_f64(68.0) / re + ed).powf(T::from_f64(0.25));
        if a(lo) >= T::from_f64(0.018) && a(hi) < T::from_f64(0.018) {
            0.0001
        } else {
            0.0
        }
    } else {
        0.0
    };
    assert!(
        f2.to_f64() <= f1.to_f64() * (1.0 + 2.0 * meta.k * T::EPSILON.to_f64()) + jump,
        "{:?} re={lo}..{hi} ed={ed}: {f1} -> {f2}",
        meta.method
    );
}

// Fixture mono=yes describes grid lines; allow Tsal's documented branch jump.
fn re_monotonic<T: Float>(rng: &mut XorShift64) {
    let mut checked = 0;
    for meta in metadata::<T>().into_iter().filter(|m| {
        m.mono
            && !matches!(
                m.method,
                Method::Laminar
                    | Method::Blasius
                    | Method::PrandtlVonKarmanNikuradse
                    | Method::VonKarman
            )
    }) {
        for _ in 0..CASES {
            let (a, mut ed) = rng.pair::<T>();
            let b = T::from_f64(rng.log_range(4e3, 1e8));
            let (lo, hi) = if a < b { (a, b) } else { (b, a) };
            if lo == hi {
                continue;
            }
            // Wood and Rao-Kumar have no value at ed=0, as their API docs state.
            if ed == T::ZERO && matches!(meta.method, Method::Wood1966 | Method::RaoKumar2007) {
                ed = T::from_f64(rng.log_range(1e-6, 0.05));
            }
            let Some(f1) = property_value(meta.method, lo, ed) else {
                continue;
            };
            let Some(f2) = property_value(meta.method, hi, ed) else {
                continue;
            };
            assert_re_decreases(&meta, lo, hi, ed, f1, f2);
            checked += 1;
        }
    }
    assert!(checked >= CASES);
}
property!(monotonic_in_re, 0xd37b_85f6_c9b0_ea74, re_monotonic);

// A larger ed/3.7 lowers the equation's RHS at fixed f, so the solution's f must rise.
fn ed_monotonic<T: Float>(rng: &mut XorShift64) {
    for m in [Method::Colebrook, Method::Clamond] {
        let bound = 2.0 * k::<T>(m) * T::EPSILON.to_f64();
        for _ in 0..CASES {
            let (re, a) = rng.pair::<T>();
            let b = T::from_f64(rng.roughness());
            let (lo, hi) = if a < b { (a, b) } else { (b, a) };
            let f1 = direct(m, re, lo).unwrap().to_f64();
            let f2 = direct(m, re, hi).unwrap().to_f64();
            assert!(f2 >= f1 * (1.0 - bound), "{m:?} re={re} ed={lo}..{hi}");
        }
    }
}
property!(monotonic_in_roughness, 0xe48c_9607_dac1_fb85, ed_monotonic);

fn assert_explicit_band<T: Float>(meta: &Metadata, re: T, ed: T, c: T, y: T) {
    let band = meta
        .band
        .expect("explicit correlation needs a fixture band");
    let bound = (band + 2.0 * meta.k * T::EPSILON.to_f64()) * c.to_f64();
    assert!(
        (y.to_f64() - c.to_f64()).abs() <= bound,
        "{:?} re={re} ed={ed}: {y} vs {c}, band={band}",
        meta.method
    );
}

// spec/manadilli_1997.yaml (and the other explicit specs) route P says
// "the replay properties". Fixture headers define bands from in_range grid
// rows, not arbitrary off-grid inputs. Randomly replay that defined domain.
fn bands<T: Float>(rng: &mut XorShift64) {
    let rows = common::read_friction(common::friction_file::<T>());
    let mut checked = 0;
    for meta in metadata::<T>().into_iter().skip(6) {
        let grid: Vec<_> = rows
            .iter()
            .filter(|r| r.function == meta.method.name() && r.in_range)
            .collect();
        assert_ne!(grid.len(), 0);
        for _ in 0..CASES {
            let row = grid[usize::try_from(rng.next_u64() % grid.len() as u64).unwrap()];
            let (re, ed) = (T::from_f64(row.re.unwrap()), T::from_f64(row.ed.unwrap()));
            let c = colebrook(re, ed).unwrap();
            let Some(y) = property_value(meta.method, re, ed) else {
                continue;
            };
            assert_explicit_band(&meta, re, ed, c, y);
            checked += 1;
        }
    }
    assert!(checked >= CASES);
}
property!(explicit_band, 0xf59d_a718_ebd2_0c96, bands);

#[test]
fn tsal_branch_crossing_regression() {
    let lo = f64::from_bits(0x4150_023b_77d5_0be3);
    let hi = f64::from_bits(0x4191_4abb_9109_e8b5);
    let ed = f64::from_bits(0x3f47_6e3e_5e85_0e64);
    let meta = metadata::<f64>()
        .into_iter()
        .find(|m| m.method == Method::Tsal1989)
        .unwrap();
    let f1 = tsal_1989(lo, ed).unwrap();
    let f2 = tsal_1989(hi, ed).unwrap();
    assert!(f2 > f1); // The specified piecewise formula is not globally monotone.
    assert_re_decreases(&meta, lo, hi, ed, f1, f2);
}

#[test]
fn manadilli_sample_index_regression() {
    // Sample 57 in the expanded run lies inside the measured band; its index
    // cannot identify the out-of-band inputs from the shorter run.
    let re = f64::from_bits(0x4194_fc5e_00aa_0dfa);
    let ed = f64::from_bits(0x3f73_fb19_c30f_9417);
    let meta = metadata::<f64>()
        .into_iter()
        .find(|m| m.method == Method::Manadilli1997)
        .unwrap();
    let c = colebrook(re, ed).unwrap();
    let y = manadilli_1997(re, ed).unwrap();
    assert!((y - c).abs() <= meta.band.unwrap() * c);
    // Check formula_tex independently at this off-grid input, using exp/log
    // rather than the implementation's powf and inverse-square expression.
    let argument = ed / 3.7 + 95.0 * libm::exp(-0.983 * libm::log(re)) - 96.82 / re;
    let log = libm::log10(argument);
    close(y, 0.25 / (log * log), 2.0 * meta.k * f64::EPSILON);
}

// Darcy-Weisbach is fd*l*rho*v^2/(2*d); 8 eps covers products, division and scaling.
// one_phase_dp composes the pressure.tsv definitions; 4 k eps covers intermediate rounding.
fn pressure<T: Float>(rng: &mut XorShift64) {
    let eps = T::EPSILON.to_f64();
    let pk = common::read_pressure::<T>()
        .iter()
        .map(|r| r.k)
        .fold(0.0, f64::max);
    let t = T::from_f64;
    for _ in 0..CASES {
        let fd = t(rng.log_range(0.005, 0.1));
        let l = t(rng.log_range(0.1, 1e3));
        let d = t(rng.log_range(0.01, 1.0));
        let rho = t(rng.log_range(1.0, 1500.0));
        let v = t(rng.log_range(0.01, 20.0));
        let s = t(rng.range(0.25, 4.0));
        let base = darcy_weisbach(fd, l, d, rho, v).unwrap();
        for (args, scale) in [
            ([fd * s, l, d, rho, v], s),
            ([fd, l * s, d, rho, v], s),
            ([fd, l, d, rho * s, v], s),
            ([fd, l, d, rho, v * s], s * s),
            ([fd, l, d * s, rho, v], T::ONE / s),
        ] {
            let [f, length, diameter, density, velocity] = args;
            close(
                darcy_weisbach(f, length, diameter, density, velocity).unwrap(),
                base * scale,
                8.0 * eps,
            );
        }
        let mu = t(rng.log_range(1e-6, 0.01));
        let m = t(rng.log_range(1e-4, 100.0));
        let roughness = d * t(rng.roughness());
        let velocity = m / (t(core::f64::consts::PI) / t(4.0) * d * d * rho);
        let re = rho * velocity * d / mu;
        let f = friction_factor(re, roughness / d).unwrap();
        close(
            one_phase_dp(m, rho, mu, d, roughness, l).unwrap(),
            darcy_weisbach(f, l, d, rho, velocity).unwrap(),
            4.0 * pk * eps,
        );
    }
}
property!(pressure_scaling, 0x16ae_b829_fce3_1da7, pressure);
