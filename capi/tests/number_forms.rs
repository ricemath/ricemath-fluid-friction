//! Coverage and integer precision checks for the generated C number forms.
use ricemath_fluid_friction_capi::*;

#[test]
fn rounded_forms_refuse_loss_of_integer_precision() {
    let mut out = -1.0;
    // SAFETY: out is aligned and writable for each call.
    unsafe {
        assert_ne!(
            rm_friction_laminar_i64(9_007_199_254_740_993, &raw mut out),
            0
        );
        assert_eq!(out, -1.0);
        assert_ne!(
            rm_friction_laminar_ratio(RmRatio { num: 1, den: 0 }, &raw mut out),
            0
        );
        assert_eq!(out, -1.0);
        assert_ne!(
            rm_friction_laminar_ratio(
                RmRatio {
                    num: 9_007_199_254_740_993,
                    den: 1
                },
                &raw mut out
            ),
            0
        );
        assert_eq!(out, -1.0);
        assert_eq!(rm_friction_laminar_i64(128, &raw mut out), 0);
        assert_eq!(out, 0.5);
    }
}

#[test]
fn f32_overflow_leaves_output_untouched() {
    let mut out = -1.0_f32;
    // SAFETY: out is aligned and writable.
    unsafe {
        assert_ne!(rm_friction_laminar_f32(f32::from_bits(1), &raw mut out), 0);
    }
    assert_eq!(out, -1.0);
}

#[test]
fn index_coverage_and_generated_text_are_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
