//! Coverage and integer precision checks for the generated C number forms.
use ricemath_fluid_friction_capi::*;

#[test]
fn rounded_forms_refuse_loss_of_integer_precision() {
    let mut out = -1.0;
    // SAFETY: out is aligned and writable for each call.
    unsafe {
        assert_ne!(rm_friction_laminar_i64(9_007_199_254_740_993, &mut out), 0);
        assert_eq!(out, -1.0);
        assert_ne!(
            rm_friction_laminar_ratio(RmRatio { num: 1, den: 0 }, &mut out),
            0
        );
        assert_eq!(out, -1.0);
        assert_ne!(
            rm_friction_laminar_ratio(
                RmRatio {
                    num: 9_007_199_254_740_993,
                    den: 1
                },
                &mut out
            ),
            0
        );
        assert_eq!(out, -1.0);
        assert_eq!(rm_friction_laminar_i64(128, &mut out), 0);
        assert_eq!(out, 0.5);
    }
}
