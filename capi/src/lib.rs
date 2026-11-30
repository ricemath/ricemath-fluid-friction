#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_fluid_friction as core_api;

    #[test]
    fn all_wrappers_match_core_bits_and_status() {
        type Core<T> = fn(T, T) -> Result<T, Error>;
        let core64: [Core<f64>; 30] = [
            core_api::colebrook,
            core_api::clamond,
            core_api::moody,
            core_api::alshul_1952,
            core_api::wood_1966,
            core_api::churchill_1973,
            core_api::eck_1973,
            core_api::jain_1976,
            core_api::swamee_jain_1976,
            core_api::churchill_1977,
            core_api::chen_1979,
            core_api::round_1980,
            core_api::shacham_1980,
            core_api::barr_1981,
            core_api::zigrang_sylvester_1,
            core_api::zigrang_sylvester_2,
            core_api::haaland,
            core_api::serghides_1,
            core_api::serghides_2,
            core_api::tsal_1989,
            core_api::manadilli_1997,
            core_api::romeo_2002,
            core_api::sonnad_goudar_2006,
            core_api::rao_kumar_2007,
            core_api::buzzelli_2008,
            core_api::avci_karagoz_2009,
            core_api::papaevangelo_2010,
            core_api::brkic_2011_1,
            core_api::brkic_2011_2,
            core_api::fang_2011,
        ];
        let core32: [Core<f32>; 30] = [
            core_api::colebrook,
            core_api::clamond,
            core_api::moody,
            core_api::alshul_1952,
            core_api::wood_1966,
            core_api::churchill_1973,
            core_api::eck_1973,
            core_api::jain_1976,
            core_api::swamee_jain_1976,
            core_api::churchill_1977,
            core_api::chen_1979,
            core_api::round_1980,
            core_api::shacham_1980,
            core_api::barr_1981,
            core_api::zigrang_sylvester_1,
            core_api::zigrang_sylvester_2,
            core_api::haaland,
            core_api::serghides_1,
            core_api::serghides_2,
            core_api::tsal_1989,
            core_api::manadilli_1997,
            core_api::romeo_2002,
            core_api::sonnad_goudar_2006,
            core_api::rao_kumar_2007,
            core_api::buzzelli_2008,
            core_api::avci_karagoz_2009,
            core_api::papaevangelo_2010,
            core_api::brkic_2011_1,
            core_api::brkic_2011_2,
            core_api::fang_2011,
        ];
        for (i, &(name, call64, call32)) in RE_ED_FUNCTIONS.iter().enumerate() {
            for (re, ed) in [(1e5, 1e-4), (3e3, 0.0), (4e8, 0.05), (0.0, 0.0), (1e5, -1.0), (1e5, 4.0), (f64::NAN, 0.0), (1e5, f64::INFINITY)] {
                let mut out64 = -123.0_f64;
                let mut out32 = -123.0_f32;
                // SAFETY: both outputs are aligned, writable local values.
                let status64 = unsafe { call64(re, ed, &mut out64) };
                // SAFETY: out32 is aligned and writable.
                let status32 = unsafe { call32(re as f32, ed as f32, &mut out32) };
                for (status, expected, bits, sentinel) in [
                    (status64, core64[i](re, ed).map(f64::to_bits), out64.to_bits(), (-123.0_f64).to_bits()),
                    (status32, core32[i](re as f32, ed as f32).map(|v| u64::from(v.to_bits())), u64::from(out32.to_bits()), u64::from((-123.0_f32).to_bits())),
                ] {
                    match expected {
                        Ok(value) => { assert_eq!(status, 0, "{name}"); assert_eq!(bits, value, "{name}"); }
                        Err(error) => {
                            let expected_status = match error {
                                Error::InvalidInput { name: "re", .. } => 257,
                                Error::InvalidInput { name: "ed", .. } => 513,
                                Error::InvalidInput { .. } => 1,
                                Error::NoValue { .. } => 2,
                                _ => 5,
                            };
                            assert_eq!(status, expected_status, "{name}");
                            assert_eq!(bits, sentinel, "{name}");
                        }
                    }
                }
            }
            // SAFETY: null outputs are expressly supported by every wrapper.
            assert_eq!(unsafe { call64(1e5, 0.0, core::ptr::null_mut()) }, 3);
            // SAFETY: null outputs are expressly supported by every wrapper.
            assert_eq!(unsafe { call32(1e5, 0.0, core::ptr::null_mut()) }, 3);
        }
    }

    #[test]
    fn runner_guards_null_panics_and_unknown_input_names() {
        // SAFETY: null is permitted, and the closure must never be called.
        assert_eq!(unsafe { run::<f64>(&["re", "ed"], core::ptr::null_mut(), || panic!("called")) }, 3);
        let mut out = -123.0_f64;
        // SAFETY: out is aligned and writable.
        assert_eq!(unsafe { run(&["re", "ed"], &mut out, || panic!("test panic")) }, 4);
        assert_eq!(out, -123.0);
        // SAFETY: out is aligned and writable.
        assert_eq!(unsafe { run(&["re", "ed"], &mut out, || Err(Error::InvalidInput { name: "other", reason: "test" })) }, 1);
        assert_eq!(out, -123.0);
    }

    #[test]
    fn helpers_decode_status_and_return_static_strings() {
        for (status, kind, input, name) in [(0, 0, -1, c"ok"), (1, 1, -1, c"invalid_input"), (257, 1, 0, c"invalid_input"), (513, 1, 1, c"invalid_input"), (2, 2, -1, c"no_value"), (3, 3, -1, c"null_pointer"), (4, 4, -1, c"panic"), (5, 5, -1, c"unknown_error"), (6, 6, -1, c"unknown_method"), (255, 255, -1, c"unknown"), (-1, 255, -1, c"unknown")] {
            assert_eq!(rm_friction_status_kind(status), kind);
            assert_eq!(rm_friction_status_input(status), input);
            assert_eq!(rm_friction_status_name(status), name.as_ptr());
        }
        assert_eq!(rm_friction_version(), VERSION_BYTES.as_ptr().cast());
        assert_eq!(&VERSION_BYTES[..core_api::VERSION.len()], core_api::VERSION.as_bytes());
        assert!(VERSION_BYTES[core_api::VERSION.len()..].iter().all(|&byte| byte == 0));
    }
}
