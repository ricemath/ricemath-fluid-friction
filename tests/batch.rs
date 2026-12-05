//! The batch functions give the scalar bits on every lane.
mod common;

use ricemath_fluid_friction::batch::{
    BatchError, batch_kernel, darcy_weisbach_batch, friction_factor_batch,
    friction_factor_with_batch,
};
use ricemath_fluid_friction::dispatch::{Method, friction_factor, friction_factor_with};
use ricemath_fluid_friction::pressure::darcy_weisbach;
use ricemath_fluid_friction::{Error, Float};

fn same<T: Float>(x: Result<T, Error>, y: Result<T, Error>) -> bool {
    x.map(|a| a.to_f64().to_bits()) == y.map(|b| b.to_f64().to_bits())
}

fn zero<T: Float>(n: usize) -> Vec<Result<T, Error>> {
    vec![Ok(T::ZERO); n]
}
fn check_friction<T: Float>(re: &[T], ed: &[T]) {
    for method in Method::ALL.map(Some).into_iter().chain([None]) {
        let mut out = zero::<T>(re.len());
        let run = match method {
            Some(m) => friction_factor_with_batch(m, re, ed, &mut out),
            None => friction_factor_batch(re, ed, &mut out),
        };
        assert_eq!(run, Ok(()));
        for ((&r, &e), o) in re.iter().zip(ed).zip(&out) {
            let want =
                method.map_or_else(|| friction_factor(r, e), |m| friction_factor_with(m, r, e));
            assert!(same(*o, want), "{method:?}");
        }
    }
}

fn fixture_lanes<T: Float>() {
    let rows = common::read_friction(common::friction_file::<T>());
    let (re, ed): (Vec<f64>, Vec<f64>) = rows.iter().filter_map(|r| Some((r.re?, r.ed?))).unzip();
    assert_ne!(re.len(), 0);
    check_friction(&conv::<T>(&re), &conv::<T>(&ed));
}

#[test]
fn fixture_lanes_equal_scalar_f64() {
    fixture_lanes::<f64>();
}

#[test]
fn fixture_lanes_equal_scalar_f32() {
    fixture_lanes::<f32>();
}

fn check_pressure<T: Float>(c: [&[T]; 5]) {
    let [fd, l, d, rho, v] = c;
    let mut out = zero::<T>(fd.len());
    assert_eq!(darcy_weisbach_batch(fd, l, d, rho, v, &mut out), Ok(()));
    for (k, o) in out.iter().enumerate() {
        let at = |s: &[T]| s.get(k).copied().unwrap_or(T::ZERO);
        let want = darcy_weisbach(at(fd), at(l), at(d), at(rho), at(v));
        assert!(same(*o, want), "lane {k}");
    }
}

fn conv<T: Float>(x: &[f64]) -> Vec<T> {
    x.iter().map(|&v| T::from_f64(v)).collect()
}

fn pressure_lanes<T: Float>() {
    let rows = common::read_pressure::<T>();
    let col = |f: fn(&common::PressureRow) -> f64| -> Vec<T> {
        conv(&rows.iter().map(f).collect::<Vec<_>>())
    };
    let (fd, l, d) = (col(|r| r.fd), col(|r| r.l), col(|r| r.d));
    check_pressure([&fd, &l, &d, &col(|r| r.rho), &col(|r| r.v)]);
}

#[test]
fn pressure_lanes_equal_scalar() {
    pressure_lanes::<f64>();
    pressure_lanes::<f32>();
}

fn edge<T: Float>() {
    let nan = f64::NAN;
    let res = [
        0.0,
        -1.0,
        nan,
        f64::INFINITY,
        5e-324,
        2039.9999,
        2040.0,
        1e300,
    ];
    let eds = [-0.0, -1e-3, nan, f64::INFINITY, 4.0];
    let pairs = res.iter().flat_map(|&r| eds.iter().map(move |&e| (r, e)));
    let (re, ed): (Vec<f64>, Vec<f64>) = pairs.unzip();
    check_friction(&conv::<T>(&re), &conv::<T>(&ed));
    let vals = [0.0, 1.0, 5e-324, -1.0, nan, 1e200, 2.0];
    let col = |k: usize| -> Vec<T> {
        let at = |i: usize| vals.get((i + k * 2) % vals.len()).copied().unwrap_or(1.0);
        conv(
            &(0..21)
                .map(|i| if i % 5 == k { 1.0 } else { at(i) })
                .collect::<Vec<_>>(),
        )
    };
    check_pressure([&col(0), &col(1), &col(2), &col(3), &col(4)]);
}

#[test]
fn edge_lanes() {
    edge::<f64>();
    edge::<f32>();
}

#[test]
fn chunk_edges() {
    for n in [0_u32, 1, 63, 64, 65, 200] {
        let re: Vec<f64> = (0..n).map(|i| 500.0 + 37.0 * f64::from(i * i)).collect();
        let ed: Vec<f64> = (0..n).map(|i| 1e-5 * f64::from(i)).collect();
        check_friction(&re, &ed);
        let ones: Vec<f64> = (0..n).map(|i| 1.0 + f64::from(i)).collect();
        check_pressure([&ones, &ones, &ones, &ones, &ones]);
    }
}
#[test]
fn length_mismatch() {
    let mut out = vec![Err(Error::NoValue { reason: "sentinel" }); 3];
    let before = out.clone();
    let (three, two) = ([1e5_f64; 3], [1e5_f64; 2]);
    let e = |expected, found| Err(BatchError::LengthMismatch { expected, found });
    assert_eq!(friction_factor_batch(&three, &two, &mut out), e(3, 2));
    let r = friction_factor_with_batch(Method::Blasius, &two, &three, &mut out);
    assert_eq!(r, e(2, 3));
    let r = friction_factor_batch(&three, &three, &mut out[..2]);
    assert_eq!(r, e(3, 2));
    for k in 0..5 {
        let mut c = [&three[..]; 5];
        c[k] = &two[..];
        let [a, b, x, d, f] = c;
        let want = if k == 0 { e(2, 3) } else { e(3, 2) };
        assert_eq!(darcy_weisbach_batch(a, b, x, d, f, &mut out), want);
    }
    let r = darcy_weisbach_batch(&three, &three, &three, &three, &three, &mut out[..1]);
    assert_eq!(r, e(3, 1));
    assert_eq!(out, before);
}

#[test]
#[cfg(feature = "simd")]
fn kernel_name() {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    let vector = std::env::var("RICEMATH_FLUID_FRICTION_BATCH_KERNEL").as_deref() != Ok("scalar")
        && std::is_x86_feature_detected!("avx2")
        && std::is_x86_feature_detected!("fma");
    #[cfg(all(feature = "std", target_arch = "aarch64"))]
    let vector = std::env::var("RICEMATH_FLUID_FRICTION_BATCH_KERNEL").as_deref() != Ok("scalar")
        && cfg!(target_feature = "neon");
    #[cfg(not(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64"))))]
    let vector = cfg!(any(
        all(target_arch = "x86_64", target_feature = "avx2"),
        all(target_arch = "aarch64", target_feature = "neon")
    ));
    let expected = if !vector {
        "scalar"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64 neon"
    } else {
        "x86-64-v3 avx2"
    };
    assert_eq!(batch_kernel(), expected);
}

#[test]
#[cfg(not(feature = "simd"))]
fn default_kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}
