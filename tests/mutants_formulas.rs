//! Boundary regressions for the formula mutation audit.

#![expect(
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_fluid_friction::explicit_1976_1980::*;
use ricemath_fluid_friction::explicit_1980_1983::*;
use ricemath_fluid_friction::explicit_1984_2002::*;
use ricemath_fluid_friction::explicit_2010_2011::*;
use ricemath_fluid_friction::{Error, Float, colebrook::colebrook};

fn neighbors<T: Float>(x: T) -> [T; 3] {
    let x = x.to_f64();
    if x == 0.0 {
        let tiny = if T::MANTISSA_DIGITS == 53 {
            f64::from_bits(1)
        } else {
            f64::from(f32::from_bits(1))
        };
        return [-tiny, 0.0, tiny].map(T::from_f64);
    }
    if T::MANTISSA_DIGITS == 53 {
        [
            f64::from_bits(x.to_bits() - 1),
            x,
            f64::from_bits(x.to_bits() + 1),
        ]
        .map(T::from_f64)
    } else {
        let x = x as f32;
        [
            f32::from_bits(x.to_bits() - 1),
            x,
            f32::from_bits(x.to_bits() + 1),
        ]
        .map(|v| T::from_f64(f64::from(v)))
    }
}

fn boundary<T: Float>(name: &str, f: fn(T, T) -> Result<T, Error>, re: [f64; 2], ed: [f64; 2]) {
    for r in re.map(T::from_f64).into_iter().flat_map(neighbors) {
        for e in ed.map(T::from_f64).into_iter().flat_map(neighbors) {
            if e >= T::ZERO {
                let got = f(r, e).unwrap();
                assert!(got.is_finite() && got > T::ZERO, "{name}: {r:?}, {e:?}");
            }
        }
    }
    let rows = common::read_friction(common::friction_file::<T>());
    let fixture = if T::MANTISSA_DIGITS == 53 {
        include_str!("fixtures/friction.tsv")
    } else {
        include_str!("fixtures/friction_f32.tsv")
    };
    for row in rows.iter().filter(|r| r.function == name) {
        let r = row.re.unwrap();
        let e = row.ed.unwrap();
        if !(re.contains(&r) || ed.contains(&e)) {
            continue;
        }
        let expected = row.o.unwrap();
        let k: f64 = fixture
            .lines()
            .filter(|line| line.starts_with(name))
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .find(|fields| fields[1].parse::<f64>() == Ok(r) && fields[2].parse::<f64>() == Ok(e))
            .unwrap()[7]
            .parse()
            .unwrap();
        // Adjacent inputs have the same oracle value within the fixture error budget
        // plus a small rounding allowance. The oracle never calls this crate.
        for r in neighbors(T::from_f64(r)) {
            for e in neighbors(T::from_f64(e)) {
                if e < T::ZERO {
                    assert!(matches!(
                        f(r, e),
                        Err(Error::InvalidInput { name: "ed", .. })
                    ));
                    continue;
                }
                let got = f(r, e).unwrap().to_f64();
                let tolerance = (k + 32.0) * T::EPSILON.to_f64() * expected.abs();
                assert!((got - expected).abs() <= tolerance, "{name}: {r:?}, {e:?}");
            }
        }
    }
}

macro_rules! boundaries {
    ($t:ty) => {{
        boundary::<$t>(
            "swamee_jain_1976",
            swamee_jain_1976,
            [5e3, 1e8],
            [1e-6, 0.05],
        );
        boundary::<$t>("chen_1979", chen_1979, [4e3, 4e8], [1e-7, 0.05]);
        boundary::<$t>("round_1980", round_1980, [4e3, 4e8], [0.0, 0.05]);
        boundary::<$t>("shacham_1980", shacham_1980, [4e3, 4e8], [0.0, 0.05]);
        boundary::<$t>("barr_1981", barr_1981, [4e3, 1e8], [0.0, 0.05]);
        boundary::<$t>(
            "zigrang_sylvester_1",
            zigrang_sylvester_1,
            [4e3, 1e8],
            [4e-5, 0.05],
        );
        boundary::<$t>(
            "zigrang_sylvester_2",
            zigrang_sylvester_2,
            [4e3, 1e8],
            [4e-5, 0.05],
        );
        boundary::<$t>("haaland", haaland, [4e3, 1e8], [1e-6, 0.05]);
        boundary::<$t>("manadilli_1997", manadilli_1997, [5245.0, 1e8], [0.0, 0.05]);
        boundary::<$t>("romeo_2002", romeo_2002, [3e3, 1.5e8], [0.0, 0.05]);
        boundary::<$t>("brkic_2011_1", brkic_2011_1, [4e3, 1e8], [0.0, 0.05]);
        boundary::<$t>("brkic_2011_2", brkic_2011_2, [4e3, 1e8], [0.0, 0.05]);
    }};
}

#[test]
fn explicit_range_neighbors_f64() {
    boundaries!(f64);
}

#[test]
fn explicit_range_neighbors_f32() {
    boundaries!(f32);
}

#[test]
fn colebrook_exact_roots_on_both_sides_of_cancellation_switch() {
    // Choose inputs for which 1/sqrt(f) is a decimal power. This is the
    // defining equation, independent of the Lambert evaluation algorithm.
    for inverse_sqrt in [0.5, 1.0, 2.0, 4.0] {
        let expected = 1.0 / (inverse_sqrt * inverse_sqrt);
        for re in [10.0, 100.0, 1e4, 1e8] {
            let ed = 3.7 * (libm::pow(10.0, -inverse_sqrt / 2.0) - 2.51 * inverse_sqrt / re);
            if ed < 0.0 {
                continue;
            }
            let got = colebrook(re, ed).unwrap();
            assert!(
                (got - expected).abs() <= 32.0 * f64::EPSILON * expected,
                "re={re}, ed={ed}, got={got}, expected={expected}"
            );
        }
    }
}

#[test]
fn colebrook_cancellation_switch_rounded_roots_f32() {
    // These inputs lie at, or beside, a == w/2 in f32. Bisection solves
    // the Colebrook equation directly, independently of the Lambert form.
    for (re, ed) in [
        (0.003_795_689_4_f32, 1.848_391_7_f32),
        (0.001_863_724_3, 1.849_209_8),
    ] {
        let mut lo = 0.0;
        let mut hi = 100.0;
        for _ in 0..100 {
            let mid = f64::midpoint(lo, hi);
            let residual =
                mid + 2.0 * libm::log10(f64::from(ed) / 3.7 + 2.51 * mid / f64::from(re));
            if residual > 0.0 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let low = (1.0 / (hi * hi)) as f32;
        let high = (1.0 / (lo * lo)) as f32;
        assert_eq!(low.to_bits(), high.to_bits());
        assert_eq!(colebrook(re, ed).unwrap().to_bits(), low.to_bits());
    }
}
