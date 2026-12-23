//! The `_propagate` C exports: replay of the reference table, error numbers, notes and output safety.
use ricemath_fluid_friction_capi::*;
use std::ffi::{CStr, c_char};

type Prop2 = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut *const c_char,
) -> i32;

fn call2(
    f: Prop2,
    x: [f64; 2],
    sd: [f64; 2],
    corr: Option<[f64; 4]>,
) -> (i32, f64, f64, i32, [f64; 2]) {
    let (mut v, mut s, mut n, mut g) = (-1.0, -1.0, -1, [-1.0; 2]);
    let c = corr.as_ref().map_or(core::ptr::null(), |c| c.as_ptr());
    // SAFETY: every pointer is valid for its documented count.
    let st = unsafe {
        f(
            x.as_ptr(),
            sd.as_ptr(),
            c,
            &raw mut v,
            &raw mut s,
            &raw mut n,
            g.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    (st, v, s, n, g)
}

#[test]
fn replay_reference_rows_through_the_c_exports() {
    let table: [(&str, Prop2); 5] = [
        ("colebrook", rm_friction_colebrook_propagate),
        ("moody", rm_friction_moody_propagate),
        ("alshul_1952", rm_friction_alshul_1952_propagate),
        ("friction_factor", rm_friction_friction_factor_propagate),
        ("clamond", rm_friction_clamond_propagate),
    ];
    let text = include_str!("../../tests/data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let Some((_, call)) = table.iter().find(|(n, _)| *n == f[0]) else {
            continue;
        };
        let num = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        let (st, v, s, note, g) = call2(*call, [num(f[1]), num(f[2])], [0.0, 0.0], None);
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs() + 1e-30;
        assert_eq!(st, 0, "{}", f[0]);
        assert!(
            close(v, num(f[3])) && close(g[0], num(f[4])) && close(g[1], num(f[5])),
            "{line}"
        );
        assert_eq!((s, note), (0.0, 0), "exact inputs");
        rows += 1;
    }
    assert!(rows >= 10, "{rows}");
}

#[test]
fn correlation_gradient_and_errors() {
    let f: Prop2 = rm_friction_colebrook_propagate;
    let x = [1e5, 1e-4];
    let sd = [1e3, 1e-5];
    let (st, _, s0, _, g) = call2(f, x, sd, None);
    assert_eq!(st, 0);
    let (st, _, s1, _, _) = call2(f, x, sd, Some([1.0, 0.5, 0.5, 1.0]));
    assert_eq!(st, 0);
    let var =
        g[0] * g[0] * sd[0] * sd[0] + g[1] * g[1] * sd[1] * sd[1] + g[0] * g[1] * sd[0] * sd[1];
    assert!((s1 * s1 - var).abs() <= 1e-9 * var && s1 != s0);
    // A bad std_dev, a bad matrix and a bad input leave the sentinels alone.
    assert_eq!(call2(f, x, [-1.0, 0.0], None).0, 7 + 256);
    assert_eq!(call2(f, x, [0.0, f64::NAN], None).0, 7 + 512);
    assert_eq!(call2(f, x, sd, Some([1.0, 2.0, 2.0, 1.0])).0, 8);
    let r = call2(f, [-1.0, 1e-4], [0.0, 0.0], None);
    assert_eq!((r.0, r.1, r.3), (257, -1.0, -1));
    // SAFETY: NULL x is checked first.
    let st = unsafe {
        f(
            core::ptr::null(),
            sd.as_ptr(),
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(st, 3);
}

#[test]
fn note_text_and_near_limit_note() {
    let (st, _, _, note, _) = call2(
        rm_friction_colebrook_propagate,
        [1e5, 1e-5],
        [1e3, 1e-5],
        None,
    );
    assert_eq!((st, note), (0, 1 + 256 * 2));
    // SAFETY: the returned text is static and nul-terminated.
    let t = |n: i32| {
        unsafe { CStr::from_ptr(rm_friction_note_text(n)) }
            .to_str()
            .map(str::to_owned)
    };
    assert_eq!(t(0).as_deref(), Ok("none"));
    assert_eq!(t(note).as_deref(), Ok("near_limit"));
    assert_eq!(t(2 + 256).as_deref(), Ok("unavailable"));
}
