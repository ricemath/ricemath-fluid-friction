//! Public dispatch parity for fixture, tail, and exceptional lanes.
mod common;
use ricemath_fluid_friction::batch::{
    batch_kernel, darcy_weisbach_batch, friction_factor_batch, friction_factor_with_batch,
};
use ricemath_fluid_friction::{
    Error, Float, Method, darcy_weisbach, friction_factor, friction_factor_with,
};
fn same<T: Float>(a: Result<T, Error>, b: Result<T, Error>) {
    let bits = |r: Result<T, Error>| r.map(|x| x.to_f64().to_bits());
    assert_eq!(bits(a), bits(b));
}
fn friction<T: Float>(re: &[T], ed: &[T]) {
    let mut out = vec![Ok(T::ZERO); re.len()];
    for method in Method::ALL {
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
    let c: [Vec<T>; 5] = core::array::from_fn(|i| {
        rows.iter()
            .map(|r| T::from_f64([r.fd, r.l, r.d, r.rho, r.v][i]))
            .collect()
    });
    pressure(c.each_ref().map(Vec::as_slice));
}
#[test]
fn dispatch_matches_scalar_functions() {
    println!("{}", batch_kernel());
    fixtures::<f64>();
    fixtures::<f32>();
}
#[test]
fn odd_lane_counts() {
    for n in (0..=17).chain([31, 32, 33, 63, 64, 65, 127, 128, 129]) {
        fn check<T: Float>(n: i32) {
            let re: Vec<T> = (0..n)
                .map(|i| T::from_f64(1000.0 + 1000.0 * f64::from(i)))
                .collect();
            friction(&re, &vec![T::ZERO; re.len()]);
            pressure([&re; 5]);
        }
        check::<f64>(n);
        check::<f32>(n);
    }
}
#[test]
fn special_values() {
    macro_rules! check {
        ($t:ty) => {{
            let t = <$t as Float>::from_f64(2040.0).to_bits();
            let r = [
                0.0,
                -0.0,
                -1.0,
                <$t>::NEG_INFINITY,
                <$t>::MIN_POSITIVE,
                <$t>::from_bits(1),
                <$t>::MAX,
                <$t>::NAN,
                <$t>::INFINITY,
            ];
            let r = [
                r.as_slice(),
                &[<$t>::from_bits(t - 1), 2040.0, <$t>::from_bits(t + 1), 1.0],
            ]
            .concat();
            for e in [
                0.0,
                -0.0,
                -1.0,
                <$t>::INFINITY,
                <$t>::NEG_INFINITY,
                <$t>::NAN,
            ] {
                friction(&r, &vec![e; r.len()]);
            }
            for k in 0..5 {
                let ones = vec![1.0; r.len()];
                let mut c = [&ones[..]; 5];
                c[k] = &r;
                pressure(c);
            }
        }};
    }
    check!(f64);
    check!(f32);
}

#[test]
#[cfg(not(feature = "simd"))]
fn default_dispatch_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

#[cfg(all(feature = "simd", feature = "std"))]
fn parity_child() -> std::process::Command {
    let exe = std::env::current_exe().unwrap();
    // The cross-target gate supplies a QEMU runner; child processes need it too.
    if cfg!(target_arch = "aarch64") {
        if let Ok(runner) = std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER") {
            let mut words = runner.split_whitespace();
            if let Some(program) = words.next() {
                let mut command = std::process::Command::new(program);
                command.args(words).arg(&exe);
                return command;
            }
        }
    }
    std::process::Command::new(exe)
}

#[test]
#[cfg(all(feature = "simd", feature = "std"))]
fn batch_paths_have_identical_bits() {
    const CHILD: &str = "RICEMATH_BATCH_PARITY_CHILD";
    if std::env::var_os(CHILD).is_some() {
        fn snapshot<T: Float>() {
            let special = [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, 1e-40, 2040.0];
            let re: Vec<T> = (0..65)
                .map(|i| {
                    T::from_f64(if i < special.len() {
                        special[i]
                    } else {
                        1000.0 * f64::from(u32::try_from(i).unwrap())
                    })
                })
                .collect();
            let ed = vec![T::from_f64(1e-4); re.len()];
            let mut out = vec![Ok(T::ZERO); re.len()];
            let bits = |out: &[Result<T, Error>]| {
                out.iter()
                    .map(|r| r.map(|v| v.to_f64().to_bits()))
                    .collect::<Vec<_>>()
            };
            for method in Method::ALL {
                friction_factor_with_batch(method, &re, &ed, &mut out).unwrap();
                println!("bits: {:?}", bits(&out));
            }
            friction_factor_batch(&re, &ed, &mut out).unwrap();
            println!("bits: {:?}", bits(&out));
            for k in 0..5 {
                let mut c = [&ed[..]; 5];
                c[k] = &re;
                let [a, b, c, d, e] = c;
                darcy_weisbach_batch(a, b, c, d, e, &mut out).unwrap();
                println!("bits: {:?}", bits(&out));
            }
        }
        snapshot::<f64>();
        snapshot::<f32>();
        return;
    }
    let run = |scalar| {
        let mut child = parity_child();
        child.args(["--exact", "batch_paths_have_identical_bits", "--nocapture"]);
        child.env(CHILD, "1");
        if scalar {
            child.env("RICEMATH_FLUID_FRICTION_BATCH_KERNEL", "scalar");
        } else {
            child.env_remove("RICEMATH_FLUID_FRICTION_BATCH_KERNEL");
        }
        let output = child.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("bits:"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let scalar = run(true);
    assert_eq!(scalar.len(), 2 * (Method::ALL.len() + 6));
    assert_eq!(scalar, run(false));
}
