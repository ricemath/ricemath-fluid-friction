//! Public dispatch parity for fixture, tail, and exceptional lanes.
mod common;
use ricemath_fluid_friction::batch::{
    batch_kernel, darcy_weisbach_batch, friction_factor_batch, friction_factor_with_batch,
};
use ricemath_fluid_friction::{
    Error, Float, Method, darcy_weisbach, friction_factor, friction_factor_with,
};

fn same<T: Float>(a: Result<T, Error>, b: Result<T, Error>) {
    assert_eq!(
        a.map(|x| x.to_f64().to_bits()),
        b.map(|x| x.to_f64().to_bits())
    );
}
fn friction<T: Float>(re: &[T], ed: &[T]) {
    let mut out = vec![Ok(T::ZERO); re.len()];
    for method in [Method::Laminar, Method::Blasius, Method::Clamond] {
        friction_factor_with_batch(method, re, ed, &mut out).unwrap();
        for ((&r, &e), &o) in re.iter().zip(ed).zip(&out) {
            same(o, friction_factor_with(method, r, e));
        }
    }
    friction_factor_batch(re, ed, &mut out).unwrap();
    for ((&r, &e), &o) in re.iter().zip(ed).zip(&out) {
        same(o, friction_factor(r, e));
    }
}
fn pressure<T: Float>(c: [&[T]; 5]) {
    let [a, b, c, d, e] = c;
    let mut out = vec![Ok(T::ZERO); a.len()];
    darcy_weisbach_batch(a, b, c, d, e, &mut out).unwrap();
    for (i, &o) in out.iter().enumerate() {
        same(o, darcy_weisbach(a[i], b[i], c[i], d[i], e[i]));
    }
}
fn fixtures<T: Float>() {
    let rows = common::read_friction(common::friction_file::<T>());
    let (re, ed): (Vec<T>, Vec<T>) = rows
        .iter()
        .filter_map(|r| Some((T::from_f64(r.re?), T::from_f64(r.ed?))))
        .unzip();
    friction(&re, &ed);
    let rows = common::read_pressure::<T>();
    let col = |f: fn(&common::PressureRow) -> f64| {
        rows.iter().map(|r| T::from_f64(f(r))).collect::<Vec<_>>()
    };
    pressure([
        &col(|r| r.fd),
        &col(|r| r.l),
        &col(|r| r.d),
        &col(|r| r.rho),
        &col(|r| r.v),
    ]);
}
#[test]
fn dispatch_matches_scalar_functions() {
    println!("{}", batch_kernel());
    fixtures::<f64>();
    fixtures::<f32>();
}
#[test]
fn odd_lane_counts() {
    for n in 1..=17 {
        let re: Vec<f64> = (0..n).map(|i| 1000.0 + 1000.0 * f64::from(i)).collect();
        let ed = vec![0.0; re.len()];
        friction(&re, &ed);
        pressure([&re; 5]);
        let re: Vec<f32> = (0..n)
            .map(|i| 1000.0 + 1000.0 * f32::from(i16::try_from(i).unwrap()))
            .collect();
        let ed = vec![0.0; re.len()];
        friction(&re, &ed);
        pressure([&re; 5]);
    }
}
#[test]
fn special_values() {
    macro_rules! check {
        ($t:ty) => {{
            let r: [$t; 9] = [
                -0.0,
                <$t>::from_bits(1),
                <$t>::MAX,
                <$t>::NAN,
                <$t>::INFINITY,
                <$t>::from_bits(<$t as Float>::from_f64(2040.0).to_bits() - 1),
                2040.0,
                <$t>::from_bits(<$t as Float>::from_f64(2040.0).to_bits() + 1),
                1.0,
            ];
            for e in [-0.0, <$t>::NAN] {
                friction(&r, &[e; 9]);
            }
            for k in 0..5 {
                let ones = [1.0; 9];
                let mut c = [&ones[..]; 5];
                c[k] = &r;
                pressure(c);
            }
        }};
    }
    check!(f64);
    check!(f32);
}
