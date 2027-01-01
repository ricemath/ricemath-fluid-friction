//! C boundary for the core friction functions, with no formulas or mutable global state.
//!
//! Exports 91 C functions: 64 status and two-input functions, 8 duct functions, plus 19 remaining API functions.
//!
//! Each value function returns an i32 status and writes its value through the last parameter, `out`.
//! Status 0 writes `*out` exactly once; every other status leaves it untouched.
//! A null `out` returns 3 without calling the core. Invalid input returns
//! `1 + 256 * (k + 1)`, where `k` is the zero-based position of the named parameter,
//! or 1 if the name is unknown. Thus invalid `re` returns 257 and invalid `ed` 513.
//! `NoValue` returns 2. Unwinding panics are caught and return 4 without writing.
//! Builds using panic=abort terminate on panic instead of unwinding.
use core::ffi::c_char;
pub mod measured;
mod number_forms;
mod number_forms_generated;
mod uncertain;
pub use number_forms::RmRatio;
pub use number_forms_generated::*;
pub mod whole_task;
use ricemath_fluid_friction::{Error, Float, Method};
pub use uncertain::*;
pub use whole_task::*;
/// Successful evaluation.
pub const RM_FRICTION_OK: i32 = 0;
/// Invalid input; higher bytes may identify the parameter.
pub const RM_FRICTION_INVALID_INPUT: i32 = 1;
/// The core returned `Error::NoValue`.
pub const RM_FRICTION_NO_VALUE: i32 = 2;
/// The output pointer is null.
pub const RM_FRICTION_NULL_POINTER: i32 = 3;
/// An unwinding panic was caught.
pub const RM_FRICTION_PANIC: i32 = 4;
/// An error variant unknown to this boundary version.
pub const RM_FRICTION_UNKNOWN_ERROR: i32 = 5;
/// The requested method is unknown.
pub const RM_FRICTION_UNKNOWN_METHOD: i32 = 6;
// Caller provides null or an aligned, writable output pointer.
unsafe fn run<T: Float>(
    names: &[&str],
    out: *mut T,
    call: impl FnOnce() -> Result<T, Error>,
) -> i32 {
    if out.is_null() {
        return RM_FRICTION_NULL_POINTER;
    }
    match std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) {
        Ok(Ok(value)) => {
            // SAFETY: the caller guarantees alignment and writability; null was checked above.
            unsafe { out.write(value) };
            RM_FRICTION_OK
        }
        Ok(Err(Error::InvalidInput { name, .. })) => {
            RM_FRICTION_INVALID_INPUT
                + names
                    .iter()
                    .position(|&n| n == name)
                    .and_then(|k| i32::try_from(k).ok())
                    .and_then(|k| k.checked_add(1))
                    .and_then(|k| k.checked_mul(256))
                    .unwrap_or(0)
        }
        Ok(Err(Error::NoValue { .. })) => RM_FRICTION_NO_VALUE,
        Ok(Err(_)) => RM_FRICTION_UNKNOWN_ERROR,
        Err(_) => RM_FRICTION_PANIC,
    }
}
macro_rules! re_ed_functions {
    ($($f64:ident, $f32:ident, $core:ident;)*) => {
        $(
            #[doc = concat!("C boundary for `ricemath_fluid_friction::", stringify!($core), "` (f64).")]
            ///
            /// # Safety
            /// `out` must be null, or aligned and writable for one output value.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $f64(re: f64, ed: f64, out: *mut f64) -> i32 {
                // SAFETY: the caller supplies the output pointer required by run.
                unsafe { run(&["re", "ed"], out, || ricemath_fluid_friction::$core(re, ed)) }
            }
            #[doc = concat!("C boundary for `ricemath_fluid_friction::", stringify!($core), "` (f32).")]
            ///
            /// # Safety
            /// `out` must be null, or aligned and writable for one output value.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $f32(re: f32, ed: f32, out: *mut f32) -> i32 {
                // SAFETY: the caller supplies the output pointer required by run.
                unsafe { run(&["re", "ed"], out, || ricemath_fluid_friction::$core(re, ed)) }
            }
        )*
        /// A C friction function taking Reynolds number, relative roughness, and output.
        pub type RmFrictionReEd<T> = unsafe extern "C" fn(re: T, ed: T, out: *mut T) -> i32;
        /// Core names and both C precisions, in the documented function order.
        pub const RE_ED_FUNCTIONS: [(&str, RmFrictionReEd<f64>, RmFrictionReEd<f32>); 30] = [
            $((stringify!($core), $f64, $f32),)*
        ];
    };
}
re_ed_functions! {
    rm_friction_colebrook, rm_friction_colebrook_f32, colebrook;
    rm_friction_clamond, rm_friction_clamond_f32, clamond;
    rm_friction_moody, rm_friction_moody_f32, moody;
    rm_friction_alshul_1952, rm_friction_alshul_1952_f32, alshul_1952;
    rm_friction_wood_1966, rm_friction_wood_1966_f32, wood_1966;
    rm_friction_churchill_1973, rm_friction_churchill_1973_f32, churchill_1973;
    rm_friction_eck_1973, rm_friction_eck_1973_f32, eck_1973;
    rm_friction_jain_1976, rm_friction_jain_1976_f32, jain_1976;
    rm_friction_swamee_jain_1976, rm_friction_swamee_jain_1976_f32, swamee_jain_1976;
    rm_friction_churchill_1977, rm_friction_churchill_1977_f32, churchill_1977;
    rm_friction_chen_1979, rm_friction_chen_1979_f32, chen_1979;
    rm_friction_round_1980, rm_friction_round_1980_f32, round_1980;
    rm_friction_shacham_1980, rm_friction_shacham_1980_f32, shacham_1980;
    rm_friction_barr_1981, rm_friction_barr_1981_f32, barr_1981;
    rm_friction_zigrang_sylvester_1, rm_friction_zigrang_sylvester_1_f32, zigrang_sylvester_1;
    rm_friction_zigrang_sylvester_2, rm_friction_zigrang_sylvester_2_f32, zigrang_sylvester_2;
    rm_friction_haaland, rm_friction_haaland_f32, haaland;
    rm_friction_serghides_1, rm_friction_serghides_1_f32, serghides_1;
    rm_friction_serghides_2, rm_friction_serghides_2_f32, serghides_2;
    rm_friction_tsal_1989, rm_friction_tsal_1989_f32, tsal_1989;
    rm_friction_manadilli_1997, rm_friction_manadilli_1997_f32, manadilli_1997;
    rm_friction_romeo_2002, rm_friction_romeo_2002_f32, romeo_2002;
    rm_friction_sonnad_goudar_2006, rm_friction_sonnad_goudar_2006_f32, sonnad_goudar_2006;
    rm_friction_rao_kumar_2007, rm_friction_rao_kumar_2007_f32, rao_kumar_2007;
    rm_friction_buzzelli_2008, rm_friction_buzzelli_2008_f32, buzzelli_2008;
    rm_friction_avci_karagoz_2009, rm_friction_avci_karagoz_2009_f32, avci_karagoz_2009;
    rm_friction_papaevangelo_2010, rm_friction_papaevangelo_2010_f32, papaevangelo_2010;
    rm_friction_brkic_2011_1, rm_friction_brkic_2011_1_f32, brkic_2011_1;
    rm_friction_brkic_2011_2, rm_friction_brkic_2011_2_f32, brkic_2011_2;
    rm_friction_fang_2011, rm_friction_fang_2011_f32, fang_2011;
}
/// Returns the low-byte status kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_status_kind(status: i32) -> i32 {
    status & 255
}
/// Returns the zero-based invalid input position, or -1 if none is encoded.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_status_input(status: i32) -> i32 {
    if status < 256 { -1 } else { (status >> 8) - 1 }
}
/// Returns a static, nul-terminated name for the status kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_status_name(status: i32) -> *const c_char {
    match rm_friction_status_kind(status) {
        RM_FRICTION_OK => c"ok",
        RM_FRICTION_INVALID_INPUT => c"invalid_input",
        RM_FRICTION_NO_VALUE => c"no_value",
        RM_FRICTION_NULL_POINTER => c"null_pointer",
        RM_FRICTION_PANIC => c"panic",
        RM_FRICTION_UNKNOWN_ERROR => c"unknown_error",
        RM_FRICTION_UNKNOWN_METHOD => c"unknown_method",
        _ => c"unknown",
    }
    .as_ptr()
}
const fn version_bytes() -> [u8; 32] {
    let bytes = ricemath_fluid_friction::VERSION.as_bytes();
    assert!(bytes.len() <= 31);
    let mut result = [0; 32];
    let mut source = bytes;
    let mut destination: &mut [u8] = &mut result;
    while let (Some((byte, rest)), Some((slot, remaining))) =
        (source.split_first(), destination.split_first_mut())
    {
        *slot = *byte;
        source = rest;
        destination = remaining;
    }
    result
}
static VERSION_BYTES: [u8; 32] = version_bytes();
/// Returns the core version as a static, nul-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_version() -> *const c_char {
    VERSION_BYTES.as_ptr().cast()
}
macro_rules! value_functions {
    ($($f64:ident, $f32:ident, $($core:ident)::+($($arg:ident),+);)*) => {
        $(
            #[doc = concat!("C boundary for `ricemath_fluid_friction::", stringify!($($core)::+), "` (f64).")]
            ///
            /// # Safety
            /// `out` must be null, or aligned and writable for one output value.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $f64($($arg: f64,)+ out: *mut f64) -> i32 {
                // SAFETY: the caller supplies the output pointer required by run.
                unsafe { run(&[$(stringify!($arg)),+], out, || ricemath_fluid_friction::$($core)::+($($arg),+)) }
            }
            #[doc = concat!("C boundary for `ricemath_fluid_friction::", stringify!($($core)::+), "` (f32).")]
            ///
            /// # Safety
            /// `out` must be null, or aligned and writable for one output value.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $f32($($arg: f32,)+ out: *mut f32) -> i32 {
                // SAFETY: the caller supplies the output pointer required by run.
                unsafe { run(&[$(stringify!($arg)),+], out, || ricemath_fluid_friction::$($core)::+($($arg),+)) }
            }
        )*
    };
}
value_functions! {
    rm_friction_laminar, rm_friction_laminar_f32, laminar(re);
    rm_friction_blasius, rm_friction_blasius_f32, blasius(re);
    rm_friction_prandtl_von_karman_nikuradse, rm_friction_prandtl_von_karman_nikuradse_f32, prandtl_von_karman_nikuradse(re);
    rm_friction_von_karman, rm_friction_von_karman_f32, von_karman(ed);
    rm_friction_friction_factor, rm_friction_friction_factor_f32, friction_factor(re, ed);
    rm_friction_darcy_weisbach, rm_friction_darcy_weisbach_f32, darcy_weisbach(fd, l, d, rho, v);
    rm_friction_one_phase_dp, rm_friction_one_phase_dp_f32, one_phase_dp(m, rho, mu, d, roughness, l);
    rm_friction_rectangular_laminar_product, rm_friction_rectangular_laminar_product_f32, duct_laminar::rectangular_laminar_product(aspect_ratio);
    rm_friction_annular_laminar_product, rm_friction_annular_laminar_product_f32, duct_laminar::annular_laminar_product(radius_ratio);
    rm_friction_rectangular_hydraulic_diameter, rm_friction_rectangular_hydraulic_diameter_f32, duct_laminar::rectangular_hydraulic_diameter(width, height);
    rm_friction_annular_hydraulic_diameter, rm_friction_annular_hydraulic_diameter_f32, duct_laminar::annular_hydraulic_diameter(inner_radius, outer_radius);
}
/// A C friction function taking one input and an output pointer.
pub type RmFrictionOne<T> = unsafe extern "C" fn(x: T, out: *mut T) -> i32;
/// Reynolds-only core names and both C precisions.
pub const RE_FUNCTIONS: [(&str, RmFrictionOne<f64>, RmFrictionOne<f32>); 3] = [
    ("laminar", rm_friction_laminar, rm_friction_laminar_f32),
    ("blasius", rm_friction_blasius, rm_friction_blasius_f32),
    (
        "prandtl_von_karman_nikuradse",
        rm_friction_prandtl_von_karman_nikuradse,
        rm_friction_prandtl_von_karman_nikuradse_f32,
    ),
];
/// Relative-roughness-only core names and both C precisions.
pub const ED_FUNCTIONS: [(&str, RmFrictionOne<f64>, RmFrictionOne<f32>); 1] = [(
    "von_karman",
    rm_friction_von_karman,
    rm_friction_von_karman_f32,
)];
/// Number of stable C method identifiers.
pub const RM_FRICTION_METHOD_COUNT: i32 = 34;
macro_rules! methods {
    ($($number:literal, $constant:ident, $variant:ident, $text:literal;)*) => {
        $(
            #[doc = concat!("Stable C method number for `Method::", stringify!($variant), "`.")]
            pub const $constant: i32 = $number;
        )*
        fn method_of(number: i32) -> Option<Method> {
            match number { $($constant => Some(Method::$variant),)* _ => None }
        }
        /// Returns a static, nul-terminated method name, or "unknown".
        #[unsafe(no_mangle)]
        pub extern "C" fn rm_friction_method_name(method: i32) -> *const c_char {
            match method { $($constant => $text,)* _ => c"unknown" }.as_ptr()
        }
    };
}
methods! {
    0, RM_FRICTION_METHOD_LAMINAR, Laminar, c"laminar";
    1, RM_FRICTION_METHOD_COLEBROOK, Colebrook, c"colebrook";
    2, RM_FRICTION_METHOD_CLAMOND, Clamond, c"clamond";
    3, RM_FRICTION_METHOD_BLASIUS, Blasius, c"blasius";
    4, RM_FRICTION_METHOD_PRANDTL_VON_KARMAN_NIKURADSE, PrandtlVonKarmanNikuradse, c"prandtl_von_karman_nikuradse";
    5, RM_FRICTION_METHOD_VON_KARMAN, VonKarman, c"von_karman";
    6, RM_FRICTION_METHOD_MOODY, Moody, c"moody";
    7, RM_FRICTION_METHOD_ALSHUL_1952, Alshul1952, c"alshul_1952";
    8, RM_FRICTION_METHOD_WOOD_1966, Wood1966, c"wood_1966";
    9, RM_FRICTION_METHOD_CHURCHILL_1973, Churchill1973, c"churchill_1973";
    10, RM_FRICTION_METHOD_ECK_1973, Eck1973, c"eck_1973";
    11, RM_FRICTION_METHOD_JAIN_1976, Jain1976, c"jain_1976";
    12, RM_FRICTION_METHOD_SWAMEE_JAIN_1976, SwameeJain1976, c"swamee_jain_1976";
    13, RM_FRICTION_METHOD_CHURCHILL_1977, Churchill1977, c"churchill_1977";
    14, RM_FRICTION_METHOD_CHEN_1979, Chen1979, c"chen_1979";
    15, RM_FRICTION_METHOD_ROUND_1980, Round1980, c"round_1980";
    16, RM_FRICTION_METHOD_SHACHAM_1980, Shacham1980, c"shacham_1980";
    17, RM_FRICTION_METHOD_BARR_1981, Barr1981, c"barr_1981";
    18, RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_1, ZigrangSylvester1, c"zigrang_sylvester_1";
    19, RM_FRICTION_METHOD_ZIGRANG_SYLVESTER_2, ZigrangSylvester2, c"zigrang_sylvester_2";
    20, RM_FRICTION_METHOD_HAALAND, Haaland, c"haaland";
    21, RM_FRICTION_METHOD_SERGHIDES_1, Serghides1, c"serghides_1";
    22, RM_FRICTION_METHOD_SERGHIDES_2, Serghides2, c"serghides_2";
    23, RM_FRICTION_METHOD_TSAL_1989, Tsal1989, c"tsal_1989";
    24, RM_FRICTION_METHOD_MANADILLI_1997, Manadilli1997, c"manadilli_1997";
    25, RM_FRICTION_METHOD_ROMEO_2002, Romeo2002, c"romeo_2002";
    26, RM_FRICTION_METHOD_SONNAD_GOUDAR_2006, SonnadGoudar2006, c"sonnad_goudar_2006";
    27, RM_FRICTION_METHOD_RAO_KUMAR_2007, RaoKumar2007, c"rao_kumar_2007";
    28, RM_FRICTION_METHOD_BUZZELLI_2008, Buzzelli2008, c"buzzelli_2008";
    29, RM_FRICTION_METHOD_AVCI_KARAGOZ_2009, AvciKaragoz2009, c"avci_karagoz_2009";
    30, RM_FRICTION_METHOD_PAPAEVANGELO_2010, Papaevangelo2010, c"papaevangelo_2010";
    31, RM_FRICTION_METHOD_BRKIC_2011_1, Brkic2011One, c"brkic_2011_1";
    32, RM_FRICTION_METHOD_BRKIC_2011_2, Brkic2011Two, c"brkic_2011_2";
    33, RM_FRICTION_METHOD_FANG_2011, Fang2011, c"fang_2011";
}
/// Returns the number of supported C method identifiers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_method_count() -> i32 {
    RM_FRICTION_METHOD_COUNT
}
/// Returns the Reynolds number below which the dispatcher selects laminar flow.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_laminar_transition_pipe() -> f64 {
    ricemath_fluid_friction::LAMINAR_TRANSITION_PIPE
}
macro_rules! dispatcher {
    ($name:ident, $ty:ty) => {
        /// C boundary for explicit method selection; null output precedes method validation.
        ///
        /// # Safety
        /// `out` must be null, or aligned and writable for one output value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(method: i32, re: $ty, ed: $ty, out: *mut $ty) -> i32 {
            if out.is_null() {
                return RM_FRICTION_NULL_POINTER;
            }
            let Some(method) = method_of(method) else {
                return RM_FRICTION_UNKNOWN_METHOD;
            };
            // SAFETY: the caller supplies the output pointer required by run.
            // SAFETY: out is an aligned writable local value.
            unsafe {
                run(&["method", "re", "ed"], out, || {
                    ricemath_fluid_friction::friction_factor_with(method, re, ed)
                })
            }
        }
    };
}
dispatcher!(rm_friction_friction_factor_with, f64);
dispatcher!(rm_friction_friction_factor_with_f32, f32);
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_fluid_friction as core_api;
    type Core<T> = fn(T, T) -> Result<T, Error>;

    fn core_functions<T: Float>() -> [Core<T>; 30] {
        [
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
        ]
    }

    #[test]
    fn all_wrappers_match_core_bits_and_status() {
        let core64 = core_functions::<f64>();
        let core32 = core_functions::<f32>();
        for (i, &(name, call64, call32)) in RE_ED_FUNCTIONS.iter().enumerate() {
            for (re, ed) in [
                (1e5, 1e-4),
                (3e3, 0.0),
                (4e8, 0.05),
                (0.0, 0.0),
                (1e5, -1.0),
                (1e5, 4.0),
                (f64::NAN, 0.0),
                (1e5, f64::INFINITY),
            ] {
                let mut out64 = -123.0_f64;
                let mut out32 = -123.0_f32;
                // SAFETY: both outputs are aligned, writable local values.
                let status64 = unsafe { call64(re, ed, &raw mut out64) };
                // SAFETY: out32 is aligned and writable.
                let status32 = unsafe {
                    call32(
                        <f32 as Float>::from_f64(re),
                        <f32 as Float>::from_f64(ed),
                        &raw mut out32,
                    )
                };
                for (status, expected, bits, sentinel) in [
                    (
                        status64,
                        core64[i](re, ed).map(f64::to_bits),
                        out64.to_bits(),
                        (-123.0_f64).to_bits(),
                    ),
                    (
                        status32,
                        core32[i](<f32 as Float>::from_f64(re), <f32 as Float>::from_f64(ed))
                            .map(|v| u64::from(v.to_bits())),
                        u64::from(out32.to_bits()),
                        u64::from((-123.0_f32).to_bits()),
                    ),
                ] {
                    match expected {
                        Ok(value) => {
                            assert_eq!(status, 0, "{name}");
                            assert_eq!(bits, value, "{name}");
                        }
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
        assert_eq!(
            // SAFETY: null output is rejected before the callback runs.
            unsafe { run::<f64>(&["re", "ed"], core::ptr::null_mut(), || panic!("called")) },
            3
        );
        let mut out = -123.0_f64;
        // SAFETY: out is aligned and writable.
        assert_eq!(
            // SAFETY: out is an aligned writable local value.
            unsafe { run(&["re", "ed"], &raw mut out, || panic!("test panic")) },
            4
        );
        assert_eq!(out, -123.0);
        // SAFETY: out is aligned and writable.
        assert_eq!(
            // SAFETY: out is an aligned writable local value.
            unsafe {
                run(&["re", "ed"], &raw mut out, || {
                    Err(Error::InvalidInput {
                        name: "other",
                        reason: "test",
                    })
                })
            },
            1
        );
        assert_eq!(out, -123.0);
    }
    #[test]
    fn helpers_decode_status_and_return_static_strings() {
        for (status, kind, input, name) in [
            (0, 0, -1, c"ok"),
            (1, 1, -1, c"invalid_input"),
            (257, 1, 0, c"invalid_input"),
            (513, 1, 1, c"invalid_input"),
            (2, 2, -1, c"no_value"),
            (3, 3, -1, c"null_pointer"),
            (4, 4, -1, c"panic"),
            (5, 5, -1, c"unknown_error"),
            (6, 6, -1, c"unknown_method"),
            (255, 255, -1, c"unknown"),
            (-1, 255, -1, c"unknown"),
        ] {
            assert_eq!(rm_friction_status_kind(status), kind);
            assert_eq!(rm_friction_status_input(status), input);
            // Compare the text, not the address: a compiler may keep two copies of one constant.
            // SAFETY: rm_friction_status_name returns a pointer to a static NUL-terminated string.
            let got = unsafe { std::ffi::CStr::from_ptr(rm_friction_status_name(status)) };
            assert_eq!(got, name);
            // The header says the text is static: two calls give the same address.
            assert_eq!(
                rm_friction_status_name(status),
                rm_friction_status_name(status)
            );
        }
        // Compare the version as text, not the address.
        // SAFETY: rm_friction_version returns a pointer to a static NUL-terminated string.
        let version = unsafe { std::ffi::CStr::from_ptr(rm_friction_version()) };
        assert_eq!(version.to_bytes(), core_api::VERSION.as_bytes());
        assert_eq!(
            &VERSION_BYTES[..core_api::VERSION.len()],
            core_api::VERSION.as_bytes()
        );
        assert!(
            VERSION_BYTES[core_api::VERSION.len()..]
                .iter()
                .all(|&byte| byte == 0)
        );
    }

    #[test]
    fn method_numbers_names_and_transition() {
        assert_eq!(rm_friction_method_count(), 34);
        assert_eq!(RM_FRICTION_METHOD_COUNT, 34);
        assert_eq!(rm_friction_laminar_transition_pipe(), 2040.0);
        let mut names = std::collections::HashSet::new();
        for n in 0..34 {
            let method = method_of(n).unwrap();
            // SAFETY: the API returns a static nul-terminated string.
            let name = unsafe { std::ffi::CStr::from_ptr(rm_friction_method_name(n)) };
            assert_eq!(name.to_str().unwrap(), method.name());
            assert!(names.insert(name));
        }
        for method in Method::ALL {
            assert_eq!((0..34).filter(|&n| method_of(n) == Some(method)).count(), 1);
        }
        for n in [-1, 34, i32::MIN, i32::MAX] {
            assert_eq!(method_of(n), None);
            // SAFETY: the API returns a static nul-terminated string.
            assert_eq!(
                // SAFETY: method names are static nul-terminated strings.
                unsafe { std::ffi::CStr::from_ptr(rm_friction_method_name(n)) },
                c"unknown"
            );
        }
    }
    macro_rules! check {
        ($ty:ty, $f:ident($($arg:expr),*), $expected:expr, $error:expr) => {{
            let mut out: $ty = -123.0;
            // SAFETY: out is an aligned, writable local value.
            let status = unsafe { $f($($arg,)* &mut out) };
            match $expected {
                Ok(value) => {
                    assert_eq!(status, 0);
                    assert_eq!(out.to_bits(), value.to_bits());
                }
                Err(_) => {
                    assert_eq!(status, $error);
                    let sentinel: $ty = -123.0;
                    assert_eq!(out.to_bits(), sentinel.to_bits());
                }
            }
        }};
    }
    macro_rules! remaining_wrappers {
        ($test:ident, $ty:ty, $index:tt, $lam:ident, $von:ident, $auto:ident,
         $with:ident, $darcy:ident, $dp:ident) => {
            mod $test {
                use super::*;
                #[test]
                fn inputs_and_dispatch() {
                    let cores: [fn($ty) -> Result<$ty, Error>; 3] = [
                        core_api::laminar,
                        core_api::blasius,
                        core_api::prandtl_von_karman_nikuradse,
                    ];
                    for (i, item) in RE_FUNCTIONS.iter().enumerate() {
                        let call = item.$index;
                        check!($ty, call(1e5), cores[i](1e5), 2);
                    }
                    let call = ED_FUNCTIONS[0].$index;
                    check!($ty, call(1e-4), core_api::von_karman::<$ty>(1e-4), 2);
                    check!($ty, $lam(0.0), core_api::laminar::<$ty>(0.0), 257);
                    check!($ty, $von(-1.0), core_api::von_karman::<$ty>(-1.0), 257);
                    check!($ty, $von(0.0), core_api::von_karman::<$ty>(0.0), 2);
                    for n in 0..34 {
                        for re in [1000.0, 1e5] {
                            check!(
                                $ty,
                                $with(n, re, 1e-4),
                                core_api::friction_factor_with::<$ty>(
                                    method_of(n).unwrap(),
                                    re,
                                    1e-4
                                ),
                                2
                            );
                        }
                    }
                    for n in [-1, 34] {
                        check!($ty, $with(n, 1e5, 1e-4), Err::<$ty, _>(()), 6);
                    }
                    check!($ty, $with(1, 0.0, 1e-4), Err::<$ty, _>(()), 513);
                    check!($ty, $with(1, 1e5, -1.0), Err::<$ty, _>(()), 769);
                    for re in [1000.0, 1e5] {
                        check!(
                            $ty,
                            $auto(re, 1e-4),
                            core_api::friction_factor::<$ty>(re, 1e-4),
                            2
                        );
                    }
                }
                #[test]
                fn pressure_and_null_outputs() {
                    check!(
                        $ty,
                        $dp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0),
                        core_api::one_phase_dp::<$ty>(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0),
                        2
                    );
                    check!(
                        $ty,
                        $darcy(0.02, 10.0, 0.1, 1000.0, 2.0),
                        core_api::darcy_weisbach::<$ty>(0.02, 10.0, 0.1, 1000.0, 2.0),
                        2
                    );
                    check!(
                        $ty,
                        $dp(10.0, 0.0, 1e-5, 0.1, 0.0, 1.0),
                        Err::<$ty, _>(()),
                        513
                    );
                    check!(
                        $ty,
                        $dp(10.0, 1000.0, 1e-5, 0.1, -1.0, 1.0),
                        Err::<$ty, _>(()),
                        1281
                    );
                    check!(
                        $ty,
                        $darcy(0.02, 10.0, 0.1, 1000.0, -1.0),
                        Err::<$ty, _>(()),
                        1281
                    );
                    check!(
                        $ty,
                        $darcy(0.02, 10.0, 0.1, 1000.0, 0.0),
                        core_api::darcy_weisbach::<$ty>(0.02, 10.0, 0.1, 1000.0, 0.0),
                        2
                    );
                    // Overflow in a derived Reynolds number names an input absent from this signature.
                    check!(
                        $ty,
                        $dp(<$ty>::MAX, 1.0, <$ty>::MIN_POSITIVE, 1.0, 0.0, 1.0),
                        Err::<$ty, _>(()),
                        1
                    );
                    let null = core::ptr::null_mut();
                    // SAFETY: null output pointers are explicitly supported by every boundary function.
                    unsafe {
                        assert_eq!($lam(1e5, null), 3);
                        assert_eq!($von(1e-4, null), 3);
                        assert_eq!($auto(1e5, 1e-4, null), 3);
                        assert_eq!($with(34, 0.0, -1.0, null), 3);
                        assert_eq!($darcy(0.02, 10.0, 0.1, 1000.0, 2.0, null), 3);
                        assert_eq!($dp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0, null), 3);
                    }
                }
            }
        };
    }
    remaining_wrappers!(
        remaining_f64,
        f64,
        1,
        rm_friction_laminar,
        rm_friction_von_karman,
        rm_friction_friction_factor,
        rm_friction_friction_factor_with,
        rm_friction_darcy_weisbach,
        rm_friction_one_phase_dp
    );
    remaining_wrappers!(
        remaining_f32,
        f32,
        2,
        rm_friction_laminar_f32,
        rm_friction_von_karman_f32,
        rm_friction_friction_factor_f32,
        rm_friction_friction_factor_with_f32,
        rm_friction_darcy_weisbach_f32,
        rm_friction_one_phase_dp_f32
    );
}
