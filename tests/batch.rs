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
    match (x, y) {
        (Ok(a), Ok(b)) => a.to_f64().to_bits() == b.to_f64().to_bits(),
        (Err(a), Err(b)) => a == b,
        _ => false,
    }
}

fn zero<T: Float>(n: usize) -> Vec<Result<T, Error>> {
    vec![Ok(T::ZERO); n]
}

fn check_friction<T: Float>(re: &[T], ed: &[T]) {
    for method in Method::ALL {
        let mut out = zero::<T>(re.len());
        assert_eq!(friction_factor_with_batch(method, re, ed, &mut out), Ok(()));
        for ((&r, &e), o) in re.iter().zip(ed).zip(&out) {
            assert!(
                same(*o, friction_factor_with(method, r, e)),
                "{method:?} {:e} {:e}",
                r.to_f64(),
                e.to_f64()
            );
        }
    }
    let mut out = zero::<T>(re.len());
    assert_eq!(friction_factor_batch(re, ed, &mut out), Ok(()));
    for ((&r, &e), o) in re.iter().zip(ed).zip(&out) {
        assert!(
            same(*o, friction_factor(r, e)),
            "default {:e} {:e}",
            r.to_f64(),
            e.to_f64()
        );
    }
}

fn fixture_lanes<T: Float>() {
    let rows = common::read_friction(common::friction_file::<T>());
    let pairs: Vec<(T, T)> = rows
        .iter()
        .filter_map(|r| Some((T::from_f64(r.re?), T::from_f64(r.ed?))))
        .collect();
    assert_ne!(pairs.len(), 0);
    let (re, ed): (Vec<T>, Vec<T>) = pairs.into_iter().unzip();
    check_friction(&re, &ed);
}

#[test]
fn fixture_lanes_equal_scalar_f64() {
    fixture_lanes::<f64>();
}

#[test]
fn fixture_lanes_equal_scalar_f32() {
    fixture_lanes::<f32>();
}

fn pressure_lanes<T: Float>() {
    let rows = common::read_pressure::<T>();
    let col = |f: fn(&common::PressureRow) -> f64| -> Vec<T> {
        rows.iter().map(|r| T::from_f64(f(r))).collect()
    };
    let (fd, l, d, rho, v) = (
        col(|r| r.fd),
        col(|r| r.l),
        col(|r| r.d),
        col(|r| r.rho),
        col(|r| r.v),
    );
    let mut out = zero::<T>(rows.len());
    assert_eq!(
        darcy_weisbach_batch(&fd, &l, &d, &rho, &v, &mut out),
        Ok(())
    );
    for (k, o) in out.iter().enumerate() {
        let at = |s: &[T]| s.get(k).copied().unwrap_or(T::ZERO);
        let want = darcy_weisbach(at(&fd), at(&l), at(&d), at(&rho), at(&v));
        assert!(same(*o, want), "lane {k}");
    }
}

#[test]
fn pressure_lanes_equal_scalar() {
    pressure_lanes::<f64>();
    pressure_lanes::<f32>();
}

fn edge_values<T: Float>() -> (Vec<T>, Vec<T>) {
    let res = [
        0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::from_bits(1),
        2039.9999,
        2040.0,
        1e300,
        5e4,
    ];
    let eds = [-0.0, -1e-3, f64::NAN, f64::INFINITY, 4.0, 1e-4];
    let mut re = Vec::new();
    let mut ed = Vec::new();
    for &r in &res {
        for &e in &eds {
            re.push(T::from_f64(r));
            ed.push(T::from_f64(e));
        }
    }
    (re, ed)
}

fn edge<T: Float>() {
    let (re, ed) = edge_values::<T>();
    check_friction(&re, &ed);
    let vals = [0.0, 1.0, f64::from_bits(1), -1.0, f64::NAN, 1e200, 2.0];
    let mut cols: [Vec<T>; 5] = Default::default();
    for (k, c) in cols.iter_mut().enumerate() {
        for i in 0..vals.len() * 3 {
            let x = vals.get((i + k * 2) % vals.len()).copied().unwrap_or(1.0);
            c.push(T::from_f64(if i % 5 == k { 1.0 } else { x }));
        }
    }
    let [fd, l, d, rho, v] = &cols;
    let mut out = zero::<T>(fd.len());
    assert_eq!(darcy_weisbach_batch(fd, l, d, rho, v, &mut out), Ok(()));
    for (k, o) in out.iter().enumerate() {
        let at = |s: &[T]| s.get(k).copied().unwrap_or(T::ZERO);
        assert!(
            same(*o, darcy_weisbach(at(fd), at(l), at(d), at(rho), at(v))),
            "lane {k}"
        );
    }
}

#[test]
fn edge_lanes() {
    edge::<f64>();
    edge::<f32>();
}

#[test]
fn chunk_edges() {
    for n in [0_u32, 1, 63, 64, 65, 200] {
        let re: Vec<f64> = (0..n)
            .map(|i| 500.0 + 37.0 * f64::from(i) * f64::from(i))
            .collect();
        let ed: Vec<f64> = (0..n).map(|i| 1e-5 * f64::from(i)).collect();
        check_friction(&re, &ed);
        let ones: Vec<f64> = (0..n).map(|i| 1.0 + f64::from(i)).collect();
        let mut out = zero::<f64>(ones.len());
        assert_eq!(
            darcy_weisbach_batch(&ones, &ones, &ones, &ones, &ones, &mut out),
            Ok(())
        );
        for (&x, o) in ones.iter().zip(&out) {
            assert!(same(*o, darcy_weisbach(x, x, x, x, x)));
        }
    }
}

#[test]
fn length_mismatch() {
    let mut out = vec![Err(Error::NoValue { reason: "sentinel" }); 3];
    let before = out.clone();
    let three = [1e5_f64; 3];
    let two = [1e5_f64; 2];
    let e = |expected, found| Err(BatchError::LengthMismatch { expected, found });
    assert_eq!(friction_factor_batch(&three, &two, &mut out), e(3, 2));
    assert_eq!(
        friction_factor_with_batch(Method::Blasius, &two, &three, &mut out),
        e(2, 3)
    );
    assert_eq!(
        friction_factor_batch(&three, &three, &mut out[..2]),
        e(3, 2)
    );
    for k in 0..5 {
        let mut cols = [&three[..]; 5];
        cols[k] = &two[..];
        let [a, b, c, d, f] = cols;
        let found = if k == 0 { 3 } else { 2 };
        let expected = if k == 0 { 2 } else { 3 };
        assert_eq!(
            darcy_weisbach_batch(a, b, c, d, f, &mut out),
            e(expected, found)
        );
    }
    assert_eq!(
        darcy_weisbach_batch(&three, &three, &three, &three, &three, &mut out[..1]),
        e(3, 1)
    );
    assert_eq!(out, before);
}

#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
