//! Tests that kill mutants which the other tests of `src/float.rs` and `src/simd/mod.rs` do not catch.
//!
//! The mutants that no test can tell from the real code are listed in
//! `docs/mutants/5-float-src-mod.md` with the reason.

use ricemath_fluid_friction::batch::batch_kernel;
use ricemath_fluid_friction::Float;

/// IEEE 754 quiet NaN in binary64 (exponent all ones, quiet bit 51 set, rest zero).
const QUIET_NAN_F64: u64 = 0x7ff8_0000_0000_0000;
/// IEEE 754 quiet NaN in binary32 (exponent all ones, quiet bit 22 set, rest zero).
const QUIET_NAN_F32: u32 = 0x7fc0_0000;
const SIGN_F64: u64 = 0x8000_0000_0000_0000;
const SIGN_F32: u32 = 0x8000_0000;

// A quiet NaN keeps its quiet bit when narrowed: the bit must be set, not toggled.
#[test]
fn narrowing_a_quiet_nan_keeps_it_quiet() {
    for (input, expected) in [
        (QUIET_NAN_F64, QUIET_NAN_F32),
        (QUIET_NAN_F64 | SIGN_F64, QUIET_NAN_F32 | SIGN_F32),
    ] {
        let narrowed = <f32 as Float>::from_f64(f64::from_bits(input));
        assert!(narrowed.is_nan());
        assert_eq!(narrowed.to_bits(), expected, "input {input:#018x}");
    }
}

// A signaling NaN is quieted: the result is a NaN with the quiet bit set.
#[test]
fn narrowing_a_signaling_nan_sets_the_quiet_bit() {
    for input in [0x7ff0_0000_0000_0001_u64, 0x7ff4_0000_0000_0000] {
        let narrowed = <f32 as Float>::from_f64(f64::from_bits(input));
        assert!(narrowed.is_nan());
        assert_ne!(narrowed.to_bits() & 0x0040_0000, 0, "input {input:#018x}");
    }
}

// The kernel label follows the documented selection rule of `batch_kernel`.
#[test]
fn batch_kernel_label_follows_the_selection_rule() {
    let label = batch_kernel();
    assert!(
        ["scalar", "x86-64-v3 avx2", "aarch64 neon"].contains(&label),
        "unknown label {label:?}"
    );
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    {
        let forced =
            std::env::var("RICEMATH_FLUID_FRICTION_BATCH_KERNEL").as_deref() == Ok("scalar");
        let cpu = std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
        let expected = if !forced && cpu {
            "x86-64-v3 avx2"
        } else {
            "scalar"
        };
        assert_eq!(label, expected);
    }
    #[cfg(not(feature = "simd"))]
    assert_eq!(label, "scalar");
}

// The label is stable between calls (the selection is made once).
#[test]
fn batch_kernel_label_is_stable() {
    assert_eq!(batch_kernel(), batch_kernel());
}
