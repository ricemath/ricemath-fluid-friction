//! Regression tests for the status input-position decoding boundary.

use core::ffi::CStr;
use ricemath_fluid_friction::Error;
use ricemath_fluid_friction_capi as capi;

#[test]
fn status_input_decodes_exact_byte_boundary() {
    // Given raw C status words at and around the first encoded input position,
    // when the exported decoder is called, then it preserves the byte boundary.
    for (status, expected) in [
        (i32::MIN, -1),
        (-1, -1),
        (0, -1),
        (1, -1),
        (255, -1),
        (256, 0),
        (257, 0),
        (511, 0),
        (512, 1),
        (513, 1),
        (i32::MAX, 8_388_606),
    ] {
        assert_eq!(capi::rm_friction_status_input(status), expected, "{status}");
    }
}

#[test]
fn status_input_matches_exported_core_errors() {
    // Given invalid core inputs, when the C boundary returns their status,
    // then its exact code, kind, name, position, and unchanged output agree.
    for (re, ed, name, code, position) in [
        (0.0, 0.0, "re", 257, 0),
        (100_000.0, -1.0, "ed", 513, 1),
    ] {
        assert!(matches!(
            ricemath_fluid_friction::colebrook(re, ed),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name
        ));
        let mut out = 42.0_f64;
        // SAFETY: out is aligned and writable for one f64.
        let status = unsafe { capi::rm_friction_colebrook(re, ed, &raw mut out) };
        assert_eq!(status, code);
        assert_eq!(capi::rm_friction_status_kind(status), 1);
        assert_eq!(capi::rm_friction_status_input(status), position);
        // SAFETY: the exported helper returns a static, nul-terminated string.
        let kind_name = unsafe { CStr::from_ptr(capi::rm_friction_status_name(status)) };
        assert_eq!(kind_name, c"invalid_input");
        assert_eq!(out.to_bits(), 42.0_f64.to_bits());
    }
}
