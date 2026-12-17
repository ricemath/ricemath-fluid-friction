//! C string characters compare as `u8` or `c_char`, never as `i8`.
use core::ffi::{CStr, c_char};
use ricemath_fluid_friction_capi as capi;

fn bytes_of(ptr: *const c_char) -> &'static [u8] {
    // SAFETY: the C API returns a static, nul-terminated string.
    unsafe { CStr::from_ptr(ptr) }.to_bytes()
}

fn character_eq(got: c_char, want: u8) -> bool {
    let same_character = got == c_char::from_ne_bytes([want]);
    let unsigned = u8::from_ne_bytes(got.to_ne_bytes());
    same_character && unsigned == want
}

// Given a C API name, when its characters are read, then they match as unsigned bytes.
#[test]
fn status_and_method_names_match_as_unsigned_bytes() {
    let method = bytes_of(capi::rm_friction_method_name(33));
    assert_eq!(method, b"fang_2011");
    for (got, want) in method.iter().zip(b"fang_2011".iter()) {
        assert!(character_eq(c_char::from_ne_bytes([*got]), *want));
    }
    let status = bytes_of(capi::rm_friction_status_name(1));
    assert_eq!(status, b"invalid_input");
    let version = bytes_of(capi::rm_friction_version());
    assert_ne!(version, [] as [u8; 0]);
    for byte in version {
        assert!(character_eq(c_char::from_ne_bytes([*byte]), *byte));
    }
}

// Given a byte above 127, when it is compared, then `c_char` matches and `i8` is not an index.
#[test]
fn high_byte_compares_as_c_char_not_as_i8() {
    let want = 0xE9_u8;
    let got = c_char::from_ne_bytes([want]);
    assert!(character_eq(got, want));
    let signed = i8::from_ne_bytes([want]);
    assert!(signed < 0);
    assert!(usize::try_from(signed).is_err());
    assert_eq!(usize::from(want), 0xE9);
}
