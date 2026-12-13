//! Tests for the mutants of `src/colebrook.rs` and `src/simd/mod.rs` listed in
//! `docs/mutants/15-float-src-mod.md`.

use ricemath_fluid_friction::colebrook::colebrook;

// Near the limit `ed -> 3.7` the value `fd` must solve the equation
// `1/sqrt(fd) = -2 log10(ed/3.7 + 2.51 / (re sqrt(fd)))` to a small relative residual.
// The check uses libm-free std f64 maths and no formula of the crate.
#[test]
fn colebrook_near_the_limit_solves_the_equation() {
    let mut checked = 0;
    for re in [0.1_f64, 1.0, 10.0, 1e3, 1e5] {
        for ed in [3.300_000_1_f64, 3.4, 3.6, 3.69, 3.699, 3.6999] {
            let fd = colebrook(re, ed).unwrap();
            assert!(fd.is_finite() && fd > 0.0, "re {re} ed {ed}");
            let y = 1.0 / fd.sqrt();
            let r = y + 2.0 * (ed / 3.7 + 2.51 * y / re).log10();
            assert!(r.abs() <= 1e-9 * y.max(1.0), "re {re} ed {ed} r {r}");
            checked += 1;
        }
    }
    assert_eq!(checked, 30);
}

// At and above the limit there is no value, in f64 and in f32.
#[test]
fn colebrook_has_no_value_at_the_limit() {
    for ed in [3.7_f64, 3.8, 10.0] {
        assert!(colebrook(100.0_f64, ed).is_err(), "ed {ed}");
    }
    assert!(colebrook(100.0_f32, 3.7_f32).is_err());
}

// With the feature `simd` the kernel label follows the documented rule.
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
#[test]
fn simd_kernel_label_is_vector_or_scalar() {
    let name = ricemath_fluid_friction::batch::batch_kernel();
    assert!(name == "x86-64-v3 avx2" || name == "scalar", "{name}");
    let scalar = std::env::var("RICEMATH_FLUID_FRICTION_BATCH_KERNEL").as_deref() == Ok("scalar");
    let vector = std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
    assert_eq!(name == "x86-64-v3 avx2", vector && !scalar);
}
