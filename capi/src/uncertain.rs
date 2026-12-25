//! Optional C uncertainty boundary: one `_propagate` export per precision for each core
//! `_propagate` function. No formulas live here; the core does the propagation.
//!
//! Layout of a call (f64 shown): `x` and `std_dev` are arrays of the inputs in the order of the
//! plain function; `correlation` is NULL (independent) or an N by N row-major matrix; the single
//! output goes to `out_value[0]`, `out_std_dev[0]` and `out_note[0]`; `out_grad` is NULL or N
//! partial derivatives (also of exact inputs); `error_detail` is NULL or receives a static text.
//! Memory of the outputs is written only when the status is 0.
//!
//! Note: 0 is nothing to report, else `kind + 256 * (input position + 1)`; kind 1 is `near_limit`
//! and kind 2 is `unavailable`. A note keeps status 0.
use core::ffi::{CStr, c_char};
use ricemath_fluid_friction::uncertain::{Propagated, UncertainError, WarningKind};
use ricemath_fluid_friction::{Error, Float};

/// The standard deviation of an input is negative, infinite or NaN; the input is encoded.
pub const RM_FRICTION_BAD_STD_DEV: i32 = 7;
/// The correlation matrix is not valid.
pub const RM_FRICTION_BAD_CORRELATION: i32 = 8;
/// The only output is unavailable (a jump, or a slope that is not finite).
pub const RM_FRICTION_UNAVAILABLE: i32 = 9;
/// Note kind: an input or seam is within 2 standard deviations of a limit.
pub const RM_FRICTION_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable.
pub const RM_FRICTION_NOTE_UNAVAILABLE: i32 = 2;

fn encode(kind: i32, names: &[&str], name: &str) -> i32 {
    names
        .iter()
        .position(|&n| n == name)
        .and_then(|k| i32::try_from(k).ok())
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .map_or(kind, |p| kind + p)
}

fn set_detail(detail: *mut *const c_char, text: &'static CStr) {
    if !detail.is_null() {
        // SAFETY: the caller passes NULL or an aligned writable pointer slot.
        unsafe { detail.write(text.as_ptr()) };
    }
}

fn detail_of(name: &str) -> &'static CStr {
    match name {
        "re" => c"re",
        "ed" => c"ed",
        "fd" => c"fd",
        "l" => c"l",
        "d" => c"d",
        "rho" => c"rho",
        "v" => c"v",
        "m" => c"m",
        "mu" => c"mu",
        "roughness" => c"roughness",
        "width" => c"width",
        "height" => c"height",
        "inner_radius" => c"inner_radius",
        "outer_radius" => c"outer_radius",
        _ => c"input",
    }
}

/// Returns a static, nul-terminated text for a note.
#[unsafe(no_mangle)]
pub extern "C" fn rm_friction_note_text(note: i32) -> *const c_char {
    if note == 0 {
        return c"none".as_ptr();
    }
    match note & 255 {
        RM_FRICTION_NOTE_NEAR_LIMIT => c"near_limit",
        RM_FRICTION_NOTE_UNAVAILABLE => c"unavailable",
        _ => c"unknown",
    }
    .as_ptr()
}

type Call<T, const N: usize> =
    dyn FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>;

/// The pointers of one call.
struct Ptrs<T> {
    x: *const T,
    std_dev: *const T,
    correlation: *const T,
    out_value: *mut T,
    out_std_dev: *mut T,
    out_note: *mut i32,
    out_grad: *mut T,
    error_detail: *mut *const c_char,
}

/// Copies `n` values from a non-null pointer.
unsafe fn read_all<T: Float>(p: *const T, n: usize) -> Vec<T> {
    // SAFETY: the caller gives a non-null pointer to n readable values.
    unsafe { core::slice::from_raw_parts(p, n) }.to_vec()
}

/// Writes one value through a non-null pointer.
unsafe fn put<T>(p: *mut T, v: T) {
    // SAFETY: the caller gives a non-null, aligned, writable pointer.
    unsafe { p.write(v) };
}

/// Shared body. `call` runs the core `_propagate` function.
// The caller passes NULL or valid pointers for N inputs and one output.
unsafe fn run_propagate<T: Float, const N: usize>(
    names: &[&str; N],
    p: &Ptrs<T>,
    call: Box<Call<T, N>>,
) -> i32 {
    let detail = p.error_detail;
    if p.x.is_null()
        || p.std_dev.is_null()
        || p.out_value.is_null()
        || p.out_std_dev.is_null()
        || p.out_note.is_null()
    {
        set_detail(detail, c"null_pointer");
        return crate::RM_FRICTION_NULL_POINTER;
    }
    let zero = T::from_f64(0.0);
    let mut xs = [zero; N];
    let mut sd = [zero; N];
    // SAFETY: x is non-null and holds N values.
    let xv = unsafe { read_all(p.x, N) };
    // SAFETY: std_dev is non-null and holds N values.
    let sv = unsafe { read_all(p.std_dev, N) };
    for (d, s) in xs.iter_mut().zip(&xv) {
        *d = *s;
    }
    for (d, s) in sd.iter_mut().zip(&sv) {
        *d = *s;
    }
    let mut matrix = [[zero; N]; N];
    if !p.correlation.is_null() {
        // SAFETY: a non-null correlation holds N * N values.
        let flat = unsafe { read_all(p.correlation, N * N) };
        for (row, src) in matrix.iter_mut().zip(flat.chunks(N)) {
            for (d, s) in row.iter_mut().zip(src) {
                *d = *s;
            }
        }
    }
    let corr = if p.correlation.is_null() {
        None
    } else {
        Some(&matrix)
    };
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| call(xs, sd, corr)))
    else {
        return crate::RM_FRICTION_PANIC;
    };
    match result {
        Ok(r) => {
            let note = r.output.warning.map_or(0, |w| match w.kind {
                WarningKind::NearLimit => encode(RM_FRICTION_NOTE_NEAR_LIMIT, names, w.input),
                _ => RM_FRICTION_NOTE_NEAR_LIMIT,
            });
            // SAFETY: required pointers were checked.
            unsafe { put(p.out_value, r.output.value) };
            // SAFETY: required pointers were checked.
            unsafe { put(p.out_std_dev, r.output.std_dev) };
            // SAFETY: required pointers were checked.
            unsafe { put(p.out_note, note) };
            if !p.out_grad.is_null() {
                // SAFETY: a non-null out_grad holds N values.
                unsafe { core::slice::from_raw_parts_mut(p.out_grad, N) }
                    .copy_from_slice(&r.gradient);
            }
            crate::RM_FRICTION_OK
        }
        Err(UncertainError::BadStdDev { input }) => {
            set_detail(detail, c"std_dev");
            encode(RM_FRICTION_BAD_STD_DEV, names, input)
        }
        Err(UncertainError::BadCorrelation { .. }) => {
            set_detail(detail, c"correlation");
            RM_FRICTION_BAD_CORRELATION
        }
        Err(UncertainError::Unavailable(_)) => {
            set_detail(detail, c"unavailable");
            RM_FRICTION_UNAVAILABLE
        }
        Err(UncertainError::Plain(Error::InvalidInput { name, .. })) => {
            set_detail(detail, detail_of(name));
            encode(crate::RM_FRICTION_INVALID_INPUT, names, name)
        }
        Err(UncertainError::Plain(Error::NoValue { .. })) => {
            set_detail(detail, c"no_value");
            crate::RM_FRICTION_NO_VALUE
        }
        Err(_) => crate::RM_FRICTION_UNKNOWN_ERROR,
    }
}

macro_rules! propagate_exports {
    ($($f64:ident, $f32:ident, [$($name:literal),+], $core:path;)*) => {
        $(
            #[doc = concat!("Propagation for `", stringify!($core), "` (f64).")]
            ///
            /// # Safety
            /// Each pointer is NULL where NULL is allowed, or valid for the documented count.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $f64(
                x: *const f64, std_dev: *const f64, correlation: *const f64,
                out_value: *mut f64, out_std_dev: *mut f64, out_note: *mut i32,
                out_grad: *mut f64, error_detail: *mut *const c_char,
            ) -> i32 {
                let p = Ptrs { x, std_dev, correlation, out_value, out_std_dev, out_note,
                    out_grad, error_detail };
                // SAFETY: the caller meets the pointer rules above.
                unsafe { run_propagate(&[$($name),+], &p, Box::new(|x, s, c| $core(x, s, c))) }
            }
            #[doc = concat!("Propagation for `", stringify!($core), "` (f32).")]
            ///
            /// # Safety
            /// Each pointer is NULL where NULL is allowed, or valid for the documented count.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $f32(
                x: *const f32, std_dev: *const f32, correlation: *const f32,
                out_value: *mut f32, out_std_dev: *mut f32, out_note: *mut i32,
                out_grad: *mut f32, error_detail: *mut *const c_char,
            ) -> i32 {
                let p = Ptrs { x, std_dev, correlation, out_value, out_std_dev, out_note,
                    out_grad, error_detail };
                // SAFETY: the caller meets the pointer rules above.
                unsafe { run_propagate(&[$($name),+], &p, Box::new(|x, s, c| $core(x, s, c))) }
            }
        )*
    };
}

use ricemath_fluid_friction as core_api;
propagate_exports! {
    rm_friction_colebrook_propagate, rm_friction_colebrook_propagate_f32, ["re", "ed"], core_api::colebrook_propagate;
    rm_friction_clamond_propagate, rm_friction_clamond_propagate_f32, ["re", "ed"], core_api::clamond_propagate;
    rm_friction_moody_propagate, rm_friction_moody_propagate_f32, ["re", "ed"], core_api::moody_propagate;
    rm_friction_alshul_1952_propagate, rm_friction_alshul_1952_propagate_f32, ["re", "ed"], core_api::alshul_1952_propagate;
    rm_friction_wood_1966_propagate, rm_friction_wood_1966_propagate_f32, ["re", "ed"], core_api::wood_1966_propagate;
    rm_friction_churchill_1973_propagate, rm_friction_churchill_1973_propagate_f32, ["re", "ed"], core_api::churchill_1973_propagate;
    rm_friction_eck_1973_propagate, rm_friction_eck_1973_propagate_f32, ["re", "ed"], core_api::eck_1973_propagate;
    rm_friction_jain_1976_propagate, rm_friction_jain_1976_propagate_f32, ["re", "ed"], core_api::jain_1976_propagate;
    rm_friction_swamee_jain_1976_propagate, rm_friction_swamee_jain_1976_propagate_f32, ["re", "ed"], core_api::swamee_jain_1976_propagate;
    rm_friction_churchill_1977_propagate, rm_friction_churchill_1977_propagate_f32, ["re", "ed"], core_api::churchill_1977_propagate;
    rm_friction_chen_1979_propagate, rm_friction_chen_1979_propagate_f32, ["re", "ed"], core_api::chen_1979_propagate;
    rm_friction_round_1980_propagate, rm_friction_round_1980_propagate_f32, ["re", "ed"], core_api::round_1980_propagate;
    rm_friction_shacham_1980_propagate, rm_friction_shacham_1980_propagate_f32, ["re", "ed"], core_api::shacham_1980_propagate;
    rm_friction_barr_1981_propagate, rm_friction_barr_1981_propagate_f32, ["re", "ed"], core_api::barr_1981_propagate;
    rm_friction_zigrang_sylvester_1_propagate, rm_friction_zigrang_sylvester_1_propagate_f32, ["re", "ed"], core_api::zigrang_sylvester_1_propagate;
    rm_friction_zigrang_sylvester_2_propagate, rm_friction_zigrang_sylvester_2_propagate_f32, ["re", "ed"], core_api::zigrang_sylvester_2_propagate;
    rm_friction_haaland_propagate, rm_friction_haaland_propagate_f32, ["re", "ed"], core_api::haaland_propagate;
    rm_friction_serghides_1_propagate, rm_friction_serghides_1_propagate_f32, ["re", "ed"], core_api::serghides_1_propagate;
    rm_friction_serghides_2_propagate, rm_friction_serghides_2_propagate_f32, ["re", "ed"], core_api::serghides_2_propagate;
    rm_friction_tsal_1989_propagate, rm_friction_tsal_1989_propagate_f32, ["re", "ed"], core_api::tsal_1989_propagate;
    rm_friction_manadilli_1997_propagate, rm_friction_manadilli_1997_propagate_f32, ["re", "ed"], core_api::manadilli_1997_propagate;
    rm_friction_romeo_2002_propagate, rm_friction_romeo_2002_propagate_f32, ["re", "ed"], core_api::romeo_2002_propagate;
    rm_friction_sonnad_goudar_2006_propagate, rm_friction_sonnad_goudar_2006_propagate_f32, ["re", "ed"], core_api::sonnad_goudar_2006_propagate;
    rm_friction_rao_kumar_2007_propagate, rm_friction_rao_kumar_2007_propagate_f32, ["re", "ed"], core_api::rao_kumar_2007_propagate;
    rm_friction_buzzelli_2008_propagate, rm_friction_buzzelli_2008_propagate_f32, ["re", "ed"], core_api::buzzelli_2008_propagate;
    rm_friction_avci_karagoz_2009_propagate, rm_friction_avci_karagoz_2009_propagate_f32, ["re", "ed"], core_api::avci_karagoz_2009_propagate;
    rm_friction_papaevangelo_2010_propagate, rm_friction_papaevangelo_2010_propagate_f32, ["re", "ed"], core_api::papaevangelo_2010_propagate;
    rm_friction_brkic_2011_1_propagate, rm_friction_brkic_2011_1_propagate_f32, ["re", "ed"], core_api::brkic_2011_1_propagate;
    rm_friction_brkic_2011_2_propagate, rm_friction_brkic_2011_2_propagate_f32, ["re", "ed"], core_api::brkic_2011_2_propagate;
    rm_friction_fang_2011_propagate, rm_friction_fang_2011_propagate_f32, ["re", "ed"], core_api::fang_2011_propagate;
    rm_friction_friction_factor_propagate, rm_friction_friction_factor_propagate_f32, ["re", "ed"], core_api::friction_factor_propagate;
    rm_friction_laminar_propagate, rm_friction_laminar_propagate_f32, ["re"], core_api::laminar_propagate;
    rm_friction_blasius_propagate, rm_friction_blasius_propagate_f32, ["re"], core_api::blasius_propagate;
    rm_friction_prandtl_von_karman_nikuradse_propagate, rm_friction_prandtl_von_karman_nikuradse_propagate_f32, ["re"], core_api::prandtl_von_karman_nikuradse_propagate;
    rm_friction_von_karman_propagate, rm_friction_von_karman_propagate_f32, ["ed"], core_api::von_karman_propagate;
    rm_friction_darcy_weisbach_propagate, rm_friction_darcy_weisbach_propagate_f32, ["fd", "l", "d", "rho", "v"], core_api::darcy_weisbach_propagate;
    rm_friction_one_phase_dp_propagate, rm_friction_one_phase_dp_propagate_f32, ["m", "rho", "mu", "d", "roughness", "l"], core_api::one_phase_dp_propagate;
    rm_friction_rectangular_laminar_product_propagate, rm_friction_rectangular_laminar_product_propagate_f32, ["aspect_ratio"], core_api::duct_laminar::rectangular_laminar_product_propagate;
    rm_friction_annular_laminar_product_propagate, rm_friction_annular_laminar_product_propagate_f32, ["radius_ratio"], core_api::duct_laminar::annular_laminar_product_propagate;
    rm_friction_rectangular_hydraulic_diameter_propagate, rm_friction_rectangular_hydraulic_diameter_propagate_f32, ["width", "height"], core_api::duct_laminar::rectangular_hydraulic_diameter_propagate;
    rm_friction_annular_hydraulic_diameter_propagate, rm_friction_annular_hydraulic_diameter_propagate_f32, ["inner_radius", "outer_radius"], core_api::duct_laminar::annular_hydraulic_diameter_propagate;
}

macro_rules! with_exports {
    ($($name:ident, $t:ty;)*) => {
        $(
            /// Propagation for `friction_factor_with` with an explicit method number.
            ///
            /// # Safety
            /// Each pointer is NULL where NULL is allowed, or valid for the documented count.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $name(
                method: i32,
                x: *const $t, std_dev: *const $t, correlation: *const $t,
                out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32,
                out_grad: *mut $t, error_detail: *mut *const c_char,
            ) -> i32 {
                let p = Ptrs { x, std_dev, correlation, out_value, out_std_dev, out_note,
                    out_grad, error_detail };
                if p.out_value.is_null() {
                    return crate::RM_FRICTION_NULL_POINTER;
                }
                let Some(m) = crate::method_of(method) else {
                    return crate::RM_FRICTION_UNKNOWN_METHOD;
                };
                // SAFETY: the caller meets the pointer rules above.
                unsafe {
                    run_propagate(&["re", "ed"], &p, Box::new(move |x, s, c| {
                        core_api::friction_factor_with_propagate(m, x, s, c)
                    }))
                }
            }
        )*
    };
}
with_exports! {
    rm_friction_friction_factor_with_propagate, f64;
    rm_friction_friction_factor_with_propagate_f32, f32;
}
