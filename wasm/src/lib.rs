#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::CStr, sync::Mutex};
    static LOCK: Mutex<()> = Mutex::new(());

    fn text(ptr: *const core::ffi::c_char) -> &'static CStr {
        // SAFETY: callers pass only static nul-terminated C API strings.
        unsafe { CStr::from_ptr(ptr) }
    }
    macro_rules! precision_tests {
        ($test:ident, $ty:ty, $index:tt, $field:ident, $direct:ident, $auto:ident,
         $with:ident, $darcy:ident, $dp:ident, $cauto:ident, $cwith:ident, $cdarcy:ident, $cdp:ident) => {
            #[test]
            fn $test() {
                let _guard = LOCK.lock().unwrap();
                let read = || {
                    // SAFETY: LOCK serializes every test that accesses the buffers.
                    unsafe { (*BUFFERS.0.get()).$field }
                };
                macro_rules! parity {
                    ($wasm:expr, $c:ident($($arg:expr),*)) => {{
                        let mut expected: $ty = 0.0;
                        // SAFETY: expected is an aligned, writable local value.
                        let status = unsafe { capi::$c($($arg,)* &mut expected) };
                        let before = read().to_bits();
                        assert_eq!($wasm, status);
                        assert_eq!(read().to_bits(), if status == 0 { expected.to_bits() } else { before });
                    }};
                }
                for n in 0..34 {
                    let name = text(method_text(n)).to_str().unwrap();
                    let (re, ed) = (1e5, 1e-4);
                    let mut expected: $ty = 0.0;
                    // SAFETY: every selected C function receives an aligned writable local.
                    let status = unsafe {
                        if let Some(row) = capi::RE_ED_FUNCTIONS.iter().find(|row| row.0 == name) {
                            row.$index(re, ed, &mut expected)
                        } else if let Some(row) = capi::RE_FUNCTIONS.iter().find(|row| row.0 == name) {
                            row.$index(re, &mut expected)
                        } else {
                            let row = capi::ED_FUNCTIONS.iter().find(|row| row.0 == name).unwrap();
                            row.$index(ed, &mut expected)
                        }
                    };
                    assert_eq!(status, 0, "{name}");
                    assert_eq!($direct(n, re, ed), status, "{name}");
                    assert_eq!(read().to_bits(), expected.to_bits(), "{name}");
                    for re in [1000.0, 1e5] {
                        parity!($with(n, re, ed), $cwith(n as i32, re, ed));
                        parity!($auto(re, ed), $cauto(re, ed));
                    }
                }
                parity!($dp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0), $cdp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0));
                parity!($darcy(0.02, 10.0, 0.1, 1000.0, 2.0), $cdarcy(0.02, 10.0, 0.1, 1000.0, 2.0));
                let before = read().to_bits();
                for n in [34, i32::MAX as u32 + 1, u32::MAX] {
                    assert_eq!($direct(n, 1e5, 1e-4), 6);
                    assert_eq!($with(n, 1e5, 1e-4), 6);
                    assert_eq!(read().to_bits(), before);
                }
                for (n, re, ed, status) in [
                    (1, 0.0, 1e-4, 257), (1, 1e5, 4.0, 2), (5, 1e5, -1.0, 257),
                    (1, <$ty>::NAN, 0.0, 257), (1, 1e5, <$ty>::INFINITY, 513),
                ] {
                    assert_eq!($direct(n, re, ed), status);
                    assert_eq!(read().to_bits(), before);
                }
                assert_eq!($with(1, 0.0, 1e-4), 513);
                assert_eq!(read().to_bits(), before);
                parity!($auto(0.0, 0.0), $cauto(0.0, 0.0));
                parity!($darcy(-1.0, 10.0, 0.1, 1000.0, 2.0), $cdarcy(-1.0, 10.0, 0.1, 1000.0, 2.0));
                parity!($dp(10.0, 1000.0, 0.0, 0.1, 0.0, 1.0), $cdp(10.0, 1000.0, 0.0, 0.1, 0.0, 1.0));
            }
        };
    }
    precision_tests!(parity_f64, f64, 1, f64_out, rm_friction_wasm_direct,
        rm_friction_wasm_friction_factor, rm_friction_wasm_friction_factor_with,
        rm_friction_wasm_darcy_weisbach, rm_friction_wasm_one_phase_dp,
        rm_friction_friction_factor, rm_friction_friction_factor_with,
        rm_friction_darcy_weisbach, rm_friction_one_phase_dp);
    precision_tests!(parity_f32, f32, 2, f32_out, rm_friction_wasm_direct_f32,
        rm_friction_wasm_friction_factor_f32, rm_friction_wasm_friction_factor_with_f32,
        rm_friction_wasm_darcy_weisbach_f32, rm_friction_wasm_one_phase_dp_f32,
        rm_friction_friction_factor_f32, rm_friction_friction_factor_with_f32,
        rm_friction_darcy_weisbach_f32, rm_friction_one_phase_dp_f32);

    #[test]
    fn metadata() {
        let _guard = LOCK.lock().unwrap();
        assert_eq!(rm_friction_wasm_method_count(), 34);
        for (n, name) in [(0, c"laminar"), (33, c"fang_2011"), (34, c"unknown"), (u32::MAX, c"unknown")] {
            assert_eq!(text(method_text(n)), name);
            assert_eq!(rm_friction_wasm_method_name(n), method_text(n) as usize as u32);
        }
        for (n, name) in [(0, c"ok"), (1, c"invalid_input"), (6, c"unknown_method")] {
            assert_eq!(text(status_text(n)), name);
            assert_eq!(rm_friction_wasm_status_name(n), status_text(n) as usize as u32);
        }
        assert_eq!(rm_friction_wasm_laminar_transition_pipe(), 2040.0);
        assert_eq!(text(version_text()).to_str().unwrap(), ricemath_fluid_friction::VERSION);
        assert_eq!(rm_friction_wasm_version(), version_text() as usize as u32);
        assert_eq!(rm_friction_wasm_out_ptr(), f64_ptr() as usize as u32);
        assert_eq!(rm_friction_wasm_out_ptr_f32(), f32_ptr() as usize as u32);
    }
}
