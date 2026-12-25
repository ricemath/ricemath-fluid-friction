//! Optional measured C calls: `rm_friction_<name>_u` and `_f32_u`. Each call takes the plain
//! arguments with every real replaced by a measured struct (`value`, `std_dev`), gives one measured
//! output with a note, and ends with `error_detail`. The work is the independent-input
//! `_propagate` export; this file only converts arguments and keeps outputs unchanged on failure.
//! Check `note` after every call: 1 is `near_limit`, 2 is `unavailable`; see the header.
use core::ffi::c_char;

/// A measured f64 input.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasured {
    /// Value.
    pub value: f64,
    /// Standard deviation.
    pub std_dev: f64,
}
/// A measured f32 input.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasuredF32 {
    /// Value.
    pub value: f32,
    /// Standard deviation.
    pub std_dev: f32,
}
/// A measured f64 output.
#[repr(C)]
#[derive(Debug)]
pub struct RmMeasuredOut {
    /// Value.
    pub value: f64,
    /// Standard deviation.
    pub std_dev: f64,
    /// Note, see the header.
    pub note: i32,
}
/// A measured f32 output.
#[repr(C)]
#[derive(Debug)]
pub struct RmMeasuredOutF32 {
    /// Value.
    pub value: f32,
    /// Standard deviation.
    pub std_dev: f32,
    /// Note, see the header.
    pub note: i32,
}

/// Sets the detail slot to `null_pointer` and returns the status.
fn null_out(error_detail: *mut *const c_char) -> i32 {
    if !error_detail.is_null() {
        // SAFETY: a non-null slot is writable.
        unsafe { error_detail.write(c"null_pointer".as_ptr()) };
    }
    crate::RM_FRICTION_NULL_POINTER
}

macro_rules! measured_exports {
    ($($u:ident, $u32:ident, $p:ident, $p32:ident, [$($arg:ident),+];)*) => {
        $(
            #[doc = concat!("Measured call (f64) over `", stringify!($p), "`.")]
            ///
            /// # Safety
            /// `out` and `error_detail` are NULL or valid for one write.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $u(
                $($arg: RmMeasured,)+ out: *mut RmMeasuredOut, error_detail: *mut *const c_char,
            ) -> i32 {
                if out.is_null() {
                    return null_out(error_detail);
                }
                let x = [$($arg.value),+];
                let s = [$($arg.std_dev),+];
                let (mut v, mut d, mut n) = (0.0_f64, 0.0_f64, 0_i32);
                // SAFETY: the arrays and locals are valid; the optional pointers are NULL.
                let st = unsafe {
                    crate::uncertain::$p(x.as_ptr(), s.as_ptr(), core::ptr::null(), &mut v, &mut d,
                        &mut n, core::ptr::null_mut(), error_detail)
                };
                if st == 0 {
                    // SAFETY: out is non-null and writable.
                    unsafe { out.write(RmMeasuredOut { value: v, std_dev: d, note: n }) };
                }
                st
            }
            #[doc = concat!("Measured call (f32) over `", stringify!($p32), "`.")]
            ///
            /// # Safety
            /// `out` and `error_detail` are NULL or valid for one write.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $u32(
                $($arg: RmMeasuredF32,)+ out: *mut RmMeasuredOutF32, error_detail: *mut *const c_char,
            ) -> i32 {
                if out.is_null() {
                    return null_out(error_detail);
                }
                let x = [$($arg.value),+];
                let s = [$($arg.std_dev),+];
                let (mut v, mut d, mut n) = (0.0_f32, 0.0_f32, 0_i32);
                // SAFETY: the arrays and locals are valid; the optional pointers are NULL.
                let st = unsafe {
                    crate::uncertain::$p32(x.as_ptr(), s.as_ptr(), core::ptr::null(), &mut v, &mut d,
                        &mut n, core::ptr::null_mut(), error_detail)
                };
                if st == 0 {
                    // SAFETY: out is non-null and writable.
                    unsafe { out.write(RmMeasuredOutF32 { value: v, std_dev: d, note: n }) };
                }
                st
            }
        )*
    };
}

measured_exports! {
// GENERATED-MEASURED-BEGIN
    rm_friction_colebrook_u, rm_friction_colebrook_f32_u, rm_friction_colebrook_propagate, rm_friction_colebrook_propagate_f32, [re, ed];
    rm_friction_clamond_u, rm_friction_clamond_f32_u, rm_friction_clamond_propagate, rm_friction_clamond_propagate_f32, [re, ed];
    rm_friction_moody_u, rm_friction_moody_f32_u, rm_friction_moody_propagate, rm_friction_moody_propagate_f32, [re, ed];
    rm_friction_alshul_1952_u, rm_friction_alshul_1952_f32_u, rm_friction_alshul_1952_propagate, rm_friction_alshul_1952_propagate_f32, [re, ed];
    rm_friction_wood_1966_u, rm_friction_wood_1966_f32_u, rm_friction_wood_1966_propagate, rm_friction_wood_1966_propagate_f32, [re, ed];
    rm_friction_churchill_1973_u, rm_friction_churchill_1973_f32_u, rm_friction_churchill_1973_propagate, rm_friction_churchill_1973_propagate_f32, [re, ed];
    rm_friction_eck_1973_u, rm_friction_eck_1973_f32_u, rm_friction_eck_1973_propagate, rm_friction_eck_1973_propagate_f32, [re, ed];
    rm_friction_jain_1976_u, rm_friction_jain_1976_f32_u, rm_friction_jain_1976_propagate, rm_friction_jain_1976_propagate_f32, [re, ed];
    rm_friction_swamee_jain_1976_u, rm_friction_swamee_jain_1976_f32_u, rm_friction_swamee_jain_1976_propagate, rm_friction_swamee_jain_1976_propagate_f32, [re, ed];
    rm_friction_churchill_1977_u, rm_friction_churchill_1977_f32_u, rm_friction_churchill_1977_propagate, rm_friction_churchill_1977_propagate_f32, [re, ed];
    rm_friction_chen_1979_u, rm_friction_chen_1979_f32_u, rm_friction_chen_1979_propagate, rm_friction_chen_1979_propagate_f32, [re, ed];
    rm_friction_round_1980_u, rm_friction_round_1980_f32_u, rm_friction_round_1980_propagate, rm_friction_round_1980_propagate_f32, [re, ed];
    rm_friction_shacham_1980_u, rm_friction_shacham_1980_f32_u, rm_friction_shacham_1980_propagate, rm_friction_shacham_1980_propagate_f32, [re, ed];
    rm_friction_barr_1981_u, rm_friction_barr_1981_f32_u, rm_friction_barr_1981_propagate, rm_friction_barr_1981_propagate_f32, [re, ed];
    rm_friction_zigrang_sylvester_1_u, rm_friction_zigrang_sylvester_1_f32_u, rm_friction_zigrang_sylvester_1_propagate, rm_friction_zigrang_sylvester_1_propagate_f32, [re, ed];
    rm_friction_zigrang_sylvester_2_u, rm_friction_zigrang_sylvester_2_f32_u, rm_friction_zigrang_sylvester_2_propagate, rm_friction_zigrang_sylvester_2_propagate_f32, [re, ed];
    rm_friction_haaland_u, rm_friction_haaland_f32_u, rm_friction_haaland_propagate, rm_friction_haaland_propagate_f32, [re, ed];
    rm_friction_serghides_1_u, rm_friction_serghides_1_f32_u, rm_friction_serghides_1_propagate, rm_friction_serghides_1_propagate_f32, [re, ed];
    rm_friction_serghides_2_u, rm_friction_serghides_2_f32_u, rm_friction_serghides_2_propagate, rm_friction_serghides_2_propagate_f32, [re, ed];
    rm_friction_tsal_1989_u, rm_friction_tsal_1989_f32_u, rm_friction_tsal_1989_propagate, rm_friction_tsal_1989_propagate_f32, [re, ed];
    rm_friction_manadilli_1997_u, rm_friction_manadilli_1997_f32_u, rm_friction_manadilli_1997_propagate, rm_friction_manadilli_1997_propagate_f32, [re, ed];
    rm_friction_romeo_2002_u, rm_friction_romeo_2002_f32_u, rm_friction_romeo_2002_propagate, rm_friction_romeo_2002_propagate_f32, [re, ed];
    rm_friction_sonnad_goudar_2006_u, rm_friction_sonnad_goudar_2006_f32_u, rm_friction_sonnad_goudar_2006_propagate, rm_friction_sonnad_goudar_2006_propagate_f32, [re, ed];
    rm_friction_rao_kumar_2007_u, rm_friction_rao_kumar_2007_f32_u, rm_friction_rao_kumar_2007_propagate, rm_friction_rao_kumar_2007_propagate_f32, [re, ed];
    rm_friction_buzzelli_2008_u, rm_friction_buzzelli_2008_f32_u, rm_friction_buzzelli_2008_propagate, rm_friction_buzzelli_2008_propagate_f32, [re, ed];
    rm_friction_avci_karagoz_2009_u, rm_friction_avci_karagoz_2009_f32_u, rm_friction_avci_karagoz_2009_propagate, rm_friction_avci_karagoz_2009_propagate_f32, [re, ed];
    rm_friction_papaevangelo_2010_u, rm_friction_papaevangelo_2010_f32_u, rm_friction_papaevangelo_2010_propagate, rm_friction_papaevangelo_2010_propagate_f32, [re, ed];
    rm_friction_brkic_2011_1_u, rm_friction_brkic_2011_1_f32_u, rm_friction_brkic_2011_1_propagate, rm_friction_brkic_2011_1_propagate_f32, [re, ed];
    rm_friction_brkic_2011_2_u, rm_friction_brkic_2011_2_f32_u, rm_friction_brkic_2011_2_propagate, rm_friction_brkic_2011_2_propagate_f32, [re, ed];
    rm_friction_fang_2011_u, rm_friction_fang_2011_f32_u, rm_friction_fang_2011_propagate, rm_friction_fang_2011_propagate_f32, [re, ed];
    rm_friction_friction_factor_u, rm_friction_friction_factor_f32_u, rm_friction_friction_factor_propagate, rm_friction_friction_factor_propagate_f32, [re, ed];
    rm_friction_laminar_u, rm_friction_laminar_f32_u, rm_friction_laminar_propagate, rm_friction_laminar_propagate_f32, [re];
    rm_friction_blasius_u, rm_friction_blasius_f32_u, rm_friction_blasius_propagate, rm_friction_blasius_propagate_f32, [re];
    rm_friction_prandtl_von_karman_nikuradse_u, rm_friction_prandtl_von_karman_nikuradse_f32_u, rm_friction_prandtl_von_karman_nikuradse_propagate, rm_friction_prandtl_von_karman_nikuradse_propagate_f32, [re];
    rm_friction_von_karman_u, rm_friction_von_karman_f32_u, rm_friction_von_karman_propagate, rm_friction_von_karman_propagate_f32, [ed];
    rm_friction_darcy_weisbach_u, rm_friction_darcy_weisbach_f32_u, rm_friction_darcy_weisbach_propagate, rm_friction_darcy_weisbach_propagate_f32, [fd, l, d, rho, v];
    rm_friction_one_phase_dp_u, rm_friction_one_phase_dp_f32_u, rm_friction_one_phase_dp_propagate, rm_friction_one_phase_dp_propagate_f32, [m, rho, mu, d, roughness, l];
    rm_friction_rectangular_laminar_product_u, rm_friction_rectangular_laminar_product_f32_u, rm_friction_rectangular_laminar_product_propagate, rm_friction_rectangular_laminar_product_propagate_f32, [aspect_ratio];
    rm_friction_annular_laminar_product_u, rm_friction_annular_laminar_product_f32_u, rm_friction_annular_laminar_product_propagate, rm_friction_annular_laminar_product_propagate_f32, [radius_ratio];
    rm_friction_rectangular_hydraulic_diameter_u, rm_friction_rectangular_hydraulic_diameter_f32_u, rm_friction_rectangular_hydraulic_diameter_propagate, rm_friction_rectangular_hydraulic_diameter_propagate_f32, [width, height];
    rm_friction_annular_hydraulic_diameter_u, rm_friction_annular_hydraulic_diameter_f32_u, rm_friction_annular_hydraulic_diameter_propagate, rm_friction_annular_hydraulic_diameter_propagate_f32, [inner_radius, outer_radius];
// GENERATED-MEASURED-END
}

macro_rules! with_u {
    ($($u:ident, $p:ident, $m:ident, $o:ident, $t:ty;)*) => {
        $(
            #[doc = concat!("Measured call of `friction_factor_with` over `", stringify!($p), "`.")]
            ///
            /// # Safety
            /// `out` and `error_detail` are NULL or valid for one write.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $u(
                method: i32, re: $m, ed: $m, out: *mut $o, error_detail: *mut *const c_char,
            ) -> i32 {
                if out.is_null() {
                    return null_out(error_detail);
                }
                let x = [re.value, ed.value];
                let s = [re.std_dev, ed.std_dev];
                let (mut v, mut d, mut n) = (<$t>::default(), <$t>::default(), 0_i32);
                // SAFETY: the arrays and locals are valid; the optional pointers are NULL.
                let st = unsafe {
                    crate::uncertain::$p(method, x.as_ptr(), s.as_ptr(), core::ptr::null(), &mut v,
                        &mut d, &mut n, core::ptr::null_mut(), error_detail)
                };
                if st == 0 {
                    // SAFETY: out is non-null and writable.
                    unsafe { out.write($o { value: v, std_dev: d, note: n }) };
                }
                st
            }
        )*
    };
}
with_u! {
    rm_friction_friction_factor_with_u, rm_friction_friction_factor_with_propagate, RmMeasured, RmMeasuredOut, f64;
    rm_friction_friction_factor_with_f32_u, rm_friction_friction_factor_with_propagate_f32, RmMeasuredF32, RmMeasuredOutF32, f32;
}
